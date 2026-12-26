// SPDX-License-Identifier: GPL-3.0-or-later
//! Un ensemble d'écrans jamais vu ouvre la question : étendre, dupliquer, un seul (AFF-003). Connu, rien ne s'affiche :
//! le compositeur remet sa disposition (AFF-002).
use std::collections::BTreeSet;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Duration;

use abib_machine::Outil;

/// La plaque de l'écran : marque, modèle, série. Sans elle, le nom de la prise.
fn branches(racine: &Path) -> BTreeSet<String> {
    let un = |d: PathBuf| {
        let etat = std::fs::read_to_string(d.join("status")).ok()?;
        (etat.trim() == "connected").then_some(())?;
        let plaque = std::fs::read(d.join("edid")).unwrap_or_default();
        let prise = d.file_name()?.to_string_lossy().into_owned();
        let lue: String = plaque.get(8..18).unwrap_or_default().iter().map(|o| format!("{o:02x}")).collect();
        Some(if lue.is_empty() { prise } else { lue })
    };
    std::fs::read_dir(racine).into_iter().flatten().flatten().filter_map(|e| un(e.path())).collect()
}

/// Rend l'ensemble s'il faut poser la question.
fn nouveau(ici: &BTreeSet<String>, connus: &str) -> Option<String> {
    let ligne = ici.iter().map(String::as_str).collect::<Vec<_>>().join(" ");
    (ici.len() > 1 && !connus.lines().any(|l| l == ligne)).then_some(ligne)
}

#[allow(clippy::print_stderr, reason = "journald recueille l'erreur standard")]
fn regarder(memoire: &Path) {
    let connus = std::fs::read_to_string(memoire).unwrap_or_default();
    let Some(ligne) = nouveau(&branches(Path::new("/sys/class/drm")), &connus) else { return };
    if let Err(e) = abib_etat::ecrire(memoire, format!("{connus}{ligne}\n").as_bytes()) {
        eprintln!("écrans connus : {e}");
    }
    if let Err(e) = Outil::Systemctl.faire(&["--user", "start", "abib-ecran.service"]) {
        eprintln!("question sur l'écran : {e}");
    }
}

pub(crate) fn guetter(memoire: &Path) {
    // Le bureau d'abord.
    std::thread::sleep(Duration::from_secs(20));
    regarder(memoire);
    let guet = Command::new("/usr/bin/udevadm")
        .args(["monitor", "--udev", "--subsystem-match=drm"])
        .env_clear()
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .spawn();
    let Ok(mut guet) = guet else { return };
    let sortie = guet.stdout.take();
    for ligne in sortie.into_iter().flat_map(|s| BufReader::new(s).lines()).map_while(Result::ok) {
        if ligne.starts_with("UDEV") {
            // Le compositeur allume d'abord : la question vient sur une image (AFF-001).
            std::thread::sleep(Duration::from_secs(2));
            regarder(memoire);
        }
    }
    let _ = guet.wait();
}

#[cfg(test)]
mod essais {
    use super::*;

    #[test]
    fn la_meme_salle_demain_ne_demande_rien() {
        let deux = BTreeSet::from(["aa".to_owned(), "bb".to_owned()]);
        assert_eq!(nouveau(&deux, "").as_deref(), Some("aa bb"));
        assert_eq!(nouveau(&deux, "cc\naa bb\n"), None);
        assert_eq!(nouveau(&BTreeSet::from(["aa".to_owned()]), ""), None, "un seul écran");
    }
}
