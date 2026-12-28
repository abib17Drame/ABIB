// SPDX-License-Identifier: MPL-2.0
//! Un reste part, fichier, dossier ou lien. Ce que vise un lien ne part jamais.
use std::fs;

#[test]
fn un_reste_part_et_ce_que_vise_un_lien_reste() {
    let lieu = std::env::temp_dir().join(format!("abib-oter-{}", std::process::id()));
    fs::create_dir_all(lieu.join("dossier/dedans")).unwrap();
    fs::create_dir_all(lieu.join("documents")).unwrap();
    fs::write(lieu.join("documents/lettre"), "garde").unwrap();
    fs::write(lieu.join("fichier"), "x").unwrap();
    std::os::unix::fs::symlink(lieu.join("documents"), lieu.join("lien")).unwrap();
    for nom in ["dossier", "fichier", "lien", "jamais né"] {
        abib_etat::oter(lieu.join(nom));
        assert!(lieu.join(nom).symlink_metadata().is_err(), "{nom}");
    }
    assert_eq!(fs::read_to_string(lieu.join("documents/lettre")).unwrap(), "garde");
    fs::remove_dir_all(lieu).unwrap();
}
