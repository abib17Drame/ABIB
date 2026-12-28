// SPDX-License-Identifier: MPL-2.0
//! Écrire chez quelqu'un sans toucher à ce qui s'y trouve déjà (C1, FIC-001, MIG-002).
//!
//! Un dossier d'arrivée s'ouvre nom par nom, sans suivre de lien. Un fichier d'attente naît ici, et un registre dans
//! l'état de la personne dit lesquels sont à nous : rien d'autre ne se reprend ni ne s'efface.
use std::ffi::OsStr;
use std::fs::{File, OpenOptions, read_dir, symlink_metadata};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::io::{self, ErrorKind};
use std::os::fd::{AsRawFd, OwnedFd};
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::{MetadataExt, OpenOptionsExt};
use std::path::{Component, Path, PathBuf};

use rustix::fs::{CWD, FlockOperation, Mode, OFlags, RenameFlags, flock, mkdirat, openat};
use rustix::io::Errno;

/// Un dossier tenu ouvert. Ce qui s'y écrit y reste, même si un lien prend sa place entre-temps.
#[derive(Debug)]
pub(crate) struct Ancre(OwnedFd);

impl Ancre {
    /// `racine` est le choix de la personne, lien ou non. Dessous, un lien est refusé.
    pub(crate) fn ouvrir(racine: &Path, relatif: &Path, creer: bool) -> io::Result<Self> {
        let dossier = OFlags::DIRECTORY | OFlags::CLOEXEC | OFlags::RDONLY;
        let mut ici = openat(CWD, racine, dossier, Mode::empty())?;
        for morceau in relatif.components() {
            let Component::Normal(nom) = morceau else { return Err(ErrorKind::InvalidInput.into()) };
            if creer {
                match mkdirat(&ici, nom, Mode::from_raw_mode(0o777)) {
                    Ok(()) | Err(Errno::EXIST) => {}
                    Err(e) => return Err(e.into()),
                }
            }
            ici = openat(&ici, nom, dossier | OFlags::NOFOLLOW, Mode::empty())?;
        }
        Ok(Self(ici))
    }

    pub(crate) fn chemin(&self) -> PathBuf {
        PathBuf::from(format!("/proc/self/fd/{}", self.0.as_raw_fd()))
    }
}

/// Un vrai dossier, pas un lien vers un dossier.
pub(crate) fn vrai_dossier(chemin: &Path) -> bool {
    symlink_metadata(chemin).is_ok_and(|m| m.is_dir())
}

/// Un fichier en cours de copie. Le verrou dit aux autres copies qu'il sert.
#[derive(Debug)]
pub(crate) struct Partiel {
    /// Par l'ancre.
    pub(crate) chemin: PathBuf,
    reel: PathBuf,
    pub(crate) fichier: File,
}

impl Partiel {
    /// Reprend le nôtre s'il attend, sinon en crée un. Un fichier d'autrui qui porte ce nom reste tel quel.
    pub(crate) fn reprendre(ancre: &Ancre, dossier: &Path, nom: &str, source: &Path) -> io::Result<Self> {
        let court: String = nom.char_indices().take_while(|(i, _)| *i < 200).map(|(_, c)| c).collect();
        let nom_de = |n: u32| match n {
            1 => format!(".{court}.abib-partiel"),
            n => format!(".{court}.{n}.abib-partiel"),
        };
        for nom in (1..).map(nom_de) {
            let (chemin, reel) = (ancre.chemin().join(&nom), dossier.join(&nom));
            // La note d'abord, si la place est libre : une coupure entre les deux ne laisse pas de reste inconnu.
            if symlink_metadata(&chemin).is_err_and(|e| e.kind() == ErrorKind::NotFound) {
                #[expect(
                    clippy::let_underscore_must_use,
                    reason = "sans note, un reste se retire à la main : la copie, elle, se fait"
                )]
                let _ = noter(&reel, source);
            }
            let mut options = OpenOptions::new();
            options.read(true).write(true).mode(0o600);
            match options.clone().create_new(true).open(&chemin) {
                Ok(fichier) => return Ok(Self::naitre(chemin, reel, fichier)),
                Err(e) if e.kind() == ErrorKind::AlreadyExists => {}
                Err(e) => return Err(e),
            }
            if note(&reel).is_some_and(|s| s == source)
                && let Some(fichier) = ouvrir_le_notre(&chemin)
            {
                return Ok(Self { chemin, reel, fichier });
            }
        }
        Err(ErrorKind::AlreadyExists.into())
    }

    /// Un nom imprévisible, pour une copie qui recommence plutôt que de reprendre.
    pub(crate) fn neuf(dossier: &Path, source: &Path) -> io::Result<Self> {
        let vrai = dossier.canonicalize()?;
        let reel_de = |chemin: &Path| vrai.join(chemin.file_name().unwrap_or_default());
        // Sans cette note, une copie coupée laisse un reste que personne n'ose enlever. Mieux vaut ce reste que de
        // refuser de sortir ses documents d'un disque plein (C1).
        let annoncer = |chemin: &Path| drop(noter(&reel_de(chemin), source));
        let (chemin, fichier) = abib_etat::a_cote_annonce(dossier, "abib-import", annoncer)?;
        Ok(Self::naitre(chemin.clone(), reel_de(&chemin), fichier))
    }

    fn naitre(chemin: PathBuf, reel: PathBuf, fichier: File) -> Self {
        #[expect(clippy::let_underscore_must_use, reason = "un support sans verrou se copie quand même")]
        let _ = flock(&fichier, FlockOperation::NonBlockingLockExclusive);
        Self { chemin, reel, fichier }
    }

    pub(crate) fn retirer(&self) {
        abib_etat::oter(&self.chemin);
        self.oublier();
    }

    /// Prend un nom libre, sans jamais remplacer.
    pub(crate) fn nommer(&self, chemin: &Path) -> io::Result<()> {
        match rustix::fs::renameat_with(CWD, &self.chemin, CWD, chemin, RenameFlags::NOREPLACE) {
            // Certains formats ne connaissent pas cette garantie : on prend d'abord le nom, puis on le remplit.
            Err(Errno::INVAL | Errno::NOSYS | Errno::OPNOTSUPP) => {
                prendre_puis_nommer(&self.chemin, chemin)?;
            }
            issue => issue?,
        }
        self.oublier();
        Ok(())
    }

    fn oublier(&self) {
        abib_etat::oter(fiche(&self.reel));
    }
}

fn prendre_puis_nommer(attente: &Path, chemin: &Path) -> io::Result<()> {
    drop(OpenOptions::new().write(true).create_new(true).open(chemin)?);
    std::fs::rename(attente, chemin).inspect_err(|_| {
        // Vide et créé à l'instant : c'est le nôtre.
        if symlink_metadata(chemin).is_ok_and(|m| m.is_file() && m.len() == 0) {
            abib_etat::oter(chemin);
        }
    })
}

/// Un fichier ordinaire, à cette personne, sans autre nom ailleurs, et qui ne sert à aucune copie en cours.
fn ouvrir_le_notre(chemin: &Path) -> Option<File> {
    let sans_lien = i32::try_from((OFlags::NOFOLLOW | OFlags::NONBLOCK).bits()).ok()?;
    let fichier = OpenOptions::new().read(true).write(true).custom_flags(sans_lien).open(chemin).ok()?;
    let infos = fichier.metadata().ok()?;
    let notre = infos.is_file() && infos.nlink() == 1 && infos.uid() == rustix::process::geteuid().as_raw();
    let libre = flock(&fichier, FlockOperation::NonBlockingLockExclusive) != Err(Errno::WOULDBLOCK);
    (notre && libre).then_some(fichier)
}

fn registre() -> PathBuf {
    if cfg!(test) {
        return std::env::temp_dir().join(format!("abib-partiels-{}", std::process::id()));
    }
    let home = PathBuf::from(std::env::var_os("HOME").unwrap_or_default());
    let etat = std::env::var_os("XDG_STATE_HOME").map_or_else(|| home.join(".local/state"), PathBuf::from);
    etat.join("abib/partiels")
}

/// Une fiche par fichier d'attente : deux copies n'écrivent jamais la même.
fn fiche(reel: &Path) -> PathBuf {
    let mut nombre = DefaultHasher::new();
    reel.hash(&mut nombre);
    registre().join(format!("{:016x}", nombre.finish()))
}

fn noter(reel: &Path, source: &Path) -> io::Result<()> {
    let mots = [reel.as_os_str().as_bytes(), source.as_os_str().as_bytes()].join(&0);
    std::fs::create_dir_all(registre())?;
    // Sans synchroniser : perdre une note ne coûte qu'un reste, et des milliers de petits fichiers passent ici.
    std::fs::write(fiche(reel), mots)
}

fn lire(fiche: &Path) -> Option<(PathBuf, PathBuf)> {
    let octets = std::fs::read(fiche).ok()?;
    let coupe = octets.iter().position(|o| *o == 0)?;
    let (reel, source) = (octets.get(..coupe)?, octets.get(coupe + 1..)?);
    Some((OsStr::from_bytes(reel).into(), OsStr::from_bytes(source).into()))
}

/// La source d'un fichier d'attente que nous avons créé.
fn note(reel: &Path) -> Option<PathBuf> {
    lire(&fiche(reel)).filter(|(r, _)| r == reel).map(|(_, source)| source)
}

/// Les fichiers d'attente nés de ces sources, sous cette destination.
pub(crate) fn restes(sources: &[PathBuf], destination: &Path) -> Vec<PathBuf> {
    let fiches = read_dir(registre()).into_iter().flatten().flatten();
    let lues = fiches.filter_map(|f| lire(&f.path()));
    lues.filter(|(reel, source)| {
        reel.starts_with(destination) && sources.iter().any(|s| source.starts_with(s))
    })
    .map(|(reel, _)| reel)
    .collect()
}

/// Ôte ces fichiers d'attente, et eux seuls. Une copie en cours garde les siens.
pub(crate) fn balayer(sources: &[PathBuf], destination: &Path) {
    for reel in restes(sources, destination) {
        let (Some(dossier), Some(nom)) = (reel.parent(), reel.file_name()) else { continue };
        let relatif = dossier.strip_prefix(destination).unwrap_or(dossier);
        let Ok(ancre) = Ancre::ouvrir(destination, relatif, false) else { continue };
        let chemin = ancre.chemin().join(nom);
        if let Some(fichier) = ouvrir_le_notre(&chemin) {
            Partiel { chemin, reel, fichier }.retirer();
        } else if symlink_metadata(&chemin).is_err_and(|e| e.kind() == ErrorKind::NotFound) {
            abib_etat::oter(fiche(&reel));
        }
    }
}

#[cfg(test)]
mod essais {
    use super::*;

    #[test]
    fn fic_002_un_support_sans_garantie_ne_remplace_rien_non_plus() {
        let l = std::env::temp_dir().join(format!("abib-pose-{}", std::process::id()));
        std::fs::create_dir_all(&l).unwrap();
        std::fs::write(l.join("attente"), "copie").unwrap();
        std::fs::write(l.join("pris"), "d'ici").unwrap();
        let pris = prendre_puis_nommer(&l.join("attente"), &l.join("pris")).unwrap_err();
        assert_eq!(pris.kind(), ErrorKind::AlreadyExists);
        assert_eq!(std::fs::read_to_string(l.join("pris")).unwrap(), "d'ici");
        prendre_puis_nommer(&l.join("attente"), &l.join("libre")).unwrap();
        assert_eq!(std::fs::read_to_string(l.join("libre")).unwrap(), "copie");
        std::fs::remove_dir_all(l).unwrap();
    }
}
