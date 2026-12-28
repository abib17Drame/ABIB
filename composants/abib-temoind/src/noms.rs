// SPDX-License-Identifier: GPL-3.0-or-later
//! Le nom de domaine derrière une adresse, d'après les réponses de `systemd-resolved`.
use std::collections::{HashMap, VecDeque};
use std::io::{ErrorKind, Read, Write};
use std::net::IpAddr;
use std::os::fd::AsFd;
use std::os::unix::net::UnixStream;

use serde_json::Value;

const GARDES: usize = 4096;
const DEMANDE: &[u8] = b"{\"method\":\"io.systemd.Resolve.Monitor.SubscribeQueryResults\",\"more\":true}\0";

#[derive(Debug, Default)]
pub(crate) struct Noms {
    pub(crate) flux: Option<UnixStream>,
    recu: Vec<u8>,
    /// Vide quand deux sites partagent l'adresse : on ne sait plus lequel, et on ne l'invente pas (C12).
    noms: HashMap<IpAddr, String>,
    ordre: VecDeque<IpAddr>,
}

impl Noms {
    /// systemd a déjà branché l'entrée standard sur la prise, que seul `resolved` peut ouvrir. Ici, aucun privilège.
    pub(crate) fn brancher(&mut self) -> std::io::Result<()> {
        let entree = std::io::stdin().as_fd().try_clone_to_owned()?;
        let mut flux = UnixStream::from(entree);
        flux.peer_addr()?;
        flux.write_all(DEMANDE)?;
        flux.set_nonblocking(true)?;
        self.recu.clear();
        self.flux = Some(flux);
        Ok(())
    }

    /// Lit tout ce qui attend. Sans `resolved`, les adresses restent des adresses.
    pub(crate) fn lire(&mut self) {
        let Some(mut flux) = self.flux.take() else { return };
        let mut tampon = [0; 8192];
        loop {
            match flux.read(&mut tampon) {
                Ok(0) => return,
                Ok(n) => self.recu.extend(tampon.iter().take(n)),
                Err(e) if e.kind() == ErrorKind::WouldBlock => break,
                Err(e) if e.kind() == ErrorKind::Interrupted => {}
                Err(_) => return,
            }
            self.decouper();
            if self.recu.len() > 1 << 20 {
                return;
            }
        }
        self.flux = Some(flux);
    }

    fn decouper(&mut self) {
        while let Some(fin) = self.recu.iter().position(|o| *o == 0) {
            let message: Vec<u8> = self.recu.drain(..=fin).collect();
            if let Ok(message) = serde_json::from_slice(message.get(..fin).unwrap_or_default()) {
                self.retenir(&message);
            }
        }
    }

    fn retenir(&mut self, message: &Value) {
        // Le nom demandé, pas celui de l'hébergeur vers lequel il renvoie.
        let Some(nom) = message.pointer("/parameters/question/0/name").and_then(Value::as_str) else {
            return;
        };
        let reponses = message.pointer("/parameters/answer").and_then(Value::as_array);
        for adresse in reponses.into_iter().flatten().filter_map(|r| r.pointer("/rr/address")) {
            let octets: Vec<u8> = adresse
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|o| u8::try_from(o.as_u64()?).ok())
                .collect();
            let adresse = match (<[u8; 4]>::try_from(&*octets), <[u8; 16]>::try_from(&*octets)) {
                (Ok(v4), _) => IpAddr::from(v4),
                (_, Ok(v6)) => IpAddr::from(v6),
                _ => continue,
            };
            match self.noms.get_mut(&adresse) {
                Some(deja) if deja != nom => deja.clear(),
                Some(_) => {}
                None => {
                    self.noms.insert(adresse, nom.to_owned());
                    self.ordre.push_back(adresse);
                }
            }
            if self.ordre.len() > GARDES
                && let Some(ancienne) = self.ordre.pop_front()
            {
                self.noms.remove(&ancienne);
            }
        }
    }

    pub(crate) fn de(&self, adresse: IpAddr) -> String {
        self.noms.get(&adresse).filter(|n| !n.is_empty()).cloned().unwrap_or_else(|| adresse.to_string())
    }
}

#[cfg(test)]
mod essais {
    use super::*;

    #[test]
    fn une_reponse_coupee_en_deux_donne_son_nom_a_l_adresse() {
        let mut n = Noms::default();
        let message = br#"{"parameters":{"state":"success","question":[{"class":1,"type":1,"name":"exemple.sn"}],
            "answer":[{"rr":{"key":{"class":1,"type":5,"name":"exemple.sn"},"name":"cdn.exemple"}},
            {"rr":{"key":{"class":1,"type":1,"name":"cdn.exemple"},"address":[192,0,2,7]},"raw":"x"}]},"continues":true}"#;
        for morceau in message.chunks(90) {
            n.recu.extend(morceau);
            n.decouper();
        }
        assert_eq!(n.de(IpAddr::from([192, 0, 2, 7])), "192.0.2.7");
        n.recu.push(0);
        n.decouper();
        assert_eq!(n.de(IpAddr::from([192, 0, 2, 7])), "exemple.sn");
        assert!(n.recu.is_empty());
    }
    #[test]
    fn deux_sites_sur_une_adresse_ne_se_prennent_pas_l_un_pour_l_autre() {
        let mut n = Noms::default();
        let dire = |n: &mut Noms, nom: &str| {
            n.retenir(&serde_json::json!({"parameters": {"question": [{"name": nom}],
                "answer": [{"rr": {"address": [192, 0, 2, 7]}}]}}));
            n.de(IpAddr::from([192, 0, 2, 7]))
        };
        assert_eq!(dire(&mut n, "exemple.sn"), "exemple.sn");
        assert_eq!(dire(&mut n, "exemple.sn"), "exemple.sn");
        assert_eq!(dire(&mut n, "autre.sn"), "192.0.2.7");
        assert_eq!(dire(&mut n, "exemple.sn"), "192.0.2.7", "le doute ne s'efface pas en redemandant");
    }
}
