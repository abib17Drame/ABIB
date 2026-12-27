// SPDX-License-Identifier: GPL-3.0-or-later
//! Quelles applications tournent : lu dans l'arbre des cgroups, prévenu à chaque naissance.
use std::collections::HashMap;
use std::mem::MaybeUninit;
use std::os::fd::OwnedFd;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};

use rustix::fs::inotify::{self, CreateFlags, ReadFlags, Reader, WatchFlags};
use rustix::io::Errno;

use crate::domaine::{Application, situer};

#[derive(Debug)]
pub(crate) struct Recensement {
    racine: PathBuf,
    pub(crate) fd: OwnedFd,
    suivis: HashMap<i32, PathBuf>,
    /// L'identifiant reste après la fin : ses derniers octets se comptent encore.
    pub(crate) connus: HashMap<u64, Application>,
    /// Le compte de celles qui n'ont pas encore de nom, et leur dossier.
    lieux: HashMap<u64, (u32, PathBuf)>,
}

/// Le premier programme d'une unité sans nom d'application, comme un document ouvert par `xdg-open`.
///
/// `presse` : un paquet attend. Un script qui envoie lui-même est alors le programme, sinon son réseau ne s'ouvrirait
/// jamais dès qu'une autre application est coupée.
fn programme(unite: &Path, presse: bool) -> Option<String> {
    let tous = std::fs::read_to_string(unite.join("cgroup.procs")).ok()?;
    // Le chemin du programme demanderait un privilège de plus que ceux de TEM-009. Son nom suffit.
    let noms = tous.lines().filter_map(|n| {
        let court = std::fs::read_to_string(format!("/proc/{n}/comm")).ok()?;
        let ordre = std::fs::read(format!("/proc/{n}/cmdline")).unwrap_or_default();
        Some(entier(court.trim_end(), &ordre))
    });
    choisir(&noms.collect::<Vec<_>>(), presse)
}

/// Le noyau coupe un nom à quinze octets. L'ordre de lancement donne la suite, s'il commence bien pareil : un
/// programme peut écrire ce qu'il veut dans l'un comme dans l'autre.
fn entier(court: &str, ordre: &[u8]) -> String {
    let premier = ordre.split(|o| *o == 0).next().unwrap_or_default();
    let nom = premier.rsplit(|o| *o == b'/').next().and_then(|n| std::str::from_utf8(n).ok());
    let suite = nom.filter(|n| court.len() == 15 && n.starts_with(court) && n.len() <= 64);
    suite.filter(|n| !n.contains(char::is_control)).unwrap_or(court).to_owned()
}

fn choisir(noms: &[String], presse: bool) -> Option<String> {
    // Ceux-là ne font que passer.
    let passe =
        |nom: &&String| ["xdg-open", "bash", "sh", "dash", "gio", "systemd-executor"].contains(&nom.as_str());
    if presse {
        noms.iter().find(|n| !passe(n)).or(noms.first()).cloned()
    } else {
        noms.first().filter(|n| !passe(n)).cloned()
    }
}

impl Recensement {
    pub(crate) fn nouveau(racine: PathBuf) -> std::io::Result<Self> {
        let fd = inotify::init(CreateFlags::CLOEXEC | CreateFlags::NONBLOCK)?;
        Ok(Self { racine, fd, suivis: HashMap::new(), connus: HashMap::new(), lieux: HashMap::new() })
    }

    /// Lit l'arbre des comptes. Rend les applications neuves.
    pub(crate) fn tout_lire(&mut self) -> Vec<(u64, Application)> {
        self.suivre(self.racine.join("user.slice"), &[])
    }

    /// Un paquet de `presses` attend : celles-là se reconnaissent, au besoin par leur script. Une autre qui démarre
    /// garde son temps : nommée trop tôt, elle porterait pour toujours le nom de son lanceur (TEM-003).
    pub(crate) fn reconnaitre_tout(&mut self, presses: &[u64]) -> Vec<(u64, Application)> {
        self.suivre(self.racine.join("user.slice"), presses)
    }

    /// À qui est cet envoi. Rien : personne ne le sait, et aucun compte ne doit le lire à la place d'un autre.
    pub(crate) fn de(&self, id: u64) -> Option<Application> {
        if id == 0 {
            return Some(Application::systeme());
        }
        let sans_nom = || self.lieux.get(&id).map(|(compte, _)| Application::sans_nom(*compte));
        let hors_unite = || crate::noyau::hors_unite(id).map(Application::sans_nom);
        self.connus.get(&id).cloned().or_else(sans_nom).or_else(hors_unite)
    }

    /// Oublie les applications finies dont plus rien ne se compte.
    pub(crate) fn oublier(&mut self, compte_encore: impl Fn(u64) -> bool) {
        self.lieux.retain(|id, (_, dossier)| compte_encore(*id) || dossier.is_dir());
        self.connus.retain(|id, _| self.lieux.contains_key(id));
    }

    fn suivre(&mut self, depart: PathBuf, presses: &[u64]) -> Vec<(u64, Application)> {
        let (mut attente, mut neuves) = (vec![depart], Vec::new());
        while let Some(dossier) = attente.pop() {
            let relatif =
                dossier.strip_prefix(&self.racine).unwrap_or(&dossier).to_string_lossy().into_owned();
            if let Some((compte, application, unite)) = situer(&relatif) {
                neuves.extend(self.reconnaitre(&dossier, compte, application, unite, presses));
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
        presses: &[u64],
    ) -> Option<(u64, Application)> {
        let id = std::fs::metadata(dossier).ok()?.ino();
        if self.connus.contains_key(&id) {
            return None;
        }
        self.lieux.insert(id, (compte, dossier.to_owned()));
        // Les programmes d'ABIB n'ont rien à cacher à qui partage la machine. Tout le reste est à la personne.
        let sans_nom =
            if unite.starts_with("abib-") { Application::systeme() } else { Application::sans_nom(compte) };
        let qui = if application {
            // Une unité vide n'a pas encore de programme : elle sera reconnue à son premier paquet.
            match abib_machine::application_de(unite) {
                Some(cle) => Application::nommee(compte, cle),
                None if unite.starts_with("run-") => {
                    Application::nommee(compte, programme(dossier, presses.contains(&id))?)
                }
                None => sans_nom,
            }
        } else {
            sans_nom
        };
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
        nes.into_iter().flat_map(|n| self.suivre(n, &[])).collect()
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, reason = "essai")]
mod essais {
    use std::process::Stdio;

    use std::fs;

    use super::*;

    #[test]
    fn tem_003_un_nom_coupe_se_complete() {
        assert_eq!(entier("transmission-gt", b"/usr/bin/transmission-gtk\0--x\0"), "transmission-gtk");
        assert_eq!(entier("transmission-gt", b"/usr/bin/autre\0"), "transmission-gt");
        assert_eq!(entier("curl", b"curl-menteur\0"), "curl", "un nom entier ne se remplace pas");
        assert_eq!(entier("transmission-gt", b""), "transmission-gt");
    }

    #[test]
    fn tem_006_ce_qui_n_a_pas_de_nom_reste_a_son_compte() {
        let racine = std::env::temp_dir().join(format!("abib-cgroups-a-moi-{}", std::process::id()));
        let session = racine.join("user.slice/user-1000.slice/user@1000.service");
        let ino = |u: &str| std::fs::metadata(session.join(u)).unwrap().ino();
        for unite in ["session.slice/perso.service", "app.slice/run-1.scope", "app.slice/app-systeme-1.scope"]
        {
            fs::create_dir_all(session.join(unite)).unwrap();
        }
        let mut r = Recensement::nouveau(racine.clone()).unwrap();
        r.tout_lire();
        assert_eq!(r.de(ino("session.slice/perso.service")), Some(Application::sans_nom(1000)));
        // Pas encore de programme : déjà un propriétaire.
        assert_eq!(r.de(ino("app.slice/run-1.scope")), Some(Application::sans_nom(1000)));
        assert_eq!(r.de(ino("app.slice/app-systeme-1.scope")).unwrap().cle, "run-systeme");
        assert_eq!((r.de(0), r.de(7)), (Some(Application::systeme()), None));
        assert_eq!(r.de((1 << 62) | 1001), Some(Application::sans_nom(1001)), "hors de toute unité");
        fs::remove_dir_all(&racine).unwrap();
        r.oublier(|_| false);
        assert!(r.connus.is_empty() && r.lieux.is_empty(), "la mémoire ne grossit pas à chaque application");
    }

    #[test]
    fn un_script_qui_envoie_finit_par_etre_reconnu() {
        let noms = |n: &[&str]| n.iter().map(|n| (*n).to_owned()).collect::<Vec<_>>();
        assert_eq!(choisir(&noms(&["bash"]), false), None);
        assert_eq!(choisir(&noms(&["bash"]), true).as_deref(), Some("bash"));
        assert_eq!(choisir(&noms(&["sh", "curl"]), true).as_deref(), Some("curl"));
        assert_eq!(choisir(&[], true), None);
    }

    #[test]
    fn tem_003_un_paquet_ne_nomme_que_celle_qui_l_envoie() {
        let racine = std::env::temp_dir().join(format!("abib-presses-{}", std::process::id()));
        let apps = racine.join("user.slice/user-1000.slice/user@1000.service/app.slice");
        let mut lanceur = std::process::Command::new("/bin/sh")
            .args(["-c", "read x; exit"])
            .stdin(Stdio::piped())
            .spawn()
            .unwrap();
        // Deux unités encore à l'étape du lanceur. Une seule envoie.
        for nom in ["run-1.scope", "run-2.scope"] {
            fs::create_dir_all(apps.join(nom)).unwrap();
            fs::write(apps.join(nom).join("cgroup.procs"), format!("{}\n", lanceur.id())).unwrap();
        }
        let mut r = Recensement::nouveau(racine.clone()).unwrap();
        assert!(r.tout_lire().is_empty());
        let presse = fs::metadata(apps.join("run-1.scope")).unwrap().ino();
        let nommees = r.reconnaitre_tout(&[presse]);
        lanceur.kill().unwrap();
        lanceur.wait().unwrap();
        fs::remove_dir_all(racine).unwrap();
        assert_eq!(nommees.iter().map(|(id, _)| *id).collect::<Vec<_>>(), [presse]);
    }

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
