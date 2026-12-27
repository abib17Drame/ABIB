// SPDX-License-Identifier: MPL-2.0
//! Fichiers d'état : après une coupure, on lit l'ancien ou le nouveau, jamais un mélange (COD-006).
use std::fs::{File, create_dir_all, read, rename};
use std::io::{Error, ErrorKind, Result, Write};
use std::path::Path;

use serde::Serialize;
use serde::de::DeserializeOwned;

/// Écrit à côté, synchronise, renomme, puis synchronise le dossier.
pub fn ecrire(chemin: &Path, contenu: &[u8]) -> Result<()> {
    let dossier = chemin.parent().ok_or_else(|| Error::from(ErrorKind::InvalidInput))?;
    let nom = chemin.file_name().ok_or_else(|| Error::from(ErrorKind::InvalidInput))?;
    create_dir_all(dossier)?;
    let neuf = dossier.join(format!(".{}.neuf", nom.to_string_lossy()));
    let mut fichier = File::create(&neuf)?;
    fichier.write_all(contenu)?;
    fichier.sync_all()?;
    rename(&neuf, chemin)?;
    File::open(dossier)?.sync_all()
}

/// `None` si le fichier n'existe pas. Un fichier illisible est une erreur : l'écraser perdrait des données.
pub fn lire<T: DeserializeOwned>(chemin: &Path) -> Result<Option<T>> {
    match read(chemin) {
        Ok(octets) => serde_json::from_slice(&octets).map(Some).map_err(Error::other),
        Err(erreur) if erreur.kind() == ErrorKind::NotFound => Ok(None),
        Err(erreur) => Err(erreur),
    }
}

/// Garde les clés d'un fichier écrit par une version future, et son numéro de schéma (CTR-007). Un fichier illisible
/// est une erreur, comme pour `lire`.
pub fn completer<T: Serialize>(chemin: &Path, valeur: &T) -> Result<()> {
    let mut tout: serde_json::Map<String, serde_json::Value> = lire(chemin)?.unwrap_or_default();
    tout.entry("schema").or_insert_with(|| 1.into());
    if let serde_json::Value::Object(notres) = serde_json::to_value(valeur).map_err(Error::other)? {
        tout.extend(notres);
    }
    garder(chemin, &tout)
}

pub fn garder<T: Serialize>(chemin: &Path, valeur: &T) -> Result<()> {
    let mut texte = serde_json::to_vec_pretty(valeur).map_err(Error::other)?;
    texte.push(b'\n');
    ecrire(chemin, &texte)
}
