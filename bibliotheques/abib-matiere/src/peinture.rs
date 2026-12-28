// SPDX-License-Identifier: GPL-3.0-or-later
//! Les pixels de la matière. Le milieu est un aplat, le bord courbe le fond et reçoit la lumière.
use abib_jetons::{Contraste, Couleur, Matiere, Palette};

use crate::forme::Scene;
use crate::lumiere::Lumiere;

/// La largeur du bord qui courbe et qui brille. Aucun texte ne s'y pose.
pub const LISERE: f32 = 14.0;
/// Jusqu'où va l'ombre.
pub const OMBRE: f32 = 24.0;
/// De combien le bord va chercher le fond, au plus fort.
const COURBURE: f32 = 26.0;
/// Le filet du contraste élevé (GOU-012).
const FILET: f32 = 2.0;

/// L'image derrière la surface, à la taille des vrais pixels.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Fond {
    pub l: usize,
    pub h: usize,
    /// Rouge, vert, bleu, ligne par ligne.
    pub rvb: Vec<u8>,
}

impl Fond {
    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "borné par la taille de l'image"
    )]
    fn point(&self, x: usize, y: usize) -> [f32; 3] {
        let i = (y.min(self.h.saturating_sub(1)) * self.l + x.min(self.l.saturating_sub(1))) * 3;
        match self.rvb.get(i..i + 3) {
            Some(&[r, v, b]) => [r, v, b].map(|c| f32::from(c) / 255.0),
            _ => [0.0; 3],
        }
    }

    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "jamais négatif")]
    fn lire(&self, x: f32, y: f32) -> [f32; 3] {
        let (x, y) = (x.max(0.0), y.max(0.0));
        let (ex, ey) = (x as usize, y as usize);
        let haut = meler(self.point(ex, ey), self.point(ex + 1, ey), x.fract());
        meler(haut, meler(self.point(ex, ey + 1), self.point(ex + 1, ey + 1), x.fract()), y.fract())
    }
}

/// Ce que la personne a choisi, et la lumière du moment.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Habit {
    pub palette: Palette,
    pub contraste: Contraste,
    pub matiere: Matiere,
    pub lumiere: Lumiere,
    /// Faux quand la machine peine : le bord garde sa forme, sa courbure et son filet (GOU-004, GOU-017).
    pub reflets: bool,
}

/// Le morceau à peindre, en vrais pixels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Zone {
    pub x: usize,
    pub y: usize,
    pub l: usize,
    pub h: usize,
}

fn meler(a: [f32; 3], b: [f32; 3], part: f32) -> [f32; 3] {
    let ([r, v, b_], [r2, v2, b2]) = (a, b);
    [r + (r2 - r) * part, v + (v2 - v) * part, b_ + (b2 - b_) * part]
}

fn clair(c: Couleur) -> [f32; 3] {
    let [r, v, b, _] = c.rvba(1.0);
    [r, v, b]
}

/// Irisation du bord, puis métal : la signature de chaque ambiance.
const fn caractere(matiere: Matiere) -> (f32, f32) {
    match matiere {
        Matiere::Huile => (0.34, 0.25),
        Matiere::Nacre => (0.40, 0.15),
        Matiere::Braise => (0.34, 0.20),
        Matiere::Abysse => (0.34, 0.18),
        Matiere::Mercure => (0.24, 0.90),
        Matiere::Sahel => (0.28, 0.08),
        _ => (0.20, 0.12),
    }
}

struct Peintre<'a> {
    scene: &'a Scene,
    habit: &'a Habit,
    fond: Option<&'a Fond>,
    /// Vrais pixels par unité.
    echelle: f32,
    plan: [f32; 3],
    eclat: [f32; 3],
    reflets: ([f32; 3], [f32; 3]),
    ombre: [f32; 3],
}

impl Peintre<'_> {
    /// La couleur à `t` unités du bord, vers l'intérieur.
    fn bord(&self, x: f32, y: f32, t: f32) -> [f32; 3] {
        let part = (t / LISERE).clamp(0.0, 1.0);
        let (nx, ny) = self.scene.normale(x, y);
        let creux = (1.0 - part).powi(2);
        let calme = part * part * (3.0 - 2.0 * part);
        let mut c = self.plan;
        if let Some(fond) = self.fond {
            // Près du bord, le rayon part loin vers l'intérieur : le fond s'y voit replié, sans flou (GOU-021).
            let loin = COURBURE * creux;
            let vu = fond.lire((x - nx * loin) * self.echelle, (y - ny * loin) * self.echelle);
            c = meler(self.plan, meler(meler(vu, self.plan, 0.22), self.plan, calme), self.scene.vitre(x, y));
        }
        let l = self.habit.lumiere;
        let face = nx * l.x + ny * l.y;
        if self.habit.reflets {
            let (irisation, metal) = caractere(self.habit.matiere);
            let onde = 0.5 + 0.5 * (x * 0.011 + nx * 1.6 + t * 0.12).sin();
            c = meler(c, meler(self.reflets.0, self.reflets.1, onde), irisation * creux);
            let bandes = (t * 0.62 + nx * 2.0 + x * 0.004).sin().max(0.0).powi(3);
            c = meler(c, self.eclat, metal * 0.42 * bandes * creux * (0.35 + 0.65 * face.max(0.0)));
        }
        // La tranche : un filet net face à la lumière, un rappel très pâle en face.
        let filet = (-(t - 1.4).powi(2) / 1.8).exp();
        let large = (-t / 4.5).exp();
        let recu = face.max(0.0).powf(1.4) * (0.62 * filet + 0.16 * large) + (-face).max(0.0) * 0.14 * filet;
        meler(c, self.eclat, (recu * l.force).min(1.0))
    }

    /// Couleur et opacité d'un pixel.
    fn point(&self, surface: (f32, f32), x: f32, y: f32) -> ([f32; 3], f32) {
        let d = self.scene.distance_depuis(surface, x, y);
        if d > OMBRE {
            return ([0.0; 3], 0.0);
        }
        let dedans = (0.5 - d * self.echelle).clamp(0.0, 1.0);
        if self.habit.contraste == Contraste::Eleve {
            let c = if d > -FILET { clair(self.habit.palette.barre_texte) } else { self.plan };
            return (c, dedans);
        }
        let ombre =
            if d > -1.0 { 0.30 * (-d.max(0.0) / 7.0).exp() * (1.0 - d.max(0.0) / OMBRE) } else { 0.0 };
        if dedans <= 0.0 {
            return (self.ombre, ombre);
        }
        let c = if d < -LISERE { self.plan } else { self.bord(x, y, -d) };
        if dedans >= 1.0 {
            return (c, 1.0);
        }
        let dessous = ombre * (1.0 - dedans);
        let total = dedans + dessous;
        (meler(self.ombre, c, dedans / total), total)
    }
}

/// Peint `zone` en rouge, vert, bleu, opacité. `echelle` : vrais pixels par unité de la scène.
///
/// Sans `fond`, le bord reste plein : une fenêtre est derrière, ou l'image n'est pas encore lue.
#[allow(
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "des pixels d'écran et des composantes bornées à un octet"
)]
#[must_use]
pub fn peindre(scene: &Scene, habit: &Habit, fond: Option<&Fond>, zone: Zone, echelle: f32) -> Vec<u8> {
    let p = &habit.palette;
    let reflets = habit.matiere.reflets();
    let peintre = Peintre {
        scene,
        habit,
        fond,
        echelle,
        plan: clair(p.barre),
        eclat: habit.lumiere.teinte(p.eclat, p.ici),
        reflets: (clair(reflets.c1), clair(reflets.c2)),
        ombre: clair(p.ombre),
    };
    let unite = |n: usize| (n as f32 + 0.5) / echelle;
    let octet = |c: f32| (c.clamp(0.0, 1.0) * 255.0).round() as u8;
    let surfaces: Vec<_> =
        (0..zone.l).map(|i| (unite(zone.x + i), scene.surface(unite(zone.x + i)))).collect();
    let mut pixels = Vec::with_capacity(zone.l * zone.h * 4);
    for j in 0..zone.h {
        let y = unite(zone.y + j);
        for (x, surface) in &surfaces {
            let ([r, v, b], a) = peintre.point(*surface, *x, y);
            pixels.extend([octet(r), octet(v), octet(b), octet(a)]);
        }
    }
    pixels
}
