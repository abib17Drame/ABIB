// SPDX-License-Identifier: GPL-3.0-or-later
//! Les miniatures de Fichiers, décodées dans le bac des aperçus (MEN-002, ADR-057).
//!
//! Fichiers appelle `miniature` pour ce qu'il ne lit pas lui-même. Il lit encore les images de moins de 1 Mo : celles
//! des dossiers personnels ont donc leur miniature d'avance, et Fichiers la trouve dans la réserve commune.
use std::fs::{File, FileTimes};
use std::io::{BufWriter, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::UNIX_EPOCH;

use abib_jetons::{Ambiance, Contraste, palette};
use abib_machine::Outil;
use abib_migration::Genre;
use image::{DynamicImage, RgbaImage};

use crate::apercu;

/// Sous cette taille, Fichiers décode lui-même. La même que `thumb_cfg` dans `image/etapes/session.py`.
const LUI_MEME: u64 = 1_000_000;
const COTE: u32 = 512;
/// Assez pour un dossier de photos, sans parcourir une archive entière.
const PROFONDEUR: usize = 4;
const PAR_PASSAGE: usize = 400;
const GENRES: [Genre; 4] = [Genre::Telechargements, Genre::Bureau, Genre::Images, Genre::Documents];

fn est_un_pdf(fichier: &Path) -> bool {
    let mut debut = [0_u8; 5];
    let lu = File::open(fichier).and_then(|mut f| std::io::Read::read_exact(&mut f, &mut debut));
    lu.is_ok() && debut == *b"%PDF-"
}

fn dessiner(fichier: &Path, cote: u32) -> Option<RgbaImage> {
    let image = if est_un_pdf(fichier) {
        let (_, pages) = apercu::pages(fichier, 1, 1)?;
        DynamicImage::ImageRgb8(pages.into_iter().next()?.points)
    } else {
        apercu::vignette(fichier)?.into()
    };
    Some(a_la_taille(image, cote))
}

fn a_la_taille(image: DynamicImage, cote: u32) -> RgbaImage {
    let grande = image.width() > cote || image.height() > cote;
    if grande { image.thumbnail(cote, cote) } else { image }.into_rgba8()
}

/// Ce qui ne se décode pas reçoit une icône neutre. Sans elle, Fichiers essaierait lui-même (MEN-S1).
fn neutre(cote: u32) -> Option<RgbaImage> {
    let [r, v, b] = palette(Ambiance::Jour, Contraste::Normal).trait_.rvb();
    let icone = std::str::from_utf8(abib_widgets::icone!("document")).ok()?;
    // Une teinte moyenne se voit de jour comme de nuit.
    let dessin = apercu::dessin(icone.replace("currentColor", &format!("rgb({r},{v},{b})")).as_bytes())?;
    Some(a_la_taille(dessin.into(), cote))
}

/// Écrit d'un coup : Fichiers ne voit jamais une moitié d'image.
fn ecrire(image: &RgbaImage, sortie: &Path, textes: &[(&str, String)]) -> Option<()> {
    let attente = sortie.with_extension(format!("abib-{}", std::process::id()));
    let mut fichier = BufWriter::new(File::create(&attente).ok()?);
    let ecrit = || {
        let mut png = png::Encoder::new(&mut fichier, image.width(), image.height());
        png.set_color(png::ColorType::Rgba);
        png.set_depth(png::BitDepth::Eight);
        for (cle, texte) in textes {
            png.add_text_chunk((*cle).to_owned(), texte.clone()).ok()?;
        }
        png.write_header().ok()?.write_image_data(image.as_raw()).ok()?;
        fichier.flush().ok()
    };
    let bien = { ecrit }().and_then(|()| std::fs::rename(&attente, sortie).ok());
    if bien.is_none() {
        let _ = std::fs::remove_file(attente);
    }
    bien
}

/// `miniature COTE FICHIER SORTIE`, appelée par Fichiers.
pub(crate) fn une() -> Option<()> {
    let mut mots = std::env::args_os().skip(2);
    let cote = mots.next()?.to_str()?.parse::<u32>().ok()?.clamp(16, COTE);
    let (fichier, sortie) = (PathBuf::from(mots.next()?), PathBuf::from(mots.next()?));
    ecrire(&dessiner(&fichier, cote).or_else(|| neutre(cote))?, &sortie, &[])
}

/// L'adresse que la norme des miniatures demande, écrite comme Fichiers l'écrit.
fn adresse(fichier: &Path) -> Option<String> {
    let url = url::Url::from_file_path(fichier.canonicalize().ok()?).ok()?;
    Some(url.as_str().replace('[', "%5B").replace(']', "%5D"))
}

/// La norme nomme une miniature par le MD5 de l'adresse. C'est un nom, pas une protection.
fn md5(texte: &str) -> Option<String> {
    let mut outil = Command::new("/usr/bin/md5sum");
    let mut enfant = outil.stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().ok()?;
    enfant.stdin.take()?.write_all(texte.as_bytes()).ok()?;
    let rendu = String::from_utf8(enfant.wait_with_output().ok()?.stdout).ok()?;
    let nom = rendu.split_whitespace().next()?;
    (nom.len() == 32).then(|| nom.to_owned())
}

fn reserve() -> PathBuf {
    let maison = PathBuf::from(std::env::var_os("HOME").unwrap_or_default());
    let cache = std::env::var_os("XDG_CACHE_HOME").map_or_else(|| maison.join(".cache"), PathBuf::from);
    cache.join("thumbnails/x-large")
}

/// `Some(true)` : dessinée. `Some(false)` : déjà là.
fn preparer(fichier: &Path, reserve: &Path) -> Option<bool> {
    let infos = fichier.metadata().ok()?;
    let ecrit = infos.modified().ok()?;
    let adresse = adresse(fichier)?;
    let sortie = reserve.join(format!("{}.png", md5(&adresse)?));
    // Notre miniature porte la date de l'image : une image changée se redessine.
    if sortie.metadata().and_then(|m| m.modified()).is_ok_and(|m| m == ecrit) {
        return Some(false);
    }
    let secondes = ecrit.duration_since(UNIX_EPOCH).ok()?.as_secs().to_string();
    let textes = [
        ("Software", "ABIB".to_owned()),
        ("Thumb::URI", adresse),
        ("Thumb::MTime", secondes),
        ("Thumb::Size", infos.len().to_string()),
    ];
    ecrire(&dessiner(fichier, COTE).or_else(|| neutre(COTE))?, &sortie, &textes)?;
    File::options().append(true).open(&sortie).ok()?.set_times(FileTimes::new().set_modified(ecrit)).ok()?;
    Some(true)
}

fn petite_image(fichier: &Path) -> bool {
    let suffixe = fichier.extension().unwrap_or_default().to_string_lossy().to_lowercase();
    ["png", "jpg", "jpeg", "webp", "gif", "bmp"].contains(&&*suffixe)
        && fichier.metadata().is_ok_and(|m| m.is_file() && m.len() <= LUI_MEME)
}

/// Les plus récentes d'abord : ce sont celles que l'on vient chercher.
fn images(dossier: &Path, profondeur: usize) -> Vec<PathBuf> {
    let (mut toutes, mut a_voir) = (Vec::new(), vec![(dossier.to_path_buf(), profondeur)]);
    while let Some((ici, reste)) = a_voir.pop() {
        for e in std::fs::read_dir(ici).into_iter().flatten().flatten() {
            let cache = e.file_name().to_string_lossy().starts_with('.');
            // Un lien ne se suit pas : il peut tourner en rond.
            match e.file_type() {
                Ok(t) if t.is_dir() && !cache && reste > 0 => a_voir.push((e.path(), reste - 1)),
                Ok(t) if t.is_file() && !cache && petite_image(&e.path()) => toutes.push(e.path()),
                _ => {}
            }
        }
    }
    toutes.sort_by_cached_key(|f| std::cmp::Reverse(f.metadata().and_then(|m| m.modified()).ok()));
    toutes
}

/// Avec un dossier : ses miniatures manquantes. Sans : ceux de la personne, puis on les surveille.
pub(crate) fn toutes() {
    if let Some(dossier) = std::env::args_os().nth(2) {
        return remplir(Path::new(&dossier), &reserve());
    }
    let mut dossiers: Vec<PathBuf> = GENRES.iter().map(|g| crate::reprise::arrivee(*g)).collect();
    dossiers.retain(|d| d.is_dir());
    dossiers.dedup();
    for dossier in &dossiers {
        remplir(dossier, &reserve());
        let unite = Command::new("/usr/bin/systemd-escape")
            .args(["--path", "--template=abib-miniatures@.path"])
            .arg(dossier)
            .output();
        let nom = unite.map(|o| String::from_utf8_lossy(&o.stdout).trim().to_owned()).unwrap_or_default();
        if let Err(e) = Outil::Systemctl.faire(&["--user", "start", &nom]) {
            eprintln!("miniatures : {e}");
        }
    }
}

fn remplir(dossier: &Path, reserve: &Path) {
    use std::os::unix::fs::DirBuilderExt;
    if let Err(e) = std::fs::DirBuilder::new().recursive(true).mode(0o700).create(reserve) {
        eprintln!("réserve des miniatures : {e}");
        return;
    }
    let mut faites = 0;
    for image in images(dossier, PROFONDEUR) {
        if preparer(&image, reserve) == Some(true) {
            faites += 1;
        }
        if faites == PAR_PASSAGE {
            break;
        }
    }
}

#[cfg(test)]
mod essais {
    use super::*;

    #[test]
    fn men_002_la_reserve_suit_la_norme() {
        // L'exemple de la norme des miniatures de freedesktop.org.
        assert_eq!(md5("file:///home/jens/photos/me.png").unwrap(), "c6ee772d9e49320e97ec29a7eb5b1697");
        let ici = std::env::temp_dir().join(format!("abib-min-{}", std::process::id()));
        std::fs::create_dir_all(ici.join("été [1]/a/b/c/d/e")).unwrap();
        let image = ici.join("été [1]/a b.png");
        ecrire(&RgbaImage::new(3, 2), &image, &[("Thumb::URI", "x".into())]).unwrap();
        std::fs::copy(&image, ici.join("été [1]/a/b/c/d/e/loin.png")).unwrap();
        std::fs::write(ici.join("gros.png"), vec![0; 1_000_001]).unwrap();
        std::fs::write(ici.join("texte.txt"), "a").unwrap();
        std::os::unix::fs::symlink(&ici, ici.join("boucle")).unwrap();
        let vues = images(&ici, 4);
        let lien = adresse(&image).unwrap();
        std::fs::remove_dir_all(&ici).unwrap();
        assert_eq!(vues, [image]);
        assert!(lien.ends_with("/%C3%A9t%C3%A9%20%5B1%5D/a%20b.png"), "{lien}");
    }
}
