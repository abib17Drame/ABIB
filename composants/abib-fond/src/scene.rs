// SPDX-License-Identifier: GPL-3.0-or-later
//! Où sont les trois pièces, et qui les pousse (GOU-023, ADR-085). Rien ici ne connaît l'écran ni les images.
use std::time::Duration;

use abib_jetons::Ressort;
use abib_mouvement::{Mobile, Mouvements};

use crate::couches::PIECES;

/// Portée du pointeur et de la fenêtre qui passe, puis écart le plus grand. En parts de la hauteur de l'écran.
const PORTEE: f64 = 0.30;
/// Normal, puis vivant (GOU-008).
const ECART: f64 = 0.028;
const ECART_VIVANT: f64 = 0.048;
/// Une fenêtre pousse tant qu'elle bouge. Posée, elle cache : rien à écarter.
const PASSAGE: Duration = Duration::from_millis(260);
/// D'où viennent les pièces quand le logo se monte, en parts de la hauteur.
const DEPARTS: [(f64, f64); PIECES] = [(-0.55, 0.10), (0.0, -1.10), (0.55, -0.10)];
/// Une image en retard ne lance pas les ressorts d'un coup trop loin.
const PAS_MAX: Duration = Duration::from_millis(50);

pub(crate) type Boite = [f64; 4];

#[derive(Debug)]
struct Piece {
    boite: Boite,
    x: Mobile,
    y: Mobile,
    /// Où la personne l'a laissée.
    posee: (f64, f64),
}

#[derive(Debug)]
struct Prise {
    piece: usize,
    /// Du pointeur au déplacement de la pièce, pour qu'elle ne saute pas dans la main.
    decalage: (f64, f64),
}

#[derive(Debug)]
pub(crate) struct Scene {
    pieces: [Piece; PIECES],
    hauteur: f64,
    pointeur: Option<(f64, f64)>,
    prise: Option<Prise>,
    passage: Option<(Boite, Duration)>,
    /// De l'image d'avant à celle d'après, quand le thème, l'heure ou l'ambiance change.
    vague: Option<Mobile>,
    pub mouvements: Mouvements,
    pub vivant: bool,
}

const fn posee(valeur: f64, ressort: Ressort) -> Mobile {
    Mobile::pose(valeur, ressort)
}

impl Scene {
    pub(crate) fn nouvelle(boites: [Boite; PIECES], hauteur: f64, mouvements: Mouvements) -> Self {
        let piece = |boite| Piece {
            boite,
            x: posee(0.0, Ressort::Souple),
            y: posee(0.0, Ressort::Souple),
            posee: (0.0, 0.0),
        };
        Self {
            pieces: boites.map(piece),
            hauteur,
            pointeur: None,
            prise: None,
            passage: None,
            vague: None,
            mouvements,
            vivant: false,
        }
    }

    pub(crate) fn places(&self) -> [(f64, f64); PIECES] {
        self.pieces.each_ref().map(|p| (p.x.valeur(), p.y.valeur()))
    }

    /// Chaque pièce est chez elle : l'image finale de Blender suffit, telle quelle.
    pub(crate) fn chez_elles(&self) -> bool {
        self.places().iter().all(|(x, y)| x.abs() < f64::EPSILON && y.abs() < f64::EPSILON)
    }

    /// Où la personne a laissé les pièces.
    pub(crate) fn posees(&self) -> [(f64, f64); PIECES] {
        [0, 1, 2].map(|k| self.pieces.get(k).map_or((0.0, 0.0), |p| p.posee))
    }

    /// Plus rien ne bouge : aucune image à calculer (GOU-005).
    pub(crate) fn au_repos(&self) -> bool {
        self.vague.is_none()
            && self.passage.is_none()
            && self.pieces.iter().all(|p| p.x.au_repos() && p.y.au_repos())
    }

    pub(crate) fn vague(&self) -> Option<f64> {
        self.vague.map(|v| (v.valeur() / 1000.0).clamp(0.0, 1.0))
    }

    pub(crate) fn tient(&self) -> bool {
        self.prise.is_some()
    }

    fn vivante(&self) -> bool {
        self.mouvements == Mouvements::Vivants
    }

    pub(crate) fn pointer(&mut self, place: Option<(f64, f64)>) {
        self.pointeur = place.filter(|_| self.vivante());
        self.viser();
    }

    /// La personne attrape la pièce sous le pointeur.
    pub(crate) fn prendre(&mut self, piece: usize, (x, y): (f64, f64)) {
        if let Some(p) = self.pieces.get(piece).filter(|_| self.vivante()) {
            self.prise = Some(Prise { piece, decalage: (p.x.valeur() - x, p.y.valeur() - y) });
            self.pointer(Some((x, y)));
        }
    }

    /// Lâchée, la pièce reste où elle est. Le logo se remonte au prochain déverrouillage.
    pub(crate) fn lacher(&mut self) {
        self.prise = None;
        self.viser();
    }

    pub(crate) fn fenetre(&mut self, boite: Boite) {
        if self.vivante() {
            self.passage = Some((boite, Duration::ZERO));
            self.viser();
        }
    }

    /// Le logo se monte : chaque pièce arrive de son bord.
    pub(crate) fn monter(&mut self) {
        self.prise = None;
        let vivante = self.vivante();
        for (p, (dx, dy)) in self.pieces.iter_mut().zip(DEPARTS) {
            p.posee = (0.0, 0.0);
            let part = if vivante { self.hauteur } else { 0.0 };
            (p.x, p.y) = (posee(dx * part, Ressort::Vif), posee(dy * part, Ressort::Vif));
        }
        self.viser();
    }

    pub(crate) fn lancer_la_vague(&mut self) {
        if self.vivante() {
            let mut v = posee(0.0, Ressort::Ample);
            v.viser(1000.0, self.mouvements);
            self.vague = Some(v);
        }
    }

    /// Chaque pièce rejoint sa place, un peu poussée par ce qui passe.
    fn viser(&mut self) {
        let (portee, ecart) =
            (PORTEE * self.hauteur, if self.vivant { ECART_VIVANT } else { ECART } * self.hauteur);
        for (k, p) in self.pieces.iter_mut().enumerate() {
            let (mut x, mut y) = p.posee;
            if let Some(prise) = self.prise.as_ref().filter(|q| q.piece == k) {
                if let Some((px, py)) = self.pointeur {
                    p.posee = (px + prise.decalage.0, py + prise.decalage.1);
                    p.x.suivre(p.posee.0, 0.0);
                    p.y.suivre(p.posee.1, 0.0);
                }
                continue;
            }
            let ici = [p.boite[0] + x, p.boite[1] + y, p.boite[2] + x, p.boite[3] + y];
            let pousses = [self.pointeur.map(|(a, b)| [a, b, a, b]), self.passage.map(|(b, _)| b)];
            for poussee in pousses.into_iter().flatten() {
                let (dx, dy) = fuite(ici, poussee, portee);
                x += dx * ecart;
                y += dy * ecart;
            }
            p.x.viser(x, self.mouvements);
            p.y.viser(y, self.mouvements);
        }
    }

    pub(crate) fn avancer(&mut self, ecoule: Duration) {
        let ecoule = ecoule.min(PAS_MAX);
        if let Some((_, age)) = self.passage.as_mut() {
            *age += ecoule;
            if *age >= PASSAGE {
                self.passage = None;
                self.viser();
            }
        }
        for p in &mut self.pieces {
            p.x.avancer(ecoule);
            p.y.avancer(ecoule);
        }
        if let Some(v) = self.vague.as_mut() {
            v.avancer(ecoule);
            // Le ressort finit de se poser hors de l'écran : inutile de le regarder faire.
            if v.valeur() >= 995.0 || v.au_repos() {
                self.vague = None;
            }
        }
    }
}

/// Direction et force de la fuite, de 0 à 1 : nulle à la portée, entière au contact.
fn fuite(piece: Boite, autre: Boite, portee: f64) -> (f64, f64) {
    let milieu = |b: Boite| (f64::midpoint(b[0], b[2]), f64::midpoint(b[1], b[3]));
    let creux = |a0: f64, a1: f64, b0: f64, b1: f64| (b0 - a1).max(a0 - b1).max(0.0);
    let loin =
        creux(piece[0], piece[2], autre[0], autre[2]).hypot(creux(piece[1], piece[3], autre[1], autre[3]));
    let force = (1.0 - loin / portee.max(1.0)).max(0.0).powi(2);
    let ((px, py), (ax, ay)) = (milieu(piece), milieu(autre));
    let (dx, dy) = (px - ax, py - ay);
    let d = dx.hypot(dy).max(1.0);
    (dx / d * force, dy / d * force)
}

#[cfg(test)]
#[allow(clippy::indexing_slicing, clippy::float_cmp, reason = "essais")]
mod essais {
    use super::*;

    const BOITES: [Boite; 3] =
        [[300.0, 50.0, 500.0, 400.0], [520.0, 20.0, 600.0, 700.0], [620.0, 200.0, 820.0, 650.0]];

    fn scene() -> Scene {
        Scene::nouvelle(BOITES, 768.0, Mouvements::Vivants)
    }

    fn poser(s: &mut Scene) -> usize {
        let mut images = 0;
        while !s.au_repos() && images < 600 {
            s.avancer(Duration::from_millis(16));
            images += 1;
        }
        assert!(s.au_repos(), "la scène ne s'arrête jamais");
        images
    }

    #[test]
    fn gou_s4_rien_ne_se_calcule_au_repos() {
        let mut s = scene();
        assert!(s.au_repos() && s.chez_elles());
        s.pointer(Some((900.0, 400.0)));
        assert!(poser(&mut s) > 0);
        assert!(!s.chez_elles(), "un pointeur immobile garde la pièce écartée, sans calcul");
        s.pointer(None);
        poser(&mut s);
        assert!(s.chez_elles());
    }

    #[test]
    fn gou_023_une_piece_s_ecarte_un_peu_du_pointeur() {
        let mut s = scene();
        s.pointer(Some((840.0, 425.0)));
        poser(&mut s);
        let [gauche, _, droite] = s.places();
        assert!(droite.0 < -5.0 && droite.0 > -30.0, "{droite:?}");
        assert!(gauche.0.abs() < 1.0, "trop loin pour bouger : {gauche:?}");
    }

    #[test]
    fn gou_023_une_fenetre_pousse_en_passant_puis_plus_rien() {
        let mut s = scene();
        s.fenetre([830.0, 200.0, 1200.0, 600.0]);
        s.avancer(Duration::from_millis(16));
        s.avancer(Duration::from_millis(16));
        assert!(s.places()[2].0 < 0.0);
        poser(&mut s);
        assert!(s.chez_elles());
    }

    #[test]
    fn gou_023_une_piece_suit_la_main_et_reste_ou_on_la_laisse() {
        let mut s = scene();
        s.prendre(2, (700.0, 400.0));
        s.pointer(Some((650.0, 300.0)));
        assert_eq!(s.places()[2], (-50.0, -100.0), "sans retard");
        s.lacher();
        s.pointer(None);
        poser(&mut s);
        assert_eq!(s.places()[2], (-50.0, -100.0));
        s.monter();
        poser(&mut s);
        assert!(s.chez_elles(), "le logo se remonte entier");
    }

    #[test]
    fn gou_s9_reduire_les_mouvements_coupe_tout() {
        let mut s = Scene::nouvelle(BOITES, 768.0, Mouvements::Reduits);
        s.pointer(Some((840.0, 425.0)));
        s.fenetre([830.0, 200.0, 1200.0, 600.0]);
        s.prendre(2, (700.0, 400.0));
        s.pointer(Some((100.0, 100.0)));
        s.monter();
        s.lancer_la_vague();
        assert!(s.au_repos() && s.chez_elles() && s.vague().is_none());
    }

    #[test]
    fn gou_023_la_vague_et_le_montage_finissent_en_moins_de_deux_secondes() {
        let mut s = scene();
        s.lancer_la_vague();
        assert!(poser(&mut s) < 125);
        s.monter();
        assert!(!s.chez_elles());
        assert!(poser(&mut s) < 125);
    }
}
