// SPDX-License-Identifier: GPL-3.0-or-later
//! Ce qui se garde, ce qui se regroupe, ce qui part.
use std::collections::BTreeSet;

/// Microsecondes UTC, comme dans les contrats.
pub(crate) type Horodatage = i64;
pub(crate) const SECONDE: i64 = 1_000_000;
const HEURE: i64 = 3600 * SECONDE;
pub(crate) const JOUR: i64 = 24 * HEURE;
const REGROUPE: i64 = 30 * SECONDE;
/// Part du disque laissée au Fil, en pour cent, et ce que la personne peut choisir (FIL-009).
pub(crate) const PART: u32 = 10;
pub(crate) const PARTS: std::ops::RangeInclusive<u32> = 1..=50;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Point {
    pub(crate) id: String,
    pub(crate) fichier: i64,
    pub(crate) instant: Horodatage,
    pub(crate) taille: i64,
    /// Le tout premier état connu.
    pub(crate) depart: bool,
    /// Pas de purge avant cet instant (FIL-001).
    pub(crate) protege: Horodatage,
}

/// Deux enregistrements rapprochés ne font qu'un point. Ni le départ ni un point protégé ne se remplace. `debut` :
/// le premier enregistrement du groupe. Il ne glisse pas : enregistrer toutes les 20 s laisse quand même une histoire.
pub(crate) fn remplace(dernier: &Point, debut: Horodatage, instant: Horodatage) -> bool {
    !dernier.depart && dernier.protege <= instant && instant - debut < REGROUPE
}

/// Tout pendant 24 h, un par heure pendant 7 jours, un par jour pendant 60 jours. `points` : ceux d'un seul fichier.
pub(crate) fn a_purger(points: &[Point], maintenant: Horodatage) -> Vec<String> {
    let mut tries: Vec<&Point> = points.iter().collect();
    // Du plus récent au plus ancien : dans une heure, on garde le dernier état, celui que la personne a laissé.
    tries.sort_by_key(|p| std::cmp::Reverse(p.instant));
    let mut tranches = BTreeSet::new();
    let mut partants = Vec::new();
    for p in tries {
        let age = maintenant - p.instant;
        let garde = if p.depart || p.protege > maintenant || age < JOUR {
            true
        } else if age < 7 * JOUR {
            tranches.insert((HEURE, p.instant / HEURE))
        } else if age < 60 * JOUR {
            tranches.insert((JOUR, p.instant / JOUR))
        } else {
            false
        };
        if !garde {
            partants.push(p.id.clone());
        }
    }
    partants
}

/// Place à libérer. Le seuil : 10 % du disque ou 10 Go, le plus petit des deux (STO-002).
pub(crate) fn manque(libre: u64, total: u64) -> u64 {
    (total / 10).min(10_000_000_000).saturating_sub(libre)
}

/// Dans l'ordre où on les sacrifie quand la place manque : les plus anciens, les états de départ en dernier.
pub(crate) fn ordre_de_sacrifice(points: &mut Vec<Point>, maintenant: Horodatage) {
    points.retain(|p| p.protege <= maintenant);
    points.sort_by_key(|p| (p.depart, p.instant));
}

/// Un nom que le Fil ne suit pas : caché, verrou ou brouillon d'une application.
pub(crate) fn ignore(nom: &str) -> bool {
    nom.starts_with('.')
        || nom.starts_with("~$")
        || nom.ends_with('~')
        || nom.ends_with(".part")
        || nom.ends_with(".crdownload")
}

/// Lignes ou paragraphes ajoutés et retirés, dans l'ordre du nouveau texte.
pub(crate) fn comparer(avant: &[String], apres: &[String]) -> Vec<(char, String)> {
    let debut = avant.iter().zip(apres).take_while(|(a, b)| a == b).count();
    let fin = avant.iter().rev().zip(apres.iter().rev()).take_while(|(a, b)| a == b).count();
    let fin = fin.min(avant.len().min(apres.len()) - debut);
    let a = avant.get(debut..avant.len() - fin).unwrap_or_default();
    let b = apres.get(debut..apres.len() - fin).unwrap_or_default();
    let ligne = |signe: char| move |t: &String| (signe, t.clone());
    // Au-delà, la table prendrait trop de mémoire : on dit tout retiré puis tout ajouté, ce qui reste vrai.
    if a.len().saturating_mul(b.len()) > 4_000_000 {
        return a.iter().map(ligne('-')).chain(b.iter().map(ligne('+'))).collect();
    }
    let large = b.len() + 1;
    let mut table = vec![0_u32; (a.len() + 1) * large];
    let lire = |table: &[u32], i: usize, j: usize| table.get(i * large + j).copied().unwrap_or(0);
    for (i, x) in a.iter().enumerate().rev() {
        for (j, y) in b.iter().enumerate().rev() {
            let v = if x == y {
                lire(&table, i + 1, j + 1) + 1
            } else {
                lire(&table, i + 1, j).max(lire(&table, i, j + 1))
            };
            if let Some(case) = table.get_mut(i * large + j) {
                *case = v;
            }
        }
    }
    let (mut i, mut j, mut suite) = (0, 0, Vec::new());
    loop {
        match (a.get(i), b.get(j)) {
            (None, None) => return suite,
            (Some(x), Some(y)) if x == y => (i, j) = (i + 1, j + 1),
            (Some(x), y) if y.is_none() || lire(&table, i + 1, j) >= lire(&table, i, j + 1) => {
                suite.push(('-', x.clone()));
                i += 1;
            }
            (_, Some(y)) => {
                suite.push(('+', y.clone()));
                j += 1;
            }
            (Some(_), None) => i += 1,
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::indexing_slicing, reason = "essai")]
mod essais {
    use super::*;

    fn point(id: i64, instant: i64) -> Point {
        Point { id: id.to_string(), fichier: 1, instant, taille: 1, depart: false, protege: 0 }
    }

    #[test]
    fn la_conservation_suit_la_spec() {
        // Une seconde avant l'heure pile : chaque tranche est entière.
        let maintenant = 100 * JOUR + HEURE - SECONDE;
        // Un point toutes les dix minutes pendant 70 jours.
        let mut points: Vec<_> = (0..70 * 144).map(|i| point(i, maintenant - i * 600 * SECONDE)).collect();
        points.last_mut().unwrap().depart = true;
        points[9000].protege = maintenant + 1;
        let partants: BTreeSet<_> = a_purger(&points, maintenant).into_iter().collect();
        let restent: Vec<_> = points.iter().filter(|p| !partants.contains(&p.id)).collect();
        let entre = |a: i64, b: i64| {
            restent.iter().filter(|p| (a * JOUR..b * JOUR).contains(&(maintenant - p.instant))).count()
        };
        assert_eq!(entre(0, 1), 144);
        assert_eq!(entre(1, 7), 6 * 24);
        assert!(matches!(entre(7, 60), 53 | 54));
        assert_eq!(entre(60, 71), 2, "le départ et le point protégé");
        let reste: Vec<_> = restent.into_iter().cloned().collect();
        assert!(a_purger(&reste, maintenant).is_empty(), "purger deux fois ne perd rien de plus");
    }

    #[test]
    fn le_regroupement_ne_mange_ni_le_depart_ni_un_point_protege() {
        let mut p = point(1, 0);
        assert!(remplace(&p, p.instant, 29 * SECONDE) && !remplace(&p, p.instant, 30 * SECONDE));
        p.depart = true;
        assert!(!remplace(&p, p.instant, SECONDE));
        p = Point { protege: JOUR, ..point(1, 0) };
        assert!(!remplace(&p, p.instant, SECONDE));
    }

    #[test]
    fn la_place_a_rendre() {
        assert_eq!(manque(5_000_000_000, 1_000_000_000_000), 5_000_000_000);
        assert_eq!(manque(20_000_000_000, 100_000_000_000), 0);
        assert_eq!(manque(1_000_000_000, 64_000_000_000), 5_400_000_000);
    }

    #[test]
    fn la_comparaison_dit_ce_qui_change() {
        let l = |t: &str| t.split(' ').map(String::from).collect::<Vec<_>>();
        assert_eq!(comparer(&l("a b c d"), &l("a c x d")), [('-', "b".into()), ('+', "x".into())]);
        assert_eq!(comparer(&l("a a"), &l("a")), [('-', "a".into())]);
        assert!(comparer(&l("a b"), &l("a b")).is_empty() && comparer(&[], &[]).is_empty());
    }
}
