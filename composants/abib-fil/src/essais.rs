// SPDX-License-Identifier: GPL-3.0-or-later
#![cfg(test)]
#![allow(clippy::unwrap_used, clippy::indexing_slicing, clippy::panic, reason = "essai")]
use std::collections::{BTreeSet, VecDeque};
use std::fs::{self, File};
use std::io;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
use std::sync::atomic::{AtomicI64, AtomicU32, Ordering};
use std::time::{Duration, Instant};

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
        self.enregistrer_apres(120, texte)
    }

    fn enregistrer_apres(&mut self, secondes: i64, texte: &str) -> String {
        passer(secondes * SECONDE);
        fs::write(&self.document, texte).unwrap();
        let date = std::time::UNIX_EPOCH + Duration::from_micros(u64::try_from(heure()).unwrap());
        File::options().write(true).open(&self.document).unwrap().set_modified(date).unwrap();
        self.depot.capturer(&self.document).unwrap().unwrap().id
    }

    fn plafonner(&mut self, disque: u64) -> Result<usize, crate::depot::Echec> {
        let (points, documents) = self.depot.tous()?;
        let mesure = crate::place::relever(&points, &documents)?;
        self.depot.plafonner(disque, &mesure)
    }

    fn contenus(&self) -> Vec<String> {
        let fichier = self.depot.base.connu(&self.document).unwrap().unwrap();
        let points = self.depot.base.points(fichier, 0, 9999).unwrap();
        points.iter().map(|p| fs::read_to_string(self.depot.du_point(&p.id)).unwrap()).collect()
    }
}

/// FIL-009 : au-delà de la part choisie, les plus anciens partent, l'état de départ en dernier.
#[test]
fn fil_009_la_part_choisie_est_tenue() {
    let mut lieu = Lieu::nouveau();
    let texte = |c: &str| c.repeat(4096);
    let ids: Vec<String> = ["a", "b", "c", "d"].map(|c| lieu.enregistrer(&texte(c))).to_vec();
    rustix::fs::sync();
    let (points, documents) = lieu.depot.tous().unwrap();
    let prise = crate::place::total(&points, &documents).unwrap();
    assert_eq!(prise, 4 * 4096);
    // La moitié d'un disque de quatre blocs.
    lieu.depot.base.noter("part", "50").unwrap();
    assert_eq!(lieu.plafonner(4 * 4096).unwrap(), 2);
    let restent: BTreeSet<String> = lieu.depot.base.tous().unwrap().into_iter().map(|p| p.id).collect();
    assert_eq!(restent, BTreeSet::from([ids[0].clone(), ids[3].clone()]));
    // Un point né pendant la mesure n'a pas de poids connu : il reste.
    let (points, documents) = lieu.depot.tous().unwrap();
    let mesure = crate::place::relever(&points, &documents).unwrap();
    let neuf = lieu.enregistrer(&texte("e"));
    lieu.depot.plafonner(0, &mesure).unwrap();
    assert!(lieu.depot.base.tous().unwrap().iter().any(|p| p.id == neuf));
    assert_eq!(lieu.plafonner(4 * 4096).unwrap(), 0);
}

/// Un lien dur tient ici lieu de clone : les deux noms ont les mêmes blocs, comme sur Btrfs.
#[test]
fn fil_009_un_document_encore_la_ne_chasse_pas_l_histoire() {
    let mut lieu = Lieu::nouveau();
    let photo = lieu.racine.join("Documents/photo.jpg");
    fs::write(&photo, vec![7; 40 * 4096]).unwrap();
    let id = lieu.depot.capturer(&photo).unwrap().unwrap().id;
    fs::remove_file(&photo).unwrap();
    fs::hard_link(lieu.depot.du_point(&id), &photo).unwrap();
    for c in ["a", "b", "c", "d"] {
        lieu.enregistrer(&c.repeat(4096));
    }
    rustix::fs::sync();
    let (points, documents) = lieu.depot.tous().unwrap();
    assert_eq!(crate::place::total(&points, &documents).unwrap(), 4 * 4096);
    // Trente blocs permis : la photo en compte quarante, mais n'en coûte aucun.
    assert_eq!(lieu.plafonner(300 * 4096).unwrap(), 0);
    // Effacée, elle ne vit plus que dans le Fil : elle compte.
    fs::remove_file(&photo).unwrap();
    assert!(lieu.plafonner(300 * 4096).unwrap() > 0);
}

/// Un fichier déposé par-dessus avec sa vieille date et la même taille (mv, archive) est un autre contenu.
#[test]
fn fil_001_un_fichier_pose_par_dessus_avec_sa_vieille_date_se_garde() {
    let mut lieu = Lieu::nouveau();
    HEURE.with(|h| h.store(vraie() - 60 * SECONDE, Ordering::Relaxed));
    fs::write(&lieu.document, "AAAA").unwrap();
    let vieux = std::time::SystemTime::now() - Duration::from_secs(90 * 86400);
    let dater =
        |c: &std::path::Path| File::options().write(true).open(c).unwrap().set_modified(vieux).unwrap();
    dater(&lieu.document);
    lieu.depot.capturer(&lieu.document).unwrap().unwrap();
    assert!(lieu.depot.capturer(&lieu.document).unwrap().is_none(), "rien n'a changé");
    let autre = lieu.racine.join("autre");
    fs::write(&autre, "BBBB").unwrap();
    dater(&autre);
    fs::rename(&autre, &lieu.document).unwrap();
    assert!(lieu.depot.capturer(&lieu.document).unwrap().is_some());
    assert!(lieu.contenus().contains(&"BBBB".to_owned()));
}

/// Le courant coupé juste après l'échange : le vieux contenu, déjà gardé, ne traîne pas. Un travail inconnu se montre.
#[test]
fn fil_011_une_restauration_coupee_s_acheve_au_demarrage() {
    let mut lieu = Lieu::nouveau();
    let (un, deux) = (lieu.enregistrer("un"), lieu.enregistrer("deux"));
    let dossier = lieu.racine.join("Documents");
    let noms = || fs::read_dir(&dossier).unwrap().count();
    for (marque, contenu, restent) in [("X1", "deux", 1), ("X2", "un travail neuf", 2)] {
        lieu.depot.base.noter("restauration", &format!("{marque} {un} {deux}")).unwrap();
        fs::write(dossier.join(format!(".abib-{marque}")), contenu).unwrap();
        lieu.depot = Depot::ouvrir(lieu.racine.join("fil"), copier, heure).unwrap();
        assert_eq!(noms(), restent, "{contenu}");
    }
    assert_eq!(fs::read_to_string(dossier.join("X2 Mémoire.odt")).unwrap(), "un travail neuf");
}

/// ARC-004 : un nom de 240 octets n'arrête pas le Fil. Le travail se montre, sous un nom raccourci.
#[test]
fn fil_011_un_nom_tres_long_n_empeche_pas_de_redemarrer() {
    let mut lieu = Lieu::nouveau();
    let id = lieu.enregistrer("un");
    let long = lieu.document.with_file_name(format!("{}.odt", "é".repeat(118)));
    fs::rename(&lieu.document, &long).unwrap();
    lieu.depot.base.renommer(&lieu.document, &long).unwrap();
    lieu.depot.base.noter("restauration", &format!("01JGZ0000000000000000000X1 {id} {id}")).unwrap();
    fs::write(long.with_file_name(".abib-01JGZ0000000000000000000X1"), "un travail neuf").unwrap();
    lieu.depot = Depot::ouvrir(lieu.racine.join("fil"), copier, heure).unwrap();
    let noms = fs::read_dir(long.parent().unwrap()).unwrap().map(|e| e.unwrap().path());
    let montre = noms.filter(|p| *p != long).collect::<Vec<_>>();
    assert_eq!(montre.len(), 1);
    assert_eq!(fs::read_to_string(&montre[0]).unwrap(), "un travail neuf");
    assert!(montre[0].extension().is_some_and(|e| e == "odt"));
}

/// Ce qui change pendant une pause se lit à la reprise, sans attendre un nouvel enregistrement.
#[test]
fn une_pause_ne_perd_pas_les_fichiers_changes() {
    let mut lieu = Lieu::nouveau();
    fs::write(&lieu.document, "écrit pendant la pause").unwrap();
    let document = lieu.document.clone();
    let depot =
        std::mem::replace(&mut lieu.depot, Depot::ouvrir(lieu.racine.join("autre"), copier, heure).unwrap());
    let partage = std::sync::Arc::new(std::sync::Mutex::new(crate::Etat { depot, suspendu: i64::MAX }));
    let mut a_lire = BTreeSet::from([document]);
    assert_eq!((crate::capturer(&partage, &mut a_lire), a_lire.len()), (0, 1));
    partage.lock().unwrap().suspendu = 0;
    assert_eq!((crate::capturer(&partage, &mut a_lire), a_lire.len()), (1, 0));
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

/// Un vrai programme à part, qui réécrit le document sans arrêt. Chaque numéro n'est écrit qu'une fois.
fn ecrivain(document: &std::path::Path) -> std::process::Child {
    let script = r#"n=0; while :; do n=$((n + 1)); printf %08d "$n" > "$1"; done"#;
    std::process::Command::new("/bin/bash").args(["-c", script, "_"]).arg(document).spawn().unwrap()
}

#[test]
fn fil_s7_ecriture_concurrente() {
    let mut l = Lieu::nouveau();
    let voulu = l.enregistrer("v");
    let mut autre = ecrivain(&l.document);
    let (mut faites, mut tenus, mut derniers) = (0, VecDeque::new(), Vec::new());
    let lire = |mut f: File| {
        let mut texte = String::new();
        io::Read::read_to_string(&mut f, &mut texte).unwrap();
        texte
    };
    for _ in 0..1000 {
        // Tenu par nous : après l'échange, on lit encore ce que le fichier retiré contenait en dernier.
        let retire = File::open(&l.document).unwrap();
        match l.depot.restaurer(&voulu) {
            Ok(_) => faites += 1,
            Err(Echec::Ouvert) => continue,
            Err(e) => panic!("{e:?}"),
        }
        tenus.push_back((Instant::now(), retire));
        while tenus.front().is_some_and(|(quand, _)| quand.elapsed() > Duration::from_secs(2)) {
            derniers.extend(tenus.pop_front().map(|(_, f)| lire(f)));
        }
        let lu = fs::read_to_string(&l.document).unwrap();
        assert!(matches!(lu.len(), 0 | 1 | 8), "tronqué : {lu}");
    }
    autre.kill().unwrap();
    autre.wait().unwrap();
    assert!(faites > 300, "{faites}");
    std::thread::sleep(Duration::from_millis(1100));
    l.depot.relever().unwrap();
    derniers.extend(tenus.into_iter().map(|(_, f)| lire(f)));
    let gardes: BTreeSet<String> = l.contenus().into_iter().collect();
    let perdues: Vec<_> = derniers.iter().filter(|d| !gardes.contains(*d)).collect();
    assert!(perdues.is_empty(), "{perdues:?} sur {faites} restaurations");
    assert_eq!(fs::read_dir(l.document.parent().unwrap()).unwrap().count(), 1);
}

#[test]
fn un_fichier_prive_le_reste_sous_un_autre_nom() {
    let mut l = Lieu::nouveau();
    l.enregistrer("secret");
    l.depot.oublier(&l.document.clone(), true).unwrap();
    // Le service était arrêté : personne ne lui a dit que le fichier a changé de nom.
    let neuf = l.racine.join("Documents/autre.odt");
    fs::rename(&l.document, &neuf).unwrap();
    assert!(l.depot.capturer(&neuf).unwrap().is_none(), "ce support porte-t-il les attributs étendus ?");
    // Une application pose un fichier neuf par-dessus : la marque du fichier est partie, le nom reste connu.
    fs::remove_file(&neuf).unwrap();
    fs::write(&neuf, "secret encore").unwrap();
    assert!(l.depot.capturer(&neuf).unwrap().is_none());
    assert_eq!(fs::read_dir(l.racine.join("fil/points")).unwrap().count(), 0);
}

#[test]
fn un_dossier_renomme_garde_histoires_et_secrets() {
    let mut l = Lieu::nouveau();
    l.enregistrer("un");
    let secret = l.racine.join("Documents/secret.txt");
    l.depot.base.interdire(&secret).unwrap();
    let (avant, apres) = (l.racine.join("Documents"), l.racine.join("Papiers"));
    fs::write(&secret, "x").unwrap();
    fs::rename(&avant, &apres).unwrap();
    l.depot.base.renommer_dossier(&avant, &apres).unwrap();
    l.document = apres.join("Mémoire.odt");
    assert_eq!(l.contenus(), ["un"]);
    assert!(l.depot.capturer(&apres.join("secret.txt")).unwrap().is_none());
}

#[test]
fn un_clone_deja_absent_n_arrete_pas_l_oubli() {
    let mut l = Lieu::nouveau();
    let ids: Vec<String> = (0..5).map(|i| l.enregistrer(&format!("mot de passe {i}"))).collect();
    fs::remove_file(l.depot.du_point(&ids[4])).unwrap();
    l.depot.oublier(&l.document.clone(), false).unwrap();
    assert_eq!(fs::read_dir(l.racine.join("fil/points")).unwrap().count(), 0);
}

#[test]
fn enregistrer_sans_cesse_laisse_une_histoire() {
    let mut l = Lieu::nouveau();
    l.enregistrer("départ");
    for i in 0..18 {
        l.enregistrer_apres(20, &format!("état {i:03}"));
    }
    assert!(l.contenus().len() >= 8, "{:?}", l.contenus());
}

#[test]
fn fil_s6_un_arret_du_service_se_dit_meme_apres_un_redemarrage() {
    let l = Lieu::nouveau();
    let base = &l.depot.base;
    let poser = |il_y_a: i64| {
        base.noter("demarrage", "ancien").unwrap();
        base.noter("battement", &(l.depot.maintenant() - il_y_a).to_string()).unwrap();
    };
    // Arrêté une heure avant que la machine ne s'éteigne.
    poser(3600 * SECONDE);
    crate::absence(&l.depot, "neuf", |_| Some(heure() - 60 * SECONDE)).unwrap();
    let trous = base.trous(0).unwrap();
    assert_eq!(trous.len(), 1);
    assert!(trous[0].fin - trous[0].debut > 3500 * SECONDE && trous[0].raison == "arret");
    // Machine éteinte juste après le dernier battement : aucun trou.
    poser(3600 * SECONDE);
    crate::absence(&l.depot, "neuf", |_| Some(heure() - 3590 * SECONDE)).unwrap();
    assert_eq!(base.trous(0).unwrap().len(), 1);
    // Rien ne dit quand elle s'est éteinte : le doute se dit.
    poser(3600 * SECONDE);
    crate::absence(&l.depot, "neuf", |_| None).unwrap();
    assert_eq!(base.trous(0).unwrap().len(), 2);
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

/// Un disque qui hoquette au démarrage ne coûte aucun point, protégé ou non.
#[test]
fn fil_001_une_lecture_ratee_n_efface_rien() {
    let mut l = Lieu::nouveau();
    let un = l.enregistrer("un");
    let deux = l.enregistrer("deux");
    let vu = std::cell::Cell::new(0);
    l.depot
        .verifier(|c| {
            vu.set(vu.get() + 1);
            if vu.get() == 1 {
                Err(io::Error::from_raw_os_error(5))
            } else {
                fs::metadata(c).map(|m| m.len())
            }
        })
        .unwrap();
    for id in [un, deux] {
        assert!(l.depot.base.point(&id).unwrap().is_some() && l.depot.du_point(&id).exists());
    }
    assert!(l.depot.base.trous(0).unwrap().is_empty());
}

#[test]
fn fil_001_un_second_fil_attend_le_premier() {
    let l = Lieu::nouveau();
    let racine = l.racine.join("fil");
    let premier = crate::depot::verrouiller(&racine).unwrap();
    assert!(crate::depot::verrouiller(&racine).is_err());
    drop(premier);
    crate::depot::verrouiller(&racine).unwrap();
}

/// Un document remplacé par un lien vers un secret : ni point, ni remplacement.
#[test]
fn fil_006_restaurer_ne_range_jamais_un_secret() {
    let mut l = Lieu::nouveau();
    let id = l.enregistrer("un");
    let secret = l.racine.join("secret");
    fs::write(&secret, "mot de passe").unwrap();
    fs::remove_file(&l.document).unwrap();
    std::os::unix::fs::symlink(&secret, &l.document).unwrap();
    assert!(l.depot.restaurer(&id).is_err());
    assert!(fs::symlink_metadata(&l.document).unwrap().is_symlink());
    assert_eq!((l.contenus(), l.depot.base.tous().unwrap().len()), (vec!["un".to_owned()], 1));
}

/// `mv brouillon.odt these.odt`, quand les deux noms ont déjà une histoire.
#[test]
fn fil_001_renommer_vers_un_nom_connu_garde_les_deux_histoires() {
    let mut l = Lieu::nouveau();
    l.enregistrer("ancienne");
    let brouillon = l.racine.join("Documents/brouillon.odt");
    let these = std::mem::replace(&mut l.document, brouillon.clone());
    l.enregistrer("brouillon 1");
    l.enregistrer("brouillon 2");
    fs::rename(&brouillon, &these).unwrap();
    l.depot.base.renommer(&brouillon, &these).unwrap();
    l.document = these;
    assert_eq!(l.contenus(), ["brouillon 2", "brouillon 1", "ancienne"]);
    assert!(l.depot.base.connu(&brouillon).unwrap().is_none());
}

/// STO-002 : le disque manque de place, mais le document vit encore. L'effacer du Fil ne rendrait rien.
#[test]
fn sto_002_rien_ne_part_si_cela_ne_rend_pas_de_place() {
    let mut l = Lieu::nouveau();
    let photo = l.racine.join("Documents/photo.jpg");
    fs::write(&photo, vec![7; 10 * 4096]).unwrap();
    let id = l.depot.capturer(&photo).unwrap().unwrap().id;
    fs::remove_file(&photo).unwrap();
    fs::hard_link(l.depot.du_point(&id), &photo).unwrap();
    let ids: Vec<String> = ["a", "b"].map(|c| l.enregistrer(&c.repeat(4096))).to_vec();
    rustix::fs::sync();
    let (points, documents) = l.depot.tous().unwrap();
    let mesure = crate::place::relever(&points, &documents).unwrap();
    assert_eq!(l.depot.degager(0, &mesure).unwrap(), 0);
    assert_eq!(l.depot.degager(4096, &mesure).unwrap(), 1);
    assert_eq!(l.depot.degager(1 << 40, &mesure).unwrap(), 1, "la photo reste, même sans fond");
    assert!(l.depot.base.point(&id).unwrap().is_some());
    assert!(ids.iter().all(|i| l.depot.base.point(i).unwrap().is_none()));
}

#[test]
fn une_copie_datee_tient_dans_un_nom_deja_long() {
    let mut l = Lieu::nouveau();
    l.document = l.document.with_file_name(format!("{}.odt", "é".repeat(125)));
    let id = l.enregistrer("un");
    let copie = l.depot.copier(&id, "2026-12-27 12h00").unwrap();
    assert!(copie.file_name().unwrap().len() <= 255 && copie.extension().is_some_and(|e| e == "odt"));
}

/// L'éditeur renomme `doc` en `doc.bak`, puis écrit un `doc` neuf : l'histoire reste au document.
#[test]
fn fil_s1_une_copie_de_secours_n_emporte_pas_l_histoire() {
    let mut l = Lieu::nouveau();
    l.enregistrer("v1");
    let secours = l.racine.join("Documents/Mémoire.odt.bak");
    for n in 2..=6 {
        fs::rename(&l.document, &secours).unwrap();
        l.depot.base.renommer(&l.document, &secours).unwrap();
        l.enregistrer(&format!("v{n}"));
    }
    assert_eq!(l.contenus(), ["v6", "v5", "v4", "v3", "v2"]);
}

/// Un contenu qui ne s'efface pas garde sa ligne : recommencer ne répond pas « fait » pour rien.
#[test]
fn fil_006_oublier_a_moitie_se_dit_et_se_recommence() {
    let mut l = Lieu::nouveau();
    let id = l.enregistrer("secret");
    let clone = l.depot.du_point(&id);
    fs::remove_file(&clone).unwrap();
    fs::create_dir(&clone).unwrap();
    for _ in 0..2 {
        assert!(l.depot.oublier(&l.document, false).is_err());
        assert!(l.depot.base.point(&id).unwrap().is_some());
    }
    fs::remove_dir(&clone).unwrap();
    assert!(l.depot.oublier(&l.document, false).is_ok());
    assert!(l.depot.base.connu(&l.document).unwrap().is_none());
}

/// Le document est devenu privé : revenir en arrière mettrait son contenu dans le Fil.
#[test]
fn fil_006_restaurer_refuse_un_document_devenu_prive() {
    let mut l = Lieu::nouveau();
    let id = l.enregistrer("un");
    fs::write(&l.document, "mot de passe").unwrap();
    l.depot.base.interdire(&l.document).unwrap();
    assert!(l.depot.restaurer(&id).is_err());
    assert_eq!(fs::read_to_string(&l.document).unwrap(), "mot de passe");
    assert_eq!(l.depot.base.tous().unwrap().len(), 1);
}
