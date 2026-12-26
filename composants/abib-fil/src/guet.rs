// SPDX-License-Identifier: GPL-3.0-or-later
//! La surveillance des dossiers suivis, par `inotify`, sans privilège.
use std::collections::HashMap;
use std::ffi::OsStr;
use std::mem::MaybeUninit;
use std::os::fd::OwnedFd;
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};

use rustix::fs::inotify::{self, CreateFlags, ReadFlags, Reader, WatchFlags};

use crate::domaine::ignore;

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Nouvelle {
    Ecrit(PathBuf),
    Renomme(PathBuf, PathBuf),
    /// Le noyau a perdu des événements : il faut relire, et le dire (FIL-007).
    Sature,
}

#[derive(Debug)]
pub(crate) struct Guet {
    fd: OwnedFd,
    dossiers: HashMap<i32, PathBuf>,
}

impl Guet {
    pub(crate) fn nouveau() -> std::io::Result<Self> {
        Ok(Self { fd: inotify::init(CreateFlags::CLOEXEC)?, dossiers: HashMap::new() })
    }

    /// Suit un dossier et ses sous-dossiers. Rend les fichiers déjà là.
    pub(crate) fn suivre(&mut self, racine: &Path) -> Vec<PathBuf> {
        let (mut attente, mut fichiers) = (vec![racine.to_owned()], Vec::new());
        while let Some(dossier) = attente.pop() {
            // La surveillance d'abord, la lecture ensuite : un fichier créé entre les deux est vu deux fois, pas zéro.
            let drapeaux = WatchFlags::CLOSE_WRITE
                | WatchFlags::MOVED_TO
                | WatchFlags::MOVED_FROM
                | WatchFlags::CREATE
                | WatchFlags::ONLYDIR
                | WatchFlags::DONT_FOLLOW;
            match inotify::add_watch(&self.fd, &dossier, drapeaux) {
                Ok(n) => drop(self.dossiers.insert(n, dossier.clone())),
                Err(_) => continue,
            }
            for entree in std::fs::read_dir(&dossier).into_iter().flatten().flatten() {
                let Ok(type_) = entree.file_type() else { continue };
                if ignore(&entree.file_name().to_string_lossy()) {
                    continue;
                }
                if type_.is_dir() {
                    attente.push(entree.path());
                } else if type_.is_file() {
                    fichiers.push(entree.path());
                }
            }
        }
        fichiers
    }

    /// Bloque jusqu'aux prochains événements.
    pub(crate) fn attendre(&mut self) -> std::io::Result<Vec<Nouvelle>> {
        let mut tampon = [MaybeUninit::<u8>::uninit(); 16_384];
        let (mut nouvelles, mut partis, mut dossiers) = (Vec::new(), HashMap::new(), Vec::new());
        {
            let mut lecteur = Reader::new(&self.fd, &mut tampon);
            loop {
                let evenement = lecteur.next()?;
                let quoi = evenement.events();
                if quoi.contains(ReadFlags::QUEUE_OVERFLOW) {
                    nouvelles.push(Nouvelle::Sature);
                } else if quoi.contains(ReadFlags::IGNORED) {
                    self.dossiers.remove(&evenement.wd());
                } else if let (Some(nom), Some(dossier)) =
                    (evenement.file_name(), self.dossiers.get(&evenement.wd()))
                {
                    let nom = OsStr::from_bytes(nom.to_bytes());
                    let chemin = dossier.join(nom);
                    let cache = ignore(&nom.to_string_lossy());
                    if quoi.contains(ReadFlags::ISDIR) {
                        if !cache && quoi.intersects(ReadFlags::CREATE | ReadFlags::MOVED_TO) {
                            dossiers.push(chemin);
                        }
                    } else if quoi.contains(ReadFlags::MOVED_FROM) {
                        partis.insert(evenement.cookie(), chemin);
                    } else if quoi.contains(ReadFlags::MOVED_TO) {
                        // « Enregistrer » écrit souvent un brouillon caché, puis le renomme par-dessus le document.
                        match partis.remove(&evenement.cookie()) {
                            Some(avant)
                                if !cache
                                    && !ignore(&avant.file_name().unwrap_or_default().to_string_lossy()) =>
                            {
                                nouvelles.push(Nouvelle::Renomme(avant, chemin.clone()));
                            }
                            _ => {}
                        }
                        if !cache {
                            nouvelles.push(Nouvelle::Ecrit(chemin));
                        }
                    } else if quoi.contains(ReadFlags::CLOSE_WRITE) && !cache {
                        nouvelles.push(Nouvelle::Ecrit(chemin));
                    }
                }
                if lecteur.is_buffer_empty() {
                    break;
                }
            }
        }
        for dossier in dossiers {
            nouvelles.extend(self.suivre(&dossier).into_iter().map(Nouvelle::Ecrit));
        }
        nouvelles.dedup();
        Ok(nouvelles)
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, reason = "essai")]
mod essais {
    use std::fs;

    use super::*;

    #[test]
    fn un_enregistrement_un_renommage_et_un_dossier_neuf_se_voient() {
        let racine = std::env::temp_dir().join(format!("abib-guet-{}", std::process::id()));
        fs::create_dir_all(racine.join("a/.cache")).unwrap();
        fs::write(racine.join("a/deja"), "").unwrap();
        let mut guet = Guet::nouveau().unwrap();
        assert_eq!(guet.suivre(&racine), [racine.join("a/deja")]);
        fs::write(racine.join("a/.brouillon"), "x").unwrap();
        fs::rename(racine.join("a/.brouillon"), racine.join("a/deja")).unwrap();
        assert_eq!(guet.attendre().unwrap(), [Nouvelle::Ecrit(racine.join("a/deja"))]);
        fs::rename(racine.join("a/deja"), racine.join("neuf")).unwrap();
        let attendu = [
            Nouvelle::Renomme(racine.join("a/deja"), racine.join("neuf")),
            Nouvelle::Ecrit(racine.join("neuf")),
        ];
        assert_eq!(guet.attendre().unwrap(), attendu);
        fs::create_dir(racine.join("b")).unwrap();
        fs::write(racine.join("b/tôt"), "x").unwrap();
        assert!(guet.attendre().unwrap().contains(&Nouvelle::Ecrit(racine.join("b/tôt"))));
        fs::remove_dir_all(racine).unwrap();
    }
}
