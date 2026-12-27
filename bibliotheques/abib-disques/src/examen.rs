// SPDX-License-Identifier: MPL-2.0
//! Ce que seul un programme privilégié peut lire d'un disque : sa santé, et la place que ses fichiers prennent.
use std::fs::File;
use std::process::{Command, Stdio};

use serde::{Deserialize, Serialize};

use crate::disque::{Brut, Liste, lsblk, tous};
use crate::ntfs;

/// Bit 3 du code de fin de smartctl : le disque annonce lui-même sa panne.
const PANNE: i32 = 8;

#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
pub struct Examen {
    pub noyau: String,
    /// Le disque annonce sa panne (SMART).
    pub mourant: bool,
    /// Place vide à l'intérieur de ses volumes Windows.
    pub creux: u64,
}

/// `noyau` vient de `lsblk` : un nom simple, jamais un chemin.
fn dev(noyau: &str) -> Option<String> {
    let sur = !noyau.is_empty() && noyau.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-');
    sur.then(|| format!("/dev/{noyau}"))
}

/// Un disque muet, ou qui ne répond pas à temps, n'est pas accusé.
pub fn mourant(noyau: &str) -> bool {
    let Some(chemin) = dev(noyau) else { return false };
    Command::new("/usr/bin/timeout")
        .args(["15", "/usr/sbin/smartctl", "--health", &chemin])
        .env_clear()
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .ok()
        .and_then(|s| s.code())
        .is_some_and(annonce)
}

/// Le code de fin de smartctl. `timeout` rend 124 et plus quand il a dû couper : ce n'est pas un avis du disque.
const fn annonce(code: i32) -> bool {
    code >= 0 && code < 124 && code & PANNE != 0
}

fn examiner_un(brut: &Brut) -> Examen {
    let mut noeuds = Vec::new();
    tous(brut, &mut noeuds);
    let volumes = noeuds.iter().filter(|n| n.fstype.as_deref() == Some("ntfs"));
    let creux = |n: &Brut| ntfs::libre(&mut File::open(dev(&n.name)?).ok()?).map(|l| l.min(n.size));
    Examen {
        noyau: brut.name.clone(),
        mourant: mourant(&brut.name),
        creux: volumes.filter_map(|n| creux(n)).sum(),
    }
}

/// Lit seulement : aucun montage, aucune écriture (INS-002, INS-007).
pub fn examiner() -> std::io::Result<Vec<Examen>> {
    let liste: Liste = serde_json::from_str(&lsblk()?).map_err(std::io::Error::other)?;
    let vrais = liste.blockdevices.iter().filter(|b| b.genre == "disk" && !b.name.starts_with("zram"));
    // Un disque lent ne retarde pas les autres.
    Ok(std::thread::scope(|s| {
        let lances: Vec<_> = vrais.map(|b| s.spawn(|| examiner_un(b))).collect();
        lances.into_iter().filter_map(|l| l.join().ok()).collect()
    }))
}

#[cfg(test)]
mod essais {
    use super::*;

    /// Les bits sont ceux de smartctl(8) : 1 et 2, le disque ne s'ouvre pas ou refuse, 3, il annonce sa panne.
    #[test]
    fn seul_un_disque_qui_annonce_sa_panne_est_mourant() {
        for (code, oui) in
            [(0, false), (1, false), (2, false), (4, false), (8, true), (12, true), (124, false)]
        {
            assert_eq!(annonce(code), oui, "{code}");
        }
    }

    #[test]
    fn un_nom_de_disque_n_est_jamais_un_chemin() {
        assert_eq!(dev("nvme0n1").as_deref(), Some("/dev/nvme0n1"));
        for faux in ["", "../etc/passwd", "a b", "sda;"] {
            assert_eq!(dev(faux), None, "{faux}");
        }
    }
}
