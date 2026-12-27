// SPDX-License-Identifier: GPL-3.0-or-later
//! Batterie et réseau, relus à chaque minute. Le lot 2 les recevra par D-Bus, au changement.
use std::fs::{read_dir, read_to_string};
use std::path::Path;

use crate::textes::TEXTES;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reseau {
    Fil,
    Sans,
    Coupe,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Etats {
    pub reseau: Reseau,
    /// Pour cent et « en charge ». Absente sur une machine de bureau.
    pub batterie: Option<(u8, bool)>,
}

fn mot(chemin: &Path) -> Option<String> {
    Some(read_to_string(chemin).ok()?.trim().to_owned())
}

impl Etats {
    pub fn lire() -> Self {
        Self::depuis(Path::new("/sys/class"))
    }

    pub fn en_mots(&self) -> String {
        let cle = match self.reseau {
            Reseau::Fil => "voix-reseau-fil",
            Reseau::Sans => "voix-reseau-sans",
            Reseau::Coupe => "voix-reseau-coupe",
        };
        let reseau = crate::services::textes().dire(cle, &[]);
        let t = &*TEXTES;
        match self.batterie {
            None => reseau,
            Some((n, charge)) => {
                let suite = if charge { format!(", {}", t.charge) } else { String::new() };
                format!("{reseau}, {} {n}\u{a0}%{suite}", t.batterie)
            }
        }
    }

    fn depuis(racine: &Path) -> Self {
        let dossiers = |nom: &str| {
            read_dir(racine.join(nom)).into_iter().flatten().flatten().map(|e| e.path()).collect::<Vec<_>>()
        };
        let batterie = dossiers("power_supply").into_iter().find_map(|d| {
            (mot(&d.join("type"))? == "Battery" && mot(&d.join("scope")).is_none_or(|s| s == "System")).then(
                || Some((mot(&d.join("capacity"))?.parse().ok()?, mot(&d.join("status"))? == "Charging")),
            )?
        });
        let actives: Vec<_> = dossiers("net")
            .into_iter()
            .filter(|d| d.join("device").exists() && mot(&d.join("operstate")).as_deref() == Some("up"))
            .collect();
        let reseau = match &actives[..] {
            [] => Reseau::Coupe,
            liste if liste.iter().any(|d| !d.join("wireless").exists()) => Reseau::Fil,
            _ => Reseau::Sans,
        };
        Self { reseau, batterie }
    }
}

#[cfg(test)]
mod essais {
    use super::*;

    #[test]
    fn un_portable_en_wifi_puis_debranche_du_reseau() {
        let racine = std::env::temp_dir().join(format!("abib-etats-{}", std::process::id()));
        let ecrire = |chemin: &str, texte: &str| {
            let chemin = racine.join(chemin);
            std::fs::create_dir_all(chemin.parent().unwrap()).unwrap();
            std::fs::write(chemin, texte).unwrap();
        };
        for (chemin, texte) in [
            ("power_supply/BAT0/type", "Battery\n"),
            ("power_supply/BAT0/capacity", "81\n"),
            ("power_supply/BAT0/status", "Charging\n"),
            ("net/lo/operstate", "unknown\n"),
            ("net/wlan0/operstate", "up\n"),
            ("net/wlan0/device/x", ""),
            ("net/wlan0/wireless/x", ""),
        ] {
            ecrire(chemin, texte);
        }
        assert_eq!(Etats::depuis(&racine), Etats { reseau: Reseau::Sans, batterie: Some((81, true)) });
        ecrire("net/wlan0/operstate", "down\n");
        assert_eq!(Etats::depuis(&racine).reseau, Reseau::Coupe);
        std::fs::remove_dir_all(racine).unwrap();
    }
}
