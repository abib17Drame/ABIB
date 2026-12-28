// SPDX-License-Identifier: GPL-3.0-or-later
//! Prépare les images hors du fil de l'écran, et garde l'image finale pour l'écran de verrouillage (ADR-085).
use std::path::{Path, PathBuf};

use image::codecs::jpeg::JpegEncoder;
use image::{ImageError, RgbImage};

use crate::couches::{Couches, cadrer, meler, ouvrir, teinter};
use crate::reglages::{Ciel, IMAGES};

/// Assez pour que l'œil ne voie rien, et trois fois plus léger que sans perte.
const QUALITE: u8 = 92;

pub(crate) fn racine() -> PathBuf {
    PathBuf::from(IMAGES)
}

fn finale(ciel: &Ciel, racine: &Path, moment: &str) -> Result<RgbImage, ImageError> {
    let base = ouvrir(&ciel.image(racine, moment, ""))?;
    let teinte = ouvrir(&ciel.image(racine, moment, "-teinte"))?;
    Ok(teinter(&base, &teinte, ciel.teinte.couleur().rvb()))
}

/// L'image de ce moment, mêlée à ce qui reste du précédent.
fn du_moment(
    ciel: &Ciel,
    lire: impl Fn(&str) -> Result<RgbImage, ImageError>,
) -> Result<RgbImage, ImageError> {
    let ici = lire(ciel.moment)?;
    let Some((avant, reste)) = ciel.reste else { return Ok(ici) };
    let part = f32::from(u8::try_from(reste).unwrap_or(0)) / 100.0;
    Ok(meler(ici, &lire(avant)?, part))
}

pub(crate) fn couches(ciel: &Ciel, racine: &Path, (l, h): (u32, u32)) -> Result<Couches, ImageError> {
    let f = cadrer(&du_moment(ciel, |m| finale(ciel, racine, m))?, l, h);
    let d = cadrer(&du_moment(ciel, |m| ouvrir(&ciel.image(racine, m, "-decor")))?, l, h);
    let commune = |nom: &str| ouvrir(&racine.join(nom)).map(|i| cadrer(&i, l, h));
    Ok(Couches::assembler(&f, &d, &commune("pieces.png")?, &commune("ombres.png")?))
}

/// L'écran de verrouillage et cosmic-bg lisent un fichier. Il porte la couleur de la personne, et ne s'écrit que quand elle
/// change, ou l'heure. Rend le chemin du fichier.
pub(crate) fn garder(ciel: &Ciel, racine: &Path, dossier: &Path) -> Result<PathBuf, ImageError> {
    let nom = format!("{}-{}-{}.jpg", ciel.matiere.nom(), ciel.moment, ciel.teinte.nom());
    let chemin = dossier.join(&nom);
    if chemin.exists() {
        return Ok(chemin);
    }
    let image = finale(ciel, racine, ciel.moment)?;
    std::fs::create_dir_all(dossier)?;
    let neuf = dossier.join("neuf");
    JpegEncoder::new_with_quality(std::fs::File::create(&neuf)?, QUALITE).encode_image(&image)?;
    std::fs::rename(&neuf, &chemin)?;
    // Une image de clair et une de sombre servent : les deux dernières restent, les plus vieilles partent.
    let mut vieilles: Vec<_> = std::fs::read_dir(dossier)?
        .flatten()
        .filter_map(|e| Some((e.metadata().ok()?.modified().ok()?, e.path())))
        .collect();
    vieilles.sort();
    let trop = vieilles.len().saturating_sub(4);
    for (_, vieille) in vieilles.into_iter().take(trop) {
        std::fs::remove_file(vieille)?;
    }
    Ok(chemin)
}

#[cfg(test)]
#[allow(clippy::unwrap_used, reason = "essais")]
mod essais {
    use super::*;
    use abib_jetons::{Matiere, Teinte};
    use image::Rgb;

    fn faux(d: &Path) {
        for m in ["jour", "aube"] {
            for (c, v) in [("", 40), ("-teinte", 0), ("-decor", 20)] {
                RgbImage::from_pixel(64, 36, Rgb([if m == "aube" { v + 20 } else { v }; 3]))
                    .save(d.join(format!("mercure-{m}{c}.jpg")))
                    .unwrap();
            }
        }
        for n in ["pieces", "ombres"] {
            RgbImage::from_pixel(64, 36, Rgb([255, 0, 0])).save(d.join(format!("{n}.png"))).unwrap();
        }
    }

    #[test]
    fn gou_022_entre_deux_heures_la_lumiere_se_mele() {
        let d = std::env::temp_dir().join(format!("abib-fond-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        faux(&d);
        let mut ciel = Ciel {
            matiere: Matiere::Mercure,
            teinte: Teinte::Rose,
            moment: "jour",
            reste: Some(("aube", 50)),
        };
        let p = couches(&ciel, &d, (32, 18)).unwrap().finale;
        let [_, r, ..] = p.points.first().unwrap().to_be_bytes();
        assert!((48..=54).contains(&r), "{r}");
        ciel.reste = None;
        for t in Teinte::TOUTES {
            ciel.teinte = *t;
            assert!(garder(&ciel, &d, &d.join("fond")).unwrap().exists());
        }
        assert!(std::fs::read_dir(d.join("fond")).unwrap().count() <= 4, "les vieilles images partent");
        std::fs::remove_dir_all(d).unwrap();
    }
}
