// SPDX-License-Identifier: MPL-2.0
//! Reprendre les documents d'un ancien système (ADR-027).
//!
//! La source n'est lue que si le noyau la tient en lecture seule. Chaque copie est relue depuis le disque et
//! comparée octet par octet avant de prendre son nom. Rien n'est écrasé, rien n'est déplacé.
mod disque;
mod domaine;
mod navigateurs;
pub mod surs;

use std::fs::{File, Metadata, OpenOptions, read_dir, symlink_metadata};
use std::io::{self, Read, Write};
use std::os::unix::fs::{MetadataExt, OpenOptionsExt};
use std::path::{Path, PathBuf};

pub use disque::{Disques, Volume};
pub use domaine::Genre;
pub use navigateurs::{Navigateur, navigateurs};
use rustix::fs::{Advice, CWD, RenameFlags};

/// Un compte trouvé sur l'ancien disque.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Compte {
    pub nom: String,
    /// Un genre peut venir de deux endroits : le dossier du compte et OneDrive.
    pub dossiers: Vec<(Genre, PathBuf)>,
}

/// Pourquoi un fichier n'est pas venu.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Raison {
    /// Resté dans le nuage : il faut le reprendre depuis le service en ligne.
    EnLigne,
    /// Droits, chiffrement EFS ou secteur abîmé.
    Illisible,
    /// Raccourci ou fichier spécial : il pointe vers l'ancien système.
    Lien,
    /// `desktop.ini`, `Thumbs.db` : recréés par leur système.
    Technique,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Pesee {
    pub fichiers: u64,
    pub octets: u64,
    pub laisses: Vec<(Raison, PathBuf)>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Bilan {
    /// Copiés et relus identiques.
    pub copies: u64,
    /// Déjà là, au même endroit et identiques.
    pub deja: u64,
    /// Un autre fichier portait ce nom : la copie est numérotée.
    pub renommes: Vec<PathBuf>,
    pub octets: u64,
    pub laisses: Vec<(Raison, PathBuf)>,
}

#[derive(Debug)]
pub enum Refus {
    /// Le disque source peut être modifié : on ne commence pas.
    SourceOuverteEnEcriture,
    /// Il manque ce nombre d'octets.
    Place(u64),
    Annule,
    /// La copie relue diffère de la source. Le fichier abîmé a été retiré.
    CopieDifferente(PathBuf),
    /// Un dossier vers un de ses propres dossiers.
    DansLuiMeme,
    /// La destination n'accepte plus d'écriture.
    Ecriture(io::Error),
}

impl std::fmt::Display for Refus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::SourceOuverteEnEcriture => f.write_str("la source n'est pas en lecture seule"),
            Self::Place(manque) => write!(f, "il manque {manque} octets"),
            Self::Annule => f.write_str("arrêté à la demande"),
            Self::CopieDifferente(chemin) => write!(f, "copie différente : {}", chemin.display()),
            Self::DansLuiMeme => f.write_str("un dossier ne se copie pas dans lui-même"),
            Self::Ecriture(e) => write!(f, "écriture refusée : {e}"),
        }
    }
}

impl std::error::Error for Refus {}

/// Les comptes d'un disque Windows, macOS ou Linux monté sur `racine`.
pub fn comptes(racine: &Path) -> Vec<Compte> {
    let maisons = sous_dossiers(racine).into_iter().filter(|(nom, _)| {
        ["users", "home", "documents and settings"].contains(&nom.to_lowercase().as_str())
    });
    let mut comptes = Vec::new();
    for (nom, maison) in maisons.flat_map(|(_, m)| sous_dossiers(&m)) {
        if !domaine::est_un_compte(&nom) {
            continue;
        }
        let mut dossiers = connus(&maison);
        // OneDrive déplace Bureau, Documents et Images chez lui, parfois sans le dire.
        for (nuage, chemin) in sous_dossiers(&maison) {
            if nuage.to_lowercase().starts_with("onedrive") {
                dossiers.extend(connus(&chemin));
            }
        }
        dossiers.sort();
        if !dossiers.is_empty() {
            comptes.push(Compte { nom, dossiers });
        }
    }
    comptes.sort_by(|a, b| a.nom.cmp(&b.nom));
    comptes
}

/// Les vrais sous-dossiers. Les liens de Windows (« Documents and Settings », « Mes images ») feraient des doubles.
fn sous_dossiers(dossier: &Path) -> Vec<(String, PathBuf)> {
    let entrees = read_dir(dossier).into_iter().flatten().flatten();
    entrees
        .filter(|e| e.file_type().is_ok_and(|t| t.is_dir()))
        .map(|e| (e.file_name().to_string_lossy().into_owned(), e.path()))
        .collect()
}

fn connus(maison: &Path) -> Vec<(Genre, PathBuf)> {
    sous_dossiers(maison).into_iter().filter_map(|(n, c)| Some((Genre::reconnaitre(&n)?, c))).collect()
}

enum Trouve {
    Dossier(PathBuf),
    Fichier(PathBuf, Metadata),
    Laisse(Raison, PathBuf),
}

/// Parcourt sans suivre de lien. Un dossier est rendu avant son contenu.
fn parcourir(source: &Path, mut voir: impl FnMut(Trouve) -> Result<(), Refus>) -> Result<(), Refus> {
    let mut a_voir = vec![source.to_path_buf()];
    while let Some(dossier) = a_voir.pop() {
        let Ok(entrees) = read_dir(&dossier) else {
            voir(Trouve::Laisse(Raison::Illisible, dossier))?;
            continue;
        };
        voir(Trouve::Dossier(dossier.clone()))?;
        for entree in entrees {
            let Ok(entree) = entree else {
                voir(Trouve::Laisse(Raison::Illisible, dossier.clone()))?;
                continue;
            };
            let chemin = entree.path();
            let Ok(infos) = symlink_metadata(&chemin) else {
                voir(Trouve::Laisse(Raison::Illisible, chemin))?;
                continue;
            };
            if infos.is_dir() {
                a_voir.push(chemin);
            } else if !infos.is_file() {
                voir(Trouve::Laisse(Raison::Lien, chemin))?;
            } else if domaine::est_technique(&entree.file_name().to_string_lossy()) {
                voir(Trouve::Laisse(Raison::Technique, chemin))?;
            } else if domaine::en_ligne(infos.len(), infos.blocks()) {
                voir(Trouve::Laisse(Raison::EnLigne, chemin))?;
            } else {
                voir(Trouve::Fichier(chemin, infos))?;
            }
        }
    }
    Ok(())
}

/// Combien, avant de choisir. `suivi` reçoit le compte en cours et rend faux pour arrêter.
pub fn peser(source: &Path, mut suivi: impl FnMut(&Pesee) -> bool) -> Result<Pesee, Refus> {
    let mut pesee = Pesee::default();
    parcourir(source, |t| {
        match t {
            Trouve::Fichier(_, infos) => {
                pesee.fichiers += 1;
                pesee.octets += infos.len();
            }
            Trouve::Laisse(raison, chemin) => pesee.laisses.push((raison, chemin)),
            Trouve::Dossier(_) => {}
        }
        if suivi(&pesee) { Ok(()) } else { Err(Refus::Annule) }
    })?;
    Ok(pesee)
}

/// La source est-elle tenue en lecture seule par le noyau ?
pub fn en_lecture_seule(source: &Path) -> bool {
    let montages = std::fs::read_to_string("/proc/self/mountinfo").unwrap_or_default();
    let reel = source.canonicalize().unwrap_or_else(|_| source.to_path_buf());
    domaine::lecture_seule(&montages, &reel.to_string_lossy()) == Some(true)
}

/// Copie `source` dans `destination`. `suivi` est appelé à chaque morceau, avec le bilan en cours et les octets lus.
/// Il rend faux pour arrêter. Relancer après un arrêt reprend : ce qui est déjà là n'est pas recopié.
pub fn importer(
    source: &Path,
    destination: &Path,
    mut suivi: impl FnMut(&Bilan, u64) -> bool,
) -> Result<Bilan, Refus> {
    if !en_lecture_seule(source) {
        return Err(Refus::SourceOuverteEnEcriture);
    }
    let pesee = peser(source, |_| suivi(&Bilan::default(), 0))?;
    std::fs::create_dir_all(destination).map_err(Refus::Ecriture)?;
    let place = rustix::fs::statvfs(destination).map_err(|e| Refus::Ecriture(e.into()))?;
    let libre = place.f_bavail.saturating_mul(place.f_frsize);
    // Un vingtième de marge : un disque plein ralentit tout et bloque les mises à jour.
    let voulu = pesee.octets.saturating_add(pesee.octets / 20);
    if libre < voulu && !deja_presque_tout(source, destination, libre)? {
        return Err(Refus::Place(voulu - libre));
    }
    let mut bilan = Bilan::default();
    let mut lus = 0;
    parcourir(source, |t| {
        match t {
            Trouve::Dossier(d) => {
                let relatif = d.strip_prefix(source).unwrap_or(&d);
                std::fs::create_dir_all(destination.join(relatif)).map_err(Refus::Ecriture)?;
            }
            Trouve::Laisse(raison, chemin) => bilan.laisses.push((raison, chemin)),
            Trouve::Fichier(chemin, infos) => {
                let relatif = chemin.strip_prefix(source).unwrap_or(&chemin);
                let arrivee = destination.join(relatif);
                let suite = copier(&chemin, &infos, &arrivee, &mut |n| {
                    lus += n;
                    suivi(&bilan, lus)
                })?;
                match suite {
                    Suite::Copie(ici) => {
                        bilan.copies += 1;
                        bilan.octets += infos.len();
                        if ici != arrivee {
                            bilan.renommes.push(ici);
                        }
                    }
                    Suite::Deja => bilan.deja += 1,
                    Suite::Illisible => bilan.laisses.push((Raison::Illisible, chemin)),
                }
            }
        }
        if suivi(&bilan, lus) { Ok(()) } else { Err(Refus::Annule) }
    })?;
    // Les noms aussi doivent être sur le disque avant de dire que c'est fini.
    File::open(destination)
        .and_then(|d| rustix::fs::syncfs(&d).map_err(Into::into))
        .map_err(Refus::Ecriture)?;
    Ok(bilan)
}

/// Une reprise n'a besoin que de ce qui manque encore.
fn deja_presque_tout(source: &Path, destination: &Path, libre: u64) -> Result<bool, Refus> {
    let mut manque = 0_u64;
    parcourir(source, |t| {
        if let Trouve::Fichier(chemin, infos) = t {
            let ici = destination.join(chemin.strip_prefix(source).unwrap_or(&chemin));
            if symlink_metadata(ici).map_or(0, |m| m.len()) != infos.len() {
                manque = manque.saturating_add(infos.len());
            }
        }
        Ok(())
    })?;
    Ok(manque.saturating_add(manque / 20) <= libre)
}

enum Suite {
    Copie(PathBuf),
    Deja,
    Illisible,
}

fn lire_seulement(chemin: &Path) -> io::Result<File> {
    let sans_lien = i32::try_from(rustix::fs::OFlags::NOFOLLOW.bits()).unwrap_or(0);
    OpenOptions::new().read(true).custom_flags(sans_lien).open(chemin)
}

/// Compare deux fichiers. `Err` : la source ne se lit plus.
fn identiques(source: &Path, copie: &mut File) -> io::Result<bool> {
    let mut source = lire_seulement(source)?;
    let (mut a, mut b) = (vec![0; 1 << 20], vec![0; 1 << 20]);
    loop {
        let n = source.read(&mut a)?;
        if n == 0 {
            return Ok(copie.read(&mut b)? == 0);
        }
        let Some(autant) = b.get_mut(..n) else { return Ok(false) };
        if copie.read_exact(autant).is_err() || a.get(..n) != Some(&*autant) {
            return Ok(false);
        }
    }
}

fn copier(
    source: &Path,
    infos: &Metadata,
    arrivee: &Path,
    avance: &mut dyn FnMut(u64) -> bool,
) -> Result<Suite, Refus> {
    if symlink_metadata(arrivee).is_ok_and(|m| m.is_file() && m.len() == infos.len())
        && File::open(arrivee).and_then(|mut f| identiques(source, &mut f)).unwrap_or(false)
    {
        return if avance(infos.len()) { Ok(Suite::Deja) } else { Err(Refus::Annule) };
    }
    let (Some(dossier), Some(nom)) = (arrivee.parent(), arrivee.file_name()) else {
        return Ok(Suite::Illisible);
    };
    let nom = nom.to_string_lossy();
    // Un nom d'attente : un fichier à moitié copié ne porte jamais le vrai nom.
    let attente = dossier.join(".abib-import");
    let _ = std::fs::remove_file(&attente);
    let retirer = |refus| {
        let _ = std::fs::remove_file(&attente);
        Err(refus)
    };
    match transvaser(source, &attente, avance) {
        Ok(true) => {}
        Ok(false) => {
            let _ = std::fs::remove_file(&attente);
            return Ok(Suite::Illisible);
        }
        Err(refus) => return retirer(refus),
    }
    // Relire le disque, pas la mémoire : c'est ce qui restera demain.
    let relue = lire_seulement(&attente).and_then(|mut copie| {
        rustix::fs::fadvise(&copie, 0, None, Advice::DontNeed)?;
        identiques(source, &mut copie)
    });
    match relue {
        Ok(true) => {}
        Ok(false) => return retirer(Refus::CopieDifferente(arrivee.to_path_buf())),
        Err(e) => return retirer(Refus::Ecriture(e)),
    }
    // La date du document est un repère. Une date impossible ne vaut pas un échec.
    if let (Ok(date), Ok(copie)) = (infos.modified(), OpenOptions::new().write(true).open(&attente)) {
        let _ = copie.set_modified(date);
    }
    for numero in 1.. {
        let ici =
            if numero == 1 { arrivee.to_path_buf() } else { dossier.join(domaine::numeroter(&nom, numero)) };
        match rustix::fs::renameat_with(CWD, &attente, CWD, &ici, RenameFlags::NOREPLACE) {
            Ok(()) => return Ok(Suite::Copie(ici)),
            Err(rustix::io::Errno::EXIST) => {
                // Un import précédent l'avait déjà numéroté : pas de troisième exemplaire.
                let meme = File::open(&ici).and_then(|mut f| identiques(source, &mut f)).unwrap_or(false);
                if meme {
                    let _ = std::fs::remove_file(&attente);
                    return Ok(Suite::Deja);
                }
            }
            Err(e) => return retirer(Refus::Ecriture(e.into())),
        }
    }
    Ok(Suite::Illisible)
}

/// `Ok(false)` : la source ne se lit pas. Une écriture refusée, elle, arrête l'import.
fn transvaser(source: &Path, attente: &Path, avance: &mut dyn FnMut(u64) -> bool) -> Result<bool, Refus> {
    let Ok(mut lue) = lire_seulement(source) else { return Ok(false) };
    let neuf = OpenOptions::new().write(true).create_new(true).mode(0o600).open(attente);
    let mut ecrite = neuf.map_err(Refus::Ecriture)?;
    let mut morceau = vec![0; 1 << 20];
    loop {
        let Ok(n) = lue.read(&mut morceau) else { return Ok(false) };
        if n == 0 {
            break;
        }
        ecrite.write_all(morceau.get(..n).unwrap_or_default()).map_err(Refus::Ecriture)?;
        if !avance(u64::try_from(n).unwrap_or(0)) {
            return Err(Refus::Annule);
        }
    }
    ecrite.sync_all().map_err(Refus::Ecriture)?;
    Ok(true)
}

#[cfg(test)]
mod essais {
    use super::*;

    fn lieu(nom: &str) -> PathBuf {
        let lieu = std::env::temp_dir().join(format!("abib-migration-{nom}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&lieu);
        std::fs::create_dir_all(&lieu).unwrap();
        lieu
    }

    fn poser(chemin: &Path, texte: &str) {
        std::fs::create_dir_all(chemin.parent().unwrap()).unwrap();
        std::fs::write(chemin, texte).unwrap();
    }

    #[test]
    fn mig_002_une_source_ouverte_en_ecriture_est_refusee() {
        let l = lieu("ecriture");
        poser(&l.join("source/a.txt"), "a");
        let issue = importer(&l.join("source"), &l.join("ici"), |_, _| true);
        assert!(matches!(issue, Err(Refus::SourceOuverteEnEcriture)));
        assert!(!l.join("ici").exists());
        std::fs::remove_dir_all(l).unwrap();
    }

    #[test]
    fn un_disque_windows_se_reconnait() {
        let l = lieu("comptes");
        for c in [
            "Users/Awa/Documents/a",
            "Users/Awa/OneDrive - UCAD/Documents/b",
            "Users/Awa/Desktop/c",
            "Users/Public/Documents/d",
            "Users/Awa/AppData/e",
            "Windows/f",
        ] {
            poser(&l.join(c), "x");
        }
        let lus = comptes(&l);
        assert_eq!(lus.len(), 1);
        assert_eq!(lus[0].nom, "Awa");
        let genres: Vec<Genre> = lus[0].dossiers.iter().map(|d| d.0).collect();
        assert_eq!(genres, [Genre::Bureau, Genre::Documents, Genre::Documents]);
        std::fs::remove_dir_all(l).unwrap();
    }

    #[test]
    fn rien_n_est_ecrase_et_une_reprise_ne_double_rien() {
        let l = lieu("copie");
        let (source, arrivee) = (l.join("s.docx"), l.join("a/s.docx"));
        poser(&source, "ancien disque");
        poser(&arrivee, "travail d'ici");
        let infos = symlink_metadata(&source).unwrap();
        let mut avance = |_| true;
        let Suite::Copie(ici) = copier(&source, &infos, &arrivee, &mut avance).unwrap_or(Suite::Illisible)
        else {
            panic!("copie attendue");
        };
        assert_eq!(ici, l.join("a/s (2).docx"));
        assert_eq!(std::fs::read_to_string(&arrivee).unwrap(), "travail d'ici");
        assert_eq!(ici.metadata().unwrap().modified().unwrap(), infos.modified().unwrap());
        assert!(matches!(copier(&source, &infos, &arrivee, &mut avance), Ok(Suite::Deja)));
        assert!(matches!(copier(&source, &infos, &l.join("a/z"), &mut |_| false), Err(Refus::Annule)));
        assert_eq!(read_dir(l.join("a")).unwrap().count(), 2);
        std::fs::remove_dir_all(l).unwrap();
    }
}
