// SPDX-License-Identifier: GPL-3.0-or-later
//! COD-S1 : un processus tué pendant l'écriture ne laisse jamais un mélange.
#![cfg(test)]
#![allow(clippy::unwrap_used, clippy::indexing_slicing, clippy::panic, reason = "essai")]
use std::process::{Command, Stdio};
use std::time::Duration;

const TAILLE: usize = 64 * 1024;

#[test]
fn cod_s1_coupure_pendant_l_ecriture() {
    if let Ok(chemin) = std::env::var("ABIB_ECRIVAIN") {
        for i in 0_u32..u32::MAX {
            abib_etat::ecrire(chemin.as_ref(), &vec![b'a' + u8::try_from(i % 26).unwrap(); TAILLE]).unwrap();
        }
    }
    let dossier = std::env::temp_dir().join(format!("abib-etat-{}", std::process::id()));
    let chemin = dossier.join("etat");
    abib_etat::ecrire(&chemin, &vec![b'z'; TAILLE]).unwrap();
    let mut differents = std::collections::BTreeSet::new();
    for essai in 0..1000_u64 {
        let mut enfant = Command::new(std::env::current_exe().unwrap())
            .env("ABIB_ECRIVAIN", &chemin)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .unwrap();
        // Des instants étalés, sans rapport avec le rythme de l'écriture.
        std::thread::sleep(Duration::from_micros(500 + essai * 7919 % 9000));
        enfant.kill().unwrap();
        enfant.wait().unwrap();
        let lu = std::fs::read(&chemin).unwrap();
        assert_eq!(lu.len(), TAILLE, "essai {essai}");
        assert!(lu.iter().all(|o| *o == lu[0]), "mélange à l'essai {essai}");
        differents.insert(lu[0]);
    }
    assert!(differents.len() > 3, "l'écrivain n'a presque jamais écrit : {differents:?}");
    std::fs::remove_dir_all(dossier).unwrap();
}
