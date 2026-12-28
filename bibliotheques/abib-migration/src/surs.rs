// SPDX-License-Identifier: MPL-2.0
//! Copier des fichiers choisis vers une clé ou un dossier (FIC-001, FIC-002, FIC-010).
//!
//! Tout se regarde avant la première écriture : la place, les noms refusés, les conflits. Un fichier en cours porte un
//! nom d'attente. Il y reste si la clé est retirée, et la reprise repart de ce qui s'y relit identique.
use std::collections::{BTreeMap, BTreeSet};
use std::fs::{File, Permissions, symlink_metadata};
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use rustix::fs::Advice;

use crate::pose::{self, Ancre, Partiel, vrai_dossier};
use crate::{Raison, Refus, Source, Trouve, domaine, identiques, lire_seulement, parcourir};

/// Quand un autre fichier porte déjà le nom.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Choix {
    #[default]
    LesDeux,
    /// L'ancien est mis de côté par l'appelant, jamais effacé ici.
    Remplacer,
    Passer,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fiche {
    pub source: PathBuf,
    /// Depuis la destination, avec un nom que son format accepte.
    pub relatif: PathBuf,
    pub taille: u64,
    /// Le nom a dû changer.
    pub corrige: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Examen {
    pub dossiers: Vec<PathBuf>,
    pub fichiers: Vec<Fiche>,
    /// Rangs des fichiers dont le nom est pris par un autre contenu.
    pub conflits: Vec<usize>,
    /// Chaque nom refusé, et celui qu'il prendrait.
    pub noms: Vec<(String, String)>,
    /// Des dossiers dont le nom est pris là-bas par un fichier : le nom qu'ils prennent.
    pub dossiers_renommes: Vec<String>,
    /// Plus de 4 Go, sur une clé qui n'en veut pas.
    pub trop_gros: Vec<PathBuf>,
    pub laisses: Vec<(Raison, PathBuf)>,
    /// Déjà là et identiques.
    pub deja: u64,
    pub octets: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Arrivee {
    Copie(PathBuf),
    Deja,
    Passe,
    /// La source ne se lit pas.
    Illisible,
}

/// Le format du volume qui porte un chemin : `exfat`, `vfat`, `btrfs`.
pub fn format(chemin: &Path) -> String {
    let montages = std::fs::read_to_string("/proc/self/mountinfo").unwrap_or_default();
    let reel = chemin.canonicalize().unwrap_or_else(|_| chemin.to_path_buf());
    domaine::format_de(&montages, &reel.to_string_lossy()).unwrap_or_default()
}

/// La place libre pour cette personne.
pub fn libre(dossier: &Path) -> Option<u64> {
    let place = rustix::fs::statvfs(dossier).ok()?;
    Some(place.f_bavail.saturating_mul(place.f_frsize))
}

/// Le nom que prend un dossier dont un fichier porte déjà le nom à l'arrivée. Rien si la place est libre ou un dossier.
fn autre_nom(parent: &Path, nom: &str) -> Option<String> {
    let pris = |n: &str| symlink_metadata(parent.join(n)).is_ok() && !vrai_dossier(&parent.join(n));
    if !pris(nom) {
        return None;
    }
    (2..).map(|n| domaine::nom_de_rang(nom, n)).find(|n| !pris(n))
}

/// Une clé retirée n'est pas un fichier illisible : la copie s'arrête, et se reprend.
fn garder(source: &Path) -> Result<Source<'_>, Refus> {
    let garde = Source::nouvelle(source.parent().unwrap_or(source))?;
    symlink_metadata(source).map_or_else(
        |e| if e.kind() == io::ErrorKind::PermissionDenied { Ok(()) } else { Err(Refus::SourcePartie) },
        |_| Ok(()),
    )?;
    Ok(garde)
}

/// Regarde tout, n'écrit rien. `suivi` reçoit le nombre de fichiers vus et rend faux pour arrêter.
pub fn examiner(
    sources: &[PathBuf],
    destination: &Path,
    suivi: &mut dyn FnMut(usize) -> bool,
) -> Result<Examen, Refus> {
    let format = format(destination);
    let mut e = Examen::default();
    let mut noms = BTreeSet::new();
    let mut pris = BTreeSet::new();
    let mut deplaces: BTreeMap<PathBuf, Option<String>> = BTreeMap::new();
    for source in sources {
        let garde = garder(source)?;
        let racine = source.parent().unwrap_or(source);
        let mut voir = |t: Trouve| {
            let mut arriver = |chemin: &Path, dossier: bool| {
                let relatif = chemin.strip_prefix(racine).unwrap_or(chemin);
                let mut bon = PathBuf::new();
                let mut change = Vec::new();
                let profondeur = relatif.iter().count();
                for (i, nom) in relatif.iter().map(|n| n.to_string_lossy().into_owned()).enumerate() {
                    let corrige = domaine::nom_accepte(&format, &nom);
                    let parent = destination.join(&bon);
                    bon.push(&corrige);
                    if dossier || i + 1 < profondeur {
                        let autre =
                            deplaces.entry(bon.clone()).or_insert_with(|| autre_nom(&parent, &corrige));
                        if let Some(autre) = autre {
                            bon.set_file_name(autre);
                        }
                    }
                    if corrige != nom {
                        change.push((nom, corrige));
                    }
                }
                (bon, change)
            };
            match t {
                Trouve::Dossier(d) => {
                    let (relatif, change) = arriver(&d, true);
                    noms.extend(change);
                    e.dossiers.push(relatif);
                }
                Trouve::Laisse(raison, chemin) => e.laisses.push((raison, chemin)),
                Trouve::Fichier(chemin, infos) => {
                    let (relatif, change) = arriver(&chemin, false);
                    if domaine::trop_gros(&format, infos.len()) {
                        e.trop_gros.push(chemin);
                        return Ok(());
                    }
                    let arrivee = destination.join(&relatif);
                    let la = symlink_metadata(&arrivee);
                    if la.as_ref().is_ok_and(|m| m.is_file() && m.len() == infos.len())
                        && File::open(&arrivee).and_then(|mut f| identiques(&chemin, &mut f)).unwrap_or(false)
                    {
                        e.deja += 1;
                    } else {
                        if la.is_ok() || !pris.insert(relatif.clone()) {
                            e.conflits.push(e.fichiers.len());
                        }
                        e.octets = e.octets.saturating_add(infos.len());
                        let corrige = !change.is_empty();
                        e.fichiers.push(Fiche { source: chemin, relatif, taille: infos.len(), corrige });
                    }
                    noms.extend(change);
                }
            }
            if suivi(e.fichiers.len()) { Ok(()) } else { Err(Refus::Annule) }
        };
        match symlink_metadata(source) {
            Ok(infos) if infos.is_dir() => {
                // Copier un dossier dans lui-même ne finit jamais.
                let (dedans, lui) = (destination.canonicalize(), source.canonicalize());
                if let (Ok(dedans), Ok(lui)) = (dedans, lui)
                    && dedans.starts_with(&lui)
                {
                    return Err(Refus::DansLuiMeme);
                }
                parcourir(source, voir)?;
            }
            Ok(infos) if infos.is_file() => voir(Trouve::Fichier(source.clone(), infos))?,
            Ok(_) => voir(Trouve::Laisse(Raison::Lien, source.clone()))?,
            Err(_) => voir(Trouve::Laisse(Raison::Illisible, source.clone()))?,
        }
        garde.verifier()?;
    }
    e.dossiers_renommes = deplaces.into_values().flatten().collect();
    e.noms = noms.into_iter().collect();
    // Un vingtième de marge, comme pour une reprise d'ancien disque.
    let voulu = e.octets.saturating_add(e.octets / 20);
    match libre(destination) {
        Some(libre) if libre < voulu.saturating_sub(en_attente(sources, destination)) => {
            Err(Refus::Place(voulu - libre))
        }
        Some(_) => Ok(e),
        None => Err(Refus::Ecriture(io::ErrorKind::NotFound.into())),
    }
}

/// Ce qu'une copie interrompue a déjà posé là.
fn en_attente(sources: &[PathBuf], destination: &Path) -> u64 {
    let tailles = pose::restes(sources, destination).into_iter().filter_map(|c| symlink_metadata(c).ok());
    tailles.fold(0, |n, m| n.saturating_add(m.len()))
}

/// Ôte ce qu'une copie abandonnée a laissé en attente, là où elle écrivait, même si sa source n'est plus là.
pub fn balayer(sources: &[PathBuf], destination: &Path) {
    pose::balayer(sources, destination);
}

/// Crée un dossier d'arrivée, sans suivre de lien sous la destination.
pub fn creer(destination: &Path, relatif: &Path) -> Result<(), Refus> {
    Ancre::ouvrir(destination, relatif, true).map(drop).map_err(Refus::Ecriture)
}

/// Copie un fichier, le relit, puis lui donne son nom. `avance` reçoit les octets faits et rend faux pour arrêter.
/// `ranger` met de côté l'ancien fichier d'un remplacement, une fois la copie prouvée.
pub fn transporter(
    fiche: &Fiche,
    destination: &Path,
    choix: Choix,
    ranger: &dyn Fn(&Path) -> io::Result<()>,
    avance: &mut dyn FnMut(u64) -> bool,
) -> Result<Arrivee, Refus> {
    let arrivee = destination.join(&fiche.relatif);
    let (Some(dossier), Some(nom)) = (arrivee.parent(), arrivee.file_name()) else {
        return Ok(Arrivee::Illisible);
    };
    let garde = garder(&fiche.source)?;
    let nom = nom.to_string_lossy();
    let numerotee = |n: u32| {
        if n == 1 { arrivee.clone() } else { arrivee.with_file_name(domaine::nom_de_rang(&nom, n)) }
    };
    // Une reprise : cette copie a pu finir juste avant l'arrêt, sous son nom ou numérotée.
    let ici = (1..).map(numerotee).take_while(|c| symlink_metadata(c).is_ok());
    for chemin in ici {
        let meme = chemin.metadata().is_ok_and(|m| m.is_file() && m.len() == fiche.taille)
            && File::open(&chemin).and_then(|mut f| identiques(&fiche.source, &mut f)).unwrap_or(false);
        if meme {
            return if avance(fiche.taille) { Ok(Arrivee::Deja) } else { Err(Refus::Annule) };
        }
        if choix == Choix::Passer {
            return if avance(fiche.taille) { Ok(Arrivee::Passe) } else { Err(Refus::Annule) };
        }
    }
    // Le dossier reste tenu ouvert : un lien posé à sa place ne détourne rien.
    let relatif = fiche.relatif.parent().unwrap_or(Path::new(""));
    let ancre = Ancre::ouvrir(destination, relatif, true).map_err(Refus::Ecriture)?;
    let mut partiel = Partiel::reprendre(&ancre, dossier, &nom, &fiche.source).map_err(Refus::Ecriture)?;
    if !transvaser(&fiche.source, &mut partiel.fichier, avance)? {
        // Clé retirée : ce qui est déjà copié attend la reprise.
        garde.verifier()?;
        #[expect(clippy::map_err_ignore, reason = "absente ou illisible, la source est partie")]
        symlink_metadata(&fiche.source).map_err(|_| Refus::SourcePartie)?;
        partiel.retirer();
        return Ok(Arrivee::Illisible);
    }
    // Relire le disque, pas la mémoire : c'est ce qui restera demain.
    let relue = lire_seulement(&partiel.chemin).and_then(|mut copie| {
        rustix::fs::fadvise(&copie, 0, None, Advice::DontNeed)?;
        identiques(&fiche.source, &mut copie)
    });
    match relue {
        Ok(true) => {}
        Ok(false) => {
            partiel.retirer();
            return Err(Refus::CopieDifferente(arrivee));
        }
        Err(e) => {
            garde.verifier()?;
            return Err(Refus::Ecriture(e));
        }
    }
    // Date et droits sont des repères : une clé en FAT n'en garde pas tout, et ce n'est pas un échec.
    if let Ok(infos) = fiche.source.metadata() {
        #[expect(clippy::let_underscore_must_use, reason = "un repère : une clé en FAT ne le garde pas")]
        let _ = partiel.fichier.set_permissions(Permissions::from_mode(infos.permissions().mode() & 0o777));
        if let Ok(date) = infos.modified() {
            #[expect(clippy::let_underscore_must_use, reason = "un repère : une clé en FAT ne le garde pas")]
            let _ = partiel.fichier.set_modified(date);
        }
    }
    if choix == Choix::Remplacer && symlink_metadata(&arrivee).is_ok_and(|m| m.is_file()) {
        #[expect(
            clippy::let_underscore_must_use,
            reason = "sans corbeille sur cette clé, les deux fichiers restent"
        )]
        let _ = ranger(&arrivee);
    }
    for chemin in (1..).map(numerotee) {
        match partiel.nommer(&ancre.chemin().join(chemin.file_name().unwrap_or_default())) {
            Ok(()) => return Ok(Arrivee::Copie(chemin)),
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {}
            Err(e) => return Err(Refus::Ecriture(e)),
        }
    }
    Ok(Arrivee::Illisible)
}

/// `Ok(false)` : la source ne se lit pas. Un arrêt ou une clé retirée laisse le fichier d'attente pour la reprise.
fn transvaser(source: &Path, ecrite: &mut File, avance: &mut dyn FnMut(u64) -> bool) -> Result<bool, Refus> {
    let Ok(mut lue) = lire_seulement(source) else { return Ok(false) };
    let (mut a, mut b) = (vec![0; 1 << 20], vec![0; 1 << 20]);
    let (mut place, mut reprise) = (0_u64, true);
    loop {
        let Ok(n) = remplir(&mut lue, &mut a) else { return Ok(false) };
        let morceau = a.get(..n).unwrap_or_default();
        // Ce qui est déjà là ne compte que s'il se relit identique, morceau par morceau.
        if reprise {
            let la = remplir(ecrite, &mut b).map_err(Refus::Ecriture)?;
            reprise = n > 0 && la == n && b.get(..la) == Some(morceau);
            if !reprise {
                ecrite.set_len(place).map_err(Refus::Ecriture)?;
                ecrite.seek(SeekFrom::Start(place)).map_err(Refus::Ecriture)?;
            }
        }
        if n == 0 {
            break;
        }
        if !reprise {
            ecrite.write_all(morceau).map_err(Refus::Ecriture)?;
        }
        let n = u64::try_from(n).unwrap_or(0);
        place = place.saturating_add(n);
        if !avance(n) {
            return Err(Refus::Annule);
        }
    }
    ecrite.sync_all().map_err(Refus::Ecriture)?;
    Ok(true)
}

/// Un morceau entier, ou la fin du fichier.
fn remplir(fichier: &mut File, morceau: &mut [u8]) -> io::Result<usize> {
    let mut plein = 0;
    while let Some(reste) = morceau.get_mut(plein..).filter(|r| !r.is_empty()) {
        match fichier.read(reste) {
            Ok(0) => break,
            Ok(n) => plein += n,
            Err(e) if e.kind() == io::ErrorKind::Interrupted => {}
            Err(e) => return Err(e),
        }
    }
    Ok(plein)
}

/// Les noms aussi doivent être sur le disque avant de dire que c'est fini.
pub fn finir(destination: &Path) -> Result<(), Refus> {
    let ecrire = |d: File| rustix::fs::syncfs(&d).map_err(Into::into);
    File::open(destination).and_then(ecrire).map_err(Refus::Ecriture)
}

#[cfg(test)]
mod essais {
    use std::fs::OpenOptions;

    use super::*;

    fn lieu(nom: &str) -> PathBuf {
        let lieu = std::env::temp_dir().join(format!("abib-surs-{nom}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&lieu);
        std::fs::create_dir_all(lieu.join("cle")).unwrap();
        lieu
    }

    fn rien(_: &Path) -> io::Result<()> {
        panic!("rien à ranger")
    }

    fn fiche(source: PathBuf) -> Fiche {
        let relatif = PathBuf::from(source.file_name().unwrap());
        Fiche { taille: source.metadata().unwrap().len(), source, relatif, corrige: false }
    }

    #[test]
    fn fic_s1_une_cle_retiree_garde_l_original_et_reprend_ou_elle_en_etait() {
        let l = lieu("s1");
        let (source, cle) = (l.join("film.mp4"), l.join("cle"));
        let octets: Vec<u8> = (0..5 << 20).map(|i: u32| i.to_le_bytes()[1] ^ i.to_le_bytes()[2]).collect();
        std::fs::write(&source, &octets).unwrap();
        let f = fiche(source.clone());
        let mut faits = 0;
        let arret = transporter(&f, &cle, Choix::LesDeux, &rien, &mut |n| {
            faits += n;
            faits < 3 << 20
        });
        assert!(matches!(arret, Err(Refus::Annule)));
        assert_eq!(std::fs::read(&source).unwrap(), octets, "l'original est intact");
        assert!(!cle.join("film.mp4").exists(), "rien sous le nom final");
        let partiel = cle.join(".film.mp4.abib-partiel");
        assert_eq!(partiel.metadata().unwrap().len(), 3 << 20);
        // Les derniers octets n'ont pas atteint la clé : la reprise le voit.
        let abime = OpenOptions::new().write(true).open(&partiel).unwrap();
        abime.set_len((2 << 20) + 7).unwrap();
        let bien = transporter(&f, &cle, Choix::LesDeux, &rien, &mut |_| true).unwrap();
        assert_eq!(bien, Arrivee::Copie(cle.join("film.mp4")));
        assert_eq!(std::fs::read(cle.join("film.mp4")).unwrap(), octets);
        assert!(!partiel.exists());
        assert_eq!(transporter(&f, &cle, Choix::LesDeux, &rien, &mut |_| true).unwrap(), Arrivee::Deja);
        std::fs::remove_dir_all(l).unwrap();
    }

    #[test]
    fn fic_s2_deux_factures_restent_deux_factures() {
        let l = lieu("s2");
        let (source, cle) = (l.join("Facture.pdf"), l.join("cle"));
        std::fs::write(&source, "décembre").unwrap();
        std::fs::write(cle.join("Facture.pdf"), "novembre").unwrap();
        let e = examiner(std::slice::from_ref(&source), &cle, &mut |_| true).unwrap();
        assert_eq!((e.conflits.as_slice(), e.deja), ([0].as_slice(), 0));
        let f = &e.fichiers[0];
        assert_eq!(transporter(f, &cle, Choix::Passer, &rien, &mut |_| true).unwrap(), Arrivee::Passe);
        let deux = transporter(f, &cle, Choix::LesDeux, &rien, &mut |_| true).unwrap();
        assert_eq!(deux, Arrivee::Copie(cle.join("Facture (2).pdf")));
        assert_eq!(std::fs::read_to_string(cle.join("Facture.pdf")).unwrap(), "novembre");
        // Remplacer ne vaut que si l'ancien est à l'abri.
        std::fs::remove_file(cle.join("Facture (2).pdf")).unwrap();
        let refuse = |_: &Path| Err(io::ErrorKind::Unsupported.into());
        let garde = transporter(f, &cle, Choix::Remplacer, &refuse, &mut |_| true).unwrap();
        assert_eq!(garde, Arrivee::Copie(cle.join("Facture (2).pdf")));
        std::fs::remove_file(cle.join("Facture (2).pdf")).unwrap();
        let a_cote = |ancien: &Path| std::fs::rename(ancien, l.join("corbeille"));
        let remplace = transporter(f, &cle, Choix::Remplacer, &a_cote, &mut |_| true).unwrap();
        assert_eq!(remplace, Arrivee::Copie(cle.join("Facture.pdf")));
        assert_eq!(std::fs::read_to_string(l.join("corbeille")).unwrap(), "novembre");
        std::fs::remove_dir_all(l).unwrap();
    }

    #[test]
    fn fic_s1_la_source_retiree_arrete_sans_rien_perdre() {
        let l = lieu("retiree");
        let (source, cle) = (l.join("depuis/film.mp4"), l.join("cle"));
        std::fs::create_dir_all(l.join("depuis")).unwrap();
        std::fs::write(&source, vec![7; 3 << 20]).unwrap();
        let f = fiche(source.clone());
        assert!(matches!(transporter(&f, &cle, Choix::LesDeux, &rien, &mut |_| false), Err(Refus::Annule)));
        std::fs::rename(l.join("depuis"), l.join("ailleurs")).unwrap();
        let parti = transporter(&f, &cle, Choix::LesDeux, &rien, &mut |_| true);
        assert!(matches!(parti, Err(Refus::SourcePartie)), "{parti:?}");
        assert!(cle.join(".film.mp4.abib-partiel").exists(), "la reprise garde ce qui est fait");
        let revu = examiner(std::slice::from_ref(&source), &cle, &mut |_| true);
        assert!(matches!(revu, Err(Refus::SourcePartie)), "{revu:?}");
        balayer(&[source], &cle);
        assert_eq!(std::fs::read_dir(&cle).unwrap().count(), 0);
        std::fs::remove_dir_all(l).unwrap();
    }

    #[test]
    fn fic_s2_un_nom_tres_long_se_numerote_aussi() {
        let l = lieu("long");
        let nom = format!("{}.pdf", "a".repeat(248));
        let (source, cle) = (l.join(&nom), l.join("cle"));
        std::fs::write(&source, "décembre").unwrap();
        std::fs::write(cle.join(&nom), "novembre").unwrap();
        let Arrivee::Copie(ou) =
            transporter(&fiche(source), &cle, Choix::LesDeux, &rien, &mut |_| true).unwrap()
        else {
            panic!("copié sous un autre nom")
        };
        assert!(ou.to_string_lossy().ends_with(" (2).pdf"), "{}", ou.display());
        assert_eq!(std::fs::read_to_string(cle.join(&nom)).unwrap(), "novembre");
        std::fs::remove_dir_all(l).unwrap();
    }

    #[test]
    fn fic_s2_un_dossier_laisse_sa_place_au_fichier_qui_porte_son_nom() {
        let l = lieu("nom-pris");
        std::fs::create_dir_all(l.join("Cours/td")).unwrap();
        std::fs::write(l.join("Cours/td/a.txt"), "a").unwrap();
        std::fs::write(l.join("cle/Cours"), "mes notes").unwrap();
        let e = examiner(&[l.join("Cours")], &l.join("cle"), &mut |_| true).unwrap();
        assert_eq!(e.dossiers, [Path::new("Cours (2)"), Path::new("Cours (2)/td")]);
        assert_eq!(e.fichiers[0].relatif, Path::new("Cours (2)/td/a.txt"));
        assert_eq!(e.dossiers_renommes, ["Cours (2)"]);
        std::fs::remove_dir_all(l).unwrap();
    }

    #[test]
    fn un_dossier_se_copie_entier_et_jamais_dans_lui_meme() {
        let l = lieu("dossier");
        std::fs::create_dir_all(l.join("Cours/vide")).unwrap();
        std::fs::write(l.join("Cours/a.txt"), "a").unwrap();
        std::os::unix::fs::symlink("/etc/passwd", l.join("Cours/lien")).unwrap();
        let e = examiner(&[l.join("Cours")], &l.join("cle"), &mut |_| true).unwrap();
        assert_eq!(e.dossiers.len(), 2);
        assert_eq!(e.fichiers[0].relatif, Path::new("Cours/a.txt"));
        assert_eq!(e.laisses[0].0, Raison::Lien);
        let dedans = examiner(&[l.join("Cours")], &l.join("Cours/vide"), &mut |_| true);
        assert!(matches!(dedans, Err(Refus::DansLuiMeme)));
        std::fs::remove_dir_all(l).unwrap();
    }

    #[test]
    fn fic_001_une_copie_ne_touche_que_ses_propres_fichiers_d_attente() {
        let l = lieu("autrui");
        let (source, cle) = (l.join("rapport.pdf"), l.join("cle"));
        std::fs::write(&source, "ma copie").unwrap();
        std::fs::write(l.join("temoin"), "un document").unwrap();
        // Le nom d'attente est déjà pris : un deuxième nom du témoin, puis un fichier ordinaire.
        std::fs::hard_link(l.join("temoin"), cle.join(".rapport.pdf.abib-partiel")).unwrap();
        std::fs::create_dir(cle.join("Cours")).unwrap();
        std::fs::write(cle.join("Cours/.archives.abib-partiel"), "à garder").unwrap();
        let f = fiche(source.clone());
        assert!(matches!(transporter(&f, &cle, Choix::LesDeux, &rien, &mut |_| false), Err(Refus::Annule)));
        assert_eq!(std::fs::read_dir(&cle).unwrap().count(), 3, "le nôtre a pris un autre nom");
        balayer(&[source], &cle);
        assert_eq!(std::fs::read_dir(&cle).unwrap().count(), 2);
        transporter(&f, &cle, Choix::LesDeux, &rien, &mut |_| true).unwrap();
        balayer(std::slice::from_ref(&l), &cle);
        assert_eq!(std::fs::read_to_string(l.join("temoin")).unwrap(), "un document");
        assert_eq!(std::fs::read_to_string(cle.join("Cours/.archives.abib-partiel")).unwrap(), "à garder");
        assert_eq!(std::fs::read_to_string(cle.join("rapport.pdf")).unwrap(), "ma copie");
        std::fs::remove_dir_all(l).unwrap();
    }

    #[test]
    fn fic_001_l_abandon_d_une_copie_laisse_l_autre_finir() {
        let l = lieu("deux-copies");
        let (source, cle) = (l.join("film.mp4"), l.join("cle"));
        std::fs::write(&source, vec![7; 3 << 20]).unwrap();
        let f = fiche(source.clone());
        let (sources, mut passe) = ([source], false);
        let issue = transporter(&f, &cle, Choix::LesDeux, &rien, &mut |_| {
            if !std::mem::replace(&mut passe, true) {
                balayer(&sources, &cle);
            }
            true
        });
        assert_eq!(issue.unwrap(), Arrivee::Copie(cle.join("film.mp4")));
        std::fs::remove_dir_all(l).unwrap();
    }

    #[test]
    fn fic_001_un_lien_a_l_arrivee_ne_detourne_rien() {
        let l = lieu("detour");
        std::fs::create_dir_all(l.join("Cours")).unwrap();
        std::fs::create_dir_all(l.join("ailleurs")).unwrap();
        std::fs::write(l.join("Cours/a.txt"), "a").unwrap();
        std::os::unix::fs::symlink(l.join("ailleurs"), l.join("cle/Cours")).unwrap();
        let e = examiner(&[l.join("Cours")], &l.join("cle"), &mut |_| true).unwrap();
        assert_eq!(e.fichiers[0].relatif, Path::new("Cours (2)/a.txt"));
        // Même posé après l'examen.
        let f = Fiche { relatif: "Cours/a.txt".into(), ..e.fichiers[0].clone() };
        let issue = transporter(&f, &l.join("cle"), Choix::LesDeux, &rien, &mut |_| true);
        assert!(matches!(issue, Err(Refus::Ecriture(_))), "{issue:?}");
        assert!(creer(&l.join("cle"), Path::new("Cours/vide")).is_err());
        assert_eq!(std::fs::read_dir(l.join("ailleurs")).unwrap().count(), 0);
        std::fs::remove_dir_all(l).unwrap();
    }
}
