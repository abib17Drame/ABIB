// SPDX-License-Identifier: GPL-3.0-or-later
#![cfg(test)]
#![allow(clippy::unwrap_used, clippy::indexing_slicing, clippy::panic, reason = "essai")]
use std::fs::{self, File};
use std::io;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicI64, AtomicU32, Ordering};
use std::time::Duration;

use crate::depot::{Depot, Echec};
use crate::domaine::{JOUR, SECONDE};

/// Hors Btrfs, une copie tient lieu de clone : les règles essayées ici ne dépendent pas du partage des blocs.
#[allow(clippy::needless_pass_by_value, reason = "forme imposée")]
fn copier(mut source: &File, mut but: &File) -> io::Result<()> {
    io::copy(&mut source, &mut but).map(drop)
}

// Une heure par essai : ils tournent ensemble.
thread_local!(static HEURE: AtomicI64 = AtomicI64::new(vraie()));

fn vraie() -> i64 {
    i64::try_from(std::time::UNIX_EPOCH.elapsed().unwrap().as_micros()).unwrap() + SECONDE
}

fn heure() -> i64 {
    HEURE.with(|h| h.fetch_add(1000, Ordering::Relaxed))
}

fn passer(duree: i64) {
    HEURE.with(|h| h.fetch_add(duree, Ordering::Relaxed));
}

struct Lieu {
    racine: PathBuf,
    depot: Depot,
    document: PathBuf,
}

impl Lieu {
    fn nouveau() -> Self {
        static NUMERO: AtomicU32 = AtomicU32::new(0);
        let n = NUMERO.fetch_add(1, Ordering::Relaxed);
        let racine = std::env::temp_dir().join(format!("abib-fil-{}-{n}", std::process::id()));
        fs::create_dir_all(racine.join("Documents")).unwrap();
        let depot = Depot::ouvrir(racine.join("fil"), copier, heure).unwrap();
        Self { document: racine.join("Documents/Mémoire.odt"), depot, racine }
    }

    /// Enregistre puis capture, deux minutes plus tard que la fois d'avant.
    fn enregistrer(&mut self, texte: &str) -> String {
        passer(120 * SECONDE);
        fs::write(&self.document, texte).unwrap();
        let date = std::time::UNIX_EPOCH + Duration::from_micros(u64::try_from(heure()).unwrap());
        File::options().write(true).open(&self.document).unwrap().set_modified(date).unwrap();
        self.depot.capturer(&self.document).unwrap().unwrap().id
    }

    fn contenus(&self) -> Vec<String> {
        let fichier = self.depot.base.connu(&self.document).unwrap().unwrap();
        let points = self.depot.base.points(fichier, 0, 9999).unwrap();
        points.iter().map(|p| fs::read_to_string(self.depot.du_point(&p.id)).unwrap()).collect()
    }
}

impl Drop for Lieu {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.racine);
    }
}

#[test]
fn fil_s1_le_chapitre_efface() {
    let mut l = Lieu::nouveau();
    let entier = l.enregistrer("un deux trois");
    l.enregistrer("un deux");
    fs::set_permissions(&l.document, fs::Permissions::from_mode(0o640)).unwrap();
    let avant = l.depot.restaurer(&entier).unwrap().unwrap();
    assert_eq!(fs::read_to_string(&l.document).unwrap(), "un deux trois");
    assert_eq!(fs::metadata(&l.document).unwrap().permissions().mode() & 0o777, 0o640);
    assert_eq!(avant.protege, avant.instant + JOUR);
    l.depot.restaurer(&avant.id).unwrap();
    assert_eq!(fs::read_to_string(&l.document).unwrap(), "un deux");
    assert!(l.contenus().contains(&"un deux trois".to_owned()));
    assert_eq!(fs::read_dir(l.document.parent().unwrap()).unwrap().count(), 1, "aucun provisoire ne traîne");
}

#[test]
fn fil_s3_document_ouvert() {
    let mut l = Lieu::nouveau();
    let ancien = l.enregistrer("ancien");
    l.enregistrer("nouveau");
    let mut lecteur = std::process::Command::new("/bin/sleep")
        .arg("30")
        .stdin(File::open(&l.document).unwrap())
        .spawn()
        .unwrap();
    assert!(matches!(l.depot.restaurer(&ancien), Err(Echec::Ouvert)));
    let copie = l.depot.copier(&ancien, "11 h 20").unwrap();
    lecteur.kill().unwrap();
    lecteur.wait().unwrap();
    assert_eq!(copie.file_name().unwrap().to_string_lossy(), "Mémoire (11 h 20).odt");
    assert_eq!(
        l.depot.copier(&ancien, "11 h 20").unwrap().file_name().unwrap().to_string_lossy(),
        "Mémoire (11 h 20) 2.odt"
    );
    assert_eq!(fs::read_to_string(copie).unwrap(), "ancien");
    assert_eq!(fs::read_to_string(&l.document).unwrap(), "nouveau");
}

#[test]
fn fil_s5_oublier() {
    let mut l = Lieu::nouveau();
    for i in 0..12 {
        l.enregistrer(&format!("mot de passe {i}"));
    }
    l.depot.oublier(&l.document.clone(), true).unwrap();
    assert_eq!(fs::read_dir(l.racine.join("fil/points")).unwrap().count(), 0);
    passer(120 * SECONDE);
    fs::write(&l.document, "encore").unwrap();
    assert!(l.depot.capturer(&l.document).unwrap().is_none(), "un fichier privé n'est jamais suivi");
}

#[test]
fn fil_s7_ecriture_concurrente() {
    let mut l = Lieu::nouveau();
    let voulu = l.enregistrer("v");
    let (chemin, fin) = (l.document.clone(), Arc::new(AtomicBool::new(false)));
    let arret = Arc::clone(&fin);
    // Un autre processus serait plus juste, mais un fil suffit : la course porte sur les fichiers, pas la mémoire.
    let ecrivain = std::thread::spawn(move || {
        let mut n = 0_u32;
        while !arret.load(Ordering::Relaxed) {
            n += 1;
            fs::write(&chemin, format!("{n:08}")).unwrap();
            std::thread::sleep(Duration::from_micros(200));
        }
    });
    let mut faites = 0;
    for _ in 0..1000 {
        match l.depot.restaurer(&voulu) {
            Ok(_) => faites += 1,
            Err(Echec::Ouvert) => {}
            Err(e) => panic!("{e:?}"),
        }
        let lu = fs::read_to_string(&l.document).unwrap();
        assert!(matches!(lu.len(), 0 | 1 | 8), "tronqué : {lu}");
    }
    fin.store(true, Ordering::Relaxed);
    ecrivain.join().unwrap();
    assert!(faites > 500, "{faites}");
    assert!(l.contenus().iter().all(|c| matches!(c.len(), 0 | 1 | 8)));
}

#[test]
fn un_fichier_efface_revient_sans_ecraser() {
    let mut l = Lieu::nouveau();
    let id = l.enregistrer("texte");
    fs::remove_file(&l.document).unwrap();
    assert!(l.depot.restaurer(&id).unwrap().is_none());
    assert_eq!(fs::read_to_string(&l.document).unwrap(), "texte");
}

#[test]
fn les_enregistrements_rapproches_se_regroupent_et_le_depart_reste() {
    let mut l = Lieu::nouveau();
    l.enregistrer("départ");
    l.enregistrer("a");
    for texte in ["ab", "abc"] {
        passer(5 * SECONDE);
        fs::write(&l.document, texte).unwrap();
        l.depot.capturer(&l.document).unwrap().unwrap();
    }
    assert_eq!(l.contenus(), ["abc", "départ"]);
    // La date du fichier est la vraie : bien avant l'heure de l'essai. Rien n'a changé, donc aucun point.
    assert!(l.depot.capturer(&l.document).unwrap().is_none());
}

#[test]
fn une_coupure_laisse_un_trou_dit_et_aucun_reste() {
    let mut l = Lieu::nouveau();
    let a = l.enregistrer("un");
    let b = l.enregistrer("deux");
    fs::write(l.depot.du_point(&b), "").unwrap();
    fs::write(l.racine.join("fil/points/ORPHELIN"), "x").unwrap();
    let depot = Depot::ouvrir(l.racine.join("fil"), copier, heure).unwrap();
    assert!(depot.base.point(&a).unwrap().is_some() && depot.base.point(&b).unwrap().is_none());
    assert_eq!(depot.base.trous(0).unwrap()[0].raison, "coupure");
    assert_eq!(fs::read_dir(l.racine.join("fil/points")).unwrap().count(), 1);
}

#[test]
fn un_dossier_ouvert_aux_autres_est_refuse() {
    let l = Lieu::nouveau();
    fs::set_permissions(l.racine.join("fil"), fs::Permissions::from_mode(0o755)).unwrap();
    assert!(Depot::ouvrir(l.racine.join("fil"), copier, heure).is_err());
}

#[test]
fn un_lien_vers_un_secret_ne_se_suit_pas() {
    let mut l = Lieu::nouveau();
    fs::write(l.racine.join("secret"), "x").unwrap();
    std::os::unix::fs::symlink(l.racine.join("secret"), &l.document).unwrap();
    assert!(l.depot.capturer(&l.document).unwrap().is_none());
}
