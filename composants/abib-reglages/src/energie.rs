// SPDX-License-Identifier: GPL-3.0-or-later
//! L'autonomie, la limite de charge, ce qui empêche la veille (ENE-005 à ENE-007).
use std::collections::VecDeque;
use std::process::Command;
use std::time::Duration;

use abib_machine::Outil;
use abib_widgets::page::{Bouton, Controle, Ligne};
use abib_widgets::{Dire, Geste, Page, Suite};
use serde_json::Value;

use crate::reglages::Message;

abib_textes::textes!("energie");

const UPOWER: &str = "org.freedesktop.UPower";
const PILE: &str = "org.freedesktop.UPower.Device";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Quoi {
    Limite,
    UneFois,
    Veille,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Releve {
    /// L'objet de la batterie chez UPower. Vide : pas de batterie.
    objet: String,
    /// `None` : ce matériel ne sait pas s'arrêter à 80 %.
    limite: Option<bool>,
    /// Secondes avant d'être vide. Zéro : inconnu, ou branché.
    reste: u64,
    /// Qui empêche la veille, et pourquoi il le dit.
    veilleurs: Vec<(String, String)>,
}

#[derive(Clone, Debug)]
pub(crate) enum Reponse {
    Lu(Releve),
    Rate(&'static str),
}

#[derive(Debug, Default)]
pub(crate) struct Energie {
    releve: Releve,
    lectures: VecDeque<u64>,
    mot: String,
}

fn dire(cle: &str) -> String {
    textes().dire(cle, &[])
}

/// ENE-007 : arrondie à dix minutes, et seulement quand trois lectures de suite disent à peu près la même chose.
fn autonomie(lectures: &VecDeque<u64>) -> Option<u64> {
    let (bas, haut) = (*lectures.iter().min()?, *lectures.iter().max()?);
    let stable = lectures.len() >= 3 && bas > 0 && haut - bas <= bas / 7;
    let moyenne = lectures.iter().sum::<u64>() / u64::try_from(lectures.len()).ok()?;
    stable.then_some((moyenne + 300) / 600 * 10).filter(|m| *m > 0)
}

/// La sortie de `systemd-inhibit --list --json=short`. Un simple retard de quelques secondes n'empêche rien.
fn veilleurs(json: &str) -> Vec<(String, String)> {
    let liste: Vec<Value> = serde_json::from_str(json).unwrap_or_default();
    let texte = |v: &Value, cle: &str| v.get(cle).and_then(Value::as_str).unwrap_or_default().to_owned();
    let empeche = |v: &&Value| {
        let quoi = texte(v, "what");
        texte(v, "mode") == "block" && quoi.split(':').any(|q| q == "sleep" || q == "idle")
    };
    let mut tous: Vec<_> = liste.iter().filter(empeche).map(|v| (texte(v, "who"), texte(v, "why"))).collect();
    tous.sort();
    tous.dedup();
    tous
}

fn propriete(objet: &str, nom: &str) -> Option<String> {
    let lu = Outil::Busctl.lire(&["--system", "get-property", UPOWER, objet, PILE, nom])?;
    lu.split_once(' ').map(|(_, v)| v.to_owned())
}

fn relever() -> Releve {
    let liste = Outil::Busctl.lire(&[
        "--system",
        "call",
        UPOWER,
        "/org/freedesktop/UPower",
        UPOWER,
        "EnumerateDevices",
    ]);
    let liste = liste.unwrap_or_default();
    let objets = liste.split('"').filter(|o| o.starts_with("/org/"));
    let pile = objets.into_iter().find(|o| {
        propriete(o, "Type").as_deref() == Some("2") && propriete(o, "PowerSupply").as_deref() == Some("true")
    });
    let empeche = Command::new("/usr/bin/systemd-inhibit").args(["--list", "--json=short"]).output();
    let empeche = empeche.map(|s| String::from_utf8_lossy(&s.stdout).into_owned()).unwrap_or_default();
    let mut releve = Releve { veilleurs: veilleurs(&empeche), ..Releve::default() };
    if let Some(objet) = pile {
        objet.clone_into(&mut releve.objet);
        if propriete(objet, "ChargeThresholdSupported").as_deref() == Some("true") {
            releve.limite = Some(propriete(objet, "ChargeThresholdEnabled").as_deref() == Some("true"));
        }
        if !abib_machine::secteur() {
            releve.reste = propriete(objet, "TimeToEmpty").and_then(|t| t.parse().ok()).unwrap_or(0);
        }
    }
    releve
}

/// `une_fois` : abib-echeance remet la limite au prochain débranchement.
fn limiter(objet: &str, oui: bool, une_fois: bool) -> Result<(), String> {
    if une_fois {
        let ici = std::env::var_os("XDG_RUNTIME_DIR").ok_or("session sans dossier")?;
        let marque = std::path::PathBuf::from(ici).join("abib-charge-une-fois");
        std::fs::write(marque, objet).map_err(|e| e.to_string())?;
    }
    let valeur = if oui { "true" } else { "false" };
    Outil::Busctl.faire(&["--system", "call", UPOWER, objet, PILE, "EnableChargeThreshold", "b", valeur])
}

impl Energie {
    /// Relève tant que la page est ouverte : l'autonomie ne se dit qu'après plusieurs lectures.
    pub(crate) fn suivre(voix: &Dire<Message>) {
        let voix = voix.clone();
        std::thread::spawn(move || {
            for _ in 0..30 {
                voix.dire(Message::Energie(Reponse::Lu(relever())));
                std::thread::sleep(Duration::from_secs(10));
            }
        });
    }

    pub(crate) fn annonce(&self) -> &str {
        &self.mot
    }

    pub(crate) fn page(&self, page: &mut Page<Quoi>) {
        let t = textes();
        if !self.mot.is_empty() {
            page.erreur(&self.mot);
        }
        if let Some(minutes) = autonomie(&self.lectures) {
            let (h, m) = (u32::try_from(minutes / 60).unwrap_or(0), u32::try_from(minutes % 60).unwrap_or(0));
            page.texte(&t.dire("autonomie", &[("h", h.into()), ("m", m.into())]));
        }
        if let Some(oui) = self.releve.limite {
            let mot = dire(if oui { "oui" } else { "non" });
            let mut ligne = Ligne::nouvelle(dire("limite"), Controle::Bascule(oui, mot), Quoi::Limite);
            ligne.detail = dire("limite-dit");
            page.ligne(ligne);
            if oui {
                page.boutons([(dire("une-fois"), Bouton::Simple, Quoi::UneFois)]);
            }
        }
        page.section(&dire("veille"));
        for (qui, pourquoi) in &self.releve.veilleurs {
            page.rangee(&t.dire("empeche", &[("qui", qui.clone().into())]), pourquoi, "", false, None);
        }
        if self.releve.veilleurs.is_empty() {
            page.note(&dire("personne"));
        }
        let mot = dire(if self.releve.veilleurs.is_empty() { "dormir" } else { "quand-meme" });
        page.boutons([(mot, Bouton::Simple, Quoi::Veille)]);
        if !self.releve.objet.is_empty() {
            page.note(&dire("perte"));
        }
    }

    pub(crate) fn geste(&mut self, quoi: Quoi, geste: &Geste, voix: &Dire<Message>) -> Suite<Quoi> {
        if *geste != Geste::Toucher {
            return Suite::Rien;
        }
        self.mot.clear();
        let objet = self.releve.objet.clone();
        let limite = self.releve.limite == Some(true);
        let voix = voix.clone();
        std::thread::spawn(move || {
            let (issue, rate) = match quoi {
                Quoi::Limite => (limiter(&objet, !limite, false), "limite-rate"),
                Quoi::UneFois => (limiter(&objet, false, true), "limite-rate"),
                Quoi::Veille => (Outil::Systemctl.faire(&["suspend", "--ignore-inhibitors"]), "veille-rate"),
            };
            if let Err(e) = issue {
                eprintln!("énergie : {e}");
                voix.dire(Message::Energie(Reponse::Rate(rate)));
            }
            voix.dire(Message::Energie(Reponse::Lu(relever())));
        });
        Suite::Rien
    }

    pub(crate) fn recevoir(&mut self, reponse: Reponse) -> Suite<Quoi> {
        match reponse {
            Reponse::Lu(releve) => {
                if releve.reste == 0 {
                    self.lectures.clear();
                } else {
                    self.lectures.push_back(releve.reste);
                    if self.lectures.len() > 3 {
                        self.lectures.pop_front();
                    }
                }
                self.releve = releve;
            }
            Reponse::Rate(cle) => self.mot = dire(cle),
        }
        Suite::Rien
    }
}

#[cfg(test)]
mod essais {
    use super::*;

    #[test]
    fn ene_007_une_mesure_instable_ne_se_montre_pas() {
        assert_eq!(autonomie(&VecDeque::from([9000, 9100])), None);
        assert_eq!(autonomie(&VecDeque::from([9000, 20000, 9100])), None);
        assert_eq!(autonomie(&VecDeque::from([9000, 9200, 9100])), Some(150));
    }

    #[test]
    fn ene_s3_celui_qui_empeche_est_nomme() {
        let json = r#"[
            {"who":"Lecteur","why":"Lecture en cours","what":"idle","mode":"block"},
            {"who":"NetworkManager","why":"x","what":"sleep","mode":"delay"},
            {"who":"UPower","why":"x","what":"handle-lid-switch","mode":"block"}
        ]"#;
        assert_eq!(veilleurs(json), [("Lecteur".to_owned(), "Lecture en cours".to_owned())]);
    }
}
