// SPDX-License-Identifier: MPL-2.0
//! La phrase du disque et sa clé de secours. Le hasard vient du noyau.
use rustix::rand::{GetRandomFlags, getrandom};

/// CHI-002.
pub const PHRASE_MIN: usize = 12;
const MOTS: usize = 5;
/// Ces lettres sont à la même place sur presque tous les claviers latins : la clé se tape même mal réglée.
const LETTRES: &[u8; 16] = b"cbdefghijklnrtuv";

fn hasard<const N: usize>() -> std::io::Result<[u8; N]> {
    let mut octets = [0; N];
    // Jusqu'à 256 octets, le noyau rend tout ou une erreur.
    if getrandom(&mut octets, GetRandomFlags::empty())? == N {
        Ok(octets)
    } else {
        Err(std::io::ErrorKind::UnexpectedEof.into())
    }
}

/// Un rang tiré au sort, sans favoriser les premiers mots.
fn rang(n: usize) -> std::io::Result<usize> {
    let n = u32::try_from(n).map_err(std::io::Error::other)?.max(1);
    let limite = u32::MAX - u32::MAX % n;
    loop {
        let tire = u32::from_ne_bytes(hasard::<4>()?);
        if tire < limite {
            return usize::try_from(tire % n).map_err(std::io::Error::other);
        }
    }
}

/// Répéter l'espace n'allonge pas une phrase : douze espaces se devinent au premier essai.
pub fn phrase_courte(phrase: &str) -> bool {
    phrase.split_whitespace().collect::<Vec<_>>().join(" ").chars().count() < PHRASE_MIN
}

/// Huit groupes de quatre lettres, celles que `cle_de_secours` tire, et rien d'autre : le Secours n'en lit pas d'autre.
pub fn cle_formee(cle: &str) -> bool {
    let groupe = |g: &str| g.len() == 4 && g.bytes().all(|b| LETTRES.contains(&b));
    cle.split('-').count() == 8 && cle.split('-').all(groupe)
}

/// Cinq mots, dans la langue de la personne.
pub fn phrase(francais: bool) -> std::io::Result<String> {
    let liste = if francais { include_str!("../mots/fr.txt") } else { include_str!("../mots/en.txt") };
    let mots: Vec<&str> = liste.lines().collect();
    let tires: std::io::Result<Vec<&str>> =
        (0..MOTS).map(|_| Ok(mots.get(rang(mots.len())?).copied().unwrap_or_default())).collect();
    Ok(tires?.join(" "))
}

/// Le premier signe que l'écran de démarrage pourrait ne pas savoir taper (SAI-005). Les accents passent souvent par une
/// touche morte, et `' " ^ ~` et l'accent grave aussi sur un QWERTY avec accents : le démarrage n'en compose aucune.
/// Une phrase refusée ici se change. Une phrase impossible à retaper ferme le disque pour toujours.
pub fn signe_perdu(phrase: &str) -> Option<char> {
    phrase.chars().find(|c| !(c.is_ascii_graphic() || *c == ' ') || matches!(c, '\'' | '"' | '^' | '~' | '`'))
}

/// 128 bits, par groupes de quatre lettres. Les traits font partie de la clé.
pub fn cle_de_secours() -> std::io::Result<String> {
    let octets = hasard::<16>()?;
    let lettre = |n: u8| char::from(LETTRES.get(usize::from(n)).copied().unwrap_or(b'c'));
    let lettres: Vec<char> = octets.iter().flat_map(|o| [lettre(o >> 4), lettre(o & 15)]).collect();
    Ok(lettres.chunks(4).map(|g| g.iter().collect::<String>()).collect::<Vec<_>>().join("-"))
}

#[cfg(test)]
mod essais {
    use super::*;

    #[test]
    fn une_phrase_tient_les_douze_signes_et_ne_se_repete_pas() {
        for francais in [true, false] {
            let (a, b) = (phrase(francais).unwrap(), phrase(francais).unwrap());
            assert_eq!(a.split(' ').count(), MOTS);
            assert!(a.len() >= PHRASE_MIN && a.is_ascii());
            assert_ne!(a, b);
        }
    }

    #[test]
    fn chi_002_des_espaces_ne_font_pas_une_phrase() {
        for courte in ["", "            ", "a            b", " onze signes"] {
            assert!(phrase_courte(courte), "{courte:?}");
        }
        assert!(!phrase_courte("douze signes") && !phrase_courte(&phrase(true).unwrap()));
    }

    #[test]
    fn chi_003_une_cle_vide_ou_etrangere_ne_passe_pas() {
        assert!(cle_formee(&cle_de_secours().unwrap()));
        let traits = "-".repeat(39);
        for fausse in ["", &traits, "aaaa-aaaa-aaaa-aaaa-aaaa-aaaa-aaaa-aaaa", "cbde-fghi"] {
            assert!(!cle_formee(fausse), "{fausse}");
        }
    }

    #[test]
    fn sai_005_la_phrase_se_retape_au_demarrage() {
        for (texte, perdu) in [
            ("canard violon pluie 12, rue !", None),
            ("un été à Dakar", Some('é')),
            ("j'aime la pluie", Some('\'')),
            ("espace\u{a0}insécable", Some('\u{a0}')),
            ("tabulation\tici", Some('\t')),
        ] {
            assert_eq!(signe_perdu(texte), perdu, "{texte}");
        }
        assert_eq!(signe_perdu(&phrase(true).unwrap()), None);
        assert_eq!(signe_perdu(&cle_de_secours().unwrap()), None);
    }

    #[test]
    fn la_cle_de_secours_se_note() {
        let cle = cle_de_secours().unwrap();
        assert_eq!(cle.len(), 39);
        assert_eq!(cle.split('-').count(), 8);
        assert!(cle.bytes().all(|b| b == b'-' || LETTRES.contains(&b)));
    }
}
