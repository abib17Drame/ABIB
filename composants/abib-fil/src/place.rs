// SPDX-License-Identifier: GPL-3.0-or-later
//! La place vraiment prise par les points. Deux états d'un même fichier partagent leurs blocs : un bloc partagé ne
//! compte qu'une fois, et un bloc encore dans le document ne coûte rien (FIL-009).
use std::collections::{BTreeMap, HashMap, HashSet};
use std::io;
use std::ops::Bound;
use std::path::{Path, PathBuf};

const BLOC: u64 = 4096;

/// Où le contenu d'un point se trouve sur le disque.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Etendue {
    /// Début et fin, en blocs.
    bandes: Vec<(u64, u64)>,
    /// Rangé dans l'index du disque, sans bloc à lui : Btrfs le fait pour un tout petit fichier.
    a_part: u64,
}

/// La réunion de plusieurs étendues.
#[derive(Default)]
pub(crate) struct Occupe {
    bandes: BTreeMap<u64, u64>,
    pub(crate) octets: u64,
}

impl Occupe {
    /// Part de ce que les documents occupent déjà : l'oublier effacerait l'histoire pour des blocs qui ne partiraient
    /// pas.
    fn autour(vivants: &[Etendue]) -> Self {
        let mut occupe = Self::default();
        vivants.iter().for_each(|e| occupe.ajouter(&Etendue { a_part: 0, ..e.clone() }));
        occupe.octets = 0;
        occupe
    }

    /// Ce que cette étendue ajouterait.
    fn cout(&self, etendue: &Etendue) -> u64 {
        let mut blocs = 0;
        for &(debut, fin) in &etendue.bandes {
            let avant = self.bandes.range(..=debut).next_back();
            let suite = self.bandes.range((Bound::Excluded(debut), Bound::Excluded(fin)));
            let deja: u64 =
                avant.into_iter().chain(suite).map(|(d, f)| fin.min(*f).saturating_sub(debut.max(*d))).sum();
            blocs += (fin - debut) - deja;
        }
        blocs * BLOC + etendue.a_part
    }

    pub(crate) fn ajouter(&mut self, etendue: &Etendue) {
        self.octets += etendue.a_part;
        for &(mut debut, mut fin) in &etendue.bandes {
            let mut deja = 0;
            while let Some((&d, &f)) = self.bandes.range(..=fin).next_back().filter(|(_, f)| **f >= debut) {
                self.bandes.remove(&d);
                deja += f - d;
                (debut, fin) = (debut.min(d), fin.max(f));
            }
            self.bandes.insert(debut, fin);
            self.octets += (fin - debut - deja) * BLOC;
        }
    }
}

/// Ce que dit `filefrag -v` : une section par fichier, une ligne par morceau.
fn lire(dit: &str) -> HashMap<PathBuf, Etendue> {
    let mut lues = HashMap::new();
    let mut ici: Option<(PathBuf, Etendue)> = None;
    for ligne in dit.lines() {
        if let Some(reste) = ligne.strip_prefix("File size of ") {
            lues.extend(ici.take());
            ici = reste.rsplit_once(" is ").map(|(chemin, _)| (chemin.into(), Etendue::default()));
            continue;
        }
        let Some((_, etendue)) = &mut ici else { continue };
        let colonnes: Vec<&str> = ligne.split(':').map(str::trim).collect();
        let [rang, _, physique, longueur, reste @ ..] = colonnes.as_slice() else { continue };
        let (Ok(_), Ok(longueur)) = (rang.parse::<u32>(), longueur.parse::<u64>()) else { continue };
        let debut = physique.split_once("..").and_then(|(d, _)| d.trim().parse::<u64>().ok());
        let range = !reste.iter().any(|r| r.contains("inline") || r.contains("unknown_loc"));
        match debut.filter(|_| range) {
            Some(debut) => etendue.bandes.push((debut, debut + longueur)),
            None => etendue.a_part += longueur * BLOC,
        }
    }
    lues.extend(ici);
    lues
}

fn demander(lot: &[PathBuf]) -> io::Result<HashMap<PathBuf, Etendue>> {
    let mut filefrag = std::process::Command::new("/usr/sbin/filefrag");
    let sortie = filefrag.env("LC_ALL", "C").args(["-v", "-b4096"]).args(lot).output()?;
    Ok(lire(&String::from_utf8_lossy(&sortie.stdout)))
}

/// Sans ouvrir le contenu : le noyau dit seulement où il est.
pub(crate) fn mesurer(points: &[PathBuf]) -> io::Result<HashMap<PathBuf, Etendue>> {
    let mut lues = HashMap::new();
    for lot in points.chunks(500) {
        lues.extend(demander(lot)?);
    }
    // Un fichier vide n'a pas de morceau, mais il est nommé. Un point non lu fausserait le compte : on le dit.
    if points.iter().any(|p| !lues.contains_key(p) && p.exists()) {
        return Err(io::Error::other("filefrag n'a pas tout lu"));
    }
    Ok(lues)
}

/// Les documents d'aujourd'hui. Un fichier effacé ou renommé pendant la mesure n'arrête rien. Un document encore là et
/// non mesuré, si : ses blocs passeraient pour ceux du Fil, et l'histoire partirait pour rien.
pub(crate) fn vivants(documents: &[PathBuf]) -> io::Result<Vec<Etendue>> {
    completer(documents, documents.chunks(500).map(demander).collect::<io::Result<_>>()?)
}

fn completer(documents: &[PathBuf], lots: Vec<HashMap<PathBuf, Etendue>>) -> io::Result<Vec<Etendue>> {
    let lues: HashMap<PathBuf, Etendue> = lots.into_iter().flatten().collect();
    if documents.iter().any(|d| !lues.contains_key(d) && d.symlink_metadata().is_ok_and(|m| m.is_file())) {
        return Err(io::Error::other("filefrag n'a pas lu tous les documents"));
    }
    Ok(lues.into_values().collect())
}

/// Où sont les blocs des points et des documents, à un instant.
#[derive(Debug)]
pub(crate) struct Mesure {
    pub(crate) points: HashMap<PathBuf, Etendue>,
    pub(crate) documents: Vec<Etendue>,
}

pub(crate) fn relever(points: &[PathBuf], documents: &[PathBuf]) -> io::Result<Mesure> {
    Ok(Mesure { points: mesurer(points)?, documents: vivants(documents)? })
}

/// Octets que ces étendues prennent en plus des documents.
pub(crate) fn cumul<'a>(points: impl Iterator<Item = &'a Etendue>, vivants: &[Etendue]) -> u64 {
    let mut occupe = Occupe::autour(vivants);
    points.for_each(|e| occupe.ajouter(e));
    occupe.octets
}

/// Octets que ces points prennent en plus des documents.
pub(crate) fn total(points: &[PathBuf], documents: &[PathBuf]) -> io::Result<u64> {
    Ok(cumul(mesurer(points)?.values(), &vivants(documents)?))
}

/// Les points à rendre pour tenir sous `plafond`. `ordre` : le premier à partir en tête. Les `proteges` restent, et
/// comptent d'abord. Un point qui ne rendrait aucun bloc reste aussi : l'effacer ne servirait à rien.
pub(crate) fn de_trop<'a>(
    ordre: &'a [PathBuf],
    proteges: &[PathBuf],
    lues: &HashMap<PathBuf, Etendue>,
    vivants: &[Etendue],
    plafond: u64,
) -> HashSet<&'a Path> {
    let mut occupe = Occupe::autour(vivants);
    proteges.iter().filter_map(|p| lues.get(p)).for_each(|e| occupe.ajouter(e));
    let mut plein = false;
    let mut partent = HashSet::new();
    for point in ordre.iter().rev() {
        let Some(etendue) = lues.get(point) else { continue };
        let cout = occupe.cout(etendue);
        plein |= cout > 0 && occupe.octets + cout > plafond;
        if plein && cout > 0 {
            partent.insert(point.as_path());
        } else {
            occupe.ajouter(etendue);
        }
    }
    partent
}

#[cfg(test)]
#[allow(clippy::unwrap_used, reason = "essai")]
mod essais {
    use super::*;

    fn en(bandes: &[(u64, u64)]) -> Etendue {
        Etendue { bandes: bandes.to_vec(), a_part: 0 }
    }

    #[test]
    fn fil_009_un_bloc_partage_ne_compte_qu_une_fois() {
        let mut o = Occupe::default();
        for (bandes, blocs) in [
            (vec![(10, 20)], 10),
            (vec![(10, 20)], 10),
            (vec![(30, 40), (15, 18)], 20),
            (vec![(20, 30)], 30),
            (vec![(5, 45)], 40),
            (vec![(100, 101)], 41),
        ] {
            assert_eq!(o.cout(&en(&bandes)), blocs * BLOC - o.octets, "{bandes:?}");
            o.ajouter(&en(&bandes));
            assert_eq!(o.octets, blocs * BLOC, "{bandes:?}");
        }
    }

    #[test]
    fn la_reponse_de_filefrag_se_lit() {
        let dit = "Filesystem type is: 9123683e\nFile size of /f/A is 9000000 (2198 blocks of 4096 bytes)\n \
                   ext:     logical_offset:        physical_offset: length:   expected: flags:\n   \
                   0:        0..    2047:    8740864..   8742911:   2048:             shared\n   \
                   1:     2048..    2197:    8727789..   8727938:    150:    8742912: last,eof\n/f/A: 2 extents found\n\
                   File size of /f/B is 4 (1 block of 4096 bytes)\n   \
                   0:        0..       0:          0..         0:      1:             last,not_aligned,inline,eof\n\
                   File size of /f/vide is 0 (0 blocks of 4096 bytes)\n/f/vide: 0 extents found\n";
        let lues = lire(dit);
        assert_eq!(lues[Path::new("/f/A")], en(&[(8_740_864, 8_742_912), (8_727_789, 8_727_939)]));
        assert_eq!(lues[Path::new("/f/B")], Etendue { bandes: vec![], a_part: BLOC });
        assert_eq!(lues[Path::new("/f/vide")], Etendue::default());
    }

    #[test]
    fn fil_009_une_photo_jamais_changee_ne_chasse_personne() {
        let noms: Vec<PathBuf> = ["photo", "memoire 1", "memoire 2"].map(PathBuf::from).to_vec();
        let lues = HashMap::from([
            (noms[0].clone(), en(&[(0, 1000)])),
            (noms[1].clone(), en(&[(2000, 2010)])),
            (noms[2].clone(), en(&[(2000, 2008), (3000, 3002)])),
        ]);
        let vivants = [en(&[(0, 1000)]), en(&[(2000, 2008), (3000, 3002)])];
        let partent = |blocs: u64| de_trop(&noms, &[], &lues, &vivants, blocs * BLOC);
        assert!(partent(2).is_empty());
        // Même sans place, seul part ce qui en rend.
        assert_eq!(partent(1), HashSet::from([noms[1].as_path()]));
    }

    #[test]
    fn les_plus_anciens_partent_et_le_protege_reste() {
        let noms: Vec<PathBuf> = ["vieux", "moyen", "neuf"].map(PathBuf::from).to_vec();
        let garde = vec![PathBuf::from("avant")];
        let lues = HashMap::from([
            (noms[0].clone(), en(&[(0, 10), (50, 60)])),
            (noms[1].clone(), en(&[(0, 10), (20, 22)])),
            (noms[2].clone(), en(&[(0, 10), (30, 31)])),
            (garde[0].clone(), en(&[(90, 100)])),
        ]);
        let partent = |blocs: u64| de_trop(&noms, &garde, &lues, &[], blocs * BLOC).len();
        // 10 protégés, puis 11 pour le neuf, 2 de plus pour le moyen, 10 de plus pour le vieux.
        assert_eq!([33, 32, 23, 22, 21, 20, 0].map(partent), [0, 1, 1, 2, 2, 3, 3]);
    }
}
