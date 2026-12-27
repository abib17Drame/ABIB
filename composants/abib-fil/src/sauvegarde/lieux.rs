// SPDX-License-Identifier: GPL-3.0-or-later
//! Où sont les disques, et les fichiers d'état de la sauvegarde.
use std::collections::HashMap;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};

use super::domaine::{Destination, EXCLUS, Genre, Montage, Registre, amovible, est_machine, exclu, montages};
use super::restic::Depot;

/// Le dossier posé sur un disque ou un partage : le dépôt, et comment le relire sans nous.
pub(crate) const DOSSIER: &str = "Sauvegarde ABIB";

fn variable(nom: &str, repli: &str) -> PathBuf {
    std::env::var_os(nom).map_or_else(|| maison().join(repli), PathBuf::from)
}

/// Le vrai chemin : restic nomme les fichiers ainsi, même quand `/home` est un lien.
pub(crate) fn maison() -> PathBuf {
    let maison = PathBuf::from(std::env::var_os("HOME").unwrap_or_default());
    maison.canonicalize().unwrap_or(maison)
}

pub(crate) fn etat() -> PathBuf {
    variable("XDG_STATE_HOME", ".local/state").join("abib/sauvegarde")
}

fn cache() -> PathBuf {
    variable("XDG_CACHE_HOME", ".cache").join("abib/restic")
}

fn registre() -> PathBuf {
    etat().join("registre.json")
}

fn copie_du_registre() -> PathBuf {
    etat().join("registre.copie.json")
}

/// Le registre, et vrai s'il a fallu repartir de zéro. Un registre abîmé ne doit pas arrêter la sauvegarde : sa copie
/// le remplace. Sans elle, il est mis de côté, et la personne rouvre ses sauvegardes avec leurs clés.
pub(crate) fn ouvrir() -> std::io::Result<(Registre, bool)> {
    let erreur = match abib_etat::lire(&registre()) {
        Ok(Some(lu)) => return Ok((lu, false)),
        // Aucune copie non plus : la première fois.
        Ok(None) if !copie_du_registre().exists() => return Ok((Registre::default(), false)),
        Ok(None) => None,
        Err(e) if e.get_ref().is_some_and(|e| e.is::<serde_json::Error>()) => Some(e),
        // Un disque qui ne répond pas n'est pas un registre abîmé : systemd réessaiera.
        Err(e) => return Err(e),
    };
    if let Some(e) = erreur {
        super::journal(&format!("registre des sauvegardes abîmé, mis de côté : {e}"));
        std::fs::rename(registre(), etat().join(format!("registre.abime-{}.json", super::maintenant())))?;
    }
    match abib_etat::lire(&copie_du_registre()) {
        Ok(Some(lu)) => {
            abib_etat::garder(&registre(), &lu)?;
            Ok((lu, false))
        }
        _ => Ok((Registre::default(), true)),
    }
}

pub(crate) fn garder(valeur: &Registre) -> std::io::Result<()> {
    abib_etat::garder(&registre(), valeur)?;
    // Le registre est écrit : sa copie en retard se refera, et ne fait pas échouer ce qui est fait.
    if let Err(e) = abib_etat::garder(&copie_du_registre(), valeur) {
        super::journal(&format!("copie du registre des sauvegardes non écrite : {e}"));
    }
    Ok(())
}

pub(crate) fn cle(id: &str) -> PathBuf {
    etat().join(format!("{id}.cle"))
}

pub(crate) fn acces(id: &str) -> PathBuf {
    etat().join(format!("{id}.acces.json"))
}

fn montes() -> Vec<Montage> {
    montages(&std::fs::read_to_string("/proc/self/mountinfo").unwrap_or_default())
}

/// `/dev/sdb1` vers son identifiant de volume.
fn uuids() -> HashMap<PathBuf, String> {
    let liens = std::fs::read_dir("/dev/disk/by-uuid").into_iter().flatten().flatten();
    liens
        .filter_map(|l| Some((l.path().canonicalize().ok()?, l.file_name().to_string_lossy().into_owned())))
        .collect()
}

/// Les disques branchés : identifiant, nom montré, point de montage.
pub(crate) fn disques() -> Vec<(String, String, PathBuf)> {
    let uuids = uuids();
    montes()
        .iter()
        .filter(|m| amovible(m))
        .filter_map(|m| {
            let uuid = uuids.get(&Path::new(&m.source).canonicalize().ok()?)?.clone();
            let point = PathBuf::from(&m.point);
            Some((uuid, point.file_name()?.to_string_lossy().into_owned(), point))
        })
        .collect()
}

/// Où serait son dossier, qu'il existe ou non. `None` : le disque n'est pas branché.
pub(crate) fn endroit(d: &Destination) -> Option<PathBuf> {
    if d.genre == Genre::Partage { Some(PathBuf::from(&d.lieu)) } else { dossier(d) }
}

/// Le dossier de la destination sur cette machine, s'il est là maintenant. `None` pour S3 aussi.
pub(crate) fn dossier(d: &Destination) -> Option<PathBuf> {
    match d.genre {
        Genre::Disque => {
            let (_, _, point) = disques().into_iter().find(|(uuid, ..)| *uuid == d.uuid)?;
            Some(point.join(&d.lieu))
        }
        Genre::Partage => Some(PathBuf::from(&d.lieu)).filter(|p| p.is_dir()),
        Genre::S3 => None,
    }
}

pub(crate) fn depot(d: &Destination) -> Option<Depot> {
    let lieu = match d.genre {
        Genre::S3 => format!("s3:{}", d.lieu),
        _ => dossier(d)?.join("depot").to_string_lossy().into_owned(),
    };
    let acces: HashMap<String, String> = abib_etat::lire(&acces(&d.id)).ok().flatten().unwrap_or_default();
    Some(Depot { lieu, cle: cle(&d.id), acces: acces.into_iter().collect(), cache: cache() })
}

/// Un fichier tenu ouvert : `flock` et verrous d'octets donnent son numéro, quel que soit le compte de la machine virtuelle.
fn verrouilles() -> Vec<u64> {
    let texte = std::fs::read_to_string("/proc/locks").unwrap_or_default();
    texte
        .lines()
        .filter_map(|l| l.split_whitespace().find_map(|m| m.splitn(3, ':').nth(2)?.parse().ok()))
        .collect()
}

fn tenus() -> Vec<(u64, u64)> {
    let processus = std::fs::read_dir("/proc").into_iter().flatten().flatten();
    processus
        .filter(|p| p.file_name().to_string_lossy().bytes().all(|o| o.is_ascii_digit()))
        .flat_map(|p| std::fs::read_dir(p.path().join("fd")).into_iter().flatten().flatten())
        .filter_map(|f| std::fs::metadata(f.path()).ok())
        .filter(std::fs::Metadata::is_file)
        .map(|m| (m.dev(), m.ino()))
        .collect()
}

/// Les machines virtuelles allumées, dans les dossiers où elles vivent.
fn machines(maison: &Path) -> Vec<String> {
    let (verrouilles, tenus) = (verrouilles(), tenus());
    let mut allumees = Vec::new();
    let mut a_voir: Vec<(PathBuf, u8)> =
        [".local/share/gnome-boxes/images", ".local/share/libvirt/images", "VirtualBox VMs", "vmware"]
            .iter()
            .map(|d| (maison.join(d), 0))
            .collect();
    while let Some((dossier, profondeur)) = a_voir.pop() {
        for entree in std::fs::read_dir(dossier).into_iter().flatten().flatten() {
            let Ok(infos) = entree.metadata() else { continue };
            if infos.is_dir() && profondeur < 3 {
                a_voir.push((entree.path(), profondeur + 1));
            }
            let machine = infos.is_file() && est_machine(&entree.file_name().to_string_lossy());
            if machine && (verrouilles.contains(&infos.ino()) || tenus.contains(&(infos.dev(), infos.ino())))
            {
                allumees.extend(
                    entree.path().strip_prefix(maison).ok().map(|p| p.to_string_lossy().into_owned()),
                );
            }
        }
    }
    allumees
}

/// Ce dossier vu depuis le dossier personnel, liens résolus. `None` : il n'y est pas.
fn sous(maison: &Path, dossier: &Path) -> Option<String> {
    let reel = dossier.canonicalize().unwrap_or_else(|_| dossier.to_path_buf());
    let relatif = reel.strip_prefix(maison).ok()?.to_string_lossy().into_owned();
    (!relatif.is_empty()).then_some(relatif)
}

/// Tout ce qui ne part pas vers cette destination : la table, et son propre dépôt s'il est ici.
pub(crate) fn laisses_vers(d: &Destination) -> Vec<(String, String)> {
    let depot = dossier(d).and_then(|p| sous(&maison(), &p)).map(|c| ("autre-disque".to_owned(), c));
    laisses().into_iter().chain(depot).collect()
}

/// Raison et chemin sous le dossier personnel de tout ce qui ne part pas (SAU-007).
pub(crate) fn laisses() -> Vec<(String, String)> {
    let maison = maison();
    let mut laisses: Vec<(String, String)> = EXCLUS.iter().map(|(r, c)| ((*r).into(), (*c).into())).collect();
    // Les clés suivent `XDG_STATE_HOME` : leur vrai dossier compte, pas celui de la table (SAU-007).
    laisses.extend([etat(), cache()].iter().zip(["cle", "caches"]).filter_map(|(d, raison)| {
        sous(&maison, d)
            .map(|c| (raison.to_owned(), c))
            .filter(|(_, c)| !EXCLUS.iter().any(|(_, e)| exclu(e, c)))
    }));
    laisses.extend(machines(&maison).into_iter().map(|c| ("machine-allumee".into(), c)));
    // Un partage ou un disque monté dans le dossier personnel n'est pas à cette machine.
    let montes = montes();
    let hote = montes.iter().filter(|m| maison.starts_with(&m.point)).max_by_key(|m| m.point.len());
    let hote = hote.map(|m| m.source.clone()).unwrap_or_default();
    let montes = montes.iter().filter(|m| m.source != hote).filter_map(|m| {
        let sous = Path::new(&m.point).strip_prefix(&maison).ok()?.to_string_lossy().into_owned();
        (!sous.is_empty()).then(|| ("autre-disque".into(), sous))
    });
    laisses.extend(montes);
    laisses
}
