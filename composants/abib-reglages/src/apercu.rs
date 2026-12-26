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

/// Le plus grand côté de l'aperçu, en points : net sur un écran à 200 %.
const COTE: u32 = 512;
/// Au-delà, l'aperçu coûte plus que ce qu'il montre.
const PLUS_LOURD: u64 = 64 << 20;
const MEMOIRE: u64 = 512 << 20;
const PATIENCE: Duration = Duration::from_secs(5);
/// Assez pour reconnaître une lettre.
const SIGNES: usize = 240;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Apercu {
    Image((u32, u32), Vec<u8>),
    Texte(String),
}

/// Dans le bac : lit l'image sur l'entrée, écrit largeur, hauteur et points sur la sortie.
pub(crate) fn decoder() -> Result<(), Box<dyn std::error::Error>> {
    let mut octets = Vec::new();
    std::io::stdin().lock().take(PLUS_LOURD).read_to_end(&mut octets)?;
    let mut lecteur = image::ImageReader::new(BufReader::new(Cursor::new(octets))).with_guessed_format()?;
    let mut limites = image::Limits::default();
    limites.max_alloc = Some(MEMOIRE);
    lecteur.limits(limites);
    let mut decodeur = lecteur.into_decoder()?;
    let sens = image::ImageDecoder::orientation(&mut decodeur)?;
    let mut petite = image::DynamicImage::from_decoder(decodeur)?.thumbnail(COTE, COTE);
    petite.apply_orientation(sens);
    let petite = petite.into_rgba8();
    let mut sortie = std::io::stdout().lock();
    sortie.write_all(&petite.width().to_le_bytes())?;
    sortie.write_all(&petite.height().to_le_bytes())?;
    sortie.write_all(petite.as_raw())?;
    Ok(sortie.flush()?)
}

/// `/usr` pour les bibliothèques, ce programme, et rien d'autre.
fn bac(programme: &Path) -> Command {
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
        .arg("--ro-bind")
        .arg(programme)
        .args(["/abib", "--chdir", "/", "--", "/abib", "decoder"]);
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
    (points.len() == attendu).then(|| Apercu::Image((large, haut), points.to_vec()))
}

fn image(fichier: &Path) -> Option<Apercu> {
    let entree = File::open(fichier).ok()?;
    if entree.metadata().ok()?.len() > PLUS_LOURD {
        return None;
    }
    let mut enfant = bac(&std::env::current_exe().ok()?)
        .stdin(entree)
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    let sortie = enfant.stdout.take()?;
    // Une image qui boucle ne bloque pas la fenêtre.
    let (dire, entendre) = std::sync::mpsc::channel();
    let plus = u64::from(COTE) * u64::from(COTE) * 4 + 9;
    std::thread::spawn(move || {
        let mut octets = Vec::new();
        let lu = sortie.take(plus).read_to_end(&mut octets);
        let _ = dire.send(lu.ok().map(|_| octets));
    });
    let octets = entendre.recv_timeout(PATIENCE).ok().flatten();
    let _ = enfant.kill();
    let _ = enfant.wait();
    lire_points(&octets?)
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
    fn le_debut_d_un_texte_se_lit_et_un_binaire_non() {
        let ici = std::env::temp_dir().join(format!("abib-apercu-{}", std::process::id()));
        std::fs::write(&ici, "Facture\n  de décembre\t12").unwrap();
        assert_eq!(texte(&ici), Some(Apercu::Texte("Facture de décembre 12".into())));
        std::fs::write(&ici, b"PK\0\x01").unwrap();
        assert_eq!(texte(&ici), None);
        std::fs::remove_file(ici).unwrap();
    }
}
