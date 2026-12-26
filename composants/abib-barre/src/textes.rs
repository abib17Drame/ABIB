// SPDX-License-Identifier: GPL-3.0-or-later
//! Les mots de la Barre qui ne changent pas, lus une seule fois dans `barre.ftl` (C7). Le dessin les relit à
//! chaque image : il ne doit pas repasser par Fluent.
use std::sync::LazyLock;

use abib_textes::Langue;

use crate::services::textes;

/// Un mot, ou une liste de mots séparés par une espace.
trait Lu {
    fn lire(texte: &'static str) -> Self;
}

impl Lu for &'static str {
    fn lire(texte: &'static str) -> Self {
        texte
    }
}

impl<const N: usize> Lu for [&'static str; N] {
    fn lire(texte: &'static str) -> Self {
        let mut mots = texte.split_whitespace();
        std::array::from_fn(|_| mots.next().unwrap_or_default())
    }
}

macro_rules! mots {
    ($($champ:ident: $genre:ty,)*) => {
        pub struct Textes {
            /// La virgule sépare les décimales.
            pub virgule: bool,
            $(pub $champ: $genre,)*
        }

        impl Textes {
            fn lire() -> Self {
                Self {
                    virgule: textes().langue == Langue::Francais,
                    // Gardés jusqu'à la fin du programme : une fois, une soixantaine de mots.
                    $($champ: Lu::lire(
                        textes().dire(&format!("mot-{}", stringify!($champ).replace('_', "-")), &[]).leak(),
                    ),)*
                }
            }
        }
    };
}

mots! {
    lumiere: &'static str,
    son: &'static str,
    muet: &'static str,
    wifi: &'static str,
    silence: &'static str,
    nuit: &'static str,
    energie: [&'static str; 3],
    application: &'static str,
    reglage: &'static str,
    action: &'static str,
    calcul: &'static str,
    ouvrir: &'static str,
    nouvelle: &'static str,
    epingler: &'static str,
    detacher: &'static str,
    reduire: &'static str,
    fermer: &'static str,
    fermer_tout: &'static str,
    barre: &'static str,
    placer_en_haut: &'static str,
    placer_en_bas: &'static str,
    web: &'static str,
    sort: &'static str,
    fenetre: &'static str,
    rien: &'static str,
    question: &'static str,
    energie_nom: &'static str,
    calme: &'static str,
    calme_etats: [&'static str; 2],
    active: &'static str,
    coupe: &'static str,
    reglages: &'static str,
    verrouiller: &'static str,
    eteindre: &'static str,
    veille: &'static str,
    redemarrer: &'static str,
    enregistre: &'static str,
    rapides: &'static str,
    agenda: &'static str,
    arret: &'static str,
    mois_avant: &'static str,
    mois_apres: &'static str,
    secteur: &'static str,
    charge: &'static str,
    batterie: &'static str,
    jours: [&'static str; 7],
    mois: [&'static str; 12],
}

pub static TEXTES: LazyLock<Textes> = LazyLock::new(Textes::lire);

#[cfg(test)]
mod essais {
    use super::*;

    #[test]
    fn chaque_mot_existe_et_les_listes_sont_entieres() {
        let t = &*TEXTES;
        let listes = t.energie.iter().chain(&t.calme_etats).chain(&t.jours).chain(&t.mois);
        assert!(listes.clone().all(|m| !m.is_empty()));
        for (langue, contenu) in [
            ("fr", include_str!("../../../textes/fr/barre.ftl")),
            ("en", include_str!("../../../textes/en/barre.ftl")),
        ] {
            let compte = |cle: &str| {
                let ligne = contenu.lines().find_map(|l| l.strip_prefix(cle)?.strip_prefix(" = "));
                ligne.map_or(0, |l| l.split_whitespace().count())
            };
            let voulus = [("mot-energie", 3), ("mot-calme-etats", 2), ("mot-jours", 7), ("mot-mois", 12)];
            for (cle, n) in voulus {
                assert_eq!(compte(cle), n, "{langue} {cle}");
            }
        }
        assert_eq!(t.question, textes().dire("mot-question", &[]));
    }
}
