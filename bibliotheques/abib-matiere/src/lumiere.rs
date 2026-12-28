// SPDX-License-Identifier: GPL-3.0-or-later
//! Une seule lumière pour tout le bureau (GOU-022). Elle suit l'heure, par pas : au repos, rien ne se recalcule.
use abib_jetons::Couleur;

/// La lumière avance toutes les cinq minutes. Un pas ne se voit pas.
const PAS: f32 = 5.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lumiere {
    /// D'où elle vient, longueur 1. Vers le haut de l'écran, `y` est négatif.
    pub x: f32,
    pub y: f32,
    pub force: f32,
    /// De 0, blanche, à 1, dorée.
    pub chaleur: f32,
}

impl Lumiere {
    /// Le jour, elle va de la gauche à la droite, basse et dorée aux deux bouts. La nuit, elle ne bouge pas.
    #[allow(clippy::cast_precision_loss, reason = "moins de 1440 minutes")]
    #[must_use]
    pub fn a(minutes: u32) -> Self {
        let heure = ((minutes % 1440) as f32 / PAS).floor() * PAS / 60.0;
        let part = (heure - 6.0) / 13.0;
        let (x, y, force, chaleur) = if (0.0..=1.0).contains(&part) {
            let angle = part * std::f32::consts::PI;
            let haut = angle.sin();
            (-angle.cos(), -0.35 - 0.65 * haut, 0.75 + 0.25 * haut, (1.0 - haut).powi(2))
        } else {
            (-0.45, -0.9, 0.7, 0.0)
        };
        let n = x.hypot(y);
        Self { x: x / n, y: y / n, force, chaleur }
    }

    /// Sa couleur, entre deux jetons.
    pub(crate) fn teinte(self, blanche: Couleur, doree: Couleur) -> [f32; 3] {
        let [r, v, b, _] = blanche.vers(doree, self.chaleur * 0.6).rvba(1.0);
        [r, v, b]
    }
}
