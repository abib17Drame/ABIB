// SPDX-License-Identifier: GPL-3.0-or-later
//! Avant l'écran de connexion, quand l'affichage d'une session vient de tomber : dire ce qui s'est passé (SES-003).
use abib_widgets::page::Bouton;
use abib_widgets::{Dire, Fenetre, Geste, Page, Suite};

abib_textes::textes!("reglages");

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Quoi {
    Connexion,
}

pub(crate) struct Perte;

impl Fenetre for Perte {
    type Quoi = Quoi;
    type Message = ();
    const ID: &'static str = "io.github.abib17drame.Abib.Secours";
    const PLEINE: bool = true;

    fn ouvrir(_: Dire<()>) -> Self {
        Self
    }

    fn nom(&self) -> String {
        textes().dire("affichage-perdu-titre", &[])
    }

    fn ciel(&self) -> Option<f64> {
        Some(3.0)
    }

    fn page(&self, page: &mut Page<Quoi>) {
        let t = textes();
        page.titre(&t.dire("affichage-perdu-titre", &[]));
        page.texte(&t.dire("affichage-perdu", &[]));
        page.boutons([(t.dire("affichage-perdu-suite", &[]), Bouton::Principal, Quoi::Connexion)]);
    }

    /// L'écran de connexion suit.
    fn geste(&mut self, _: Quoi, geste: Geste) -> Suite<Quoi> {
        if geste == Geste::Toucher { Suite::Fermer } else { Suite::Rien }
    }

    fn recevoir(&mut self, (): ()) -> Suite<Quoi> {
        Suite::Rien
    }
}

#[cfg(test)]
mod essais {
    use super::*;

    #[test]
    fn ses_s2_l_ecran_explique_puis_laisse_la_place() {
        let mut page = Page::nouvelle(700.0, |t, _| t.chars().count() as f64 * 8.0);
        Perte.page(&mut page);
        assert_eq!(page.pieces.into_iter().filter_map(|p| p.quoi).collect::<Vec<_>>(), [Quoi::Connexion]);
        assert_eq!(Perte.geste(Quoi::Connexion, Geste::Toucher), Suite::Fermer);
    }
}
