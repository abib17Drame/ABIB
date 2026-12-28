// SPDX-License-Identifier: GPL-3.0-or-later
//! Plusieurs feuilles, un seul PDF (IMP-008). `scanimage` lit la vitre, ce fichier écrit le PDF.
use std::io::{ErrorKind, Write};
use std::os::unix::fs::DirBuilderExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering};

/// Une bonne lecture pour du texte, sans peser.
const POINTS: u32 = 300;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Scanner {
    pub adresse: String,
    pub nom: String,
    /// Le nom que ce modèle donne à son chargeur, s'il en a un.
    pub chargeur: Option<String>,
    couleur: bool,
    /// En millimètres : le plus grand rectangle de la vitre, au plus un A4.
    cadre: (u32, u32),
}

fn scanimage() -> Command {
    let mut c = Command::new("/usr/bin/scanimage");
    c.env_clear().env("LC_ALL", "C.UTF-8");
    c
}

/// `scanimage -A` : le chargeur et la taille de la vitre.
fn options(texte: &str) -> (Option<String>, (u32, u32)) {
    let valeur = |debut: &str| texte.lines().map(str::trim).find_map(|l| l.strip_prefix(debut));
    let sources = valeur("--source ").and_then(|l| l.split(" [").next()).unwrap_or_default();
    let chargeur = sources.split('|').find(|s| {
        let bas = s.to_lowercase();
        (bas.contains("adf") || bas.contains("feeder")) && !bas.contains("duplex")
    });
    let cote = |nom: &str, papier: u32| {
        let borne = valeur(nom).and_then(|l| l.split_once("..")).map(|(_, r)| r);
        let borne = borne.and_then(|r| r.split(['.', 'm']).next()).and_then(|r| r.parse::<u32>().ok());
        borne.map_or(papier, |b| b.min(papier))
    };
    (chargeur.map(str::to_owned), (cote("-x ", 210), cote("-y ", 297)))
}

pub(crate) fn chercher() -> Vec<Scanner> {
    let Ok(liste) = scanimage().args(["-f", "%d\t%v %m\n"]).output() else { return Vec::new() };
    let liste = String::from_utf8_lossy(&liste.stdout).into_owned();
    let un = |ligne: &str| {
        let (adresse, nom) = ligne.split_once('\t')?;
        // Une webcam se présente aussi comme un scanner.
        if adresse.starts_with('-') || adresse.starts_with("v4l:") {
            return None;
        }
        let texte = scanimage().args(["-d", adresse, "-A"]).output().ok()?;
        let texte = String::from_utf8_lossy(&texte.stdout);
        let (chargeur, cadre) = options(&texte);
        let couleur = texte.lines().any(|l| l.trim().starts_with("--mode ") && l.contains("Color"));
        Some(Scanner { adresse: adresse.to_owned(), nom: nom.trim().to_owned(), chargeur, couleur, cadre })
    };
    liste.lines().filter_map(un).collect()
}

/// Un dossier à cette lecture, et à elle seule : une page d'avant n'entre jamais dans le document d'aujourd'hui.
/// Il disparaît avec la session, ou à la lecture suivante si la fenêtre qui l'a fait n'est plus là.
fn atelier(session: &Path) -> std::io::Result<PathBuf> {
    static RANG: AtomicU32 = AtomicU32::new(0);
    let commun = session.join("abib-numeriser");
    std::fs::create_dir_all(&commun)?;
    for reste in std::fs::read_dir(&commun)?.flatten() {
        let nom = reste.file_name().to_string_lossy().into_owned();
        let a = nom.split_once('-').and_then(|(p, _)| p.parse::<u32>().ok());
        if a.is_some_and(|p| !Path::new("/proc").join(p.to_string()).exists()) {
            abib_etat::oter(reste.path());
        }
    }
    loop {
        let rang = RANG.fetch_add(1, Ordering::Relaxed);
        let nous = commun.join(format!("{}-{rang}", std::process::id()));
        match std::fs::DirBuilder::new().mode(0o700).create(&nous) {
            // Un vieux dossier, d'un programme qui portait notre numéro.
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
            issue => return issue.map(|()| nous),
        }
    }
}

/// Une image finie : ses données ont commencé, et la marque de fin est là. Sinon la page est coupée.
fn entiere(jpeg: &[u8]) -> bool {
    let reste = jpeg.iter().rposition(|o| *o != 0).and_then(|i| jpeg.get(..=i)).unwrap_or_default();
    mesure(jpeg).is_some() && reste.ends_with(&[0xff, 0xd9]) && jpeg.windows(2).any(|d| d == [0xff, 0xda])
}

/// Les pages lues, dans l'ordre, et vrai si la lecture s'est arrêtée avant la dernière feuille.
pub(crate) fn lire(scanner: &Scanner, tout_le_chargeur: bool) -> Result<(Vec<PathBuf>, bool), String> {
    let session = PathBuf::from(std::env::var_os("XDG_RUNTIME_DIR").ok_or("pas de session")?);
    let atelier = atelier(&session).map_err(|e| e.to_string())?;
    let (points, large, haut) =
        (POINTS.to_string(), scanner.cadre.0.to_string(), scanner.cadre.1.to_string());
    let mut ordre = scanimage();
    ordre.args(["-d", &scanner.adresse, "--format=jpeg", "--resolution", &points, "-x", &large, "-y", &haut]);
    if scanner.couleur {
        ordre.args(["--mode", "Color"]);
    }
    let modele = atelier.join("page-%03d.jpg");
    if let Some(source) = scanner.chargeur.as_ref().filter(|_| tout_le_chargeur) {
        ordre.args(["--source", source]);
    } else {
        ordre.arg("--batch-count=1");
    }
    ordre.arg(format!("--batch={}", modele.display()));
    let issue = ordre.output().map_err(|e| e.to_string())?;
    let dit = String::from_utf8_lossy(&issue.stderr).trim().to_owned();
    // Un chargeur qui se vide finit par une erreur : celle-là dit que tout est lu.
    let finie = issue.status.success() || dit.contains("out of documents");
    let (pages, coupee) = ramasser(&atelier);
    if pages.is_empty() { Err(dit) } else { Ok((pages, coupee || !finie)) }
}

/// Les pages entières de cette lecture, jusqu'à la première qui manque ou qui est coupée.
fn ramasser(atelier: &Path) -> (Vec<PathBuf>, bool) {
    let mut pages = Vec::new();
    for n in 1.. {
        let page = atelier.join(format!("page-{n:03}.jpg"));
        match std::fs::read(&page) {
            Ok(jpeg) if entiere(&jpeg) => pages.push(page),
            lue => return (pages, !lue.is_err_and(|e| e.kind() == std::io::ErrorKind::NotFound)),
        }
    }
    (pages, false)
}

/// Largeur, hauteur et nombre de couleurs d'une image JPEG.
fn mesure(jpeg: &[u8]) -> Option<(u32, u32, u8)> {
    let mut i = 2;
    loop {
        let (&debut, &marque) = (jpeg.get(i)?, jpeg.get(i + 1)?);
        if debut != 0xff {
            return None;
        }
        let taille = usize::from(u16::from_be_bytes([*jpeg.get(i + 2)?, *jpeg.get(i + 3)?]));
        if (0xc0..=0xcf).contains(&marque) && ![0xc4, 0xc8, 0xcc].contains(&marque) {
            let deux = |k| Some(u32::from(u16::from_be_bytes([*jpeg.get(i + k)?, *jpeg.get(i + k + 1)?])));
            return Some((deux(7)?, deux(5)?, *jpeg.get(i + 9)?));
        }
        i += 2 + taille;
    }
}

/// Chaque page garde son image telle que le scanner l'a rendue : rien n'est recompressé.
fn pdf(pages: &[Vec<u8>]) -> Option<Vec<u8>> {
    let mut sortie = b"%PDF-1.4\n%\xe2\xe3\xcf\xd3\n".to_vec();
    let mut places = Vec::new();
    let mut objet = |sortie: &mut Vec<u8>, morceaux: &[&[u8]]| {
        places.push(sortie.len());
        sortie.extend(format!("{} 0 obj\n", places.len()).as_bytes());
        for m in morceaux {
            sortie.extend(*m);
        }
        sortie.extend(b"\nendobj\n");
    };
    objet(&mut sortie, &[b"<< /Type /Catalog /Pages 2 0 R >>"]);
    let enfants: Vec<String> = (0..pages.len()).map(|i| format!("{} 0 R", 3 + i * 3)).collect();
    let liste = format!("<< /Type /Pages /Count {} /Kids [{}] >>", pages.len(), enfants.join(" "));
    objet(&mut sortie, &[liste.as_bytes()]);
    for (i, jpeg) in pages.iter().enumerate() {
        let (large, haut, couleurs) = mesure(jpeg)?;
        let (l, h) = (large * 72 / POINTS, haut * 72 / POINTS);
        let espace = if couleurs == 1 { "DeviceGray" } else { "DeviceRGB" };
        let n = 3 + i * 3;
        let page = format!(
            "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {l} {h}] /Contents {} 0 R /Resources << /XObject << /I {} 0 R >> >> >>",
            n + 1,
            n + 2
        );
        objet(&mut sortie, &[page.as_bytes()]);
        let dessin = format!("q {l} 0 0 {h} 0 0 cm /I Do Q");
        let dessin = format!("<< /Length {} >>\nstream\n{dessin}\nendstream", dessin.len());
        objet(&mut sortie, &[dessin.as_bytes()]);
        let image = format!(
            "<< /Type /XObject /Subtype /Image /Width {large} /Height {haut} /ColorSpace /{espace} /BitsPerComponent 8 /Filter /DCTDecode /Length {} >>\nstream\n",
            jpeg.len()
        );
        objet(&mut sortie, &[image.as_bytes(), jpeg, b"\nendstream"]);
    }
    let table = sortie.len();
    let mut fin = format!("xref\n0 {}\n0000000000 65535 f \n", places.len() + 1);
    for place in &places {
        fin.push_str(&format!("{place:010} 00000 n \n"));
    }
    fin.push_str(&format!(
        "trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{table}\n%%EOF\n",
        places.len() + 1
    ));
    sortie.extend(fin.as_bytes());
    Some(sortie)
}

/// Le PDF, dans Documents. Un fichier du même nom n'est jamais remplacé.
pub(crate) fn enregistrer(pages: &[PathBuf], dossier: &Path, base: &str) -> Result<PathBuf, String> {
    let lues: Result<Vec<_>, _> = pages.iter().map(std::fs::read).collect();
    let lues = lues.map_err(|e| e.to_string())?;
    if let Some(n) = lues.iter().position(|p| !entiere(p)) {
        return Err(format!("page {} coupée", n + 1));
    }
    let contenu = pdf(&lues).ok_or("page illisible")?;
    for n in 1..1000 {
        let nom = if n == 1 { format!("{base}.pdf") } else { format!("{base} ({n}).pdf") };
        let chemin = dossier.join(nom);
        match poser_neuf(&chemin, &contenu) {
            Ok(()) => {
                oublier(pages);
                return Ok(chemin);
            }
            Err(e) if e.kind() == ErrorKind::AlreadyExists => {}
            Err(e) => return Err(e.to_string()),
        }
    }
    Err("aucun nom libre".into())
}

/// Le nom se prend en créant le fichier : deux fenêtres ne peuvent pas choisir le même.
fn poser_neuf(chemin: &Path, contenu: &[u8]) -> std::io::Result<()> {
    let mut fichier = std::fs::File::create_new(chemin)?;
    let ecrit = fichier.write_all(contenu).and_then(|()| fichier.sync_all());
    if ecrit.is_err() {
        // Créé à l'instant : c'est le nôtre, à moitié écrit. Les pages restent pour un autre essai.
        abib_etat::oter(chemin);
    }
    ecrit
}

pub(crate) fn oublier(pages: &[PathBuf]) {
    for page in pages {
        abib_etat::oter(page);
        // Le dossier de cette lecture part avec sa dernière page.
        let _ = page.parent().map(std::fs::remove_dir);
    }
}

#[cfg(test)]
mod essais {
    use super::*;

    #[test]
    fn le_chargeur_et_la_vitre_sont_lus() {
        let texte = "    --source Flatbed|ADF|ADF Duplex [Flatbed]\n  -x 0..215.9mm [215.9]\n  -y 0..200mm (in steps) [200]\n";
        assert_eq!(options(texte), (Some("ADF".into()), (210, 200)));
        assert_eq!(options("rien"), (None, (210, 297)));
    }

    #[test]
    fn imp_008_une_page_coupee_ou_ancienne_n_entre_pas() {
        let session = std::env::temp_dir().join(format!("abib-scan-{}", std::process::id()));
        std::fs::create_dir_all(session.join("abib-numeriser/4194999-0")).unwrap();
        let coupee = vec![0xff, 0xd8, 0xff, 0xc0, 0, 11, 8, 0x0d, 0xb4, 0x09, 0xb0, 1, 0, 0, 0];
        let mut bonne = coupee.clone();
        bonne.extend([0xff, 0xda, 0, 2, 0x12, 0xff, 0xd9]);
        assert!(entiere(&bonne) && !entiere(&coupee));
        let (avant, ici) = (atelier(&session).unwrap(), atelier(&session).unwrap());
        assert!(!session.join("abib-numeriser/4194999-0").exists(), "une fenêtre disparue ne laisse rien");
        for n in 1..=3 {
            std::fs::write(avant.join(format!("page-00{n}.jpg")), &bonne).unwrap();
        }
        assert_eq!(ramasser(&ici), (Vec::new(), false));
        std::fs::write(ici.join("page-001.jpg"), &bonne).unwrap();
        assert_eq!(ramasser(&ici), (vec![ici.join("page-001.jpg")], false), "aucune page d'avant");
        std::fs::write(ici.join("page-002.jpg"), &coupee).unwrap();
        let (pages, arretee) = ramasser(&ici);
        assert!(pages.len() == 1 && arretee);
        let toutes = [ici.join("page-001.jpg"), ici.join("page-002.jpg")];
        assert!(enregistrer(&toutes, &session, "x").is_err() && toutes.iter().all(|p| p.exists()));
        // Un nom pris, même par un lien qui ne mène nulle part, reste à son maître.
        std::fs::write(session.join("x.pdf"), "autre").unwrap();
        std::os::unix::fs::symlink(session.join("nulle-part"), session.join("x (2).pdf")).unwrap();
        assert_eq!(enregistrer(&pages, &session, "x"), Ok(session.join("x (3).pdf")));
        assert!(!pages[0].exists() && !session.join("nulle-part").exists());
        assert_eq!(std::fs::read(session.join("x.pdf")).unwrap(), b"autre");
        std::fs::remove_dir_all(session).unwrap();
    }

    #[test]
    fn imp_s4_trois_pages_un_seul_pdf() {
        // Le début d'un JPEG gris de 2480 sur 3508 points.
        let jpeg = vec![0xff, 0xd8, 0xff, 0xc0, 0, 11, 8, 0x0d, 0xb4, 0x09, 0xb0, 1, 0, 0, 0];
        let fait = String::from_utf8_lossy(&pdf(&[jpeg.clone(), jpeg.clone(), jpeg]).unwrap()).into_owned();
        assert!(fait.contains("/Count 3"));
        assert_eq!(fait.matches("/MediaBox [0 0 595 841]").count(), 3);
        assert_eq!(pdf(&[vec![0xff, 0xd8, 0, 0]]), None);
    }
}
