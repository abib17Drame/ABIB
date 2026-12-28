// SPDX-License-Identifier: MPL-2.0
//! Le dernier jour où chaque application a été ouverte (ISO-005). Une marque vide par application, sur la machine, et
//! rien d'autre : ni l'heure, ni la durée, ni ce qui a été fait.
use std::fs::{File, create_dir_all, read_dir, read_to_string};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use crate::application_de;

const JOUR: Duration = Duration::from_hours(24);

/// L'arbre des processus de la session, rangé par application.
pub fn app_slice() -> Option<PathBuf> {
    let sien = read_to_string("/proc/self/cgroup").ok()?;
    let (avant, _) = sien.trim().trim_start_matches("0::").split_once("/app.slice")?;
    Some(PathBuf::from(format!("/sys/fs/cgroup{avant}/app.slice")))
}

fn dossier() -> PathBuf {
    let maison = PathBuf::from(std::env::var_os("HOME").unwrap_or_default());
    let etat = std::env::var_os("XDG_STATE_HOME").map_or_else(|| maison.join(".local/state"), PathBuf::from);
    etat.join("abib/applications-ouvertes")
}

/// Le nom vient d'une unité : il ne sort pas du dossier.
fn sur(id: &str) -> bool {
    !id.starts_with('.')
        && (1..=255).contains(&id.len())
        && id.bytes().all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))
}

fn age(marque: &Path) -> Option<Duration> {
    let pose = marque.metadata().ok()?.modified().ok()?;
    // Une horloge reculée ne vieillit rien.
    Some(SystemTime::now().duration_since(pose).unwrap_or_default())
}

/// Une écriture par application et par jour, au plus.
fn noter(dossier: &Path, id: &str) {
    let marque = dossier.join(id);
    if !sur(id) || age(&marque).is_some_and(|a| a < JOUR) {
        return;
    }
    #[expect(
        clippy::let_underscore_must_use,
        reason = "sans marque, l'application passe pour ouverte : rien n'est proposé à tort"
    )]
    let _ = create_dir_all(dossier)
        .and_then(|()| File::options().write(true).create(true).truncate(false).open(&marque))
        .and_then(|f| f.set_modified(SystemTime::now()));
}

/// Ce qui tourne en ce moment vient d'être vu. La Barre le demande quand une fenêtre change.
pub fn noter_ouvertes() {
    let Some(apps) = app_slice() else { return };
    let ici = dossier();
    for unite in read_dir(apps).into_iter().flatten().flatten() {
        if let Some(id) = application_de(&unite.file_name().to_string_lossy()) {
            noter(&ici, &id);
        }
    }
}

/// Jours entiers depuis la dernière ouverture. Une application jamais vue commence à compter maintenant.
pub fn jours_sans_ouvrir(id: &str) -> u64 {
    jours(&dossier(), id)
}

fn jours(dossier: &Path, id: &str) -> u64 {
    match age(&dossier.join(id)) {
        Some(a) if sur(id) => a.as_secs() / JOUR.as_secs(),
        _ => {
            noter(dossier, id);
            0
        }
    }
}

#[cfg(test)]
mod essais {
    use super::*;

    #[test]
    fn iso_005_le_compte_part_de_la_derniere_ouverture() {
        let ici = std::env::temp_dir().join(format!("abib-vues-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&ici);
        assert_eq!(jours(&ici, "org.exemple.Neuve"), 0, "inconnue : elle compte à partir d'aujourd'hui");
        let marque = ici.join("org.exemple.Neuve");
        let vieille = SystemTime::now() - JOUR * 91;
        File::options().write(true).open(&marque).unwrap().set_modified(vieille).unwrap();
        assert_eq!(jours(&ici, "org.exemple.Neuve"), 91);
        noter(&ici, "org.exemple.Neuve");
        assert_eq!(jours(&ici, "org.exemple.Neuve"), 0);
        for piege in ["../dehors", ".cache", "", "a/b"] {
            noter(&ici, piege);
        }
        assert_eq!(read_dir(&ici).unwrap().count(), 1);
        std::fs::remove_dir_all(ici).unwrap();
    }
}
