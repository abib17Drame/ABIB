// SPDX-License-Identifier: GPL-3.0-or-later
//! Couper une caméra USB pour de vrai : la machine cesse de lui parler, même au milieu d'un appel (TEM-008).
//! Une caméra qui n'est pas en USB n'est pas coupée : `couper` le dit.
use std::path::{Path, PathBuf};

pub(crate) const RACINE: &str = "/sys/class/video4linux";

fn appareil(entree: &Path) -> Option<PathBuf> {
    let reel = std::fs::canonicalize(entree.join("device")).ok()?;
    let usb = reel.ancestors().find(|a| a.join("idVendor").is_file() && a.join("authorized").is_file())?;
    Some(usb.to_owned())
}

/// Les appareils débranchés, et si une caméra n'a pas pu l'être.
pub(crate) fn couper(racine: &Path) -> (Vec<PathBuf>, bool) {
    let (mut coupees, mut reste) = (Vec::new(), false);
    let mut appareils = Vec::new();
    for entree in std::fs::read_dir(racine).into_iter().flatten().flatten() {
        match appareil(&entree.path()) {
            Some(a) if !appareils.contains(&a) => appareils.push(a),
            Some(_) => {}
            None => reste = true,
        }
    }
    for a in appareils {
        match std::fs::write(a.join("authorized"), "0") {
            Ok(()) => coupees.push(a),
            Err(_) => reste = true,
        }
    }
    (coupees, reste)
}

pub(crate) fn rendre(appareils: &[PathBuf]) {
    for a in appareils {
        // Retirée entre-temps : elle sera permise en revenant.
        if let Err(e) = std::fs::write(a.join("authorized"), "1")
            && e.kind() != std::io::ErrorKind::NotFound
        {
            crate::journal(&format!("caméra non rendue : {e}"));
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, reason = "essai")]
mod essais {
    use std::fs;
    use std::os::unix::fs::symlink;

    use super::*;

    #[test]
    fn une_camera_usb_se_debranche_et_une_autre_se_signale() {
        let lieu = std::env::temp_dir().join(format!("abib-camera-{}", std::process::id()));
        let (usb, classe) = (lieu.join("usb1/1-5"), lieu.join("classe"));
        fs::create_dir_all(usb.join("1-5:1.0")).unwrap();
        fs::write(usb.join("idVendor"), "046d").unwrap();
        fs::write(usb.join("authorized"), "1").unwrap();
        for (nom, but) in [("video0", usb.join("1-5:1.0")), ("video1", usb.join("1-5:1.0"))] {
            fs::create_dir_all(classe.join(nom)).unwrap();
            symlink(but, classe.join(nom).join("device")).unwrap();
        }
        let (coupees, reste) = couper(&classe);
        assert_eq!((coupees.len(), reste), (1, false));
        assert_eq!(fs::read_to_string(usb.join("authorized")).unwrap(), "0");
        rendre(&coupees);
        assert_eq!(fs::read_to_string(usb.join("authorized")).unwrap(), "1");
        fs::create_dir_all(classe.join("video2")).unwrap();
        assert!(couper(&classe).1);
        fs::remove_dir_all(lieu).unwrap();
    }
}
