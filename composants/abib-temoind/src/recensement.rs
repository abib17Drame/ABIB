// SPDX-License-Identifier: GPL-3.0-or-later
//! Quelles applications tournent : lu dans l'arbre des cgroups, prévenu à chaque naissance.
use std::collections::HashMap;
use std::mem::MaybeUninit;
use std::os::fd::OwnedFd;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};

use rustix::fs::inotify::{self, CreateFlags, ReadFlags, Reader, WatchFlags};
use rustix::io::Errno;

use crate::domaine::{Application, SYSTEME, situer};

#[derive(Debug)]
pub(crate) struct Recensement {
    racine: PathBuf,
    pub(crate) fd: OwnedFd,
    suivis: HashMap<i32, PathBuf>,
    /// L'identifiant reste après la fin : ses derniers octets se comptent encore.
    pub(crate) connus: HashMap<u64, Application>,
}

/// Le premier programme d'une unité sans nom d'application, comme un document ouvert par `xdg-open`.
fn programme(unite: &Path) -> Option<String> {
    let premier = std::fs::read_to_string(unite.join("cgroup.procs")).ok()?.lines().next()?.to_owned();
    // Le chemin du programme demanderait un privilège de plus que ceux de TEM-009. Son nom suffit.
    let nom = std::fs::read_to_string(format!("/proc/{premier}/comm")).ok()?.trim_end().to_owned();
    // Ceux-là ne font que passer.
    (!["xdg-open", "bash", "sh", "dash", "gio", "systemd-executor"].contains(&nom.as_str())).then_some(nom)
}

impl Recensement {
    pub(crate) fn nouveau(racine: PathBuf) -> std::io::Result<Self> {
        let fd = inotify::init(CreateFlags::CLOEXEC | CreateFlags::NONBLOCK)?;
        Ok(Self { racine, fd, suivis: HashMap::new(), connus: HashMap::new() })
    }

    /// Lit l'arbre des comptes. Rend les applications neuves.
    pub(crate) fn tout_lire(&mut self) -> Vec<(u64, Application)> {
        self.suivre(self.racine.join("user.slice"))
    }

    fn suivre(&mut self, depart: PathBuf) -> Vec<(u64, Application)> {
        let (mut attente, mut neuves) = (vec![depart], Vec::new());
        while let Some(dossier) = attente.pop() {
            let relatif =
                dossier.strip_prefix(&self.racine).unwrap_or(&dossier).to_string_lossy().into_owned();
            if let Some((compte, application, unite)) = situer(&relatif) {
                neuves.extend(self.reconnaitre(&dossier, compte, application, unite));
                continue;
            }
            // La surveillance d'abord : une unité née entre les deux est vue deux fois, pas zéro.
            if let Ok(n) = inotify::add_watch(&self.fd, &dossier, WatchFlags::CREATE | WatchFlags::ONLYDIR) {
                self.suivis.insert(n, dossier.clone());
            }
            let enfants = std::fs::read_dir(&dossier).into_iter().flatten().flatten();
            attente.extend(enfants.filter(|e| e.file_type().is_ok_and(|t| t.is_dir())).map(|e| e.path()));
        }
        neuves
    }

    fn reconnaitre(
        &mut self,
        dossier: &Path,
        compte: u32,
        application: bool,
        unite: &str,
    ) -> Option<(u64, Application)> {
        let id = std::fs::metadata(dossier).ok()?.ino();
        if self.connus.contains_key(&id) {
            return None;
        }
        let cle = if application {
            // Une unité vide n'a pas encore de programme : elle sera reconnue à son premier paquet.
            match abib_machine::application_de(unite) {
                Some(cle) => cle,
                None if unite.starts_with("run-") => programme(dossier)?,
                None => SYSTEME.into(),
            }
        } else {
            SYSTEME.into()
        };
        let qui = if cle == SYSTEME { Application::systeme() } else { Application { compte, cle } };
        self.connus.insert(id, qui.clone());
        Some((id, qui))
    }

    /// Ce que le noyau vient d'annoncer.
    pub(crate) fn lire(&mut self) -> Vec<(u64, Application)> {
        let mut tampon = [MaybeUninit::<u8>::uninit(); 8192];
        let (mut nes, mut perdu) = (Vec::new(), false);
        {
            let mut lecteur = Reader::new(&self.fd, &mut tampon);
            loop {
                match lecteur.next() {
                    Ok(e) if e.events().contains(ReadFlags::QUEUE_OVERFLOW) => perdu = true,
                    Ok(e) if e.events().contains(ReadFlags::IGNORED) => drop(self.suivis.remove(&e.wd())),
                    Ok(e) => {
                        if let (Some(nom), Some(ou)) = (e.file_name(), self.suivis.get(&e.wd())) {
                            nes.push(ou.join(nom.to_string_lossy().as_ref()));
                        }
                    }
                    Err(Errno::INTR) => {}
                    Err(_) => break,
                }
            }
        }
        if perdu {
            return self.tout_lire();
        }
        nes.into_iter().flat_map(|n| self.suivre(n)).collect()
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, reason = "essai")]
mod essais {
    use std::fs;

    use super::*;

    #[test]
    fn une_application_lancee_est_reconnue_avant_son_premier_paquet() {
        let racine = std::env::temp_dir().join(format!("abib-cgroups-{}", std::process::id()));
        let session = racine.join("user.slice/user-1000.slice/user@1000.service");
        fs::create_dir_all(session.join("session.slice/abib-barre.service")).unwrap();
        fs::create_dir_all(racine.join("system.slice/sshd.service")).unwrap();
        let mut r = Recensement::nouveau(racine.clone()).unwrap();
        assert_eq!(r.tout_lire().into_iter().map(|n| n.1).collect::<Vec<_>>(), [Application::systeme()]);
        fs::create_dir_all(session.join("app.slice/app-flatpak-org.exemple.App-7.scope/enfant")).unwrap();
        let neuves = r.lire();
        assert_eq!(neuves.len(), 1);
        assert_eq!(neuves.first().unwrap().1, Application { compte: 1000, cle: "org.exemple.App".into() });
        fs::create_dir(session.join("app.slice/app-org.exemple.App@2.service")).unwrap();
        assert_eq!(r.lire().len(), 1);
        assert!(r.lire().is_empty());
        fs::remove_dir_all(racine).unwrap();
    }
}
