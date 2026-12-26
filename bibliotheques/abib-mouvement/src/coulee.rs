// SPDX-License-Identifier: MPL-2.0
use std::time::Duration;

use abib_jetons::Ressort;

use crate::{Mobile, Mouvements};

/// Le soufre qui coule : un segment dont le bord avant part vite et dont le bord arrière suit.
///
/// Il n'y en a qu'un par surface. Il ne saute jamais et ne disparaît jamais en route.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Coulee {
    debut: Mobile,
    fin: Mobile,
}

impl Coulee {
    #[must_use]
    pub const fn pose(debut: f64, fin: f64) -> Self {
        Self { debut: Mobile::pose(debut, Ressort::Souple), fin: Mobile::pose(fin, Ressort::Souple) }
    }

    pub fn couler_vers(&mut self, debut: f64, fin: f64, mouvements: Mouvements) {
        let vers_la_fin = debut + fin > self.debut.valeur() + self.fin.valeur();
        let (avant, arriere) = (Ressort::Net, Ressort::Souple);
        self.debut = self.debut.avec(if vers_la_fin { arriere } else { avant });
        self.fin = self.fin.avec(if vers_la_fin { avant } else { arriere });
        self.debut.viser(debut, mouvements);
        self.fin.viser(fin, mouvements);
    }

    pub fn avancer(&mut self, ecoule: Duration) {
        self.debut.avancer(ecoule);
        self.fin.avancer(ecoule);
    }

    /// Début et fin, toujours dans l'ordre.
    #[must_use]
    pub const fn bords(&self) -> (f64, f64) {
        let (a, b) = (self.debut.valeur(), self.fin.valeur());
        (a.min(b), a.max(b))
    }

    #[must_use]
    pub fn au_repos(&self) -> bool {
        self.debut.au_repos() && self.fin.au_repos()
    }
}
