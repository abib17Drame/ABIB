// SPDX-License-Identifier: MPL-2.0
//! Le Cran en relief, en tête de chaque fenêtre : le même objet et la même lumière que le bureau (ADR-024).
//!
//! La caméra vole d'une page à l'autre. Le ciel suit l'heure : aube, jour, soir, nuit.
use std::sync::LazyLock;
use std::time::Duration;

use abib_jetons::{Ambiance, Ressort};
use abib_mouvement::{Mobile, Mouvements};
use chrono::Timelike;
use cosmic::iced::advanced::image::Handle;

static IMAGES: LazyLock<[Handle; 4]> = LazyLock::new(|| {
    [
        Handle::from_bytes(include_bytes!("../decor/aube.jpg").as_slice()),
        Handle::from_bytes(include_bytes!("../decor/jour.jpg").as_slice()),
        Handle::from_bytes(include_bytes!("../decor/soir.jpg").as_slice()),
        Handle::from_bytes(include_bytes!("../decor/nuit.jpg").as_slice()),
    ]
});
/// La moitié des images : elles restent nettes à 200 %.
const TAILLE: (f64, f64) = (1200.0, 500.0);
/// Le bord gauche de l'objet dans l'image. Avant lui, un mur nu : la place du titre.
const OBJET: f64 = 555.0;

/// Place, hauteur et approche de la caméra. Une par page, puis on recommence.
const VUES: [(f64, f64, f64); 8] = [
    (1.0, 0.62, 1.0),
    (0.7, 0.05, 1.15),
    (1.0, 0.95, 1.3),
    (0.45, 0.4, 1.0),
    (1.0, 0.2, 1.35),
    (0.8, 0.8, 1.05),
    (0.6, 0.55, 1.4),
    (1.0, 0.35, 1.1),
];

pub(crate) struct Decor {
    x: Mobile,
    y: Mobile,
    zoom: Mobile,
    /// 0 l'aube, 1 le jour, 2 le soir, 3 la nuit.
    heure: Mobile,
}

fn heure(ambiance: Ambiance) -> f64 {
    let ici = chrono::Local::now().hour();
    match ambiance {
        Ambiance::Jour if (5..9).contains(&ici) => 0.0,
        Ambiance::Jour => 1.0,
        Ambiance::Nuit if (17..21).contains(&ici) => 2.0,
        Ambiance::Nuit => 3.0,
    }
}

fn vue(lieu: usize) -> (f64, f64, f64) {
    VUES.get(lieu % VUES.len()).copied().unwrap_or((1.0, 0.5, 1.0))
}

impl Decor {
    pub(crate) fn pose(lieu: usize, ambiance: Ambiance) -> Self {
        let ((x, y, zoom), heure) = (vue(lieu), heure(ambiance));
        let mobile = |v| Mobile::pose(v, Ressort::Ample);
        Self { x: mobile(x), y: mobile(y), zoom: mobile(zoom * 1.12), heure: mobile(heure) }
    }

    pub(crate) fn viser(
        &mut self,
        lieu: usize,
        ambiance: Ambiance,
        ciel: Option<f64>,
        mouvements: Mouvements,
    ) {
        let (x, y, zoom) = vue(lieu);
        self.x.viser(x, mouvements);
        self.y.viser(y, mouvements);
        self.zoom.viser(zoom, mouvements);
        self.heure.viser(ciel.unwrap_or_else(|| heure(ambiance)), mouvements);
    }

    pub(crate) fn au_repos(&self) -> bool {
        [&self.x, &self.y, &self.zoom, &self.heure].iter().all(|m| m.au_repos())
    }

    pub(crate) fn avancer(&mut self, ecoule: Duration) {
        for m in [&mut self.x, &mut self.y, &mut self.zoom, &mut self.heure] {
            m.avancer(ecoule);
        }
    }

    /// Où poser l'image entière pour remplir un bandeau de cette taille.
    pub(crate) fn cadre(&self, large: f64, haut: f64) -> (f64, f64, f64, f64) {
        let echelle = (large / (TAILLE.0 - 40.0)).max(0.64) * self.zoom.valeur();
        let (l, h) = (TAILLE.0 * echelle, TAILLE.1 * echelle);
        // Le titre garde les 57 % de gauche.
        let max = (l - large).min(OBJET * echelle - large * 0.57).max(0.0);
        let x = (max * self.x.valeur()).clamp(0.0, l - large);
        let y = ((h - haut) * self.y.valeur()).clamp(0.0, (h - haut).max(0.0));
        (-x, -y, l, h)
    }

    /// Le premier ciel est déjà là : la fenêtre ne s'ouvre pas sur un éclair de jour.
    pub(crate) fn poser_ciel(&mut self, ciel: Option<f64>) {
        if let Some(ciel) = ciel {
            self.heure = Mobile::pose(ciel, Ressort::Souple);
        }
    }

    /// Plein écran : tout le décor, sans place à garder pour un titre.
    pub(crate) fn plein(&self, large: f64, haut: f64) -> (f64, f64, f64, f64) {
        let echelle = (large / TAILLE.0).max(haut / TAILLE.1) * (0.96 + 0.1 * self.zoom.valeur()).max(1.0);
        let (l, h) = (TAILLE.0 * echelle, TAILLE.1 * echelle);
        (-(l - large) * self.x.valeur().clamp(0.0, 1.0), -(h - haut) * self.y.valeur().clamp(0.0, 1.0), l, h)
    }

    /// Largeur du mur nu, à gauche de l'objet : le titre s'y tient.
    pub(crate) fn mur(&self, large: f64, haut: f64) -> f64 {
        let (x, _, l, _) = self.cadre(large, haut);
        OBJET * l / TAILLE.0 + x
    }

    /// Les deux lumières à fondre, et la part de la seconde.
    pub(crate) fn lumieres(&self) -> (&'static Handle, Option<(&'static Handle, f64)>) {
        let [aube, jour, soir, nuit] = &*IMAGES;
        let h = self.heure.valeur().clamp(0.0, 3.0);
        let (avant, apres, part) = match h {
            h if h < 1.0 => (aube, jour, h),
            h if h < 2.0 => (jour, soir, h - 1.0),
            h => (soir, nuit, h - 2.0),
        };
        match part {
            p if p < 0.004 => (avant, None),
            p if p > 0.996 => (apres, None),
            p => (avant, Some((apres, p))),
        }
    }
}

#[cfg(test)]
mod essais {
    use super::*;

    #[test]
    fn le_decor_remplit_toujours_le_bandeau_et_laisse_la_place_du_titre() {
        for lieu in 0..VUES.len() {
            let decor = Decor::pose(lieu, Ambiance::Jour);
            for (large, haut) in [(520.0, 44.0), (634.0, 168.0), (1140.0, 168.0), (2560.0, 168.0)] {
                let (x, y, l, h) = decor.cadre(large, haut);
                assert!(x <= 0.0 && y <= 0.0 && x + l >= large - 0.5 && y + h >= haut, "{lieu} {large}");
                assert!(decor.mur(large, haut) >= large * 0.4, "{lieu} {large}");
            }
        }
    }
}
