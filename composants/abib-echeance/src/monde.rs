// SPDX-License-Identifier: GPL-3.0-or-later
//! La vraie machine : horloges, écrans, réseau, applications et réglages.
use std::fs::{read_dir, read_to_string};
use std::io::ErrorKind;
use std::path::Path;

use abib_machine::{Outil, Reglage, lieu_lu};

use crate::domaine::{Alentour, Inconnu, Moment};
use crate::moteur::Monde;

#[derive(Debug)]
pub(crate) struct Reel;

fn mot(chemin: impl AsRef<Path>) -> Option<String> {
    Some(read_to_string(chemin).ok()?.trim().to_owned())
}

/// Écrans branchés et sorties son, par leur nom stable.
///
/// `None` : l'un d'eux ne se lit pas, et personne ne sait s'il est parti.
fn peripheriques() -> Option<Vec<String>> {
    let mut vus = Vec::new();
    for (classe, champ) in [("/sys/class/drm", "status"), ("/proc/asound", "id")] {
        let entrees = match read_dir(classe) {
            // Une machine sans carte de son n'a pas ce dossier.
            Err(e) if e.kind() == ErrorKind::NotFound => continue,
            lu => lu.ok()?,
        };
        for entree in entrees {
            let entree = entree.ok()?;
            let nom = entree.file_name().to_string_lossy().into_owned();
            let ecran = nom.split_once('-').map(|(_, n)| n.to_owned()).filter(|_| champ == "status");
            if ecran.is_none() && (champ == "status" || !nom.starts_with("card")) {
                continue;
            }
            let lu = match read_to_string(entree.path().join(champ)) {
                // Parti pendant la lecture, ou « cards », qui est un fichier.
                Err(e) if matches!(e.kind(), ErrorKind::NotFound | ErrorKind::NotADirectory) => continue,
                lu => lu.ok()?.trim().to_owned(),
            };
            match ecran {
                Some(nom) if lu == "connected" => vus.push(nom),
                Some(_) => {}
                None => vus.push(lu),
            }
        }
    }
    Some(vus)
}

/// Une unité systemd par application : `app-cosmic-us.zoom.Zoom-1234.scope`.
fn applications() -> Option<Vec<String>> {
    let liste = ["--user", "list-units", "--plain", "--no-legend", "--state=active", "app-*"];
    let liste = Outil::Systemctl.lire(&liste)?;
    Some(liste.lines().filter_map(|l| nom_d_application(l.split_whitespace().next()?)).collect())
}

fn nom_d_application(unite: &str) -> Option<String> {
    let corps = unite.strip_prefix("app-")?.rsplit_once('.')?.0;
    let corps = corps.split_once('@').map_or(corps, |c| c.0);
    let sans_numero = corps.rsplit_once('-').filter(|(_, n)| n.bytes().all(|c| c.is_ascii_hexdigit()));
    let corps = sans_numero.map_or(corps, |c| c.0);
    Some(corps.rsplit_once('-').map_or(corps, |c| c.1).replace("\\x2d", "-"))
}

impl Monde for Reel {
    fn moment(&self) -> Moment {
        let maintenant = chrono::Local::now();
        // /proc/uptime compte la veille, contrairement à `Instant`.
        let marche =
            mot("/proc/uptime").and_then(|t| t.split(['.', ' ']).next()?.parse().ok()).unwrap_or_default();
        Moment {
            utc: maintenant.timestamp(),
            marche,
            demarrage: mot("/proc/sys/kernel/random/boot_id").unwrap_or_default(),
            locale: maintenant.naive_local(),
        }
    }

    fn alentour(&self) -> Alentour {
        let (peripheriques, lieu, applications) = (peripheriques(), lieu_lu(), applications());
        let inconnu = Inconnu {
            peripheriques: peripheriques.is_none(),
            lieu: lieu.is_none(),
            applications: applications.is_none(),
        };
        Alentour {
            peripheriques: peripheriques.unwrap_or_default(),
            lieu: lieu.flatten(),
            applications: applications.unwrap_or_default(),
            inconnu,
        }
    }

    fn taire(&self, prochaine: Option<&str>) -> Result<(), String> {
        abib_machine::taire(prochaine)
    }

    /// Le matériel met parfois un instant à répondre la nouvelle valeur.
    fn relire(&self, reglage: &str, avant: Option<&str>) -> Option<String> {
        for _ in 0..5 {
            let lue = self.lire(reglage);
            if lue.as_deref() != avant {
                return lue;
            }
            std::thread::sleep(std::time::Duration::from_millis(80));
        }
        self.lire(reglage)
    }

    fn lire(&self, reglage: &str) -> Option<String> {
        Reglage::trouver(reglage)?.lire()
    }

    fn ecrire(&self, reglage: &str, valeur: &str) -> Result<(), String> {
        Reglage::trouver(reglage).ok_or("réglage inconnu")?.ecrire(valeur)
    }
}

#[cfg(test)]
mod essais {
    use super::nom_d_application;

    #[test]
    fn une_unite_dit_son_application() {
        for (unite, nom) in [
            ("app-cosmic-us.zoom.Zoom-1234.scope", "us.zoom.Zoom"),
            ("app-flatpak-org.mozilla.firefox-98.scope", "org.mozilla.firefox"),
            ("app-org.gnome.Evince@a1b2.service", "org.gnome.Evince"),
            ("app-cosmic-mon\\x2dappli-7.scope", "mon-appli"),
        ] {
            assert_eq!(nom_d_application(unite).as_deref(), Some(nom));
        }
    }
}
