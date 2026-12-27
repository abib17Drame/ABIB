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

/// Sur la clé : le bureau d'essai n'a pas pu s'ouvrir, et l'installation est déjà fermée (INS-007).
pub(crate) struct EssaiRate {
    /// Il s'était ouvert, puis il est tombé.
    ouvert: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Choix {
    Redemarrer,
    Eteindre,
}

impl Fenetre for EssaiRate {
    type Quoi = Choix;
    type Message = ();
    const ID: &'static str = "io.github.abib17drame.Abib.Secours";
    const PLEINE: bool = true;

    fn ouvrir(_: Dire<()>) -> Self {
        Self { ouvert: std::env::args().nth(1).as_deref() == Some("essai-tombe") }
    }

    fn nom(&self) -> String {
        textes().dire(if self.ouvert { "essai-tombe-titre" } else { "essai-ferme-titre" }, &[])
    }

    fn ciel(&self) -> Option<f64> {
        Some(3.0)
    }

    fn page(&self, page: &mut Page<Choix>) {
        let t = textes();
        page.titre(&self.nom());
        page.texte(&t.dire(if self.ouvert { "essai-tombe" } else { "essai-ferme" }, &[]));
        page.boutons([
            (t.dire("essai-ferme-redemarrer", &[]), Bouton::Principal, Choix::Redemarrer),
            (t.dire("essai-ferme-eteindre", &[]), Bouton::Simple, Choix::Eteindre),
        ]);
    }

    fn geste(&mut self, quoi: Choix, geste: Geste) -> Suite<Choix> {
        if geste == Geste::Toucher {
            let mot = if quoi == Choix::Redemarrer { "reboot" } else { "poweroff" };
            std::thread::spawn(move || {
                if let Err(e) = abib_machine::Outil::Systemctl.faire(&[mot]) {
                    eprintln!("{mot} : {e}");
                }
            });
        }
        Suite::Rien
    }

    fn recevoir(&mut self, (): ()) -> Suite<Choix> {
        Suite::Rien
    }
}

#[cfg(test)]
mod essais {
    use super::*;

    #[test]
    fn ins_007_un_essai_rate_laisse_deux_sorties() {
        let mut page = Page::nouvelle(700.0, |t, _| t.chars().count() as f64 * 8.0);
        EssaiRate { ouvert: false }.page(&mut page);
        let choix: Vec<_> = page.pieces.into_iter().filter_map(|p| p.quoi).collect();
        assert_eq!(choix, [Choix::Redemarrer, Choix::Eteindre]);
        assert_ne!(EssaiRate { ouvert: true }.nom(), EssaiRate { ouvert: false }.nom());
    }

    #[test]
    fn ses_s2_l_ecran_explique_puis_laisse_la_place() {
        let mut page = Page::nouvelle(700.0, |t, _| t.chars().count() as f64 * 8.0);
        Perte.page(&mut page);
        assert_eq!(page.pieces.into_iter().filter_map(|p| p.quoi).collect::<Vec<_>>(), [Quoi::Connexion]);
        assert_eq!(Perte.geste(Quoi::Connexion, Geste::Toucher), Suite::Fermer);
    }
}
