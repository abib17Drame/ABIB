// SPDX-License-Identifier: MPL-2.0
//! Fichiers d'état : après une coupure, on lit l'ancien ou le nouveau, jamais un mélange (COD-006).
#![cfg_attr(
    test,
    allow(clippy::let_underscore_must_use, reason = "un essai range ses restes sans s'y arrêter")
)]
use std::fs::{File, create_dir_all, read, read_dir, remove_dir_all, remove_file, rename, symlink_metadata};
use std::hash::{BuildHasher, Hasher, RandomState};
use std::io::{Error, ErrorKind, Result, Write};
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde::Serialize;
use serde::de::DeserializeOwned;

/// Un reste plus vieux que cela vient d'une écriture coupée : aucune ne dure aussi longtemps.
const RESTE: Duration = Duration::from_hours(24);

/// Crée un fichier à côté de `nom`, sous un nom imprévisible. Il naît ici : ni un lien ni un fichier d'autrui ne peut
/// se trouver à sa place (COD-006). L'appelant ne supprime que ce chemin-là.
pub fn a_cote(dossier: &Path, nom: &str) -> Result<(PathBuf, File)> {
    a_cote_annonce(dossier, nom, |_| {})
}

/// Le même, dont le nom se dit juste avant de naître : une coupure entre les deux laisse une note, jamais un reste
/// sans maître.
pub fn a_cote_annonce(dossier: &Path, nom: &str, annoncer: impl Fn(&Path)) -> Result<(PathBuf, File)> {
    let court: String = nom.char_indices().take_while(|(i, _)| *i < 200).map(|(_, c)| c).collect();
    loop {
        let chemin =
            dossier.join(format!(".{court}.{:016x}.neuf", RandomState::new().build_hasher().finish()));
        annoncer(&chemin);
        match File::options().read(true).write(true).create_new(true).open(&chemin) {
            Err(e) if e.kind() == ErrorKind::AlreadyExists => {}
            issue => return issue.map(|f| (chemin, f)),
        }
    }
}

/// Ce qu'une écriture coupée a laissé. Une écriture en cours, même ailleurs, n'est pas touchée.
fn balayer(dossier: &Path, nom: &str) {
    let debut = format!(".{nom}.");
    for entree in read_dir(dossier).into_iter().flatten().flatten() {
        let lu = entree.file_name();
        let hasard = lu.to_str().and_then(|n| n.strip_prefix(&debut)?.strip_suffix(".neuf"));
        let ancien = || {
            let infos = entree.metadata().ok().filter(std::fs::Metadata::is_file)?;
            infos.modified().ok()?.elapsed().ok()
        };
        if hasard.is_some_and(|h| h.len() == 16 && h.bytes().all(|o| o.is_ascii_hexdigit()))
            && ancien().is_some_and(|age| age > RESTE)
        {
            #[expect(
                clippy::let_underscore_must_use,
                reason = "un vieux reste se retentera à la prochaine écriture"
            )]
            let _ = remove_file(entree.path());
        }
    }
}

/// Écrit à côté, synchronise, renomme, puis synchronise le dossier. Chaque écrivain a son propre fichier à côté.
pub fn ecrire(chemin: &Path, contenu: &[u8]) -> Result<()> {
    let dossier = chemin.parent().ok_or_else(|| Error::from(ErrorKind::InvalidInput))?;
    let nom = chemin.file_name().ok_or_else(|| Error::from(ErrorKind::InvalidInput))?.to_string_lossy();
    create_dir_all(dossier)?;
    balayer(dossier, &nom);
    let (neuf, mut fichier) = a_cote(dossier, &nom)?;
    let pose =
        fichier.write_all(contenu).and_then(|()| fichier.sync_all()).and_then(|()| rename(&neuf, chemin));
    if pose.is_err() {
        #[expect(
            clippy::let_underscore_must_use,
            reason = "la panne d'écriture, rendue plus bas, compte seule"
        )]
        let _ = remove_file(&neuf);
    }
    pose?;
    File::open(dossier)?.sync_all()
}

/// Retire un reste, fichier ou dossier. Absent, c'est l'état voulu. Sinon la panne va au journal, sans dire son nom : il
/// peut être celui d'un document. Pour ce dont la suite dépend, retire-le toi-même et lis la réponse.
#[expect(clippy::print_stderr, reason = "journald recueille l'erreur standard")]
pub fn oter(chemin: impl AsRef<Path>) {
    let chemin = chemin.as_ref();
    let issue = symlink_metadata(chemin)
        .and_then(|m| if m.is_dir() { remove_dir_all(chemin) } else { remove_file(chemin) });
    if let Err(e) = issue
        && e.kind() != ErrorKind::NotFound
    {
        eprintln!("un reste n'a pas pu partir : {e}");
    }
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
