// SPDX-License-Identifier: GPL-3.0-or-later
//! La feuille telle qu'elle sortira : recto, verso, pages par face, et ce que l'imprimante ne touche pas (IMP-006).
use abib_jetons::{Ambiance, Contraste, Couleur, palette};
use image::imageops::{FilterType, overlay, resize};
use image::{DynamicImage, Rgba, RgbaImage};

use crate::apercu::Feuillet;

/// A4 (IMP-005), à deux points par millimètre.
const A4: (u32, u32) = (420, 594);
const ENTRE: u32 = 24;
/// Un point plus sombre que cela est de l'encre.
const ENCRE: u8 = 240;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Pose {
    /// Pages sur une face : 1, 2 ou 4.
    pub(crate) par: u32,
    pub(crate) verso: bool,
    /// Taille réelle : la page garde ses mesures, et déborde peut-être.
    pub(crate) reelle: bool,
    /// Haut, droite, bas, gauche, en centièmes de millimètre.
    pub(crate) marges: [u32; 4],
}

impl Pose {
    /// La face se lit-elle en largeur ? Deux pages debout tiennent côte à côte sur une feuille couchée.
    pub(crate) fn couchee(self, page_couchee: bool) -> bool {
        page_couchee != (self.par == 2)
    }
}

pub(crate) struct Feuille {
    pub(crate) taille: (u32, u32),
    pub(crate) points: Vec<u8>,
    /// De l'encre tombe là où l'imprimante ne va pas.
    pub(crate) coupee: bool,
}

fn point(c: Couleur) -> Rgba<u8> {
    let [r, v, b] = c.rvb();
    Rgba([r, v, b, u8::MAX])
}

/// `taille` agrandie ou réduite pour toucher les bords de `place`, sans se déformer.
fn tenir(taille: (u32, u32), place: (u32, u32)) -> (u32, u32) {
    let ((l, h), (pl, ph)) = ((taille.0.max(1), taille.1.max(1)), place);
    if l * ph > pl * h { (pl, (h * pl / l).max(1)) } else { ((l * ph / h).max(1), ph) }
}

fn face(pages: &[Feuillet], pose: Pose, couchee: bool) -> (RgbaImage, bool) {
    let jour = palette(Ambiance::Jour, Contraste::Normal);
    let papier = point(jour.champ);
    let (large, haut) = if couchee { (A4.1, A4.0) } else { A4 };
    let mut marges = pose.marges.map(|m| (m * 2).div_ceil(100).min(A4.0 / 4));
    if couchee {
        marges.rotate_right(1);
    }
    let [m_haut, m_droite, m_bas, m_gauche] = marges;
    let mut image = RgbaImage::from_pixel(large, haut, papier);
    let poser = |image: &mut RgbaImage, page: &Feuillet, (l, h): (u32, u32), (x, y): (i64, i64)| {
        let vue = resize(&page.points, l, h, FilterType::Triangle);
        overlay(image, &DynamicImage::ImageRgb8(vue).into_rgba8(), x, y);
    };
    let dedans =
        |x: u32, y: u32| (m_gauche..large - m_droite).contains(&x) && (m_haut..haut - m_bas).contains(&y);
    let mut coupee = false;
    if pose.reelle && pose.par == 1 {
        if let Some(page) = pages.first() {
            let (l, h) = ((page.taille.0 / 5).max(1), (page.taille.1 / 5).max(1));
            poser(
                &mut image,
                page,
                (l, h),
                ((i64::from(large) - i64::from(l)) / 2, (i64::from(haut) - i64::from(h)) / 2),
            );
            coupee = l > large || h > haut;
        }
        for (x, y, p) in image.enumerate_pixels_mut().filter(|(x, y, _)| !dedans(*x, *y)) {
            coupee |= p.0.iter().take(3).any(|c| *c < ENCRE);
            if (x + y) % 8 < 3 {
                *p = point(jour.irreversible);
            }
        }
    } else {
        let (colonnes, rangs) = match (pose.par, couchee) {
            (4, _) => (2, 2),
            (2, true) => (2, 1),
            (2, false) => (1, 2),
            _ => (1, 1),
        };
        let place = ((large - m_gauche - m_droite) / colonnes, (haut - m_haut - m_bas) / rangs);
        for (page, i) in pages.iter().zip(0..) {
            let (l, h) = tenir(page.taille, place);
            let x = m_gauche + i % colonnes * place.0 + (place.0 - l) / 2;
            let y = m_haut + i / colonnes * place.1 + (place.1 - h) / 2;
            poser(&mut image, page, (l, h), (x.into(), y.into()));
        }
    }
    let bord = point(jour.trait_);
    for (_, _, p) in image
        .enumerate_pixels_mut()
        .filter(|(x, y, _)| *x == 0 || *y == 0 || *x == large - 1 || *y == haut - 1)
    {
        *p = bord;
    }
    (image, coupee)
}

/// Le recto, et le verso à sa droite, dans le sens où on les lit.
pub(crate) fn composer(pages: &[Feuillet], pose: Pose) -> Feuille {
    let couchee = pose.couchee(pages.first().is_some_and(|p| p.taille.0 > p.taille.1));
    let par = usize::try_from(pose.par).unwrap_or(1);
    let (devant, derriere) = pages.split_at(par.min(pages.len()));
    let (recto, mut coupee) = face(devant, pose, couchee);
    let (large, haut) = recto.dimensions();
    let mut tout = recto;
    if pose.verso {
        let (verso, aussi) = face(derriere, pose, couchee);
        coupee |= aussi;
        let mut deux = RgbaImage::new(large * 2 + ENTRE, haut);
        overlay(&mut deux, &tout, 0, 0);
        overlay(&mut deux, &verso, (large + ENTRE).into(), 0);
        tout = deux;
    }
    Feuille { taille: tout.dimensions(), points: tout.into_raw(), coupee }
}

#[cfg(test)]
mod essais {
    use super::*;

    fn page(l: u32, h: u32) -> Feuillet {
        Feuillet { points: image::RgbImage::from_pixel(l / 10, h / 10, image::Rgb([0; 3])), taille: (l, h) }
    }

    const POSE: Pose = Pose { par: 1, verso: false, reelle: false, marges: [423; 4] };

    #[test]
    fn imp_006_les_bords_perdus_se_voient() {
        let a4 = [page(2100, 2970)];
        assert!(!composer(&a4, POSE).coupee, "ajustée, rien ne se perd");
        let reelle = Pose { reelle: true, ..POSE };
        assert!(composer(&a4, reelle).coupee);
        assert!(!composer(&[page(1000, 1000)], reelle).coupee, "petite, elle tient");
        assert!(
            !composer(&a4, Pose { reelle: true, marges: [0; 4], ..POSE }).coupee,
            "sans marge, tout sort"
        );
        assert!(composer(&[page(3000, 4000)], Pose { reelle: true, marges: [0; 4], ..POSE }).coupee);
    }

    #[test]
    fn imp_006_la_feuille_tourne_avec_ses_pages() {
        let (debout, couche) = (page(2100, 2970), page(2970, 2100));
        let taille = |pages: &[Feuillet], pose| composer(pages, pose).taille;
        assert_eq!(taille(std::slice::from_ref(&debout), POSE), (420, 594));
        assert_eq!(taille(std::slice::from_ref(&couche), POSE), (594, 420));
        assert_eq!(taille(&[debout.clone(), debout.clone()], Pose { par: 2, ..POSE }), (594, 420));
        assert_eq!(taille(&[couche.clone(), couche], Pose { par: 2, ..POSE }), (420, 594));
        assert_eq!(taille(&[debout], Pose { par: 4, verso: true, ..POSE }), (420 * 2 + 24, 594));
        assert_eq!(composer(&[], Pose { marges: [u32::MAX / 4; 4], ..POSE }).taille, (420, 594));
    }
}
