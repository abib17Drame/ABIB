// SPDX-License-Identifier: GPL-3.0-or-later
//! La vraie machine : horloges, écrans, réseau, applications et réglages.
use std::fs::{read_dir, read_to_string};
use std::path::Path;

use abib_machine::{Outil, Reglage, lieu};

use crate::domaine::{Alentour, Moment};
use crate::moteur::Monde;

#[derive(Debug)]
pub(crate) struct Reel;

fn mot(chemin: impl AsRef<Path>) -> Option<String> {
    Some(read_to_string(chemin).ok()?.trim().to_owned())
}

/// Écrans branchés et sorties son, par leur nom stable.
fn peripheriques() -> Vec<String> {
    let ecrans = read_dir("/sys/class/drm").into_iter().flatten().flatten().filter_map(|e| {
        let nom = e.file_name().to_string_lossy().split_once('-')?.1.to_owned();
        (mot(e.path().join("status"))? == "connected").then_some(nom)
    });
    let sons = read_dir("/proc/asound").into_iter().flatten().flatten().filter_map(|e| {
        e.file_name().to_string_lossy().starts_with("card").then(|| mot(e.path().join("id")))?
    });
    ecrans.chain(sons).collect()
}

/// Une unité systemd par application : `app-cosmic-us.zoom.Zoom-1234.scope`.
fn applications() -> Vec<String> {
    let liste = ["--user", "list-units", "--plain", "--no-legend", "--state=active", "app-*"];
    let liste = Outil::Systemctl.lire(&liste).unwrap_or_default();
    liste.lines().filter_map(|l| nom_d_application(l.split_whitespace().next()?)).collect()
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
        Alentour { peripheriques: peripheriques(), lieu: lieu(), applications: applications() }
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
