// SPDX-License-Identifier: GPL-3.0-or-later
//! Ce qui réveille le fond : un réglage qui change, un écran qu'on déverrouille. Le fil dort le reste du temps (GOU-005).
use std::fs::create_dir_all;
use std::mem::MaybeUninit;
use std::path::PathBuf;

use rustix::fs::inotify::{self, CreateFlags, ReadFlags, WatchFlags};

/// Le témoin que l'écran de verrouillage laisse tant qu'il est fermé.
const VERROU: &str = "cosmic-greeter-";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Signe {
    Reglage,
    Deverrouille,
}

fn lire(nom: &str, parti: bool) -> Option<Signe> {
    if nom.starts_with(VERROU) {
        return (parti && nom.ends_with(".lock")).then_some(Signe::Deverrouille);
    }
    // « Rétablir » supprime le fichier : le défaut revient aussitôt (GOU-008).
    Some(Signe::Reglage)
}

/// Bloque dans son propre fil. `dire` rend faux quand plus personne n'écoute.
pub(crate) fn guetter(
    reglages: &[PathBuf],
    session: Option<PathBuf>,
    dire: impl Fn(Signe) -> bool,
) -> std::io::Result<()> {
    let fil = inotify::init(CreateFlags::CLOEXEC)?;
    let mut verrou = None;
    for dossier in reglages {
        create_dir_all(dossier)?;
        inotify::add_watch(
            &fil,
            dossier,
            WatchFlags::MOVED_TO | WatchFlags::CLOSE_WRITE | WatchFlags::DELETE,
        )?;
    }
    if let Some(dossier) = session {
        verrou = Some(inotify::add_watch(&fil, &dossier, WatchFlags::DELETE)?);
    }
    let mut tampon = [MaybeUninit::uninit(); 4096];
    let mut lecteur = inotify::Reader::new(&fil, &mut tampon);
    loop {
        let e = lecteur.next()?;
        let nom = e.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        let parti = e.events().contains(ReadFlags::DELETE);
        // Le dossier de la session en voit passer d'autres : seul le verrou compte.
        let signe = lire(&nom, parti).filter(|s| (*s == Signe::Deverrouille) == (Some(e.wd()) == verrou));
        if signe.is_some_and(|s| !dire(s)) {
            return Ok(());
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, reason = "essais")]
mod essais {
    use super::*;
    use std::sync::mpsc::channel;
    use std::time::Duration;

    #[test]
    fn gou_023_un_reglage_et_un_deverrouillage_reveillent_le_fond() {
        let d = std::env::temp_dir().join(format!("abib-guet-{}", std::process::id()));
        let (r, s) = (d.join("reglages"), d.join("session"));
        create_dir_all(&s).unwrap();
        let (dire, entendre) = channel();
        let (r2, s2) = (r.clone(), s.clone());
        std::thread::spawn(move || guetter(&[r2], Some(s2), |x| dire.send(x).is_ok()));
        std::thread::sleep(Duration::from_millis(200));
        std::fs::write(s.join("autre"), "").unwrap();
        std::fs::remove_file(s.join("autre")).unwrap();
        std::fs::write(r.join("is_dark.neuf"), "true").unwrap();
        assert_eq!(entendre.recv_timeout(Duration::from_secs(2)).unwrap(), Signe::Reglage);
        std::fs::remove_file(r.join("is_dark.neuf")).unwrap();
        assert_eq!(entendre.recv_timeout(Duration::from_secs(2)).unwrap(), Signe::Reglage, "rétablir");
        std::fs::write(s.join("cosmic-greeter-1.lock"), "").unwrap();
        std::fs::remove_file(s.join("cosmic-greeter-1.lock")).unwrap();
        assert_eq!(entendre.recv_timeout(Duration::from_secs(2)).unwrap(), Signe::Deverrouille);
        assert!(entendre.recv_timeout(Duration::from_millis(200)).is_err(), "rien d'autre ne réveille");
        std::fs::remove_dir_all(d).unwrap();
    }
}
