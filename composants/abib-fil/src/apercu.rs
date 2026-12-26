// SPDX-License-Identifier: GPL-3.0-or-later
//! Ce qu'un point contient, en paragraphes, sans ouvrir d'application (FIL-003).
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;

const TEXTE_MAX: u64 = 4_000_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Genre {
    Texte,
    Image,
    Autre,
}

fn nombre(octets: &[u8], ou: usize, combien: usize) -> Option<u64> {
    let morceau = octets.get(ou..ou.checked_add(combien)?)?;
    Some(morceau.iter().rev().fold(0, |v, o| v << 8 | u64::from(*o)))
}

/// Un seul fichier d'une archive ZIP. L'archive vient d'on ne sait où : chaque taille est vérifiée.
fn extraire(fichier: &mut File, voulu: &str) -> Option<Vec<u8>> {
    let taille = fichier.metadata().ok()?.len();
    let queue = taille.min(66_000);
    let mut lire = |ou: u64, combien: u64| {
        let mut octets = Vec::new();
        fichier.seek(SeekFrom::Start(ou)).ok()?;
        fichier.by_ref().take(combien.min(TEXTE_MAX * 4)).read_to_end(&mut octets).ok()?;
        Some(octets)
    };
    let fin = lire(taille - queue, queue)?;
    let pied = fin.windows(4).rposition(|f| f == b"PK\x05\x06")?;
    let table = lire(nombre(&fin, pied + 16, 4)?, nombre(&fin, pied + 12, 4)?)?;
    let mut ou = 0;
    while table.get(ou..ou + 4)? == b"PK\x01\x02" {
        let nom = usize::try_from(nombre(&table, ou + 28, 2)?).ok()?;
        let reste = usize::try_from(nombre(&table, ou + 30, 2)? + nombre(&table, ou + 32, 2)?).ok()?;
        if table.get(ou + 46..ou + 46 + nom)? == voulu.as_bytes() {
            let (methode, taille) = (nombre(&table, ou + 10, 2)?, nombre(&table, ou + 20, 4)?);
            let debut = nombre(&table, ou + 42, 4)?;
            let entete = lire(debut, 30)?;
            let donnees = debut + 30 + nombre(&entete, 26, 2)? + nombre(&entete, 28, 2)?;
            let brut = lire(donnees, taille)?;
            return match methode {
                0 => Some(brut),
                8 => miniz_oxide::inflate::decompress_to_vec_with_limit(&brut, 32_000_000).ok(),
                _ => None,
            };
        }
        ou += 46 + nom + reste;
    }
    None
}

/// Le texte entre les balises, coupé à chaque fin de paragraphe.
fn paragraphes(xml: &str, fins: &[&str]) -> Vec<String> {
    let (mut tout, mut courant, mut reste) = (Vec::new(), String::new(), xml);
    while let Some((texte, suite)) = reste.split_once('<') {
        courant.push_str(texte);
        let Some((balise, apres)) = suite.split_once('>') else { break };
        if fins.contains(&balise) {
            tout.push(std::mem::take(&mut courant));
        } else if ["text:s/", "text:tab/", "w:tab/"].contains(&balise) || balise.starts_with("text:s ") {
            courant.push(' ');
        }
        reste = apres;
    }
    let decoder = |t: String| {
        let t = t.replace("&lt;", "<").replace("&gt;", ">").replace("&quot;", "\"").replace("&apos;", "'");
        t.replace("&amp;", "&").trim().to_owned()
    };
    tout.into_iter().map(decoder).filter(|t| !t.is_empty()).collect()
}

/// `nom` donne l'extension : un point n'en a pas.
pub(crate) fn lire(contenu: &Path, nom: &Path) -> (Genre, Vec<String>) {
    let extension = nom.extension().unwrap_or_default().to_string_lossy().to_lowercase();
    let Ok(mut fichier) = File::open(contenu) else { return (Genre::Autre, Vec::new()) };
    let xml = match extension.as_str() {
        "png" | "jpg" | "jpeg" | "webp" | "gif" | "avif" | "svg" => return (Genre::Image, Vec::new()),
        "odt" | "ott" => Some(("content.xml", ["/text:p", "/text:h"].as_slice())),
        "docx" => Some(("word/document.xml", ["/w:p"].as_slice())),
        _ => None,
    };
    if let Some((dedans, fins)) = xml {
        let texte = extraire(&mut fichier, dedans).map(|o| paragraphes(&String::from_utf8_lossy(&o), fins));
        return texte.map_or((Genre::Autre, Vec::new()), |t| (Genre::Texte, t));
    }
    let mut octets = Vec::new();
    if fichier.take(TEXTE_MAX).read_to_end(&mut octets).is_err() || octets.contains(&0) {
        return (Genre::Autre, Vec::new());
    }
    // La limite peut couper une lettre accentuée en deux.
    let valides = std::str::from_utf8(&octets)
        .map_or_else(|e| if e.error_len().is_none() { e.valid_up_to() } else { 0 }, str::len);
    match std::str::from_utf8(octets.get(..valides).unwrap_or_default()) {
        Ok(t) if valides > 0 || octets.is_empty() => (Genre::Texte, t.lines().map(String::from).collect()),
        _ => (Genre::Autre, Vec::new()),
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, reason = "essai")]
mod essais {
    use super::*;

    /// FIL-S2 : les paragraphes ajoutés et retirés d'un ODT se voient sans LibreOffice.
    #[test]
    fn fil_s2_comparer() {
        let dossier = std::env::temp_dir().join(format!("abib-apercu-{}", std::process::id()));
        std::fs::create_dir_all(&dossier).unwrap();
        let odt = |nom: &str, corps: &str| {
            let chemin = dossier.join(nom);
            let xml = format!("<?xml version=\"1.0\"?><office:text>{corps}</office:text>");
            let code = "import sys,zipfile\nz=zipfile.ZipFile(sys.argv[1],'w',zipfile.ZIP_DEFLATED)\nz.writestr('mimetype','x'*99)\nz.writestr('content.xml',sys.argv[2])\nz.close()";
            let issue = std::process::Command::new("/usr/bin/python3")
                .args(["-c", code])
                .arg(&chemin)
                .arg(xml)
                .status();
            assert!(issue.unwrap().success());
            lire(&chemin, Path::new("Mémoire.odt"))
        };
        let (genre, avant) =
            odt("a", "<text:h>Titre</text:h><text:p>Un &amp; <text:span>deux</text:span></text:p>");
        let (_, apres) = odt("b", "<text:h>Titre</text:h><text:p>Chapitre<text:s/>3</text:p>");
        assert_eq!(
            (genre, avant.as_slice()),
            (Genre::Texte, ["Titre".to_owned(), "Un & deux".to_owned()].as_slice())
        );
        let suite = crate::domaine::comparer(&avant, &apres);
        assert_eq!(suite, [('-', "Un & deux".to_owned()), ('+', "Chapitre 3".to_owned())]);
        // Une archive abîmée ne fait pas tomber le service.
        std::fs::write(
            dossier.join("c"),
            b"PK\x05\x06\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff",
        )
        .unwrap();
        assert_eq!(lire(&dossier.join("c"), Path::new("x.docx")).0, Genre::Autre);
        std::fs::write(dossier.join("d"), [0, 1, 2]).unwrap();
        assert_eq!(lire(&dossier.join("d"), Path::new("x.bin")).0, Genre::Autre);
        std::fs::remove_dir_all(dossier).unwrap();
    }
}
