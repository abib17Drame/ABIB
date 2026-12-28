// SPDX-License-Identifier: GPL-3.0-or-later
//! Les couches calculées dans Blender, et leur assemblage (GOU-020, ADR-085). Rien ici ne connaît l'écran.
use std::path::Path;
use std::sync::LazyLock;

use image::imageops::{FilterType, crop_imm, resize};
use image::{ImageError, RgbImage};

pub(crate) const PIECES: usize = 3;
/// Au-dessus, l'image d'origine n'a plus de détail : l'écran agrandit lui-même.
pub(crate) const LARGEUR_MAX: u32 = 2560;

/// D'une composante sRVB à la lumière, de 0 à 1.
static LUMIERE: LazyLock<Vec<f32>> = LazyLock::new(|| {
    (0..256_u16)
        .map(|v| {
            let c = f32::from(v) / 255.0;
            if c <= 0.040_45 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }
        })
        .collect()
});
/// Le retour, en 4096 pas : assez fin pour les noirs.
static COMPOSANTE: LazyLock<Vec<u8>> = LazyLock::new(|| {
    (0..4096_u16)
        .map(|v| {
            let l = f32::from(v) / 4095.0;
            octet(255.0 * if l <= 0.003_130_8 { l * 12.92 } else { 1.055 * l.powf(1.0 / 2.4) - 0.055 })
        })
        .collect()
});

#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "borné entre 0 et 255")]
fn octet(v: f32) -> u8 {
    v.round().clamp(0.0, 255.0) as u8
}

fn lumiere(v: u8) -> f32 {
    LUMIERE.get(usize::from(v)).copied().unwrap_or(0.0)
}

#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "borné entre 0 et 4095")]
fn composante(l: f32) -> u8 {
    COMPOSANTE.get((l.clamp(0.0, 1.0) * 4095.0).round() as usize).copied().unwrap_or(255)
}

/// La base et ce que la couleur de la personne y ajoute. Le même calcul que la lumière : aucun disque terne ou sali.
pub(crate) fn teinter(base: &RgbImage, teinte: &RgbImage, couleur: [u8; 3]) -> RgbImage {
    let mut finale = base.clone();
    let couleur = couleur.map(lumiere);
    for (sortie, ajout) in finale.pixels_mut().zip(teinte.pixels()) {
        for ((c, a), k) in sortie.0.iter_mut().zip(ajout.0).zip(couleur) {
            if a > 0 {
                *c = composante(k.mul_add(lumiere(a), lumiere(*c)));
            }
        }
    }
    finale
}

/// `a` à `part` du chemin vers `b` : entre deux heures, la lumière avance par petits pas.
pub(crate) fn meler(mut a: RgbImage, b: &RgbImage, part: f32) -> RgbImage {
    for (x, y) in a.iter_mut().zip(b.iter()) {
        *x = octet((f32::from(*y) - f32::from(*x)).mul_add(part, f32::from(*x)));
    }
    a
}

pub(crate) fn ouvrir(chemin: &Path) -> Result<RgbImage, ImageError> {
    Ok(image::ImageReader::open(chemin)?.with_guessed_format()?.decode()?.into_rgb8())
}

/// Coupe au format de l'écran puis met à sa taille, sans jamais étirer.
pub(crate) fn cadrer(image: &RgbImage, largeur: u32, hauteur: u32) -> RgbImage {
    let (l, h) = image.dimensions();
    let (l64, h64) = (u64::from(l), u64::from(h));
    let borner = |v: u64, max: u32| u32::try_from(v).unwrap_or(max).clamp(1, max.max(1));
    let cl = borner(h64 * u64::from(largeur) / u64::from(hauteur.max(1)), l);
    let ch = borner(l64 * u64::from(hauteur) / u64::from(largeur.max(1)), h);
    let coupe = crop_imm(image, (l - cl) / 2, (h - ch) / 2, cl, ch);
    if (cl, ch) == (largeur, hauteur) {
        coupe.to_image()
    } else {
        resize(&*coupe, largeur, hauteur, FilterType::Triangle)
    }
}

/// Une image prête à afficher : un entier par point, 0xAARRVVBB.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Plan {
    pub largeur: usize,
    pub hauteur: usize,
    pub points: Vec<u32>,
}

impl Plan {
    pub(crate) fn de(image: &RgbImage) -> Self {
        let points = image.pixels().map(|p| u32::from_be_bytes([255, p.0[0], p.0[1], p.0[2]])).collect();
        Self { largeur: image.width() as usize, hauteur: image.height() as usize, points }
    }

    pub(crate) fn image(&self) -> RgbImage {
        let taille = |n: usize| u32::try_from(n).unwrap_or(0);
        let mut image = RgbImage::new(taille(self.largeur), taille(self.hauteur));
        for (s, p) in image.pixels_mut().zip(&self.points) {
            let [_, r, v, b] = p.to_be_bytes();
            s.0 = [r, v, b];
        }
        image
    }

    fn ligne(&self, y: usize) -> &[u32] {
        self.points.get(y * self.largeur..(y + 1) * self.largeur).unwrap_or(&[])
    }
}

/// Une pièce du logo avec son pied, son ombre et son onde, déjà multipliés par leur part.
#[derive(Debug)]
struct Piece {
    x: usize,
    y: usize,
    plan: Plan,
    /// Ce qui s'efface quand la pièce s'éloigne : l'onde coupée par le bord de l'image y montrerait une ligne droite.
    coupe: Vec<u8>,
}

#[derive(Debug)]
pub(crate) struct Couches {
    pub finale: Plan,
    decor: Plan,
    pieces: Vec<Piece>,
    /// À quelle pièce appartient chaque point : 0 au bain, puis 1 à 3.
    prises: Vec<u8>,
    /// Boîte de chaque pièce, dans l'image : gauche, haut, droite, bas.
    pub boites: [[f64; 4]; PIECES],
}

#[allow(clippy::cast_precision_loss, reason = "des tailles d'écran")]
fn reel(v: usize) -> f64 {
    v as f64
}

impl Couches {
    /// `pieces` et `ombres` portent une pièce par canal, déjà à la taille de l'écran.
    pub(crate) fn assembler(
        finale: &RgbImage,
        decor: &RgbImage,
        pieces: &RgbImage,
        ombres: &RgbImage,
    ) -> Self {
        let largeur = finale.width() as usize;
        let mut boites = [[f64::MAX, f64::MAX, 0.0, 0.0]; PIECES];
        let mut prises = Vec::with_capacity(finale.pixels().len());
        for (i, p) in pieces.pixels().enumerate() {
            let k = p.0.iter().position(|v| *v > 127);
            if let Some(b) = k.and_then(|k| boites.get_mut(k)) {
                let (x, y) = (reel(i % largeur), reel(i / largeur));
                *b = [b[0].min(x), b[1].min(y), b[2].max(x), b[3].max(y)];
            }
            prises.push(k.and_then(|k| u8::try_from(k + 1).ok()).unwrap_or(0));
        }
        let decoupees = (0..PIECES).map(|k| Piece::decouper(finale, pieces, ombres, k)).collect();
        Self { finale: Plan::de(finale), decor: Plan::de(decor), pieces: decoupees, prises, boites }
    }

    /// La pièce sous un point de l'écran, compte tenu de son déplacement.
    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "vérifié positif et dans l'image"
    )]
    pub(crate) fn sous(&self, x: f64, y: f64, places: &[(f64, f64); PIECES]) -> Option<usize> {
        (0..PIECES).rev().find(|k| {
            let Some((dx, dy)) = places.get(*k) else { return false };
            let (px, py) = (x - dx, y - dy);
            let dedans =
                px >= 0.0 && py >= 0.0 && px < reel(self.finale.largeur) && py < reel(self.finale.hauteur);
            dedans
                && self.prises.get(py as usize * self.finale.largeur + px as usize).copied()
                    == u8::try_from(k + 1).ok()
        })
    }

    /// L'assemblage du moment, gardé en une image : la vague part d'elle.
    pub(crate) fn figer(&self, places: &[(f64, f64); PIECES]) -> Plan {
        let mut octets = vec![0; self.finale.points.len() * 4];
        self.peindre(&mut octets, places);
        let points = octets.as_chunks().0.iter().map(|c| u32::from_ne_bytes(*c)).collect();
        Plan { points, ..self.finale }
    }

    /// Le décor, puis chaque pièce à sa place. Au repos chez elles, elles redonnent l'image finale au niveau près.
    pub(crate) fn peindre(&self, sortie: &mut [u8], places: &[(f64, f64); PIECES]) {
        en_bandes(sortie, self.finale.largeur, self.finale.hauteur, |y, ligne| {
            let decor = self.decor.ligne(y);
            // Ce que les pièces posent, et la part du décor qu'elles cachent.
            let mut pose = vec![0_u32; decor.len()];
            for (piece, place) in self.pieces.iter().zip(places) {
                piece.poser(&mut pose, y, *place);
            }
            for ((s, d), p) in ligne.as_chunks_mut().0.iter_mut().zip(decor).zip(&pose) {
                let couvert = p >> 24;
                let v = if couvert == 255 { *p } else { ajouter(*p, part(*d, 255 - couvert)) };
                *s = (v | 0xFF00_0000).to_ne_bytes();
            }
        });
    }
}

impl Piece {
    fn decouper(finale: &RgbImage, pieces: &RgbImage, ombres: &RgbImage, canal: usize) -> Self {
        let largeur = finale.width() as usize;
        let hauteur = finale.height() as usize;
        let part_de = |p: &image::Rgb<u8>| p.0.get(canal).copied().unwrap_or(0);
        let (mut x0, mut y0, mut x1, mut y1) = (usize::MAX, usize::MAX, 0, 0);
        for (i, _) in ombres.pixels().enumerate().filter(|(_, p)| part_de(p) > 0) {
            let (x, y) = (i % largeur, i / largeur);
            (x0, y0, x1, y1) = (x0.min(x), y0.min(y), x1.max(x + 1), y1.max(y + 1));
        }
        if x0 >= x1 {
            return Self { x: 0, y: 0, plan: Plan::default(), coupe: Vec::new() };
        }
        let (l, h) = (x1 - x0, y1 - y0);
        let mut points = Vec::with_capacity(l * h);
        let mut coupe = Vec::with_capacity(l * h);
        for (i, ((p, o), corps)) in finale.pixels().zip(ombres.pixels()).zip(pieces.pixels()).enumerate() {
            let (x, y) = (i % largeur, i / largeur);
            if (x0..x1).contains(&x) && (y0..y1).contains(&y) {
                points.push(part(u32::from_be_bytes([255, p.0[0], p.0[1], p.0[2]]), u32::from(part_de(o))));
                let bord = x.min(y).min(largeur - 1 - x).min(hauteur - 1 - y);
                coupe.push(if part_de(corps) > 0 { 0 } else { effacement(bord, hauteur, part_de(o)) });
            }
        }
        Self { x: x0, y: y0, plan: Plan { largeur: l, hauteur: h, points }, coupe }
    }

    /// Pose une rangée. Le déplacement garde sa fraction de point : sans elle, une pièce lente avancerait par à-coups.
    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_possible_wrap,
        clippy::cast_sign_loss,
        reason = "des places à l'écran, bornées avant usage"
    )]
    fn poser(&self, pose: &mut [u32], y: usize, (dx, dy): (f64, f64)) {
        let (ex, ey) = (dx.floor(), dy.floor());
        let (fx, fy) = (((dx - ex) * 256.0) as u32, ((dy - ey) * 256.0) as u32);
        let rang = y as i64 - self.y as i64 - ey as i64;
        let vide: &[u32] = &[];
        let ligne = |r: i64| {
            usize::try_from(r).ok().filter(|r| *r < self.plan.hauteur).map_or(vide, |r| self.plan.ligne(r))
        };
        let (haut, bas) = (ligne(rang - 1), ligne(rang));
        if haut.is_empty() && bas.is_empty() {
            return;
        }
        let debut = self.x as i64 + ex as i64;
        let un = |l: &[u32], x: i64| usize::try_from(x).ok().and_then(|x| l.get(x)).copied().unwrap_or(0);
        let de = debut.clamp(0, pose.len() as i64) as usize;
        let a = (debut + self.plan.largeur as i64 + 1).clamp(0, pose.len() as i64) as usize;
        // Chez elle, une pièce garde tout : l'image finale revient au niveau près.
        let loin = (dx.hypot(dy) * CHEMIN).min(255.0) as u32;
        let coupe = usize::try_from(rang)
            .ok()
            .and_then(|r| self.coupe.get(r * self.plan.largeur..(r + 1) * self.plan.largeur))
            .unwrap_or(&[]);
        for (x, p) in pose.iter_mut().enumerate().take(a).skip(de) {
            let ici = x as i64 - debut;
            let lu = if fx == 0 && fy == 0 {
                un(bas, ici)
            } else {
                let h = entre(un(haut, ici - 1), un(haut, ici), 256 - fx);
                entre(h, entre(un(bas, ici - 1), un(bas, ici), 256 - fx), 256 - fy)
            };
            let retire = usize::try_from(ici)
                .ok()
                .and_then(|i| coupe.get(i))
                .map_or(0, |c| u32::from(*c) * loin / 255);
            let lu = if retire == 0 { lu } else { part(lu, 255 - retire) };
            if lu != 0 {
                *p = superposer(*p, lu);
            }
        }
    }
}

/// Une onde coupée a tout à fait disparu de son bord après 64 points de chemin.
const CHEMIN: f64 = 4.0;

/// Ce qu'un point perd, sur 255, à cette distance du bord. L'onde légère s'efface de loin, le pied de la pièce au dernier moment.
#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss,
    reason = "borné entre 0 et 255, des tailles d'écran"
)]
fn effacement(bord: usize, hauteur: usize, poids: u8) -> u8 {
    let large = hauteur as f32 * 0.16_f32.mul_add(1.0 - f32::from(poids) / 255.0, 0.012);
    let reste = (1.0 - bord as f32 / large).clamp(0.0, 1.0);
    (reste * reste * 2.0_f32.mul_add(-reste, 3.0) * 255.0) as u8
}

/// Deux parts s'ajoutent tant qu'elles tiennent dans un point : c'est ce qui rend l'image finale au repos.
/// Au-delà, la pièce du dessus cache l'autre.
fn superposer(dessous: u32, dessus: u32) -> u32 {
    let (a, b) = (dessous >> 24, dessus >> 24);
    if a + b <= 255 {
        return ajouter(dessous, dessus);
    }
    ajouter(part(dessous, (255 - b) * 255 / a.max(1)), dessus)
}

/// Un point multiplié par `v` sur 255, deux canaux à la fois.
fn part(p: u32, v: u32) -> u32 {
    let moitie = |c: u32| {
        let t = c * v + 0x0080_0080;
        ((t + ((t >> 8) & 0x00FF_00FF)) >> 8) & 0x00FF_00FF
    };
    moitie(p & 0x00FF_00FF) | (moitie((p >> 8) & 0x00FF_00FF) << 8)
}

/// `a` à `f` sur 256 du chemin vers `b`.
fn entre(a: u32, b: u32, f: u32) -> u32 {
    let moitie = |a: u32, b: u32| ((a * (256 - f) + b * f) >> 8) & 0x00FF_00FF;
    moitie(a & 0x00FF_00FF, b & 0x00FF_00FF) | (moitie((a >> 8) & 0x00FF_00FF, (b >> 8) & 0x00FF_00FF) << 8)
}

/// Une somme par canal, qui s'arrête à 255 : l'arrondi peut dépasser d'un niveau.
fn ajouter(a: u32, b: u32) -> u32 {
    let [aa, ar, av, ab] = a.to_be_bytes();
    let [ba, br, bv, bb] = b.to_be_bytes();
    u32::from_be_bytes([
        aa.saturating_add(ba),
        ar.saturating_add(br),
        av.saturating_add(bv),
        ab.saturating_add(bb),
    ])
}

/// La vague qui traverse l'écran entre clair et sombre. `front` va de 0 à 1.
#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_possible_wrap,
    reason = "des places à l'écran, bornées"
)]
pub(crate) fn vague(sortie: &mut [u8], avant: &Plan, apres: &Plan, front: f32) {
    let (l, h) = (avant.largeur as f32, avant.hauteur as f32);
    let (large, houle) = (l * 0.10, l * 0.05);
    en_bandes(sortie, avant.largeur, avant.hauteur, |y, ligne| {
        let v = y as f32 / h;
        let bord =
            front * (l + 2.0 * (large + houle)) - large - houle + houle * (v * 5.0 + front * 4.0).sin();
        let (a, b) = (avant.ligne(y), apres.ligne(y));
        for (x, s) in ligne.as_chunks_mut().0.iter_mut().enumerate() {
            let loin = (x as f32 - bord) / large;
            let p = if loin <= -1.0 {
                b.get(x).copied().unwrap_or(0)
            } else if loin >= 1.0 {
                a.get(x).copied().unwrap_or(0)
            } else {
                // La crête courbe les deux images, comme une goutte, puis passe de l'une à l'autre.
                let creux = (1.0 - loin * loin) * loin * large * 0.55;
                let lu = |i: &[u32]| {
                    i.get((x as i64 + creux as i64).clamp(0, i.len() as i64 - 1).max(0) as usize)
                        .copied()
                        .unwrap_or(0)
                };
                let t = 0.5 - 0.5 * loin;
                entre(lu(a), lu(b), (t * t * (3.0 - 2.0 * t) * 256.0) as u32)
            };
            *s = (p | 0xFF00_0000).to_ne_bytes();
        }
    });
}

pub(crate) fn recopier(sortie: &mut [u8], plan: &Plan) {
    for (s, p) in sortie.as_chunks_mut().0.iter_mut().zip(&plan.points) {
        *s = p.to_ne_bytes();
    }
}

/// Partage l'écran entre quatre fils au plus. Ils n'existent que le temps d'une image.
fn en_bandes(sortie: &mut [u8], largeur: usize, hauteur: usize, faire: impl Fn(usize, &mut [u8]) + Sync) {
    if largeur == 0 || hauteur == 0 {
        return;
    }
    let fils = std::thread::available_parallelism().map_or(1, usize::from).clamp(1, 4);
    let rangs = hauteur.div_ceil(fils);
    let faire = &faire;
    std::thread::scope(|s| {
        for (n, bande) in sortie.chunks_mut(rangs * largeur * 4).enumerate() {
            s.spawn(move || {
                for (y, ligne) in bande.chunks_exact_mut(largeur * 4).enumerate() {
                    faire(n * rangs + y, ligne);
                }
            });
        }
    });
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::indexing_slicing, reason = "essais")]
mod essais {
    use super::*;
    use image::Rgb;

    fn couches() -> Couches {
        let finale = RgbImage::from_fn(60, 20, |x, y| Rgb([(x * 4) as u8, (y * 12) as u8, 90]));
        let decor = RgbImage::from_pixel(60, 20, Rgb([10, 20, 30]));
        // Trois pièces de 20 points, qui se partagent leurs bords.
        let ombres = RgbImage::from_fn(60, 20, |x, _| match x {
            19 => Rgb([128, 127, 0]),
            39 => Rgb([0, 100, 155]),
            0..19 => Rgb([255, 0, 0]),
            20..39 => Rgb([0, 255, 0]),
            _ => Rgb([0, 0, 255]),
        });
        let pieces = RgbImage::from_fn(60, 20, |x, _| {
            let mut p = [0; 3];
            if x % 20 > 4 && x % 20 < 15 {
                p[(x / 20) as usize] = 255;
            }
            Rgb(p)
        });
        Couches::assembler(&finale, &decor, &pieces, &ombres)
    }

    fn lu(sortie: &[u8], i: usize) -> u32 {
        u32::from_ne_bytes(sortie[i * 4..i * 4 + 4].try_into().unwrap())
    }

    #[test]
    fn gou_020_au_repos_les_couches_redonnent_l_image_finale() {
        let c = couches();
        let mut s = vec![0; 60 * 20 * 4];
        c.peindre(&mut s, &[(0.0, 0.0); 3]);
        for (i, voulu) in c.finale.points.iter().enumerate() {
            for (a, b) in lu(&s, i).to_be_bytes().into_iter().zip(voulu.to_be_bytes()) {
                assert!(a.abs_diff(b) <= 1, "point {i} : {a} et {b}");
            }
        }
    }

    #[test]
    fn gou_020_une_piece_deplacee_decouvre_le_decor_et_se_prend_ou_elle_est() {
        let c = couches();
        let places = [(0.0, 0.0), (0.0, 0.0), (0.0, 12.0)];
        let mut s = vec![0; 60 * 20 * 4];
        c.peindre(&mut s, &places);
        assert_eq!(lu(&s, 50), 0xFF0A_141E, "le bain, là où la pièce était");
        assert_eq!(lu(&s, 12 * 60 + 50), c.finale.points[50]);
        assert_eq!(c.sous(50.0, 1.0, &places), None);
        assert_eq!(c.sous(50.0, 13.0, &places), Some(2));
        assert_eq!(c.sous(10.0, 5.0, &places), Some(0));
        assert_eq!(c.boites[1], [25.0, 0.0, 34.0, 19.0]);
    }

    #[test]
    fn gou_020_un_demi_point_reste_entre_ses_deux_voisins() {
        let c = couches();
        let mut s = vec![0; 60 * 20 * 4];
        c.peindre(&mut s, &[(0.5, 0.0), (0.0, 0.0), (0.0, 0.0)]);
        let [_, r, ..] = lu(&s, 5 * 60 + 10).to_be_bytes();
        assert!((36..=40).contains(&r), "{r}");
    }

    #[test]
    fn gou_020_une_onde_coupee_par_le_bord_s_efface_en_s_eloignant() {
        let plein = |v: [u8; 3]| RgbImage::from_pixel(60, 100, Rgb(v));
        let c = Couches::assembler(&plein([200; 3]), &plein([0; 3]), &plein([0; 3]), &plein([100, 0, 0]));
        let mut s = vec![0; 60 * 100 * 4];
        let rouge = |s: &[u8], y: usize| lu(s, y * 60 + 30).to_be_bytes()[1];
        c.peindre(&mut s, &[(0.0, 0.0); 3]);
        assert_eq!(rouge(&s, 0), 78);
        c.peindre(&mut s, &[(0.0, 64.0), (0.0, 0.0), (0.0, 0.0)]);
        assert_eq!((rouge(&s, 63), rouge(&s, 64)), (0, 0), "aucune ligne au bord");
        assert!(rouge(&s, 64) <= rouge(&s, 68) && rouge(&s, 68) < rouge(&s, 72));
    }

    #[test]
    fn gou_020_la_couleur_ne_touche_que_le_disque() {
        let base = RgbImage::from_pixel(2, 1, Rgb([12, 40, 80]));
        let teinte = RgbImage::from_fn(2, 1, |x, _| Rgb([if x == 0 { 0 } else { 255 }; 3]));
        let f = teinter(&base, &teinte, [245, 196, 0]);
        assert_eq!(f.get_pixel(0, 0).0, [12, 40, 80]);
        let [r, v, b] = f.get_pixel(1, 0).0;
        assert!(r >= 245 && v >= 196 && b == 80, "{r} {v} {b}");
    }

    #[test]
    fn gou_023_la_vague_part_d_une_image_et_finit_sur_l_autre() {
        let (a, b) = (couches().finale, couches().decor);
        let mut s = vec![0; 60 * 20 * 4];
        vague(&mut s, &a, &b, 0.0);
        assert!((0..1200).all(|i| lu(&s, i) == a.points[i]));
        vague(&mut s, &a, &b, 1.0);
        assert!((0..1200).all(|i| lu(&s, i) == b.points[i]));
    }

    #[test]
    fn gou_020_une_image_se_coupe_au_format_de_l_ecran_sans_s_etirer() {
        let image = RgbImage::from_fn(160, 90, |x, _| Rgb([x as u8, 0, 0]));
        let c = cadrer(&image, 90, 90);
        assert_eq!(c.dimensions(), (90, 90));
        assert_eq!((c.get_pixel(0, 0).0[0], c.get_pixel(89, 0).0[0]), (35, 124));
        assert_eq!(cadrer(&image, 320, 180).dimensions(), (320, 180));
    }

    /// Une mesure, pas une épreuve : `cargo test --release -- --ignored --nocapture mesure`.
    #[test]
    #[ignore = "une mesure"]
    fn mesure_d_une_image() {
        let (l, h) = (1366, 768);
        let gris = |v| RgbImage::from_pixel(l, h, Rgb([v; 3]));
        let ombres = RgbImage::from_fn(l, h, |x, _| {
            let mut p = [0; 3];
            p[(x * 3 / l) as usize] = 255;
            Rgb(p)
        });
        let c = Couches::assembler(&gris(200), &gris(20), &ombres, &ombres);
        let mut s = vec![0; (l * h * 4) as usize];
        for (nom, places) in [("entière", [(3.0, 4.0); 3]), ("fraction", [(3.4, 4.7); 3])] {
            let t = std::time::Instant::now();
            for _ in 0..50 {
                c.peindre(&mut s, &places);
            }
            println!("{nom} : {:?} par image", t.elapsed() / 50);
        }
        let t = std::time::Instant::now();
        for i in 0..50_u8 {
            vague(&mut s, &c.finale, &c.decor, f32::from(i) / 50.0);
        }
        println!("vague : {:?} par image", t.elapsed() / 50);
    }
}
