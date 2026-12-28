// SPDX-License-Identifier: GPL-3.0-or-later
//! Les programmes internes des appareils, mis à jour par `fwupd` : jamais sans accord, jamais sur une batterie faible (MAJ-012).
//!
//! Rien ne part au réseau tant que la personne n'a pas demandé de chercher (C3).
use std::process::{Command, Stdio};

use abib_widgets::page::Bouton;
use abib_widgets::{Dire, Geste, Page, Suite};
use serde_json::Value;

use crate::reglages::Message;

abib_textes::textes!("micrologiciels");

/// En dessous, une coupure au milieu de l'écriture rendrait l'appareil inutilisable.
const CHARGE_MIN: u8 = 30;
const CLES: &str = "/sys/firmware/efi/efivars/db-d719b2cb-3d3a-4596-a3bc-dad00e67656f";
/// `fwupdmgr` finit par 2 quand il n'y a rien à faire.
const RIEN: i32 = 2;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Quoi {
    Chercher,
    Choisir(usize),
    Poser,
    Renoncer,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Neuf {
    id: String,
    nom: String,
    ici: String,
    vers: String,
    /// La machine redémarre pour l'écrire.
    redemarre: bool,
}

#[derive(Clone, Debug)]
pub(crate) enum Reponse {
    /// Vrai si le micrologiciel ignore le certificat de 2023.
    Certificat(bool),
    Trouves(Vec<Neuf>),
    Pose(bool),
    Rate(&'static str),
}

#[derive(Debug, Default)]
pub(crate) struct Micrologiciels {
    sans_2023: bool,
    /// `None` : pas encore cherché.
    neufs: Option<Vec<Neuf>>,
    choisi: Option<usize>,
    /// Ce qui se passe en ce moment.
    attend: Option<&'static str>,
    mot: String,
    rate: bool,
}

fn dire(cle: &str) -> String {
    textes().dire(cle, &[])
}

/// CHI-008 : les certificats que le micrologiciel accepte sont dans cette variable, noms en clair.
fn ignore_2023(cles: &[u8]) -> bool {
    let contient = |mot: &[u8]| cles.windows(mot.len()).any(|f| f == mot);
    contient(b"Microsoft Corporation UEFI CA 2011") && !contient(b"Microsoft UEFI CA 2023")
}

fn lire(json: &str) -> Option<Vec<Neuf>> {
    let lu: Value = serde_json::from_str(json).ok()?;
    let mot = |v: &Value, cle: &str| v.get(cle).and_then(Value::as_str).unwrap_or_default().to_owned();
    let un = |a: &Value| {
        let vers = mot(a.get("Releases")?.as_array()?.first()?, "Version");
        let drapeaux = a.get("Flags").and_then(Value::as_array).into_iter().flatten();
        let redemarre =
            drapeaux.filter_map(Value::as_str).any(|d| d == "needs-reboot" || d == "needs-shutdown");
        let id = mot(a, "DeviceId");
        // Un identifiant devient un argument : seulement ce que fwupd écrit.
        let sur = !id.is_empty() && id.bytes().all(|b| b.is_ascii_hexdigit());
        sur.then(|| Neuf { id, nom: mot(a, "Name"), ici: mot(a, "Version"), vers, redemarre })
    };
    Some(lu.get("Devices")?.as_array()?.iter().filter_map(un).collect())
}

fn fwupd(arguments: &[&str]) -> Result<String, &'static str> {
    let issue = Command::new("/usr/bin/fwupdmgr")
        .args(arguments)
        .env("LC_ALL", "C.UTF-8")
        .stdin(Stdio::null())
        .output()
        .map_err(crate::perdu("fwupdmgr", "absent"))?;
    if issue.status.success() || issue.status.code() == Some(RIEN) {
        return Ok(String::from_utf8_lossy(&issue.stdout).into_owned());
    }
    eprintln!("fwupd : {}", String::from_utf8_lossy(&issue.stderr).trim());
    Err("rate")
}

fn chercher() -> Reponse {
    let cherche =
        fwupd(&["refresh", "--force", "--json"]).map_err(|c| if c == "rate" { "rate-reseau" } else { c });
    let lus = cherche.and_then(|_| fwupd(&["get-updates", "--no-metadata-check", "--json"]));
    match lus {
        Ok(texte) if texte.trim().is_empty() => Reponse::Trouves(Vec::new()),
        Ok(texte) => lire(&texte).map_or(Reponse::Rate("rate"), Reponse::Trouves),
        Err(cle) => Reponse::Rate(cle),
    }
}

/// MAJ-012 : la raison de ne pas écrire maintenant.
fn empeche(secteur: bool, batterie: Option<u8>) -> Option<&'static str> {
    if !secteur {
        return Some("sans-secteur");
    }
    batterie.is_some_and(|c| c < CHARGE_MIN).then_some("batterie-basse")
}

fn empeche_ici() -> Option<&'static str> {
    empeche(abib_machine::secteur(), abib_machine::batterie())
}

fn poser(neuf: &Neuf) -> Reponse {
    // Relu juste avant : la prise a pu partir depuis l'affichage.
    if let Some(raison) = empeche_ici() {
        return Reponse::Rate(raison);
    }
    match fwupd(&["update", &neuf.id, "--no-metadata-check", "--no-reboot-check", "--json"]) {
        Ok(_) => Reponse::Pose(neuf.redemarre),
        Err(cle) => Reponse::Rate(cle),
    }
}

impl Micrologiciels {
    pub(crate) fn lire(voix: &Dire<Message>) {
        let voix = voix.clone();
        std::thread::spawn(move || {
            let cles = std::fs::read(CLES).unwrap_or_default();
            voix.dire(Message::Micrologiciels(Reponse::Certificat(ignore_2023(&cles))));
        });
    }

    pub(crate) fn annonce(&self) -> &str {
        &self.mot
    }

    pub(crate) fn page(&self, page: &mut Page<Quoi>) {
        let t = textes();
        page.section(&dire("titre"));
        if self.sans_2023 {
            page.erreur(&dire("sans-2023"));
            page.note(&dire("sans-2023-dit"));
        }
        if !self.mot.is_empty() {
            if self.rate { page.erreur(&self.mot) } else { page.note(&self.mot) }
        }
        if let Some(cle) = self.attend {
            page.progres(None, &dire(cle));
            return page.note(&dire(cle));
        }
        if let Some(neuf) = self.choisi.and_then(|i| self.neufs.as_ref()?.get(i)) {
            let mots = [("nom", neuf.nom.clone().into()), ("vers", neuf.vers.clone().into())];
            page.texte(&t.dire("sur", &mots));
            page.note(&dire(if neuf.redemarre { "sur-redemarre" } else { "sur-dit" }));
            let raison = empeche_ici();
            if let Some(raison) = raison {
                page.erreur(&dire(raison));
            }
            let mut gestes = Vec::new();
            if raison.is_none() {
                gestes.push((dire("poser"), Bouton::Irreversible, Quoi::Poser));
            }
            gestes.push((dire("renoncer"), Bouton::Lien, Quoi::Renoncer));
            return page.boutons(gestes);
        }
        match &self.neufs {
            None => page.note(&dire("jamais-cherche")),
            Some(neufs) if neufs.is_empty() => page.note(&dire("a-jour")),
            Some(neufs) => {
                for (i, n) in neufs.iter().enumerate() {
                    let mots = [("ici", n.ici.clone().into()), ("vers", n.vers.clone().into())];
                    page.rangee(&n.nom, &t.dire("de-a", &mots), "", false, Some(Quoi::Choisir(i)));
                }
            }
        }
        page.boutons([(dire("chercher"), Bouton::Simple, Quoi::Chercher)]);
    }

    fn travailler(
        &mut self,
        cle: &'static str,
        voix: &Dire<Message>,
        faire: impl FnOnce() -> Reponse + Send + 'static,
    ) {
        self.attend = Some(cle);
        let voix = voix.clone();
        std::thread::spawn(move || voix.dire(Message::Micrologiciels(faire())));
    }

    pub(crate) fn geste(&mut self, quoi: &Quoi, geste: &Geste, voix: &Dire<Message>) -> Suite<Quoi> {
        if *geste != Geste::Toucher || self.attend.is_some() {
            return Suite::Rien;
        }
        self.mot.clear();
        match quoi {
            Quoi::Chercher => self.travailler("cherche", voix, chercher),
            Quoi::Choisir(i) => {
                self.choisi = Some(*i);
                return Suite::Tenir(Quoi::Renoncer);
            }
            Quoi::Poser => {
                if let Some(neuf) = self.choisi.and_then(|i| self.neufs.as_ref()?.get(i)).cloned() {
                    self.travailler("pose", voix, move || poser(&neuf));
                }
            }
            Quoi::Renoncer => {
                self.choisi = None;
                return Suite::Tenir(Quoi::Chercher);
            }
        }
        Suite::Rien
    }

    pub(crate) fn recevoir(&mut self, reponse: Reponse) -> Suite<Quoi> {
        if let Reponse::Certificat(manque) = reponse {
            self.sans_2023 = manque;
            return Suite::Rien;
        }
        self.attend = None;
        self.choisi = None;
        self.rate = matches!(reponse, Reponse::Rate(_));
        match reponse {
            Reponse::Trouves(neufs) => self.neufs = Some(neufs),
            Reponse::Pose(redemarre) => {
                self.neufs = None;
                self.mot = dire(if redemarre { "pose-redemarre" } else { "pose-faite" });
            }
            Reponse::Rate(cle) => self.mot = dire(cle),
            Reponse::Certificat(_) => {}
        }
        Suite::Tenir(Quoi::Chercher)
    }
}

#[cfg(test)]
mod essais {
    use super::*;

    #[test]
    fn maj_012_le_secteur_et_trente_pour_cent() {
        assert_eq!(empeche(false, Some(90)), Some("sans-secteur"));
        assert_eq!(empeche(true, Some(29)), Some("batterie-basse"));
        assert_eq!(empeche(true, Some(30)), None);
        assert_eq!(empeche(true, None), None, "un ordinateur de bureau n'a pas de batterie");
    }

    #[test]
    fn chi_008_le_certificat_de_2023_se_cherche_dans_le_micrologiciel() {
        assert!(ignore_2023(b"\x07\0Microsoft Corporation UEFI CA 2011\x30"));
        assert!(!ignore_2023(b"Microsoft Corporation UEFI CA 2011 Microsoft UEFI CA 2023"));
        assert!(!ignore_2023(b""), "sans UEFI, la question ne se pose pas");
        assert!(!ignore_2023(b"les seules cles du proprietaire"));
    }

    #[test]
    fn la_reponse_de_fwupd_se_lit() {
        let dit = r#"{"Devices":[
            {"Name":"System Firmware","DeviceId":"a45df35ac0e948ee180fe216a5f703f32dda163f","Version":"1.2","Flags":["updatable","needs-reboot"],"Releases":[{"Version":"1.4"},{"Version":"1.3"}]},
            {"Name":"Souris","DeviceId":"--force","Version":"1","Releases":[{"Version":"2"}]},
            {"Name":"Dock","DeviceId":"ab","Version":"1"}]}"#;
        let lus = lire(dit).unwrap();
        assert_eq!(lus.len(), 1, "un identifiant étrange et un appareil sans version neuve sont écartés");
        assert_eq!((lus[0].vers.as_str(), lus[0].redemarre), ("1.4", true));
        assert_eq!(lire("pas du json"), None);
    }
}
