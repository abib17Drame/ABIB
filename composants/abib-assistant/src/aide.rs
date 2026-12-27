// SPDX-License-Identifier: GPL-3.0-or-later
//! L'aide, incluse dans le programme : elle marche sans réseau (DIA-006).
use abib_textes::Langue;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Page {
    pub(crate) id: &'static str,
    pub(crate) titre: &'static str,
    pub(crate) corps: &'static str,
}

pub(crate) fn pages(langue: Langue) -> Vec<Page> {
    let texte = match langue {
        Langue::Francais => include_str!("../../../textes/fr/aide.md"),
        Langue::Anglais => include_str!("../../../textes/en/aide.md"),
    };
    let page = |bloc: &'static str| {
        let (tete, corps) = bloc.split_once('\n')?;
        let (id, titre) = tete.split_once(" : ")?;
        Some(Page { id, titre, corps: corps.trim() })
    };
    texte.split("\n## ").skip(1).filter_map(page).collect()
}

/// Les pages qui contiennent les mots. Celles qui les ont tous, puis celles qui les ont dans le titre, d'abord.
pub(crate) fn chercher(langue: Langue, demande: &str) -> Vec<Page> {
    let demande = crate::domaine::plier(demande);
    // Un mot de deux lettres est partout. Seul, il compte quand même.
    let longs: Vec<&str> = demande.split_whitespace().filter(|m| m.len() > 2).collect();
    let mots = if longs.is_empty() { demande.split_whitespace().collect() } else { longs };
    let points = |p: &Page| {
        let (titre, corps) = (crate::domaine::plier(p.titre), crate::domaine::plier(p.corps));
        let mut total = 0;
        for mot in &mots {
            total += match (titre.contains(mot), corps.contains(mot)) {
                (true, _) => 110,
                (_, true) => 101,
                _ => 0,
            };
        }
        total
    };
    let mut trouvees: Vec<(i32, Page)> = pages(langue).into_iter().map(|p| (points(&p), p)).collect();
    trouvees.retain(|(n, _)| *n > 0 || mots.is_empty());
    trouvees.sort_by_key(|(n, _)| -n);
    trouvees.into_iter().map(|(_, p)| p).collect()
}

#[cfg(test)]
mod essais {
    use super::*;

    #[test]
    fn chaque_panne_a_sa_page_dans_les_deux_langues() {
        for langue in [Langue::Francais, Langue::Anglais] {
            let pages = pages(langue);
            for p in &crate::domaine::savoir().unwrap().pannes {
                let page = pages.iter().find(|q| q.id == p.id).unwrap();
                // DIA-007 : la réponse d'abord, et un écran de texte.
                let premiere = page.corps.lines().next().unwrap();
                assert!(premiere.ends_with('.') && !premiere.starts_with("1."), "{}", p.id);
                assert!(
                    page.corps.lines().count() <= 12 && page.corps.len() < 800,
                    "{} {}",
                    p.id,
                    page.corps.len()
                );
            }
            // Vingt pannes, puis venir d'un autre système et y retourner (MIG-007), la limite des clés (PER-005), la revente (CHI-010), et ce qu'ABIB ne couvre pas (menaces.md).
            assert_eq!(pages.len(), 25);
        }
    }

    #[test]
    fn l_aide_se_cherche() {
        let premier = |l, t| chercher(l, t).first().map(|p| p.id);
        assert_eq!(premier(Langue::Francais, "caméra"), Some("camera"));
        assert_eq!(premier(Langue::Francais, "écran externe"), Some("ecran-externe"));
        assert_eq!(premier(Langue::Anglais, "printer"), Some("imprimante"));
        assert_eq!(premier(Langue::Francais, "pile carte mère"), Some("heure-fausse"));
        assert_eq!(premier(Langue::Francais, "wifi campus"), Some("sans-internet"));
        assert_eq!(premier(Langue::Francais, "page hôtel"), Some("portail"));
        assert!(chercher(Langue::Francais, "zzzz").is_empty());
        assert_eq!(chercher(Langue::Francais, "").len(), 25);
        assert_eq!(premier(Langue::Francais, "machine volée"), Some("limites"));
        assert_eq!(premier(Langue::Francais, "programme clé"), Some("cle-execution"));
        assert_eq!(premier(Langue::Francais, "retourner windows"), Some("revenir"));
    }
}
