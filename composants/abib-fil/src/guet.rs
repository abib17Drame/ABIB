// SPDX-License-Identifier: GPL-3.0-or-later
//! La surveillance des dossiers suivis, par `inotify`, sans privilège.
use std::collections::HashMap;
use std::ffi::OsStr;
use std::mem::MaybeUninit;
use std::os::fd::OwnedFd;
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use std::time::Duration;

use rustix::event::{PollFd, PollFlags, Timespec};
use rustix::fs::inotify::{self, CreateFlags, ReadFlags, Reader, WatchFlags};
use rustix::io::Errno;

use crate::domaine::ignore;

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Nouvelle {
    Ecrit(PathBuf),
    Renomme(PathBuf, PathBuf),
    DossierRenomme(PathBuf, PathBuf),
    /// Le noyau a perdu des événements : il faut relire, et le dire (FIL-007).
    Sature,
}

#[derive(Debug)]
pub(crate) struct Guet {
    fd: OwnedFd,
    dossiers: HashMap<i32, PathBuf>,
    /// Partis d'un endroit, pas encore arrivés à l'autre : les deux nouvelles peuvent venir en deux lectures.
    partis: HashMap<u32, PathBuf>,
    /// Des dossiers que le noyau refuse de surveiller (FIL-007).
    pub(crate) sourd: bool,
}

impl Guet {
    pub(crate) fn nouveau() -> std::io::Result<Self> {
        Ok(Self {
            fd: inotify::init(CreateFlags::CLOEXEC)?,
            dossiers: HashMap::new(),
            partis: HashMap::new(),
            sourd: false,
        })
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
                // Effacé entre-temps, ou un lien.
                Err(Errno::NOENT | Errno::NOTDIR | Errno::LOOP) => continue,
                // La limite du noyau, ou un droit manquant. On lit quand même ce qui est là aujourd'hui.
                Err(_) => self.sourd = true,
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

    /// Y a-t-il du nouveau avant la fin du délai ?
    pub(crate) fn pret(&self, delai: Duration) -> std::io::Result<bool> {
        let mut prises = [PollFd::new(&self.fd, PollFlags::IN)];
        let delai = Timespec::try_from(delai).map_err(std::io::Error::other)?;
        match rustix::event::poll(&mut prises, Some(&delai)) {
            Err(Errno::INTR) => Ok(false),
            issue => Ok(issue? > 0),
        }
    }

    /// Bloque jusqu'aux prochains événements.
    pub(crate) fn attendre(&mut self) -> std::io::Result<Vec<Nouvelle>> {
        let mut tampon = [MaybeUninit::<u8>::uninit(); 16_384];
        let (mut nouvelles, mut dossiers) = (Vec::new(), Vec::new());
        let mut anciens = std::mem::take(&mut self.partis);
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
                        if quoi.contains(ReadFlags::MOVED_FROM) {
                            self.partis.insert(evenement.cookie(), chemin);
                        } else if !cache && quoi.intersects(ReadFlags::CREATE | ReadFlags::MOVED_TO) {
                            let numero = evenement.cookie();
                            let avant = self.partis.remove(&numero).or_else(|| anciens.remove(&numero));
                            nouvelles.extend(avant.map(|a| Nouvelle::DossierRenomme(a, chemin.clone())));
                            dossiers.push(chemin);
                        }
                    } else if quoi.contains(ReadFlags::MOVED_FROM) {
                        self.partis.insert(evenement.cookie(), chemin);
                    } else if quoi.contains(ReadFlags::MOVED_TO) {
                        // « Enregistrer » écrit souvent un brouillon caché, puis le renomme par-dessus le document.
                        let numero = evenement.cookie();
                        match self.partis.remove(&numero).or_else(|| anciens.remove(&numero)) {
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
        assert!(!guet.pret(Duration::ZERO).unwrap());
        fs::write(racine.join("a/.brouillon"), "x").unwrap();
        assert!(guet.pret(Duration::ZERO).unwrap());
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
        fs::rename(racine.join("b"), racine.join("c")).unwrap();
        let vues = guet.attendre().unwrap();
        assert!(vues.contains(&Nouvelle::DossierRenomme(racine.join("b"), racine.join("c"))), "{vues:?}");
        assert!(vues.contains(&Nouvelle::Ecrit(racine.join("c/tôt"))));
        assert!(!guet.sourd);
        fs::remove_dir_all(racine).unwrap();
    }
}
