// SPDX-License-Identifier: GPL-3.0-or-later
//! COD-006 : le fichier écrit à côté n'est jamais celui de quelqu'un d'autre.
#![cfg(test)]
#![allow(clippy::unwrap_used, reason = "essai")]
use std::fs;

#[test]
fn cod_006_un_lien_ou_un_fichier_deja_la_ne_recoit_rien() {
    let d = std::env::temp_dir().join(format!("abib-etat-liens-{}", std::process::id()));
    fs::create_dir_all(&d).unwrap();
    let temoin = d.join("rapport.pdf");
    fs::write(&temoin, "mon travail").unwrap();
    std::os::unix::fs::symlink(&temoin, d.join(".etat.neuf")).unwrap();
    abib_etat::ecrire(&d.join("etat"), b"neuf").unwrap();
    assert_eq!(fs::read_to_string(&temoin).unwrap(), "mon travail");
    assert_eq!(fs::read_to_string(d.join("etat")).unwrap(), "neuf");
    assert_eq!(fs::read_dir(&d).unwrap().count(), 3, "rien ne reste à côté");
    fs::remove_dir_all(d).unwrap();
}

#[test]
fn cod_006_deux_ecrivains_ne_partagent_jamais_un_fichier() {
    let d = std::env::temp_dir().join(format!("abib-etat-deux-{}", std::process::id()));
    fs::create_dir_all(&d).unwrap();
    let ((a, _), (b, _)) = (abib_etat::a_cote(&d, "etat").unwrap(), abib_etat::a_cote(&d, "etat").unwrap());
    assert_ne!(a, b);
    // Un reste d'avant-hier part, une écriture en cours reste.
    let vieux = std::time::SystemTime::now() - std::time::Duration::from_hours(48);
    fs::File::options().write(true).open(&a).unwrap().set_modified(vieux).unwrap();
    abib_etat::ecrire(&d.join("etat"), b"x").unwrap();
    assert!(!a.exists() && b.exists());
    fs::remove_dir_all(d).unwrap();
}

#[test]
fn fic_001_un_fichier_d_attente_se_note_avant_de_naitre() {
    let d = std::env::temp_dir().join(format!("abib-annonce-{}", std::process::id()));
    std::fs::create_dir_all(&d).unwrap();
    let dits = std::cell::RefCell::new(Vec::new());
    let (chemin, _) =
        abib_etat::a_cote_annonce(&d, "x", |c| dits.borrow_mut().push((c.to_owned(), c.exists()))).unwrap();
    assert_eq!(dits.into_inner(), [(chemin, false)]);
    std::fs::remove_dir_all(d).unwrap();
}
