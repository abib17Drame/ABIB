// SPDX-License-Identifier: GPL-3.0-or-later
//! Ce que la machine sait suivre. Quand des images se perdent, la matière retire ses reflets, puis ses vagues, sans rien
//! demander (GOU-017, GOU-025). Elle ne remonte pas avant la prochaine session : un aspect qui va et vient se remarque.
use std::time::Duration;

/// Le pas d'un écran ordinaire. Un écran plus rapide qui tient ce pas ne perd rien de visible.
const PAS: Duration = Duration::from_micros(16_667);
/// Images attendues avant de juger : environ quatre secondes de mouvement.
const ESSAI: u32 = 240;
/// Une pause de l'ordinateur entier, à l'ouverture d'une application, ne compte pas pour plus.
const PERTE_AU_PLUS: u32 = 3;
/// 5 % (GOU-017).
const TOLEREES: u32 = ESSAI / 20;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Niveau {
    #[default]
    Complet,
    Leger,
    Simple,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Allure {
    niveau: Niveau,
    attendues: u32,
    perdues: u32,
}

impl Allure {
    /// Le temps passé depuis l'image d'avant, pendant un mouvement. Rend vrai quand le niveau vient de baisser.
    pub fn compter(&mut self, ecoule: Duration) -> bool {
        if ecoule.is_zero() {
            return false;
        }
        // À la moitié d'un pas près : 1,4 pas est une image un peu en retard, 1,6 pas en est une perdue.
        let pas = (ecoule + PAS / 2).as_micros() / PAS.as_micros();
        let perdues = u32::try_from(pas.saturating_sub(1)).unwrap_or(PERTE_AU_PLUS).min(PERTE_AU_PLUS);
        self.perdues += perdues;
        self.attendues += 1 + perdues;
        if self.attendues < ESSAI {
            return false;
        }
        let trop = self.perdues > TOLEREES;
        (self.attendues, self.perdues) = (0, 0);
        let avant = self.niveau;
        if trop {
            self.niveau = if avant == Niveau::Complet { Niveau::Leger } else { Niveau::Simple };
        }
        self.niveau != avant
    }

    pub fn reflets(self) -> bool {
        self.niveau == Niveau::Complet
    }

    pub fn vagues(self) -> bool {
        self.niveau != Niveau::Simple
    }
}

#[cfg(test)]
mod essais {
    use super::*;

    fn jouer(a: &mut Allure, images: u32, une_lente_sur: u32) {
        for i in 0..images {
            a.compter(if i % une_lente_sur == 0 { PAS * 2 } else { PAS });
        }
    }

    #[test]
    fn gou_017_les_reflets_partent_avant_les_vagues() {
        let mut a = Allure::default();
        jouer(&mut a, 240, 10);
        assert!(!a.reflets() && a.vagues());
        jouer(&mut a, 240, 10);
        assert!(!a.reflets() && !a.vagues());
    }

    #[test]
    fn gou_017_une_machine_qui_suit_garde_tout() {
        let mut a = Allure::default();
        jouer(&mut a, 5000, 40);
        assert!(a.reflets() && a.vagues(), "2,5 % d'images perdues se tolèrent");
        // Un écran à 144 images par seconde, et une longue pause isolée.
        for _ in 0..1000 {
            a.compter(PAS / 2);
        }
        a.compter(Duration::from_secs(2));
        jouer(&mut a, 1000, 5000);
        assert!(a.reflets());
    }
}
