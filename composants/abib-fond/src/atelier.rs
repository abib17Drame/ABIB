// SPDX-License-Identifier: GPL-3.0-or-later
//! Prépare les images hors du fil de l'écran, et garde l'image finale pour l'écran de verrouillage (ADR-085).
use std::path::{Path, PathBuf};

use image::codecs::jpeg::JpegEncoder;
use image::{ImageError, RgbImage};

use crate::couches::{Couches, Plan, cadrer, meler, ouvrir, teinter};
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

/// Décode tout en même temps. Le décor, seul dessous, n'attend pas les autres : `premier` le montre dès qu'il est là.
pub(crate) fn couches(
    ciel: &Ciel,
    racine: &Path,
    (l, h): (u32, u32),
    premier: impl FnOnce(&RgbImage),
) -> Result<Couches, ImageError> {
    let commune = |nom: &str| ouvrir(&racine.join(nom)).map(|i| cadrer(&i, l, h));
    let perdu = |_| ImageError::IoError(std::io::Error::other("un décodage s'est arrêté"));
    std::thread::scope(|s| {
        let finale = s.spawn(|| du_moment(ciel, |m| finale(ciel, racine, m)).map(|i| cadrer(&i, l, h)));
        let (pieces, ombres) = (s.spawn(|| commune("pieces.png")), s.spawn(|| commune("ombres.png")));
        let decor = cadrer(&du_moment(ciel, |m| ouvrir(&ciel.image(racine, m, "-decor")))?, l, h);
        premier(&decor);
        let [finale, pieces, ombres] = [finale, pieces, ombres].map(|f| f.join().map_err(perdu));
        Ok(Couches::assembler(&finale??, &decor, &pieces??, &ombres??))
    })
}

/// L'image d'un moment, sans ses couches : assez pour une vague entre deux thèmes, et cinq fois moins à lire.
pub(crate) fn entiere(ciel: &Ciel, racine: &Path, (l, h): (u32, u32)) -> Result<Plan, ImageError> {
    du_moment(ciel, |m| finale(ciel, racine, m)).map(|i| Plan::de(&cadrer(&i, l, h)))
}

/// L'image avec les pièces là où la personne les a posées : la Barre la courbe, l'écran de verrouillage la montre.
/// Deux noms à tour de rôle : un nom qui change se relit.
pub(crate) fn garder_pose(plan: &Plan, dossier: &Path) -> Result<PathBuf, ImageError> {
    let noms = ["pose-0.jpg", "pose-1.jpg"].map(|n| dossier.join(n));
    let age = |p: &PathBuf| std::fs::metadata(p).and_then(|m| m.modified()).ok();
    let [un, deux] = noms;
    let chemin = if age(&un) <= age(&deux) { un } else { deux };
    ecrire(&plan.image(), dossier, &chemin)?;
    Ok(chemin)
}

fn ecrire(image: &RgbImage, dossier: &Path, chemin: &Path) -> Result<(), ImageError> {
    std::fs::create_dir_all(dossier)?;
    let neuf = dossier.join("neuf");
    let fichier = std::fs::File::create(&neuf)?;
    JpegEncoder::new_with_quality(&fichier, QUALITE).encode_image(image)?;
    fichier.sync_all()?;
    Ok(std::fs::rename(&neuf, chemin)?)
}

/// L'écran de verrouillage et cosmic-bg lisent un fichier. Il porte la couleur de la personne, et ne s'écrit que quand elle
/// change, ou l'heure. Rend le chemin du fichier.
pub(crate) fn garder(ciel: &Ciel, racine: &Path, dossier: &Path) -> Result<PathBuf, ImageError> {
    let nom = format!("{}-{}-{}.jpg", ciel.matiere.nom(), ciel.moment, ciel.teinte.nom());
    let chemin = dossier.join(&nom);
    // Une coupure de courant peut laisser un fichier vide : il se refait.
    if std::fs::metadata(&chemin).is_ok_and(|m| m.len() > 0) {
        return Ok(chemin);
    }
    ecrire(&finale(ciel, racine, ciel.moment)?, dossier, &chemin)?;
    // Une image de clair et une de sombre servent : les deux dernières restent, les plus vieilles partent.
    let mut vieilles: Vec<_> = std::fs::read_dir(dossier)?
        .flatten()
        .filter(|e| !e.file_name().to_string_lossy().starts_with("pose-"))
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
    fn gou_027_la_piece_posee_se_garde_sous_un_autre_nom() {
        let d = std::env::temp_dir().join(format!("abib-pose-{}", std::process::id()));
        let plan = Plan::de(&RgbImage::from_pixel(8, 4, Rgb([200, 180, 40])));
        let un = garder_pose(&plan, &d).unwrap();
        std::thread::sleep(std::time::Duration::from_millis(20));
        let deux = garder_pose(&plan, &d).unwrap();
        std::thread::sleep(std::time::Duration::from_millis(20));
        assert_ne!(un, deux);
        assert_eq!(garder_pose(&plan, &d).unwrap(), un, "deux fichiers suffisent");
        let Rgb([r, v, b]) = *ouvrir(&deux).unwrap().get_pixel(4, 2);
        assert!(r.abs_diff(200) < 6 && v.abs_diff(180) < 6 && b.abs_diff(40) < 6, "{r} {v} {b}");
        std::fs::remove_dir_all(d).unwrap();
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
        let mut decor = None;
        let p = couches(&ciel, &d, (32, 18), |i| decor = Some(i.dimensions())).unwrap().finale;
        assert_eq!(decor, Some((32, 18)), "le décor se montre avant le logo");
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
