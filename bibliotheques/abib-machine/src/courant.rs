// SPDX-License-Identifier: MPL-2.0
//! Ce qui alimente la machine, elle et non ses accessoires : une souris sans fil déclare aussi sa pile (ENE-004).
use std::fs::{read_dir, read_to_string};
use std::path::{Path, PathBuf};

const ICI: &str = "/sys/class/power_supply";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Batteries {
    /// Zéro sur une machine de bureau.
    pub nombre: usize,
    /// Pour toutes ensemble. `None` : l'une d'elles ne se lit pas, et personne ne devine.
    pub part: Option<u8>,
    pub en_charge: bool,
}

fn mot(alimentation: &Path, nom: &str) -> Option<String> {
    Some(read_to_string(alimentation.join(nom)).ok()?.trim().to_owned())
}

/// Celles de la machine, d'un de ces genres.
fn siennes(racine: &Path, genres: &[&str]) -> std::io::Result<Vec<PathBuf>> {
    let toutes = read_dir(racine)?.flatten().map(|d| d.path());
    let sienne = |d: &PathBuf| {
        mot(d, "type").is_some_and(|g| genres.contains(&g.as_str()))
            && mot(d, "scope").as_deref() != Some("Device")
            && mot(d, "present").as_deref() != Some("0")
    };
    Ok(toutes.filter(sienne).collect())
}

/// Les batteries de la machine, pour les fiches et leur santé.
pub fn chemins() -> Vec<PathBuf> {
    siennes(Path::new(ICI), &["Battery"]).unwrap_or_default()
}

/// La première vide n'éteint pas une machine dont la seconde est pleine : c'est l'énergie de toutes qui compte.
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "borné de 0 à 100 juste avant")]
#[allow(clippy::cast_precision_loss, reason = "un pour cent n'a pas besoin du microwatt près")]
pub fn batteries_dans(racine: &Path) -> Batteries {
    let piles = siennes(racine, &["Battery"]).unwrap_or_default();
    let nombre = |d: &Path, nom: &str| mot(d, nom)?.parse::<u64>().ok();
    let capacites: Option<Vec<f64>> =
        piles.iter().map(|d| nombre(d, "capacity").filter(|c| *c <= 100).map(|c| c as f64 / 100.0)).collect();
    // Le poids de chacune, dans une unité que toutes ont. Sinon, elles pèsent autant.
    let poids =
        |nom: &str| piles.iter().map(|d| nombre(d, nom).filter(|p| *p > 0)).collect::<Option<Vec<_>>>();
    let poids = poids("energy_full").or_else(|| poids("charge_full")).unwrap_or_else(|| vec![1; piles.len()]);
    let total: u64 = poids.iter().sum();
    let part = capacites.filter(|_| total > 0).map(|c| {
        let reste: f64 = c.iter().zip(&poids).map(|(c, p)| c * *p as f64).sum();
        (100.0 * reste / total as f64).round().clamp(0.0, 100.0) as u8
    });
    let en_charge = piles.iter().any(|d| mot(d, "status").as_deref() == Some("Charging"));
    Batteries { nombre: piles.len(), part, en_charge }
}

pub fn batteries() -> Batteries {
    batteries_dans(Path::new(ICI))
}

/// Charge en pour cent. `None` sur une machine de bureau, ou quand elle ne se lit pas.
pub fn batterie() -> Option<u8> {
    batteries().part
}

/// Une source de courant alimente la machine. Vrai aussi quand aucune ne se déclare : un ordinateur de bureau.
pub fn secteur() -> bool {
    secteur_dans(Path::new(ICI))
}

fn secteur_dans(racine: &Path) -> bool {
    let sources = siennes(racine, &["Mains", "USB", "Wireless"]).unwrap_or_default();
    sources.is_empty() || sources.iter().any(|d| mot(d, "online").is_some_and(|o| o != "0"))
}

#[cfg(test)]
mod essais {
    use super::*;

    fn poser(racine: &Path, nom: &str, champs: &[(&str, &str)]) {
        std::fs::create_dir_all(racine.join(nom)).unwrap();
        for (champ, valeur) in champs {
            std::fs::write(racine.join(nom).join(champ), format!("{valeur}\n")).unwrap();
        }
    }

    #[test]
    fn ene_004_seules_les_batteries_de_la_machine_comptent() {
        let racine = std::env::temp_dir().join(format!("abib-courant-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&racine);
        assert_eq!(batteries_dans(&racine), Batteries::default());
        poser(&racine, "a-souris", &[("type", "Battery"), ("scope", "Device"), ("capacity", "2")]);
        poser(&racine, "tablette-secteur", &[("type", "Mains"), ("scope", "Device"), ("online", "0")]);
        assert_eq!(batteries_dans(&racine).nombre, 0, "une souris n'est pas la machine");
        assert!(secteur_dans(&racine));
        let pile = |nom: &str, part: &str, plein: &str, etat: &str| {
            let commun = [("type", "Battery"), ("capacity", part), ("energy_full", plein), ("status", etat)];
            poser(&racine, nom, &commun);
        };
        pile("BAT0", "0", "20000000", "Not charging");
        pile("BAT1", "90", "60000000", "Discharging");
        let vues = Batteries { nombre: 2, part: Some(68), en_charge: false };
        assert_eq!(batteries_dans(&racine), vues, "la première vide ne dit pas que tout est vide");
        poser(&racine, "BAT1", &[("capacity", "illisible")]);
        assert_eq!(batteries_dans(&racine), Batteries { part: None, ..vues }, "inconnu n'est pas vide");
        poser(&racine, "BAT1", &[("present", "0")]);
        assert_eq!(batteries_dans(&racine), Batteries { nombre: 1, part: Some(0), en_charge: false });
        poser(&racine, "AC", &[("type", "Mains"), ("online", "0")]);
        assert!(!secteur_dans(&racine));
        std::fs::remove_dir_all(racine).unwrap();
    }
}
