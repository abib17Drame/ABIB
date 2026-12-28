// SPDX-License-Identifier: GPL-3.0-or-later
//! L'aperçu d'un fichier que l'on n'a pas écrit.
//!
//! Une image piégée vise le programme qui la décode. Le décodage se fait donc dans un bac sans réseau, sans dossier
//! personnel et sans aucun fichier : l'image entre par un tuyau, des points de couleur en sortent (MEN-002).
use std::fs::File;
use std::io::{BufReader, Cursor, Read, Write};
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::Duration;

use abib_widgets::Points;

/// Le plus grand côté de l'aperçu, en points : net sur un écran à 200 %.
const COTE: u32 = 512;
/// Au-delà, l'aperçu coûte plus que ce qu'il montre.
const PLUS_LOURD: u64 = 64 << 20;
const MEMOIRE: u64 = 512 << 20;
const PATIENCE: Duration = Duration::from_secs(10);
/// Le grand côté d'une page dessinée : une feuille A4 à deux points par millimètre.
const PAGE: u32 = 594;
/// Assez pour reconnaître une lettre.
const SIGNES: usize = 240;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Apercu {
    Image((u32, u32), Points),
    Texte(String),
}

/// Dans le bac : lit l'image sur l'entrée, écrit largeur, hauteur et points sur la sortie.
pub(crate) fn decoder() -> Result<(), Box<dyn std::error::Error>> {
    let mut octets = Vec::new();
    std::io::stdin().lock().take(PLUS_LOURD).read_to_end(&mut octets)?;
    let petite = if octets.starts_with(b"GIF8") {
        premiere_du_gif(&octets)?.thumbnail(COTE, COTE).into_rgba8()
    } else {
        photo_decodee(&octets).or_else(|e| dessin(&octets).ok_or(e))?
    };
    let mut sortie = std::io::stdout().lock();
    sortie.write_all(&petite.width().to_le_bytes())?;
    sortie.write_all(&petite.height().to_le_bytes())?;
    sortie.write_all(petite.as_raw())?;
    Ok(sortie.flush()?)
}

fn photo_decodee(octets: &[u8]) -> Result<image::RgbaImage, Box<dyn std::error::Error>> {
    let mut lecteur = image::ImageReader::new(BufReader::new(Cursor::new(octets))).with_guessed_format()?;
    let mut limites = image::Limits::default();
    limites.max_alloc = Some(MEMOIRE);
    lecteur.limits(limites);
    let mut decodeur = lecteur.into_decoder()?;
    let sens = image::ImageDecoder::orientation(&mut decodeur)?;
    let entiere = image::DynamicImage::from_decoder(decodeur)?;
    // Une petite icône garde sa taille : agrandie, elle serait floue.
    let grande = entiere.width() > COTE || entiere.height() > COTE;
    let mut petite = if grande { entiere.thumbnail(COTE, COTE) } else { entiere };
    petite.apply_orientation(sens);
    Ok(petite.into_rgba8())
}

fn premiere_du_gif(octets: &[u8]) -> Result<image::DynamicImage, Box<dyn std::error::Error>> {
    let mut options = gif::DecodeOptions::new();
    options.set_color_output(gif::ColorOutput::RGBA);
    options.set_memory_limit(gif::MemoryLimit::Bytes(std::num::NonZeroU64::new(MEMOIRE).ok_or("mémoire")?));
    let mut lecteur = options.read_info(octets)?;
    let image = lecteur.read_next_frame()?.ok_or("GIF vide")?;
    let points = image::RgbaImage::from_raw(image.width.into(), image.height.into(), image.buffer.to_vec());
    Ok(points.ok_or("GIF coupé")?.into())
}

/// Un SVG. Les fichiers qu'il cite n'existent pas dans le bac : il se dessine sans eux.
pub(crate) fn dessin(octets: &[u8]) -> Option<image::RgbaImage> {
    let mut options = resvg::usvg::Options::default();
    let polices = options.fontdb_mut();
    polices.load_system_fonts();
    // Sans nom présent ici, un texte SVG ne se dessine pas du tout. La première police droite fait l'affaire.
    let droite = |f: &&resvg::usvg::fontdb::FaceInfo| {
        f.style == resvg::usvg::fontdb::Style::Normal && f.weight.0 == 400 && !f.monospaced
    };
    let choix = polices.faces().find(droite).or_else(|| polices.faces().next());
    if let Some((nom, _)) = choix.and_then(|f| f.families.first()).cloned() {
        polices.set_serif_family(&nom);
        polices.set_sans_serif_family(&nom);
        options.font_family = nom;
    }
    let arbre = resvg::usvg::Tree::from_data(octets, &options).ok()?;
    let cote = f32::from(u16::try_from(COTE).ok()?);
    let echelle = cote / arbre.size().width().max(arbre.size().height());
    let taille = arbre.size().to_int_size().scale_to(resvg::tiny_skia::IntSize::from_wh(COTE, COTE)?);
    let mut toile = resvg::tiny_skia::Pixmap::new(taille.width().min(COTE), taille.height().min(COTE))?;
    resvg::render(&arbre, resvg::tiny_skia::Transform::from_scale(echelle, echelle), &mut toile.as_mut());
    let points = toile.pixels().iter().map(|p| p.demultiply());
    let points = points.flat_map(|p| [p.red(), p.green(), p.blue(), p.alpha()]).collect();
    image::RgbaImage::from_raw(toile.width(), toile.height(), points)
}

/// `/usr` pour les bibliothèques, et rien d'autre.
fn murs() -> Command {
    let mut bac = Command::new("/usr/bin/bwrap");
    bac.args(["--unshare-all", "--die-with-parent", "--new-session", "--clearenv", "--cap-drop", "ALL"])
        .args([
            "--ro-bind",
            "/usr",
            "/usr",
            "--symlink",
            "usr/lib",
            "/lib",
            "--symlink",
            "usr/lib64",
            "/lib64",
        ])
        .args(["--chdir", "/"]);
    bac
}

fn bac(programme: &Path) -> Command {
    let mut bac = murs();
    bac.arg("--ro-bind").arg(programme).args(["/abib", "--", "/abib", "decoder"]);
    bac
}

/// Un outil de l'amont, dans les mêmes murs. Il ne voit de plus que la liste des polices.
fn bac_pdf(outil: &str, de: u32, a: u32) -> Command {
    let mut bac = murs();
    bac.args(["--ro-bind-try", "/etc/fonts", "/etc/fonts", "--tmpfs", "/tmp", "--", outil]);
    bac.args(["-f", &de.to_string(), "-l", &a.to_string()]);
    bac
}

fn lire_points(octets: &[u8]) -> Option<Apercu> {
    let (tete, points) = octets.split_first_chunk::<8>()?;
    let [a, b, c, d, e, f, g, h] = *tete;
    let (large, haut) = (u32::from_le_bytes([a, b, c, d]), u32::from_le_bytes([e, f, g, h]));
    // Le bac peut avoir été pris : ses nombres se vérifient avant de servir.
    let juste = (1..=COTE).contains(&large) && (1..=COTE).contains(&haut);
    if !juste {
        return None;
    }
    let attendu = usize::try_from(u64::from(large) * u64::from(haut) * 4).ok()?;
    (points.len() == attendu)
        .then(|| Apercu::Image((large, haut), Points::from_rgba(large, haut, points.to_vec())))
}

fn image(fichier: &Path) -> Option<Apercu> {
    let entree = File::open(fichier).ok()?;
    if entree.metadata().ok()?.len() > PLUS_LOURD {
        return None;
    }
    let plus = u64::from(COTE) * u64::from(COTE) * 4 + 9;
    lire_points(&passer(bac(&std::env::current_exe().ok()?), entree, plus)?)
}

/// Le fichier entre par un tuyau. Ce qui sort est borné, en taille et en temps.
fn passer(mut bac: Command, entree: File, plus: u64) -> Option<Vec<u8>> {
    let mut enfant = bac.stdin(entree).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().ok()?;
    let sortie = enfant.stdout.take()?;
    // Une image qui boucle ne bloque pas la fenêtre.
    let (dire, entendre) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let mut octets = Vec::new();
        let lu = sortie.take(plus).read_to_end(&mut octets);
        #[expect(clippy::let_underscore_must_use, reason = "la voie est fermée : personne n'attend plus")]
        let _ = dire.send(lu.ok().map(|_| octets));
    });
    let octets = entendre.recv_timeout(PATIENCE).ok().flatten();
    #[expect(clippy::let_underscore_must_use, reason = "déjà fini : il n'y a plus rien à arrêter")]
    let _ = enfant.kill();
    #[expect(clippy::let_underscore_must_use, reason = "déjà fini : il n'y a plus rien à arrêter")]
    let _ = enfant.wait();
    octets
}

/// Une page dessinée, et sa taille sur le papier.
#[derive(Clone, Debug)]
pub(crate) struct Feuillet {
    pub(crate) points: image::RgbImage,
    /// En dixièmes de millimètre, dans le sens où elle se lit.
    pub(crate) taille: (u32, u32),
}

/// Le nombre de pages, puis la taille de celles de `de` à `a`, telle que `pdfinfo` l'écrit.
fn lire_infos(texte: &str) -> Option<(u32, Vec<(f64, f64)>)> {
    let total = texte.lines().find_map(|l| l.strip_prefix("Pages:"))?.trim().parse().ok()?;
    let taille = |l: &str| {
        let (_, reste) = l.strip_prefix("Page ")?.split_once("size:")?;
        let (large, haut) = reste.trim().split_once(" x ")?;
        Some((large.trim().parse().ok()?, haut.split_whitespace().next()?.parse().ok()?))
    };
    Some((total, texte.lines().filter_map(taille).collect()))
}

/// Des images `P6` à la suite, comme `pdftoppm` les écrit. Une mesure hors borne arrête la lecture.
fn lire_ppm(mut octets: &[u8]) -> Vec<image::RgbImage> {
    let mut une = || {
        let mut mots = [0_u32; 3];
        octets = octets.strip_prefix(b"P6")?;
        for mot in &mut mots {
            octets = octets.trim_ascii_start();
            let n = octets.iter().position(u8::is_ascii_whitespace)?;
            let (tete, reste) = octets.split_at_checked(n)?;
            *mot = std::str::from_utf8(tete).ok()?.parse().ok()?;
            octets = reste;
        }
        let [large, haut, 255] = mots else { return None };
        if !(1..=PAGE + 1).contains(&large) || !(1..=PAGE + 1).contains(&haut) {
            return None;
        }
        // Un seul blanc sépare l'en-tête des points.
        let (_, reste) = octets.split_first()?;
        let (points, reste) = reste.split_at_checked(usize::try_from(large * haut * 3).ok()?)?;
        octets = reste;
        image::RgbImage::from_raw(large, haut, points.to_vec())
    };
    std::iter::from_fn(&mut une).collect()
}

/// Les pages de `de` à `a` d'un PDF, et leur nombre total. `None` : illisible, ou fermé par un mot de passe.
pub(crate) fn pages(fichier: &Path, de: u32, a: u32) -> Option<(u32, Vec<Feuillet>)> {
    let ouvrir = || File::open(fichier).ok();
    let mut infos = bac_pdf("/usr/bin/pdfinfo", de, a);
    infos.arg("-");
    let (total, tailles) = lire_infos(&String::from_utf8_lossy(&passer(infos, ouvrir()?, 1 << 20)?))?;
    let mut dessin = bac_pdf("/usr/bin/pdftoppm", de, a);
    dessin.args(["-scale-to", &PAGE.to_string(), "-"]);
    let plus = u64::from(a.saturating_sub(de) + 1) * (u64::from(PAGE + 1).pow(2) * 3 + 32);
    let images = lire_ppm(&passer(dessin, ouvrir()?, plus)?);
    if images.is_empty() {
        return None;
    }
    let un = |(points, (l, h)): (image::RgbImage, (f64, f64))| {
        // Le sens vient de l'image : une page tournée garde ses mesures d'origine dans `pdfinfo`.
        let (l, h) = if (points.width() > points.height()) == (l > h) { (l, h) } else { (h, l) };
        Feuillet { points, taille: (dixiemes(l), dixiemes(h)) }
    };
    Some((total, images.into_iter().zip(tailles).map(un).collect()))
}

/// Des points de PDF, 72 par pouce, en dixièmes de millimètre. Bornés : un PDF peut mentir.
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "borné juste avant")]
fn dixiemes(points: f64) -> u32 {
    (points * 254.0 / 72.0).clamp(1.0, 50_000.0) as u32
}

/// Les points d'une image, sortis du bac et vérifiés.
pub(crate) fn vignette(fichier: &Path) -> Option<image::RgbaImage> {
    let Apercu::Image((large, haut), Points::Rgba { pixels, .. }) = image(fichier)? else { return None };
    image::RgbaImage::from_raw(large, haut, pixels.to_vec())
}

/// Une photo, étirée à la page comme CUPS le fait.
pub(crate) fn photo(fichier: &Path) -> Option<Feuillet> {
    let points = vignette(fichier)?;
    let (large, haut) = points.dimensions();
    let mut fond = image::RgbaImage::from_pixel(large, haut, image::Rgba([u8::MAX; 4]));
    image::imageops::overlay(&mut fond, &points, 0, 0);
    Some(Feuillet { points: image::DynamicImage::ImageRgba8(fond).into_rgb8(), taille: (large, haut) })
}

/// Le début d'un texte. Un fichier qui contient un octet nul n'en est pas un.
fn texte(fichier: &Path) -> Option<Apercu> {
    let mut octets = Vec::new();
    File::open(fichier).ok()?.take(4096).read_to_end(&mut octets).ok()?;
    if octets.is_empty() || octets.contains(&0) {
        return None;
    }
    let lu = match std::str::from_utf8(&octets) {
        Ok(t) => t,
        // La coupure à 4096 octets peut tomber au milieu d'une lettre.
        Err(e) if e.valid_up_to() + 4 > octets.len() => {
            std::str::from_utf8(octets.get(..e.valid_up_to())?).ok()?
        }
        Err(_) => return None,
    };
    let mots: Vec<&str> = lu.split_whitespace().collect();
    let court: String = mots.join(" ").chars().filter(|c| !c.is_control()).take(SIGNES).collect();
    (!court.is_empty()).then_some(Apercu::Texte(court))
}

pub(crate) fn apercevoir(fichier: &Path) -> Option<Apercu> {
    image(fichier).or_else(|| texte(fichier))
}

#[cfg(test)]
mod essais {
    use super::*;

    #[test]
    fn men_002_le_bac_n_a_ni_reseau_ni_documents() {
        let ordre = format!("{:?}", bac(Path::new("/usr/libexec/abib-reglages")));
        assert!(ordre.contains("--unshare-all") && !ordre.contains("--share-net"));
        assert_eq!(ordre.matches("bind").count(), 2, "seulement /usr et le programme : {ordre}");
        assert!(!ordre.contains("/home") && !ordre.contains("/run"));
    }

    #[test]
    fn men_002_ce_qui_sort_du_bac_se_verifie() {
        let points = |l: u32, h: u32, n: usize| {
            let mut o = l.to_le_bytes().to_vec();
            o.extend(h.to_le_bytes());
            o.resize(8 + n, 7);
            lire_points(&o)
        };
        assert!(points(2, 1, 8).is_some());
        assert!(points(2, 1, 7).is_none() && points(0, 1, 0).is_none());
        assert!(points(u32::MAX, u32::MAX, 8).is_none() && lire_points(b"abc").is_none());
    }

    #[test]
    fn imp_006_les_pages_se_comptent_et_se_mesurent() {
        let texte = "Pages:           12\nPage    3 size:  612 x 792 pts (letter)\nPage    3 rot:   0\n";
        assert_eq!(lire_infos(texte), Some((12, vec![(612.0, 792.0)])));
        assert_eq!((dixiemes(595.28), dixiemes(841.89), dixiemes(f64::MAX)), (2100, 2970, 50_000));
        let deux = lire_ppm(b"P6\n1 1\n255\nabcP6\n2 1\n255\nabcdef");
        assert_eq!(deux.iter().map(image::RgbImage::width).collect::<Vec<_>>(), [1, 2]);
        assert!(
            lire_ppm(b"P6\n60000 60000\n255\nabc").is_empty() && lire_ppm(b"P6\n2 1\n255\nabc").is_empty()
        );
        let murs = format!("{:?}", bac_pdf("/usr/bin/pdftoppm", 1, 2));
        assert!(murs.contains("--unshare-all") && !murs.contains("/home") && !murs.contains("--share-net"));
    }

    #[test]
    fn le_debut_d_un_texte_se_lit_et_un_binaire_non() {
        let ici = std::env::temp_dir().join(format!("abib-apercu-{}", std::process::id()));
        std::fs::write(&ici, "Facture\n  de décembre\t12").unwrap();
        assert_eq!(texte(&ici), Some(Apercu::Texte("Facture de décembre 12".into())));
        std::fs::write(&ici, b"PK\0\x01").unwrap();
        assert_eq!(texte(&ici), None);
        std::fs::remove_file(ici).unwrap();
    }
}
