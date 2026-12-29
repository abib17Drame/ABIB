// SPDX-License-Identifier: GPL-3.0-or-later
//! Copie d'un disque qui meurt : tout ce qui se lit, et le nom de tout ce qui ne se lit pas (SEC-002).
use std::fs::{File, OpenOptions, create_dir_all, read_dir, symlink_metadata};
use std::io::{ErrorKind, Read, Seek, SeekFrom, Write};
use std::os::unix::fs::FileTypeExt;
use std::path::{Path, PathBuf};

use abib_disques::secours::Bilan;

const MORCEAU: usize = 1 << 20;
/// Le grain d'une erreur : Btrfs et les disques rendent des pages de 4 Kio.
const GRAIN: usize = 4096;
/// Les noms montrés à l'écran. Le fichier les a tous.
const MONTRES: usize = 50;

pub(super) struct Copie<'a> {
    arrivee: &'a Path,
    liste: File,
    pub(super) bilan: Bilan,
    suivi: &'a mut dyn FnMut(u64, u64) -> bool,
    mesurer: fn(&File) -> std::io::Result<u64>,
}

/// Ce qui arrête tout : plus de place, ou la personne est partie.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Arret {
    Plein,
    Parti,
}

/// Un nom que FAT, exFAT et NTFS acceptent. Rien n'est changé quand le nom convient déjà.
fn nom_sur(nom: &str) -> String {
    let propre: String =
        nom.chars().map(|c| if c.is_control() || r#"<>:"/\|?*"#.contains(c) { '_' } else { c }).collect();
    let coupe = propre.trim_end_matches(['.', ' ']);
    if coupe.is_empty() { "_".into() } else { coupe.into() }
}

fn libre(dossier: &Path, nom: &str) -> PathBuf {
    let (tronc, fin) = match nom.rsplit_once('.') {
        Some((tronc, fin)) if !tronc.is_empty() => (tronc, format!(".{fin}")),
        _ => (nom, String::new()),
    };
    let mut essai = dossier.join(nom);
    let mut n = 2_u32;
    while symlink_metadata(&essai).is_ok() {
        essai = dossier.join(format!("{tronc} ({n}){fin}"));
        n = n.saturating_add(1);
    }
    essai
}

pub(super) fn plein(e: &std::io::Error) -> bool {
    matches!(e.kind(), ErrorKind::StorageFull | ErrorKind::QuotaExceeded)
}

impl<'a> Copie<'a> {
    /// Ferme la liste et rend le compte. Un fichier encore ouvert empêcherait de rendre le disque.
    pub(super) fn finie(self) -> Bilan {
        self.bilan
    }

    pub(super) fn nouvelle(
        arrivee: &'a Path,
        suivi: &'a mut dyn FnMut(u64, u64) -> bool,
    ) -> std::io::Result<Self> {
        let liste =
            OpenOptions::new().create_new(true).append(true).open(arrivee.join("Fichiers illisibles.txt"))?;
        Ok(Self {
            arrivee,
            liste,
            bilan: Bilan::default(),
            suivi,
            mesurer: |f| f.metadata().map(|m| m.len()),
        })
    }

    fn noter(&mut self, chemin: &Path, raison: &str) {
        let nom = chemin.to_string_lossy().into_owned();
        #[expect(
            clippy::let_underscore_must_use,
            reason = "la liste peut ne plus tenir : le compte, lui, reste juste"
        )]
        let _ = writeln!(self.liste, "{raison}\t{nom}");
        if self.bilan.noms.len() < MONTRES {
            self.bilan.noms.push(nom);
        }
    }

    fn perdu(&mut self, chemin: &Path, raison: &str) {
        self.bilan.illisibles = self.bilan.illisibles.saturating_add(1);
        self.noter(chemin, raison);
    }

    /// Copie un fichier. Un morceau illisible devient des zéros, et le reste vient quand même.
    fn fichier(&mut self, source: &Path, nom: &Path, cible: &Path) -> Result<(), Arret> {
        let mut entree = match File::open(source) {
            Ok(f) => f,
            Err(e) => {
                self.perdu(nom, &e.kind().to_string());
                return Ok(());
            }
        };
        // Sans sa taille, un document passerait pour un fichier vide, et serait compté comme sauvé.
        let taille = match (self.mesurer)(&entree) {
            Ok(taille) => taille,
            Err(e) => {
                self.perdu(nom, &e.kind().to_string());
                return Ok(());
            }
        };
        let mut sortie = match OpenOptions::new().write(true).create_new(true).open(cible) {
            Ok(f) => f,
            Err(e) if plein(&e) => return Err(Arret::Plein),
            Err(e) => {
                self.perdu(nom, &e.kind().to_string());
                return Ok(());
            }
        };
        let mut tampon = vec![0_u8; MORCEAU];
        // `prudent` : combien de pages lire une à une, après une erreur, avant de reprendre par grands morceaux.
        let (mut position, mut trous, mut lus, mut prudent) = (0_u64, 0_u64, 0_u64, 0_usize);
        while position < taille {
            let voulu = usize::try_from(taille.saturating_sub(position)).unwrap_or(MORCEAU).min(MORCEAU);
            let voulu = if prudent > 0 { voulu.min(GRAIN) } else { voulu };
            prudent = prudent.saturating_sub(1);
            let Some(place) = tampon.get_mut(..voulu) else { break };
            let n = match entree.seek(SeekFrom::Start(position)).and_then(|_| entree.read(place)) {
                Ok(0) => break,
                Ok(n) => {
                    lus = lus.saturating_add(n as u64);
                    n
                }
                Err(e) if e.kind() == ErrorKind::Interrupted => continue,
                Err(_) if voulu > GRAIN => {
                    prudent = MORCEAU / GRAIN;
                    continue;
                }
                Err(_) => {
                    trous = trous.saturating_add(1);
                    place.fill(0);
                    voulu
                }
            };
            if let Err(e) = sortie.write_all(tampon.get(..n).unwrap_or_default()) {
                // Un fichier coupé au milieu passerait pour entier : il part.
                abib_etat::oter(cible);
                if plein(&e) {
                    return Err(Arret::Plein);
                }
                self.perdu(nom, &e.kind().to_string());
                return Ok(());
            }
            position = position.saturating_add(n as u64);
            if !(self.suivi)(self.bilan.fichiers, self.bilan.octets.saturating_add(position)) {
                abib_etat::oter(cible);
                return Err(Arret::Parti);
            }
        }
        if taille > 0 && lus == 0 {
            abib_etat::oter(cible);
            self.perdu(nom, "illisible");
            return Ok(());
        }
        // « sync_all » dit la vérité sur une clé qui ment : ce qui n'est pas arrivé n'est pas compté.
        if let Err(e) = sortie.sync_all() {
            abib_etat::oter(cible);
            if plein(&e) {
                return Err(Arret::Plein);
            }
            self.perdu(nom, &e.kind().to_string());
            return Ok(());
        }
        if let Ok(date) = entree.metadata().and_then(|m| m.modified()) {
            #[expect(clippy::let_underscore_must_use, reason = "la date n'est qu'un repère")]
            let _ = sortie.set_modified(date);
        }
        if trous > 0 || position < taille {
            self.bilan.incomplets = self.bilan.incomplets.saturating_add(1);
            self.noter(nom, "incomplet");
        }
        self.bilan.fichiers = self.bilan.fichiers.saturating_add(1);
        self.bilan.octets = self.bilan.octets.saturating_add(position);
        Ok(())
    }

    /// `nom` : le chemin montré à la personne, depuis son dossier.
    pub(super) fn dossier(&mut self, source: &Path, nom: &Path, cible: &Path) -> Result<(), Arret> {
        if let Err(e) = create_dir_all(cible) {
            if plein(&e) {
                return Err(Arret::Plein);
            }
            self.perdu(nom, &e.kind().to_string());
            return Ok(());
        }
        let entrees = match read_dir(source) {
            Ok(entrees) => entrees,
            Err(e) => {
                self.perdu(nom, &e.kind().to_string());
                return Ok(());
            }
        };
        for entree in entrees {
            let Ok(entree) = entree else {
                self.perdu(nom, "dossier lu en partie");
                self.bilan.etendue_inconnue = true;
                break;
            };
            let brut = entree.file_name();
            let ici = nom.join(&brut);
            if ignore(&ici) {
                continue;
            }
            let arrivee = nom_sur(&brut.to_string_lossy());
            match entree.file_type() {
                Ok(genre) if genre.is_dir() => {
                    // Deux noms différents ici peuvent n'en faire qu'un là-bas : chacun garde son dossier.
                    self.dossier(&entree.path(), &ici, &libre(cible, &arrivee))?;
                }
                Ok(genre) if genre.is_file() => {
                    self.fichier(&entree.path(), &ici, &libre(cible, &arrivee))?;
                }
                // Un lien ne contient rien. Une prise ou un tube non plus.
                Ok(genre) if genre.is_symlink() || genre.is_socket() || genre.is_fifo() => {}
                Ok(_) => {}
                Err(e) => self.perdu(&ici, &e.kind().to_string()),
            }
        }
        Ok(())
    }

    /// `compte` : son dossier personnel.
    pub(super) fn compte(&mut self, source: &Path, compte: &str) -> Result<(), Arret> {
        self.dossier(source, Path::new(compte), &libre(self.arrivee, &nom_sur(compte)))
    }
}

/// Ce qui se refait seul : `compte/.cache`, et les points du Fil, qui sont d'anciennes copies.
fn ignore(nom: &Path) -> bool {
    let mut parts = nom.components().skip(1);
    let premier = parts.next().map(|c| c.as_os_str().to_string_lossy().into_owned());
    parts.next().is_none() && matches!(premier.as_deref(), Some(".cache" | ".fil"))
}

#[cfg(test)]
mod essais {
    use super::*;
    use std::fs;

    fn lieu(nom: &str) -> PathBuf {
        let lieu = std::env::temp_dir().join(format!("abib-secours-{nom}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&lieu);
        fs::create_dir_all(lieu.join("source/awa/Documents")).unwrap();
        fs::create_dir_all(lieu.join("cle")).unwrap();
        lieu
    }

    #[test]
    fn tout_ce_qui_se_lit_vient_et_la_source_ne_bouge_pas() {
        let lieu = lieu("copie");
        let source = lieu.join("source/awa");
        fs::write(source.join("Documents/lettre.txt"), "bonjour").unwrap();
        fs::write(source.join("Documents/a:b?.txt"), "nom refusé par FAT").unwrap();
        fs::create_dir_all(source.join(".cache/x")).unwrap();
        fs::write(source.join(".cache/x/jetable"), "x").unwrap();
        fs::write(source.join("vide"), "").unwrap();
        let cle = lieu.join("cle");
        let mut suivi = |_, _| true;
        let mut copie = Copie::nouvelle(&cle, &mut suivi).unwrap();
        copie.compte(&source, "awa").unwrap();
        assert_eq!((copie.bilan.fichiers, copie.bilan.illisibles), (3, 0));
        assert_eq!(fs::read_to_string(cle.join("awa/Documents/lettre.txt")).unwrap(), "bonjour");
        assert!(cle.join("awa/Documents/a_b_.txt").exists());
        assert!(!cle.join("awa/.cache").exists());
        let tenus = || {
            let tous = fs::read_dir("/proc/self/fd").unwrap().flatten();
            tous.filter(|f| fs::read_link(f.path()).is_ok_and(|l| l.starts_with(&cle))).count()
        };
        assert_eq!((tenus(), copie.finie().fichiers, tenus()), (1, 3, 0), "le disque peut être rendu");
        fs::remove_dir_all(lieu).unwrap();
    }

    #[test]
    fn deux_dossiers_au_nom_voisin_ne_se_melangent_pas() {
        let lieu = lieu("voisins");
        let source = lieu.join("source/awa");
        for nom in ["Projet?", "Projet*", "Projet_"] {
            fs::create_dir(source.join(nom)).unwrap();
            fs::write(source.join(nom).join("plan.txt"), nom).unwrap();
        }
        let cle = lieu.join("cle");
        let mut suivi = |_, _| true;
        let mut copie = Copie::nouvelle(&cle, &mut suivi).unwrap();
        copie.compte(&source, "awa").unwrap();
        let mut lus: Vec<_> = ["Projet_", "Projet_ (2)", "Projet_ (3)"]
            .map(|d| fs::read_to_string(cle.join("awa").join(d).join("plan.txt")).unwrap())
            .into();
        lus.sort();
        assert_eq!(lus, ["Projet*", "Projet?", "Projet_"]);
        fs::remove_dir_all(lieu).unwrap();
    }

    #[test]
    fn un_fichier_absent_est_nomme_et_le_reste_continue() {
        let lieu = lieu("perdu");
        let source = lieu.join("source/awa");
        let cle = lieu.join("cle");
        let mut suivi = |_, _| true;
        let mut copie = Copie::nouvelle(&cle, &mut suivi).unwrap();
        copie.fichier(&source.join("parti"), Path::new("awa/parti"), &cle.join("parti")).unwrap();
        assert_eq!((copie.bilan.fichiers, copie.bilan.illisibles), (0, 1));
        assert!(fs::read_to_string(cle.join("Fichiers illisibles.txt")).unwrap().contains("awa/parti"));
        fs::remove_dir_all(lieu).unwrap();
    }

    #[test]
    fn sec_002_un_document_sans_mesure_n_est_pas_un_fichier_vide() {
        let lieu = lieu("mesure");
        let these = lieu.join("source/awa/these.odt");
        fs::write(&these, "deux ans de travail").unwrap();
        let cle = lieu.join("cle");
        let mut suivi = |_, _| true;
        let mut copie = Copie::nouvelle(&cle, &mut suivi).unwrap();
        copie.mesurer = |_| Err(std::io::Error::from_raw_os_error(5));
        copie.fichier(&these, Path::new("awa/these.odt"), &cle.join("these.odt")).unwrap();
        assert_eq!((copie.bilan.fichiers, copie.bilan.illisibles), (0, 1));
        assert!(!cle.join("these.odt").exists());
        fs::remove_dir_all(lieu).unwrap();
    }

    #[test]
    fn un_arret_ne_laisse_pas_de_fichier_a_moitie() {
        let lieu = lieu("arret");
        let source = lieu.join("source/awa");
        fs::write(source.join("gros"), vec![7_u8; MORCEAU * 3]).unwrap();
        let cle = lieu.join("cle");
        let mut suivi = |_, octets: u64| octets < 2 * MORCEAU as u64;
        let mut copie = Copie::nouvelle(&cle, &mut suivi).unwrap();
        assert_eq!(copie.compte(&source, "awa"), Err(Arret::Parti));
        assert!(!cle.join("awa/gros").exists());
        fs::remove_dir_all(lieu).unwrap();
    }

    #[test]
    fn deux_noms_devenus_pareils_ne_s_ecrasent_pas() {
        let lieu = lieu("noms");
        let source = lieu.join("source/awa");
        fs::write(source.join("a?.txt"), "1").unwrap();
        fs::write(source.join("a*.txt"), "2").unwrap();
        let cle = lieu.join("cle");
        let mut suivi = |_, _| true;
        let mut copie = Copie::nouvelle(&cle, &mut suivi).unwrap();
        copie.compte(&source, "awa").unwrap();
        assert!(cle.join("awa/a_.txt").exists() && cle.join("awa/a_ (2).txt").exists());
        fs::remove_dir_all(lieu).unwrap();
    }
}
