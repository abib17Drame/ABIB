// SPDX-License-Identifier: GPL-3.0-or-later
//! L'historique du presse-papiers, éteint d'origine (SAI-010, ADR-053).
//!
//! En mémoire seulement : rien ne touche le disque, et le verrouillage l'efface.
use std::collections::VecDeque;
use std::io::{BufRead, BufReader, Write};
use std::process::{Child, Stdio};

use tokio::sync::mpsc::UnboundedSender;

use crate::systeme::{Outil, preference};

const REGLAGE: &str = "abib/historique-presse-papiers";
const GARDEES: usize = 20;
/// Lancé à chaque copie. Ce qu'un gestionnaire de mots de passe marque n'est même pas lu, ni ce dont on ignore le genre.
/// Une copie par ligne : les retours deviennent des tabulations verticales. Au-delà de 64 Kio, c'est coupé.
const LIRE: &str = r#"case "${CLIPBOARD_STATE:-data}" in data) ;; *) exit 0 ;; esac
types="$(/usr/bin/wl-paste --list-types)" && [ -n "$types" ] || exit 0
if printf '%s' "$types" | grep -qiE 'passwordManagerHint|x-secret|concealed'; then exit 0; fi
head -c 65536 | tr '\n\000' '\013 '; echo"#;

#[derive(Default)]
pub struct Copies {
    /// La plus récente d'abord. Le numéro ne ressert jamais.
    liste: VecDeque<(u32, String)>,
    prochain: u32,
    guet: Option<Child>,
    /// Le verrouillage nous prévient.
    permises: bool,
}

impl Copies {
    pub fn active() -> bool {
        preference(REGLAGE).is_some_and(|t| t.trim() == "true")
    }

    pub fn permettre(&mut self, oui: bool) {
        self.permises = oui;
    }

    pub fn guette(&self) -> bool {
        self.guet.is_some()
    }

    /// Suit le réglage. Éteint, l'historique s'efface aussi.
    pub fn suivre_le_reglage(&mut self, dire: &UnboundedSender<String>) {
        if self.permises && Self::active() {
            // Le guet tombé se relance.
            if self.guet.as_mut().is_some_and(|g| !matches!(g.try_wait(), Ok(None))) {
                self.arreter();
            }
            if self.guet.is_none() {
                self.guet = guetter(dire.clone()).inspect_err(|e| eprintln!("copies : {e}")).ok();
            }
        } else {
            self.arreter();
            self.vider();
        }
    }

    fn arreter(&mut self) {
        if let Some(mut guet) = self.guet.take() {
            let _ = guet.kill();
            let _ = guet.wait();
        }
    }

    /// Une copie déjà là remonte au lieu de se répéter.
    pub fn recevoir(&mut self, ligne: &str) {
        let texte = ligne.replace('\u{b}', "\n");
        if texte.trim().is_empty() || self.guet.is_none() {
            return;
        }
        self.liste.retain(|(_, t)| *t != texte);
        self.prochain = self.prochain.wrapping_add(1);
        self.liste.push_front((self.prochain, texte));
        self.liste.truncate(GARDEES);
    }

    pub fn vider(&mut self) {
        self.liste.clear();
    }

    pub fn oublier(&mut self, numero: u32) {
        self.liste.retain(|(n, _)| *n != numero);
    }

    /// Chaque copie, en une ligne.
    pub fn lignes(&self) -> impl Iterator<Item = (u32, String)> {
        self.liste.iter().map(|(n, t)| (*n, t.split_whitespace().collect::<Vec<_>>().join(" ")))
    }

    /// Remet une copie dans le presse-papiers.
    pub fn reprendre(&self, numero: u32) -> std::io::Result<()> {
        let Some((_, texte)) = self.liste.iter().find(|(n, _)| *n == numero) else {
            return Err(std::io::Error::other("copie oubliée"));
        };
        let mut commande = Outil::WlCopy.commande();
        let mut enfant =
            commande.args(["--type", "text/plain;charset=utf-8"]).stdin(Stdio::piped()).spawn()?;
        if let Some(mut entree) = enfant.stdin.take() {
            entree.write_all(texte.as_bytes())?;
        }
        // Il rend la main dès qu'il tient le presse-papiers, et reste derrière.
        enfant.wait().map(drop)
    }
}

impl Drop for Copies {
    fn drop(&mut self) {
        self.arreter();
    }
}

fn guetter(dire: UnboundedSender<String>) -> std::io::Result<Child> {
    let mut commande = Outil::WlPaste.commande();
    commande.args(["--type", "text", "--watch", "/usr/bin/sh", "-c", LIRE]);
    let mut enfant = commande.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn()?;
    let sortie = enfant.stdout.take();
    std::thread::spawn(move || {
        for ligne in sortie.into_iter().flat_map(|s| BufReader::new(s).split(b'\n')).map_while(Result::ok) {
            if dire.send(String::from_utf8_lossy(&ligne).into_owned()).is_err() {
                return;
            }
        }
    });
    Ok(enfant)
}

#[cfg(test)]
mod essais {
    use super::*;

    #[test]
    fn sai_s4_vingt_copies_sans_doublon_et_rien_apres_le_verrou() {
        let mut c = Copies::default();
        c.guet = Some(std::process::Command::new("true").spawn().unwrap());
        for i in 0..30 {
            c.recevoir(&format!("copie {i}"));
        }
        c.recevoir("copie 25");
        c.recevoir("deux\u{b}lignes");
        c.recevoir("  \u{b} ");
        let lignes: Vec<_> = c.lignes().map(|(_, t)| t).collect();
        assert_eq!(lignes.len(), GARDEES);
        assert_eq!(lignes[..3], ["deux lignes", "copie 25", "copie 29"]);
        c.vider();
        assert_eq!(c.lignes().count(), 0);
    }

    /// Le vrai tri, avec un faux `wl-paste` qui annonce ces genres et rend ce code.
    fn trier(cas: &str, etat: &str, genres: &str, code: u8) -> String {
        use std::os::unix::fs::PermissionsExt;
        let faux = std::env::temp_dir().join(format!("abib-copies-{cas}-{}", std::process::id()));
        std::fs::write(&faux, format!("#!/bin/sh\nprintf '{genres}'\nexit {code}\n")).unwrap();
        std::fs::set_permissions(&faux, std::fs::Permissions::from_mode(0o755)).unwrap();
        let tri = LIRE.replace("/usr/bin/wl-paste", &faux.to_string_lossy());
        assert_ne!(tri, LIRE);
        let mut sh = std::process::Command::new("sh");
        sh.args(["-c", &tri]).env("CLIPBOARD_STATE", etat).stdin(Stdio::piped()).stdout(Stdio::piped());
        let mut enfant = sh.spawn().unwrap();
        // Une copie écartée ferme sa porte sans lire.
        let _ = enfant.stdin.take().unwrap().write_all(b"s3cret");
        let sortie = enfant.wait_with_output().unwrap().stdout;
        std::fs::remove_file(faux).unwrap();
        String::from_utf8(sortie).unwrap()
    }

    #[test]
    fn sai_s4_un_mot_de_passe_copie_n_entre_pas() {
        assert_eq!(trier("clair", "data", "text/plain\\n", 0), "s3cret\n");
        assert_eq!(trier("kde", "data", "text/plain\\nx-kde-passwordManagerHint\\n", 0), "");
        assert_eq!(trier("sensible", "sensitive", "text/plain\\n", 0), "");
        assert_eq!(trier("panne", "data", "", 1), "", "dans le doute, rien");
    }

    #[test]
    fn eteint_il_ne_retient_rien() {
        let mut c = Copies::default();
        c.recevoir("mot de passe");
        assert_eq!(c.lignes().count(), 0);
    }
}
