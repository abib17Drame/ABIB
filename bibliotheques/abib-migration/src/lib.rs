// SPDX-License-Identifier: MPL-2.0
//! Reprendre les documents d'un ancien système (ADR-027).
//!
//! La source n'est lue que si le noyau la tient en lecture seule. Chaque copie est relue depuis le disque et
//! comparée octet par octet avant de prendre son nom. Rien n'est écrasé, rien n'est déplacé.
#![cfg_attr(
    test,
    allow(clippy::let_underscore_must_use, reason = "un essai range ses restes sans s'y arrêter")
)]
mod disque;
mod domaine;
mod navigateurs;
mod pose;
pub mod surs;

use std::collections::HashMap;
use std::fs::{File, Metadata, OpenOptions, read_dir, symlink_metadata};
use std::io::{self, Read, Write};
use std::os::unix::fs::{MetadataExt, OpenOptionsExt};
use std::path::{Path, PathBuf};

pub use disque::{Disques, Volume};
pub use domaine::Genre;
pub use navigateurs::{Navigateur, navigateurs};
use rustix::fs::Advice;

use crate::pose::{Ancre, Partiel};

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
    /// L'ancien disque a disparu en route.
    SourcePartie,
}

impl std::fmt::Display for Refus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::SourceOuverteEnEcriture => f.write_str("la source n'est pas en lecture seule"),
            Self::Place(manque) => write!(f, "il manque {manque} octets"),
            Self::Annule => f.write_str("arrêté à la demande"),
            Self::CopieDifferente(chemin) => write!(f, "copie différente : {}", chemin.display()),
            Self::SourcePartie => f.write_str("la source n'est plus là"),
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

/// L'ancien disque tel qu'il était au début : le même point de montage, et un disque encore branché derrière.
struct Source<'a> {
    chemin: &'a Path,
    identite: (u64, u64),
    peripherique: Option<PathBuf>,
}

impl<'a> Source<'a> {
    fn nouvelle(chemin: &'a Path) -> Result<Self, Refus> {
        #[expect(clippy::map_err_ignore, reason = "absente ou illisible, la source est partie")]
        let infos = symlink_metadata(chemin).map_err(|_| Refus::SourcePartie)?;
        let montages = std::fs::read_to_string("/proc/self/mountinfo").unwrap_or_default();
        #[expect(clippy::map_err_ignore, reason = "absente ou illisible, la source est partie")]
        let reel = chemin.canonicalize().map_err(|_| Refus::SourcePartie)?;
        let peripherique = domaine::peripherique(&montages, &reel.to_string_lossy()).map(PathBuf::from);
        // Déjà absent d'ici : un conteneur, par exemple. Son absence ne dira rien.
        let peripherique = peripherique.filter(|p| p.exists());
        Ok(Self { chemin, identite: (infos.dev(), infos.ino()), peripherique })
    }

    /// Un disque chiffré ouvert garde son nom quand celui qu'il cache est débranché : on regarde aussi dessous.
    fn branchee(&self) -> bool {
        let Some(nom) = &self.peripherique else { return true };
        let reel = nom.canonicalize();
        let dessous = reel.iter().filter_map(|r| r.file_name()).flat_map(|n| {
            read_dir(Path::new("/sys/class/block").join(n).join("slaves")).into_iter().flatten().flatten()
        });
        reel.is_ok() && dessous.map(|e| e.path()).all(|e| e.exists())
    }

    fn verifier(&self) -> Result<(), Refus> {
        let ici = symlink_metadata(self.chemin).is_ok_and(|m| (m.dev(), m.ino()) == self.identite);
        if ici && read_dir(self.chemin).is_ok() && self.branchee() {
            Ok(())
        } else {
            Err(Refus::SourcePartie)
        }
    }
}

/// Le dossier d'arrivée d'un dossier. Un fichier d'ici peut porter son nom : le dossier prend un numéro.
fn accueillir(parent: &Path, nom: &str) -> Result<PathBuf, Refus> {
    for numero in 1.. {
        let ici = parent.join(domaine::nom_de_rang(nom, numero));
        match std::fs::create_dir(&ici) {
            Ok(()) => return Ok(ici),
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {
                // Un lien mènerait la copie ailleurs que là où la personne la voit.
                if pose::vrai_dossier(&ici) {
                    return Ok(ici);
                }
            }
            Err(e) => return Err(Refus::Ecriture(e)),
        }
    }
    Err(Refus::Ecriture(io::ErrorKind::AlreadyExists.into()))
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
    let garde = Source::nouvelle(source)?;
    let pesee = peser(source, |_| suivi(&Bilan::default(), 0))?;
    std::fs::create_dir_all(destination).map_err(Refus::Ecriture)?;
    pose::balayer(&[source.to_path_buf()], &destination.canonicalize().map_err(Refus::Ecriture)?);
    let place = rustix::fs::statvfs(destination).map_err(|e| Refus::Ecriture(e.into()))?;
    let libre = place.f_bavail.saturating_mul(place.f_frsize);
    // Un vingtième de marge : un disque plein ralentit tout et bloque les mises à jour.
    let voulu = pesee.octets.saturating_add(pesee.octets / 20);
    if libre < voulu && !deja_presque_tout(source, destination, libre)? {
        return Err(Refus::Place(voulu - libre));
    }
    let mut bilan = Bilan::default();
    let (mut lus, mut vus) = (0, 0_u64);
    // Où chaque dossier est arrivé : un dossier renommé emmène tout son contenu.
    let mut places = HashMap::from([(source.to_path_buf(), destination.to_path_buf())]);
    let chez = |places: &HashMap<PathBuf, PathBuf>, chemin: &Path| {
        let parent = chemin.parent().and_then(|p| places.get(p)).map_or(destination, PathBuf::as_path);
        (parent.to_path_buf(), chemin.file_name().unwrap_or_default().to_os_string())
    };
    parcourir(source, |t| {
        match t {
            Trouve::Dossier(d) if d == source => {}
            Trouve::Dossier(d) => {
                let (parent, nom) = chez(&places, &d);
                let ici = accueillir(&parent, &nom.to_string_lossy())?;
                if ici.file_name() != Some(&nom) {
                    bilan.renommes.push(ici.clone());
                }
                places.insert(d, ici);
            }
            Trouve::Laisse(raison, chemin) => {
                if raison == Raison::Illisible {
                    garde.verifier()?;
                }
                bilan.laisses.push((raison, chemin));
            }
            Trouve::Fichier(chemin, infos) => {
                vus += 1;
                let (parent, nom) = chez(&places, &chemin);
                // Le dossier reste tenu ouvert : un lien posé à sa place ne détourne rien.
                let relatif = parent.strip_prefix(destination).unwrap_or(&parent);
                let ancre = Ancre::ouvrir(destination, relatif, false).map_err(Refus::Ecriture)?;
                let arrivee = ancre.chemin().join(nom);
                let suite = copier(&chemin, &infos, &arrivee, &mut |n| {
                    lus += n;
                    suivi(&bilan, lus)
                })?;
                match suite {
                    Suite::Copie(ici) => {
                        bilan.copies += 1;
                        bilan.octets += infos.len();
                        if ici != arrivee {
                            bilan.renommes.push(parent.join(ici.file_name().unwrap_or_default()));
                        }
                    }
                    Suite::Deja => bilan.deja += 1,
                    Suite::Illisible => {
                        garde.verifier()?;
                        bilan.laisses.push((Raison::Illisible, chemin));
                    }
                }
            }
        }
        if suivi(&bilan, lus) { Ok(()) } else { Err(Refus::Annule) }
    })?;
    // Moins de fichiers qu'à la pesée : la source s'est dérobée, même si aucune lecture ne l'a dit.
    garde.verifier()?;
    if vus < pesee.fichiers {
        return Err(Refus::SourcePartie);
    }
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
    let mut partiel = Partiel::neuf(dossier, source).map_err(Refus::Ecriture)?;
    let retirer = |partiel: &Partiel, refus| {
        partiel.retirer();
        Err(refus)
    };
    match transvaser(source, &mut partiel.fichier, avance) {
        Ok(true) => {}
        Ok(false) => {
            partiel.retirer();
            return Ok(Suite::Illisible);
        }
        Err(refus) => return retirer(&partiel, refus),
    }
    // Relire le disque, pas la mémoire : c'est ce qui restera demain.
    let ouverte = lire_seulement(&partiel.chemin).and_then(|copie| {
        rustix::fs::fadvise(&copie, 0, None, Advice::DontNeed)?;
        Ok(copie)
    });
    let mut copie = match ouverte {
        Ok(copie) => copie,
        Err(e) => return retirer(&partiel, Refus::Ecriture(e)),
    };
    match identiques(source, &mut copie) {
        Ok(true) => {}
        Ok(false) => return retirer(&partiel, Refus::CopieDifferente(arrivee.to_path_buf())),
        // La source se lisait, puis plus : la copie ne se prouve pas, elle ne reste pas.
        Err(_) => {
            partiel.retirer();
            return Ok(Suite::Illisible);
        }
    }
    // La date du document est un repère. Une date impossible ne vaut pas un échec.
    if let Ok(date) = infos.modified() {
        #[expect(clippy::let_underscore_must_use, reason = "une date impossible ne vaut pas un échec")]
        let _ = partiel.fichier.set_modified(date);
    }
    for numero in 1.. {
        // Un nom d'un autre alphabet que le nôtre garde ses octets : seul un nom trop long change dès le premier essai.
        let ici = if numero == 1 && nom.len() <= 255 {
            arrivee.to_path_buf()
        } else {
            dossier.join(domaine::nom_de_rang(&nom, numero))
        };
        match partiel.nommer(&ici) {
            Ok(()) => return Ok(Suite::Copie(ici)),
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {
                // Un import précédent l'avait déjà numéroté : pas de troisième exemplaire.
                let meme = File::open(&ici).and_then(|mut f| identiques(source, &mut f)).unwrap_or(false);
                if meme {
                    partiel.retirer();
                    return Ok(Suite::Deja);
                }
            }
            Err(e) => return retirer(&partiel, Refus::Ecriture(e)),
        }
    }
    Ok(Suite::Illisible)
}

/// `Ok(false)` : la source ne se lit pas. Une écriture refusée, elle, arrête l'import.
fn transvaser(source: &Path, ecrite: &mut File, avance: &mut dyn FnMut(u64) -> bool) -> Result<bool, Refus> {
    let Ok(mut lue) = lire_seulement(source) else { return Ok(false) };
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

    #[test]
    fn mig_002_un_fichier_qui_porte_le_nom_d_un_dossier_n_arrete_rien() {
        let l = lieu("dossier");
        poser(&l.join("Projets"), "un fichier d'ici");
        let ici = accueillir(&l, "Projets").unwrap();
        assert_eq!(ici, l.join("Projets (2)"));
        assert_eq!(accueillir(&l, "Projets").unwrap(), ici, "une reprise retrouve le même dossier");
        std::fs::remove_dir_all(l).unwrap();
    }

    #[test]
    fn un_nom_trop_long_et_deja_pris_arrive_quand_meme() {
        let l = lieu("long");
        let nom = format!("{}.txt", "n".repeat(248));
        let (source, arrivee) = (l.join("s"), l.join("a").join(nom));
        poser(&source, "ancien");
        poser(&arrivee, "d'ici");
        let infos = symlink_metadata(&source).unwrap();
        for _ in 0..2 {
            assert!(!matches!(
                copier(&source, &infos, &arrivee, &mut |_| true),
                Ok(Suite::Illisible) | Err(_)
            ));
        }
        assert_eq!(read_dir(l.join("a")).unwrap().count(), 2);
        std::fs::remove_dir_all(l).unwrap();
    }

    #[test]
    fn mig_s1_une_source_disparue_se_voit() {
        let l = lieu("partie");
        std::fs::create_dir_all(l.join("source")).unwrap();
        let source = l.join("source");
        let garde = Source::nouvelle(&source).unwrap();
        assert!(garde.verifier().is_ok());
        // Un autre dossier au même endroit : ce qui reste quand un disque se démonte.
        std::fs::rename(&source, l.join("ailleurs")).unwrap();
        assert!(matches!(garde.verifier(), Err(Refus::SourcePartie)));
        std::fs::create_dir(&source).unwrap();
        assert!(matches!(garde.verifier(), Err(Refus::SourcePartie)));
        std::fs::remove_dir_all(l).unwrap();
    }

    #[test]
    fn mig_002_un_document_nomme_comme_notre_attente_reste_la() {
        let l = lieu("attente");
        poser(&l.join("photo.jpg"), "photo");
        poser(&l.join("a/.abib-import"), "des données");
        poser(&l.join("ailleurs/temoin"), "x");
        let source = l.join("photo.jpg");
        let infos = symlink_metadata(&source).unwrap();
        copier(&source, &infos, &l.join("a/photo.jpg"), &mut |_| true).unwrap();
        assert_eq!(std::fs::read_to_string(l.join("a/.abib-import")).unwrap(), "des données");
        assert_eq!(std::fs::read_to_string(l.join("a/photo.jpg")).unwrap(), "photo");
        assert_eq!(read_dir(l.join("a")).unwrap().count(), 2);
        // Un lien vers un autre dossier n'est pas le dossier d'arrivée.
        std::os::unix::fs::symlink(l.join("ailleurs"), l.join("a/Cours")).unwrap();
        assert_eq!(accueillir(&l.join("a"), "Cours").unwrap(), l.join("a/Cours (2)"));
        std::fs::remove_dir_all(l).unwrap();
    }
}
