// SPDX-License-Identifier: GPL-3.0-or-later
//! Avant l'écran de connexion, après deux sessions ratées : revenir à la version d'avant, ou réessayer (MAJ-S6).
use abib_widgets::page::Bouton;
use abib_widgets::{Dire, Fenetre, Geste, Page, Suite};

use crate::services::Services;

abib_textes::textes!("reglages");

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Quoi {
    Revenir,
    Reessayer,
}

pub(crate) struct Retour {
    dire: Dire<Result<(), String>>,
    version: String,
    attend: bool,
    rate: bool,
    a_la_main: bool,
}

/// Vrai quand le service propose de revenir. `abib-porte` ne montre cet écran que dans ce cas.
pub(crate) fn propose() -> bool {
    Services::ouvrir().gardes().is_ok_and(|g| g.propose)
}

fn redemarrer() -> Result<(), String> {
    Services::ouvrir().accepter_retour()?;
    // Le retour est posé. Un redémarrage refusé se dit : à la personne d'éteindre (C4).
    abib_machine::Outil::Systemctl.faire(&["reboot"]).map_err(|e| format!("{A_LA_MAIN}{e}"))
}

/// Ce qui distingue « revenu, mais pas redémarré » d'un retour refusé.
const A_LA_MAIN: &str = "redémarrage : ";

impl Fenetre for Retour {
    type Quoi = Quoi;
    type Message = Result<(), String>;
    const ID: &'static str = "io.github.abib17drame.Abib.Secours";
    const PLEINE: bool = true;

    fn ouvrir(dire: Dire<Self::Message>) -> Self {
        let version = Services::ouvrir().gardes().map(|g| g.precedente).unwrap_or_default();
        Self { dire, version, attend: false, rate: false, a_la_main: false }
    }

    fn nom(&self) -> String {
        textes().dire("retour-titre", &[])
    }

    fn ciel(&self) -> Option<f64> {
        Some(3.0)
    }

    fn page(&self, page: &mut Page<Quoi>) {
        let t = textes();
        let mots = [("nom", self.version.clone().into())];
        page.titre(&t.dire("retour-titre", &[]));
        if self.a_la_main {
            return page.texte(&t.dire("retour-eteindre", &[]));
        }
        page.texte(&t.dire("retour-dit", &mots));
        page.note(&t.dire("maj-revenir-dit", &[]));
        if self.attend {
            return page.progres(None, &t.dire("retour-cours", &[]));
        }
        page.boutons([
            (t.dire("retour-oui", &mots), Bouton::Principal, Quoi::Revenir),
            (t.dire("retour-non", &[]), Bouton::Lien, Quoi::Reessayer),
        ]);
        if self.rate {
            page.erreur(&t.dire("retour-rate", &[]));
        }
    }

    fn annonce(&self) -> String {
        if self.a_la_main {
            return textes().dire("retour-eteindre", &[]);
        }
        if self.rate { textes().dire("retour-rate", &[]) } else { String::new() }
    }

    fn geste(&mut self, quoi: Quoi, geste: Geste) -> Suite<Quoi> {
        match (quoi, geste) {
            (Quoi::Revenir, Geste::Toucher) if !self.attend => {
                (self.attend, self.rate) = (true, false);
                let dire = self.dire.clone();
                std::thread::spawn(move || dire.dire(redemarrer()));
            }
            // L'écran de connexion suit.
            (Quoi::Reessayer, Geste::Toucher) => return Suite::Fermer,
            _ => {}
        }
        Suite::Rien
    }

    fn recevoir(&mut self, issue: Result<(), String>) -> Suite<Quoi> {
        if let Err(e) = issue {
            eprintln!("retour : {e}");
            self.a_la_main = e.starts_with(A_LA_MAIN);
            if self.a_la_main {
                return Suite::Rien;
            }
            (self.attend, self.rate) = (false, true);
            return Suite::Tenir(Quoi::Revenir);
        }
        Suite::Rien
    }

    fn fermer(&mut self) -> bool {
        !self.attend
    }
}

#[cfg(test)]
mod essais {
    use super::*;

    #[test]
    fn maj_s6_l_ecran_nomme_la_version_et_laisse_reessayer() {
        let mut r = Retour {
            dire: Dire::nouvelle(|_| {}),
            version: "2027.06.1".into(),
            attend: false,
            rate: false,
            a_la_main: false,
        };
        let lire = |r: &Retour| {
            let mut page = Page::nouvelle(700.0, |t, _| t.chars().count() as f64 * 8.0);
            r.page(&mut page);
            page.pieces
        };
        let pieces = lire(&r);
        assert!(pieces.iter().any(|p| p.nom.contains("2027.06.1")));
        let gestes: Vec<_> = pieces.into_iter().filter_map(|p| p.quoi).collect();
        assert_eq!(gestes, [Quoi::Revenir, Quoi::Reessayer]);
        assert_eq!(r.geste(Quoi::Reessayer, Geste::Toucher), Suite::Fermer);
        // Un refus du service rend la main, avec sa raison.
        r.attend = true;
        assert!(!r.fermer());
        assert_eq!(r.recevoir(Err("non".into())), Suite::Tenir(Quoi::Revenir));
        assert!(r.rate && r.fermer());
        // Revenu, mais pas redémarré : l'écran dit d'éteindre, sans bouton trompeur.
        r.recevoir(Err(format!("{A_LA_MAIN}refusé")));
        assert!(r.a_la_main && lire(&r).into_iter().all(|p| p.quoi.is_none()));
    }
}
