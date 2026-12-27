// SPDX-License-Identifier: MPL-2.0
//! La place libre dans un volume NTFS, lue sans le monter : un montage pourrait rejouer son journal (INS-002).
//!
//! Le volume vient d'un disque inconnu : chaque nombre lu est borné avant de servir.
use std::io::{Read, Seek, SeekFrom};

/// Sixième fiche de la table des fichiers : la carte des grappes prises.
const CARTE: u64 = 6;
const DONNEES: u32 = 0x80;
const FIN: u32 = 0xffff_ffff;
/// Les deux derniers octets de chaque secteur d'une fiche sont rangés à part, par pas de 512.
const PAS: usize = 512;
const BLOC: usize = 1 << 20;

fn nombre(octets: &[u8], debut: usize, taille: usize) -> Option<u64> {
    let lus = octets.get(debut..debut.checked_add(taille)?)?;
    Some(lus.iter().rev().fold(0, |n, o| (n << 8) | u64::from(*o)))
}

fn petit(octets: &[u8], debut: usize, taille: usize) -> Option<usize> {
    usize::try_from(nombre(octets, debut, taille)?).ok()
}

struct Volume {
    grappe: u64,
    grappes: u64,
    table: u64,
    fiche: usize,
}

fn volume(amorce: &[u8]) -> Option<Volume> {
    if amorce.get(3..11)? != b"NTFS    " {
        return None;
    }
    let secteur = nombre(amorce, 0x0b, 2).filter(|s| matches!(s, 512 | 1024 | 2048 | 4096))?;
    // Au-delà de 128, c'est une puissance de deux, écrite en négatif.
    let par_grappe = match *amorce.get(0x0d)? {
        n @ 1..=128 => u64::from(n),
        n => 1_u64.checked_shl(u32::from(n.wrapping_neg())).filter(|_| n > 240)?,
    };
    let grappe = secteur * par_grappe;
    let fiche = match *amorce.get(0x40)? {
        n @ 1..=127 => grappe.checked_mul(u64::from(n))?,
        n => 1_u64.checked_shl(u32::from(n.wrapping_neg()))?,
    };
    Some(Volume {
        grappe,
        grappes: nombre(amorce, 0x28, 8)? / par_grappe,
        table: nombre(amorce, 0x30, 8)?,
        fiche: usize::try_from(fiche).ok().filter(|f| (PAS..=65_536).contains(f))?,
    })
}

/// Remet en place les octets rangés à part. Une fiche déchirée par une coupure est refusée.
fn reparer(fiche: &mut [u8]) -> Option<()> {
    if fiche.get(..4)? != b"FILE" {
        return None;
    }
    let (debut, nombre_de_mots) = (petit(fiche, 4, 2)?, petit(fiche, 6, 2)?);
    let marque = fiche.get(debut..debut + 2)?.to_vec();
    for i in 1..nombre_de_mots {
        let vrai = fiche.get(debut + 2 * i..debut + 2 * i + 2)?.to_vec();
        let place = fiche.get_mut(i * PAS - 2..i * PAS)?;
        if *place != *marque {
            return None;
        }
        place.copy_from_slice(&vrai);
    }
    Some(())
}

/// Où la carte se trouve : des suites de grappes, début et longueur, puis sa taille en octets.
fn suites(fiche: &[u8]) -> Option<(Vec<(u64, u64)>, u64)> {
    let mut ici = petit(fiche, 0x14, 2)?;
    loop {
        let genre = u32::try_from(nombre(fiche, ici, 4)?).ok()?;
        let longueur = petit(fiche, ici + 4, 4).filter(|l| *l >= 16)?;
        if genre == FIN {
            return None;
        }
        // Sans nom et hors de la fiche : le contenu principal du fichier.
        if genre == DONNEES && fiche.get(ici + 8) == Some(&1) && fiche.get(ici + 9) == Some(&0) {
            break;
        }
        ici = ici.checked_add(longueur)?;
    }
    let taille = nombre(fiche, ici + 0x30, 8)?;
    let mut lu = ici.checked_add(petit(fiche, ici + 0x20, 2)?)?;
    let (mut trouvees, mut debut) = (Vec::new(), 0_i64);
    loop {
        let tete = *fiche.get(lu)?;
        if tete == 0 {
            return Some((trouvees, taille));
        }
        let (long, saut) = (usize::from(tete & 15), usize::from(tete >> 4));
        if !(1..=8).contains(&long) || !(1..=8).contains(&saut) {
            return None;
        }
        let longueur = nombre(fiche, lu + 1, long)?;
        // Le saut est signé, sur autant d'octets qu'annoncé.
        let decale = 64 - 8 * u32::try_from(saut).ok()?;
        debut = debut.checked_add((nombre(fiche, lu + 1 + long, saut)? << decale).cast_signed() >> decale)?;
        trouvees.push((u64::try_from(debut).ok()?, longueur));
        lu += 1 + long + saut;
    }
}

/// Les octets libres. `None` : ce n'est pas du NTFS, ou il est trop abîmé pour en parler.
pub(crate) fn libre(source: &mut (impl Read + Seek)) -> Option<u64> {
    let entier = source.seek(SeekFrom::End(0)).ok()?;
    let mut lire = |place: u64, taille: usize| {
        let mut octets = vec![0; taille];
        source.seek(SeekFrom::Start(place)).ok()?;
        source.read_exact(&mut octets).ok()?;
        Some(octets)
    };
    let v = volume(&lire(0, PAS)?)?;
    // Un volume plus grand que sa partition ment : sa carte se lirait pendant des heures.
    if v.grappes.checked_mul(v.grappe)? > entier {
        return None;
    }
    let place = v.table.checked_mul(v.grappe)?.checked_add(CARTE * u64::try_from(v.fiche).ok()?)?;
    let mut fiche = lire(place, v.fiche)?;
    reparer(&mut fiche)?;
    let (suites, taille) = suites(&fiche)?;
    // Un bit par grappe. Une carte plus courte que le volume ne dit pas tout.
    let mut reste = v.grappes.div_ceil(8);
    if reste == 0 || taille < reste {
        return None;
    }
    let mut prises = 0;
    for (debut, longueur) in suites {
        let mut place = debut.checked_mul(v.grappe)?;
        let mut a_lire = longueur.checked_mul(v.grappe)?.min(reste);
        while a_lire > 0 {
            let bloc = usize::try_from(a_lire).unwrap_or(BLOC).min(BLOC);
            let mut octets = lire(place, bloc)?;
            let lus = u64::try_from(bloc).ok()?;
            (place, a_lire, reste) = (place + lus, a_lire - lus, reste - lus);
            let dernier = v.grappes % 8;
            if reste == 0 && dernier != 0 {
                // Les bits d'après la fin du volume sont toujours pris : ils ne comptent pas.
                *octets.last_mut()? &= u8::try_from((1_u16 << dernier) - 1).ok()?;
            }
            prises += octets.iter().map(|o| u64::from(o.count_ones())).sum::<u64>();
        }
    }
    (reste == 0).then(|| v.grappes.saturating_sub(prises) * v.grappe)
}

#[cfg(test)]
pub(crate) mod essais {
    use std::io::Cursor;

    use super::*;

    fn ecrire(image: &mut [u8], place: usize, octets: &[u8]) {
        image[place..place + octets.len()].copy_from_slice(octets);
    }

    /// Un volume de 1 003 grappes de 4 Kio, dont la carte tient dans deux suites. Trois cents grappes sont prises.
    pub(crate) fn exemple() -> Vec<u8> {
        let mut image = vec![0; 1003 * 4096];
        ecrire(&mut image, 3, b"NTFS    ");
        ecrire(&mut image, 0x0b, &512_u16.to_le_bytes());
        image[0x0d] = 8;
        ecrire(&mut image, 0x28, &(1003_u64 * 8 + 7).to_le_bytes());
        ecrire(&mut image, 0x30, &4_u64.to_le_bytes());
        image[0x40] = 0xf6; // 2^10 octets par fiche.
        let f = 4 * 4096 + 6 * 1024;
        ecrire(&mut image, f, b"FILE");
        ecrire(&mut image, f + 4, &0x30_u16.to_le_bytes());
        ecrire(&mut image, f + 6, &3_u16.to_le_bytes());
        ecrire(&mut image, f + 0x14, &0x38_u16.to_le_bytes());
        // D'abord un attribut sans intérêt, puis le contenu.
        ecrire(&mut image, f + 0x38, &0x10_u32.to_le_bytes());
        ecrire(&mut image, f + 0x3c, &0x18_u32.to_le_bytes());
        let a = f + 0x50;
        ecrire(&mut image, a, &DONNEES.to_le_bytes());
        ecrire(&mut image, a + 4, &0x50_u32.to_le_bytes());
        image[a + 8] = 1;
        ecrire(&mut image, a + 0x20, &0x40_u16.to_le_bytes());
        ecrire(&mut image, a + 0x30, &128_u64.to_le_bytes());
        // Une grappe en 500, puis une autre 400 plus tôt : le saut est négatif.
        ecrire(&mut image, a + 0x40, &[0x21, 1, 0xf4, 1, 0x21, 1, 0x70, 0xfe, 0]);
        for i in 0..300 {
            image[500 * 4096 + i / 8] |= 1 << (i % 8);
        }
        image[500 * 4096 + 125] |= 0b1111_1000; // Après la fin du volume.
        // Les fins de secteur, rangées à part.
        ecrire(&mut image, f + 0x30, &[9, 9, 0, 0, 0, 0]);
        ecrire(&mut image, f + 510, &[9, 9]);
        ecrire(&mut image, f + 1022, &[9, 9]);
        image
    }

    #[test]
    fn ins_003_la_place_libre_se_lit_dans_la_carte() {
        assert_eq!(libre(&mut Cursor::new(exemple())), Some(703 * 4096));
    }

    #[test]
    fn un_volume_abime_ou_menteur_ne_dit_rien() {
        let f = 4 * 4096 + 6 * 1024;
        let abimer = |place: usize, octets: &[u8]| {
            let mut image = exemple();
            ecrire(&mut image, place, octets);
            libre(&mut Cursor::new(image))
        };
        assert_eq!(abimer(3, b"MSDOS5.0"), None);
        assert_eq!(abimer(f + 510, &[1, 1]), None, "fiche déchirée");
        assert_eq!(abimer(0x28, &u64::MAX.to_le_bytes()), None, "carte trop courte");
        assert_eq!(abimer(0x28, &(1100_u64 * 8).to_le_bytes()), None, "plus grand que sa partition");
        assert_eq!(abimer(0x30, &u64::MAX.to_le_bytes()), None);
        assert_eq!(abimer(f + 0x3c, &0_u32.to_le_bytes()), None, "attribut sans fin");
        assert_eq!(libre(&mut Cursor::new(vec![0; 100])), None);
        // Un octet au hasard ne doit jamais faire tomber le programme.
        for place in (0..512).chain(f..f + 1024) {
            for octet in [0, 1, 0x7f, 0x80, 0xff] {
                let _ = abimer(place, &[octet]);
            }
        }
    }
}
