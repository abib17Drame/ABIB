// SPDX-License-Identifier: GPL-3.0-or-later
//! Où est la matière. Toutes les longueurs sont comptées à la taille d'origine du texte.

/// À quelle distance deux formes commencent à se rejoindre.
const FUSION: f32 = 44.0;
/// Une goutte posée est détachée : il ne reste qu'un fil de matière au contact.
const FUSION_POSEE: f32 = 4.0;
/// La matière monte un peu contre les bords de l'écran, comme un liquide dans un verre.
const MENISQUE: (f32, f32) = (15.0, 16.0);
/// Sur quelle longueur une goutte pleine laisse la place à la bande.
const PASSAGE: f32 = 16.0;
/// La demi-largeur de la vague qui suit le pointeur.
const VAGUE: f32 = 82.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Goutte {
    pub x: f32,
    pub y: f32,
    pub l: f32,
    pub h: f32,
    pub rayon: f32,
    /// 0 : encore dans la bande. 1 : posée à sa place, détachée.
    pub levee: f32,
    /// Une fenêtre est derrière : son bord ne montre pas le fond (GOU-021). La bande garde le sien.
    pub pleine: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Scene {
    pub largeur: f32,
    pub hauteur: f32,
    /// La bande est au bord haut de l'écran, et les gouttes descendent.
    pub en_haut: bool,
    /// L'épaisseur de la bande.
    pub bande: f32,
    /// Où se soulève la surface, et de combien.
    pub vague: (f32, f32),
    pub goutte: Option<Goutte>,
}

fn union_douce(a: f32, b: f32, k: f32) -> f32 {
    let h = (k - (a - b).abs()).max(0.0) / k;
    a.min(b) - h * h * k * 0.25
}

impl Goutte {
    fn distance(&self, x: f32, y: f32) -> f32 {
        let (dl, dh) = (self.l / 2.0, self.h / 2.0);
        let r = self.rayon.min(dl).min(dh);
        let (qx, qy) = ((x - self.x - dl).abs() - dl + r, (y - self.y - dh).abs() - dh + r);
        qx.max(qy).min(0.0) + qx.max(0.0).hypot(qy.max(0.0)) - r
    }
}

impl Scene {
    /// L'épaisseur de la bande à cet endroit, et sa pente.
    pub(crate) fn surface(&self, x: f32) -> (f32, f32) {
        let menisque = |d: f32| MENISQUE.0 * (-d.max(0.0) / MENISQUE.1).exp();
        let (gauche, droite) = (menisque(x), menisque(self.largeur - x));
        let ecart = (x - self.vague.0) / VAGUE;
        let vague = self.vague.1 * (-ecart * ecart / 2.0).exp();
        (self.bande + vague + gauche + droite, (droite - gauche) / MENISQUE.1 - vague * ecart / VAGUE)
    }

    /// Négative dans la matière, positive dehors. `surface` : ce que rend [`Scene::surface`] pour ce `x`.
    pub(crate) fn distance_depuis(&self, (epaisseur, pente): (f32, f32), x: f32, y: f32) -> f32 {
        let depuis_le_bord = if self.en_haut { y } else { self.hauteur - y };
        let bande = (depuis_le_bord - epaisseur) / 1.0_f32.hypot(pente);
        self.goutte.map_or(bande, |g| {
            let k = FUSION_POSEE + (FUSION - FUSION_POSEE) * (1.0 - g.levee.clamp(0.0, 1.0).powi(3));
            union_douce(bande, g.distance(x, y), k)
        })
    }

    #[must_use]
    pub fn distance(&self, x: f32, y: f32) -> f32 {
        self.distance_depuis(self.surface(x), x, y)
    }

    /// Ce que le bord montre du fond, de 0 à 1 : rien autour d'une goutte pleine, sans couture là où elle rejoint la bande.
    pub(crate) fn vitre(&self, x: f32, y: f32) -> f32 {
        let Some(goutte) = self.goutte.filter(|g| g.pleine) else { return 1.0 };
        let bande = Self { goutte: None, ..*self }.distance(x, y);
        ((goutte.distance(x, y) - bande) / PASSAGE + 0.5).clamp(0.0, 1.0)
    }

    /// Vers où regarde le bord, à cet endroit.
    pub(crate) fn normale(&self, x: f32, y: f32) -> (f32, f32) {
        let ici = self.distance(x, y);
        let (dx, dy) = (self.distance(x + 0.5, y) - ici, self.distance(x, y + 0.5) - ici);
        let n = dx.hypot(dy).max(1e-4);
        (dx / n, dy / n)
    }
}
