// SPDX-License-Identifier: GPL-3.0-or-later
//! Cette machine. Lecture seule, par les fichiers du noyau et les outils du système.
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use abib_machine::Outil;
use abib_textes::Langue;

use crate::demande::Application;
use crate::releve::{Monde, Session};

pub(crate) struct Local;

fn maison() -> PathBuf {
    PathBuf::from(std::env::var_os("HOME").unwrap_or_default())
}

fn lieu(chemin: &str) -> PathBuf {
    chemin.strip_prefix("~/").map_or_else(|| PathBuf::from(chemin), |reste| maison().join(reste))
}

/// Le nom d'un fichier `.desktop`, dans la langue de la session.
fn nom_montre(texte: &str, francais: bool) -> Option<String> {
    let entete = abib_machine::entree_principale(texte)?;
    let lire =
        |cle: &str| entete.lines().find_map(|l| l.strip_prefix(cle)?.strip_prefix('=')).map(str::to_owned);
    francais.then(|| lire("Name[fr]")).flatten().or_else(|| lire("Name"))
}

fn lieux_des_applications() -> [PathBuf; 4] {
    [
        maison().join(".local/share/applications"),
        maison().join(".local/share/flatpak/exports/share/applications"),
        Path::new("/var/lib/flatpak/exports/share/applications").to_owned(),
        Path::new("/usr/share/applications").to_owned(),
    ]
}

fn montree(texte: &str) -> bool {
    let entete = abib_machine::entree_principale(texte).unwrap_or_default();
    let vrai = |cle: &str| entete.lines().any(|l| l.replace(' ', "") == format!("{cle}=true"));
    entete.lines().any(|l| l.replace(' ', "") == "Type=Application") && !vrai("NoDisplay") && !vrai("Hidden")
}

/// Vrai sauf si la personne a éteint les propositions dans les Réglages (ASS-008, ASS-012).
pub(crate) fn propositions() -> bool {
    let choix = std::fs::read(abib_machine::configuration().join("abib/assistant.json")).unwrap_or_default();
    let choix: serde_json::Value = serde_json::from_slice(&choix).unwrap_or_default();
    choix.get("propositions").and_then(serde_json::Value::as_bool).unwrap_or(true)
}

/// Où la personne garde le modèle qu'elle a choisi.
pub(crate) fn donnees() -> PathBuf {
    std::env::var_os("XDG_DATA_HOME").map_or_else(|| maison().join(".local/share"), PathBuf::from)
}

/// Les applications que la personne voit. Le premier lieu l'emporte, comme pour le bureau.
pub(crate) fn applications() -> Vec<Application> {
    let francais = Langue::du_systeme() == Langue::Francais;
    let mut vues = std::collections::BTreeSet::new();
    let mut liste = Vec::new();
    for lieu in lieux_des_applications() {
        for entree in std::fs::read_dir(lieu).into_iter().flatten().flatten() {
            let nom = entree.file_name().to_string_lossy().into_owned();
            let Some(cle) = nom.strip_suffix(".desktop") else { continue };
            if !vues.insert(cle.to_owned()) {
                continue;
            }
            let texte = std::fs::read_to_string(entree.path()).unwrap_or_default();
            if let Some(nom) = nom_montre(&texte, francais).filter(|_| montree(&texte)) {
                liste.push(Application { cle: cle.to_owned(), nom });
            }
        }
    }
    liste
}

impl Monde for Local {
    fn fichier(&self, chemin: &str) -> Option<String> {
        std::fs::read_to_string(lieu(chemin)).ok()
    }

    fn dossier(&self, chemin: &str) -> Vec<String> {
        let entrees = std::fs::read_dir(lieu(chemin)).into_iter().flatten().flatten();
        let mut noms: Vec<String> = entrees.map(|e| e.file_name().to_string_lossy().into_owned()).collect();
        noms.sort();
        noms
    }

    fn outil(&self, nom: Outil, arguments: &[&str]) -> Option<String> {
        nom.lire(arguments)
    }

    #[allow(clippy::cast_precision_loss, reason = "un disque de 2^53 octets n'existe pas encore")]
    fn place(&self) -> Option<(f64, f64)> {
        let v = rustix::fs::statvfs(maison()).ok()?;
        let octets = |blocs: u64| blocs.saturating_mul(v.f_frsize) as f64;
        (v.f_blocks > 0).then(|| (octets(v.f_bavail), octets(v.f_blocks)))
    }

    #[allow(clippy::cast_precision_loss, reason = "un disque de 2^53 octets n'existe pas encore")]
    fn poids(&self, relatif: &str) -> Option<f64> {
        use std::os::unix::fs::MetadataExt;
        let depart = maison().join(relatif);
        if !depart.exists() {
            return Some(0.0);
        }
        let fin = Instant::now() + Duration::from_secs(3);
        let (mut a_voir, mut total) = (vec![depart], 0_u64);
        while let Some(dossier) = a_voir.pop() {
            // Compter à moitié ferait un chiffre faux : mieux vaut aucun chiffre (C12).
            if Instant::now() > fin {
                return None;
            }
            for entree in std::fs::read_dir(dossier).into_iter().flatten().flatten() {
                let Ok(infos) = entree.metadata() else { continue };
                total = total.saturating_add(infos.blocks().saturating_mul(512));
                if infos.is_dir() {
                    a_voir.push(entree.path());
                }
            }
        }
        Some(total as f64)
    }

    fn existe(&self, chemin: &str) -> bool {
        lieu(chemin).exists()
    }

    fn patienter(&self) {
        std::thread::sleep(Duration::from_secs(1));
    }

    fn nom(&self, application: &str) -> String {
        let francais = Langue::du_systeme() == Langue::Francais;
        let lieux = lieux_des_applications();
        let fichiers = lieux.iter().map(|l| l.join(format!("{application}.desktop")));
        let montre =
            fichiers.filter_map(|f| std::fs::read_to_string(f).ok()).find_map(|t| nom_montre(&t, francais));
        montre.unwrap_or_else(|| application.rsplit('.').next().unwrap_or(application).to_owned())
    }

    fn session(&self) -> Session {
        let groupe = std::fs::read_to_string("/proc/self/cgroup").unwrap_or_default();
        let chemin = groupe.lines().find_map(|l| l.strip_prefix("0::")).unwrap_or_default();
        // « /user.slice/user-1000.slice/user@1000.service/session.slice/… »
        let racine =
            chemin.split_once(".service/").map_or(chemin.to_owned(), |(debut, _)| format!("{debut}.service"));
        Session {
            applications: format!("{}/app.slice", racine.trim_end_matches('/')),
            passage: std::env::var("XDG_RUNTIME_DIR").unwrap_or_default(),
            langue: if Langue::du_systeme() == Langue::Francais { "fr" } else { "en" }.into(),
        }
    }
}

#[cfg(test)]
mod essais {
    use super::nom_montre;

    #[test]
    fn le_nom_suit_la_langue_et_ignore_les_actions() {
        let t = "[Desktop Entry]\nName=Files\nName[fr]=Fichiers\n[Desktop Action neuf]\nName=New\n";
        assert_eq!(nom_montre(t, true).as_deref(), Some("Fichiers"));
        assert_eq!(nom_montre(t, false).as_deref(), Some("Files"));
        let precede = format!("\u{feff}# Fait par un outil\n\n{t}");
        assert_eq!(nom_montre(&precede, true).as_deref(), Some("Fichiers"));
        assert_eq!(nom_montre("[Desktop Entry]\nType=Link\n[X]\nName=Y", false), None);
    }
}
