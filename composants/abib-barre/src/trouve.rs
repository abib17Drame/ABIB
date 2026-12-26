// SPDX-License-Identifier: GPL-3.0-or-later
//! Ce que la Recherche sait trouver en plus des applications : réglages, volets et calcul.
use crate::barre::{Mode, plier};
use crate::systeme::{Bascule, Curseur};
use crate::textes::TEXTES;
use crate::tiroir::Tiroir;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Trouve {
    Application(usize),
    /// Avec la valeur tapée : « lumière 40 ».
    Curseur(Curseur, Option<u8>),
    Bascule(Bascule),
    Volet(Mode),
    Verrou,
    Calcul,
    Fenetre(usize),
    Fichier(usize),
    Web,
}

/// Le réglage et les mots par lesquels on le cherche, sans accent, dans les deux langues (REC-007).
const REGLAGES: &[(Trouve, &str)] = &[
    (
        Trouve::Curseur(Curseur::Lumiere, None),
        "lumiere luminosite ecran sombre clair brightness light display",
    ),
    (Trouve::Curseur(Curseur::Son, None), "son volume audio bruit fort haut-parleur sound speaker mute"),
    (Trouve::Bascule(Bascule::Wifi), "wi-fi wifi reseau internet connexion wireless network"),
    (Trouve::Bascule(Bascule::Bluetooth), "bluetooth casque ecouteurs sans-fil headset wireless"),
    (Trouve::Bascule(Bascule::Silence), "silence deranger avis notifications tranquille quiet disturb mute"),
    (Trouve::Bascule(Bascule::Nuit), "nuit sombre theme noir jour clair night dark mode"),
    (
        Trouve::Bascule(Bascule::Energie),
        "energie batterie economie puissance performance power battery saver",
    ),
    (Trouve::Bascule(Bascule::Calme), "mouvement animations bouger vertige motion reduce animation"),
    (Trouve::Volet(Mode::Reglages), "reglages rapides tiroir quick settings"),
    (Trouve::Volet(Mode::Agenda), "agenda calendrier date jour mois calendar today"),
    (
        Trouve::Volet(Mode::Arret),
        "eteindre redemarrer arreter veille quitter shut down restart sleep power off",
    ),
    (Trouve::Verrou, "verrouiller verrou bloquer partir lock leave"),
];

impl Trouve {
    /// Stable tant que la liste vit : sert au lecteur d'écran.
    pub fn numero(self) -> usize {
        match self {
            Self::Application(i) => 100 + i,
            Self::Fenetre(i) => 100_000 + i,
            Self::Fichier(i) => 200_000 + i,
            Self::Web => 97,
            Self::Calcul => 99,
            Self::Curseur(quoi, _) => usize::from(quoi == Curseur::Son),
            autre => REGLAGES.iter().position(|(t, _)| *t == autre).unwrap_or(98),
        }
    }
}

/// À une faute près : une lettre en trop, en moins, fausse, ou deux lettres inversées. Pas sur les mots courts.
pub fn presque(tape: &str, mot: &str) -> bool {
    let (a, b): (Vec<char>, Vec<char>) = (tape.chars().collect(), mot.chars().collect());
    if a.len() < 4 || a.len().abs_diff(b.len()) > 1 {
        return false;
    }
    let debut = a.iter().zip(&b).take_while(|(x, y)| x == y).count();
    let fin = |i: usize, j: usize| a.get(debut + i..) == b.get(debut + j..);
    let inversion = a.len() == b.len()
        && debut + 1 < a.len()
        && a[debut] == b[debut + 1]
        && a[debut + 1] == b[debut]
        && fin(2, 2);
    a == b
        || inversion
        || fin(1, 0) && debut < a.len()
        || fin(0, 1) && debut < b.len()
        || debut < a.len() && fin(1, 1)
}

/// Le nombre à la fin de la demande, puis ce qui précède : « son 30 % » donne « son » et 30.
fn valeur(demande: &str) -> (&str, Option<u8>) {
    let sans = demande.trim_end().trim_end_matches('%').trim_end();
    let mots = sans.trim_end_matches(|c: char| c.is_ascii_digit());
    match sans[mots.len()..].parse::<u16>() {
        Ok(n) if mots.ends_with(char::is_whitespace) => {
            (mots.trim_end(), Some(u8::try_from(n.min(100)).unwrap_or(100)))
        }
        _ => (demande, None),
    }
}

/// Note et réglage. La demande est déjà pliée.
pub fn reglages(demande: &str, tiroir: &Tiroir) -> Vec<(u8, Trouve)> {
    let (mots, nombre) = valeur(demande);
    let mots: Vec<&str> = mots.split_whitespace().collect();
    if mots.is_empty() {
        return Vec::new();
    }
    let present = |quoi: Trouve| match quoi {
        Trouve::Curseur(c, _) => tiroir.valeur(c).is_some(),
        Trouve::Bascule(b) => tiroir.bascules().contains(&b),
        _ => true,
    };
    REGLAGES
        .iter()
        .filter(|(quoi, _)| present(*quoi) && (nombre.is_none() || matches!(quoi, Trouve::Curseur(..))))
        .filter_map(|(quoi, synonymes)| {
            let trouve =
                |liste: &str| mots.iter().all(|m| liste.split_whitespace().any(|s| s.starts_with(m)));
            let note = if trouve(&plier(&nom(*quoi, tiroir))) { 3 } else { 2 * u8::from(trouve(synonymes)) };
            let quoi = if let Trouve::Curseur(c, _) = quoi { Trouve::Curseur(*c, nombre) } else { *quoi };
            (note > 0).then_some((note, quoi))
        })
        .collect()
}

/// Vide pour une application ou un calcul : la Barre connaît leur nom.
pub fn nom(quoi: Trouve, tiroir: &Tiroir) -> String {
    let t = *TEXTES;
    match quoi {
        Trouve::Curseur(Curseur::Lumiere, _) => t.lumiere.to_owned(),
        Trouve::Curseur(Curseur::Son, _) => t.son.to_owned(),
        Trouve::Bascule(Bascule::Wifi) => t.wifi.to_owned(),
        Trouve::Bascule(quoi) => tiroir.mots(quoi).0,
        Trouve::Volet(Mode::Agenda) => t.agenda.to_owned(),
        Trouve::Volet(Mode::Arret) => t.arret.to_owned(),
        Trouve::Volet(_) => t.rapides.to_owned(),
        Trouve::Verrou => t.verrouiller.to_owned(),
        Trouve::Web => t.web.to_owned(),
        Trouve::Application(_) | Trouve::Calcul | Trouve::Fenetre(_) | Trouve::Fichier(_) => String::new(),
    }
}

/// La nature en toutes lettres, et la valeur quand il y en a une.
pub fn nature(quoi: Trouve, tiroir: &Tiroir) -> String {
    let t = *TEXTES;
    match quoi {
        Trouve::Application(_) => t.application.to_owned(),
        Trouve::Fenetre(_) => t.fenetre.to_owned(),
        Trouve::Fichier(_) => String::new(),
        Trouve::Web => format!("{} ↗", t.sort),
        Trouve::Calcul => t.calcul.to_owned(),
        Trouve::Volet(_) | Trouve::Verrou => t.action.to_owned(),
        Trouve::Bascule(quoi) => format!("{}, {}", t.reglage, tiroir.mots(quoi).1),
        Trouve::Curseur(quoi, voulue) => {
            let avant = tiroir.valeur(quoi).unwrap_or(0);
            voulue.map_or_else(
                || format!("{}, {avant}\u{a0}%", t.reglage),
                |voulue| format!("{avant}\u{a0}% → {voulue}\u{a0}%"),
            )
        }
    }
}

#[cfg(test)]
mod essais {
    use super::*;
    use crate::systeme::Systeme;

    fn tiroir() -> Tiroir {
        let mut t = Tiroir::nouveau(chrono::NaiveDate::default(), |_| 100.0);
        t.systeme = Systeme { lumiere: Some(80), son: Some((30, false)), ..Systeme::default() };
        t
    }

    #[test]
    fn une_faute_passe_deux_non() {
        for tape in ["terminal", "terminl", "termminal", "terminak", "termianl", "erminal"] {
            assert!(presque(tape, "terminal"), "{tape}");
        }
        for tape in ["tirmunal", "ter", "termi", "fichiers"] {
            assert!(!presque(tape, "terminal"), "{tape}");
        }
    }

    #[test]
    fn un_reglage_se_change_depuis_la_liste() {
        let t = tiroir();
        assert_eq!(reglages("luminosite 40", &t)[0].1, Trouve::Curseur(Curseur::Lumiere, Some(40)));
        assert_eq!(reglages("volume 300 %", &t)[0].1, Trouve::Curseur(Curseur::Son, Some(100)));
        assert_eq!(nature(Trouve::Curseur(Curseur::Son, Some(50)), &t), "30\u{a0}% → 50\u{a0}%");
        assert!(reglages("wifi", &t).is_empty(), "cette machine n'a pas de Wi-Fi");
        assert!(reglages("40", &t).is_empty());
    }

    #[test]
    fn chaque_reglage_a_trois_synonymes_et_un_numero_a_lui() {
        let mut numeros: Vec<_> = REGLAGES.iter().map(|(t, _)| t.numero()).collect();
        numeros.sort_unstable();
        numeros.dedup();
        assert_eq!(numeros.len(), REGLAGES.len());
        for (quoi, mots) in REGLAGES {
            assert!(mots.split_whitespace().count() >= 3, "{quoi:?}");
            assert_eq!(plier(mots), *mots, "{quoi:?} : sans accent ni capitale");
        }
    }
}
