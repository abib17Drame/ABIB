// SPDX-License-Identifier: GPL-3.0-or-later
//! La place vraiment prise par les points. Deux états d'un même fichier partagent leurs blocs : un bloc partagé ne
//! compte qu'une fois (FIL-009).
use std::collections::{BTreeMap, HashMap, HashSet};
use std::io;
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

/// Sans ouvrir le contenu : le noyau dit seulement où il est.
pub(crate) fn mesurer(points: &[PathBuf]) -> io::Result<HashMap<PathBuf, Etendue>> {
    let mut lues = HashMap::new();
    for lot in points.chunks(500) {
        let sortie = std::process::Command::new("/usr/sbin/filefrag")
            .env("LC_ALL", "C")
            .args(["-v", "-b4096"])
            .args(lot)
            .output()?;
        lues.extend(lire(&String::from_utf8_lossy(&sortie.stdout)));
    }
    // Un fichier vide n'a pas de morceau, mais il est nommé. Un point non lu fausserait le compte : on le dit.
    if points.iter().any(|p| !lues.contains_key(p) && p.exists()) {
        return Err(io::Error::other("filefrag n'a pas tout lu"));
    }
    Ok(lues)
}

/// Octets pris par ces fichiers, ensemble.
pub(crate) fn total(points: &[PathBuf]) -> io::Result<u64> {
    let mut occupe = Occupe::default();
    mesurer(points)?.values().for_each(|e| occupe.ajouter(e));
    Ok(occupe.octets)
}

/// Les points à rendre pour tenir sous `plafond`. `ordre` : le premier à partir en tête. Les `proteges` restent, et
/// comptent d'abord.
pub(crate) fn de_trop<'a>(
    ordre: &'a [PathBuf],
    proteges: &[PathBuf],
    lues: &HashMap<PathBuf, Etendue>,
    plafond: u64,
) -> HashSet<&'a Path> {
    let mut occupe = Occupe::default();
    proteges.iter().filter_map(|p| lues.get(p)).for_each(|e| occupe.ajouter(e));
    let mut gardes = ordre.len();
    for point in ordre.iter().rev() {
        occupe.ajouter(lues.get(point).unwrap_or(&Etendue::default()));
        if occupe.octets > plafond {
            break;
        }
        gardes -= 1;
    }
    ordre.iter().take(gardes).map(PathBuf::as_path).collect()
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
    fn les_plus_anciens_partent_et_le_protege_reste() {
        let noms: Vec<PathBuf> = ["vieux", "moyen", "neuf"].map(PathBuf::from).to_vec();
        let garde = vec![PathBuf::from("avant")];
        let lues = HashMap::from([
            (noms[0].clone(), en(&[(0, 10), (50, 60)])),
            (noms[1].clone(), en(&[(0, 10), (20, 22)])),
            (noms[2].clone(), en(&[(0, 10), (30, 31)])),
            (garde[0].clone(), en(&[(90, 100)])),
        ]);
        let partent = |blocs: u64| de_trop(&noms, &garde, &lues, blocs * BLOC).len();
        // 10 protégés, puis 11 pour le neuf, 2 de plus pour le moyen, 10 de plus pour le vieux.
        assert_eq!([33, 32, 23, 22, 21, 20, 0].map(partent), [0, 1, 1, 2, 2, 3, 3]);
    }
}
