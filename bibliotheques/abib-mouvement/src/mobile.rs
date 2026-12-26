// SPDX-License-Identifier: MPL-2.0
use std::f64::consts::TAU;
use std::time::Duration;

use abib_jetons::Ressort;

/// Sous ces seuils, l'œil ne voit plus rien : le mobile se pose et le calcul s'arrête (MOU-004).
const ECART_INVISIBLE: f64 = 0.1;
const VITESSE_INVISIBLE: f64 = 2.0;

const PAS_DE_CASCADE: Duration = Duration::from_millis(18);
const RANGS_EN_CASCADE: u32 = 6;

/// Le réglage « Réduire les mouvements » (MOU-003).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Mouvements {
    #[default]
    Vivants,
    Reduits,
}

/// Une grandeur en pixels logiques, attachée à sa cible par un ressort.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mobile {
    valeur: f64,
    vitesse: f64,
    cible: f64,
    ressort: Ressort,
}

impl Mobile {
    #[must_use]
    pub const fn pose(valeur: f64, ressort: Ressort) -> Self {
        Self { valeur, vitesse: 0.0, cible: valeur, ressort }
    }

    pub(crate) const fn avec(self, ressort: Ressort) -> Self {
        Self { ressort, ..self }
    }

    #[must_use]
    pub const fn valeur(&self) -> f64 {
        self.valeur
    }

    /// Pixels par seconde.
    #[must_use]
    pub const fn vitesse(&self) -> f64 {
        self.vitesse
    }

    #[must_use]
    pub const fn cible(&self) -> f64 {
        self.cible
    }

    /// Vrai quand plus aucune image n'est à calculer.
    #[must_use]
    #[allow(clippy::float_cmp, reason = "`avancer` pose exactement la valeur sur la cible")]
    pub fn au_repos(&self) -> bool {
        self.valeur == self.cible && self.vitesse == 0.0
    }

    /// Change de cible en plein vol, sans saut de position ni de vitesse (MOU-001).
    pub fn viser(&mut self, cible: f64, mouvements: Mouvements) {
        self.cible = cible;
        if mouvements == Mouvements::Reduits {
            self.valeur = cible;
            self.vitesse = 0.0;
        }
    }

    /// Suit le doigt ou le pointeur sans retard, en retenant la vitesse du geste (MOU-011).
    pub fn suivre(&mut self, valeur: f64, vitesse: f64) {
        self.valeur = valeur;
        self.cible = valeur;
        self.vitesse = vitesse;
    }

    pub fn avancer(&mut self, ecoule: Duration) {
        if self.au_repos() {
            return;
        }
        let t = ecoule.as_secs_f64();
        let ecart = self.valeur - self.cible;
        let pulsation = TAU / self.ressort.reponse().as_secs_f64();
        let z = self.ressort.amortissement();
        let (ecart, vitesse) = if z < 1.0 {
            let amortie = pulsation * (1.0 - z * z).sqrt();
            let reste = (-z * pulsation * t).exp();
            let (sin, cos) = (amortie * t).sin_cos();
            let b = (self.vitesse + z * pulsation * ecart) / amortie;
            let y = reste * (ecart * cos + b * sin);
            (y, reste * amortie * (b * cos - ecart * sin) - z * pulsation * y)
        } else {
            let b = self.vitesse + pulsation * ecart;
            let reste = (-pulsation * t).exp();
            ((ecart + b * t) * reste, (self.vitesse - pulsation * b * t) * reste)
        };
        if ecart.abs() < ECART_INVISIBLE && vitesse.abs() < VITESSE_INVISIBLE {
            self.valeur = self.cible;
            self.vitesse = 0.0;
        } else {
            self.valeur = self.cible + ecart;
            self.vitesse = vitesse;
        }
    }
}

/// Retard d'une ligne dans une cascade. Au-delà de six rangs, tout arrive ensemble.
#[must_use]
pub fn cascade(rang: usize) -> Duration {
    PAS_DE_CASCADE * u32::try_from(rang).unwrap_or(u32::MAX).min(RANGS_EN_CASCADE - 1)
}
