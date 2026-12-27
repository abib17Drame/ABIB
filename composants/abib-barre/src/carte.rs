// SPDX-License-Identifier: GPL-3.0-or-later
//! La carte du clavier : ce que chaque touche écrit maintenant, et comment faire les signes du français (SAI-001).
//! Tout vient de l'agencement que le compositeur envoie. Aucune table d'agencement n'est écrite ici.
use abib_textes::Langue;
use xkbcommon::xkb;

use crate::feuille::{Acte, Demande, Feuille, Onglet, Rangee};
use crate::services::textes;

/// Rangée, place de la première touche en largeurs de touche, premier code et nombre de codes.
const PLACES: [(u8, f64, u32, u32); 6] = [
    (0, 0.0, 49, 1),
    (0, 1.0, 10, 12),
    (1, 1.5, 24, 12),
    (2, 1.75, 38, 11),
    (2, 12.75, 51, 1),
    (3, 2.25, 52, 10),
];
/// La touche `<` des claviers européens. Un clavier américain ne l'a pas : elle se propose en dernier.
const CHEVRON: (u8, f64, u32, u32) = (3, 1.25, 94, 1);
const ALT_DROITE: u32 = 108;
pub const RANGEES: u8 = 4;
/// Largeur de la rangée la plus longue, en touches.
pub const COLONNES: f64 = 13.75;

const SIGNES: &str = "éèêëàçùœ«»€ÉÈÊÀÇŒ";
/// Une touche morte, puis la lettre. Le second signe s'écrit sur la touche.
const MORTES: [(u32, &str); 5] = [
    (xkb::keysyms::KEY_dead_acute, "´"),
    (xkb::keysyms::KEY_dead_grave, "`"),
    (xkb::keysyms::KEY_dead_circumflex, "^"),
    (xkb::keysyms::KEY_dead_diaeresis, "¨"),
    (xkb::keysyms::KEY_dead_cedilla, "¸"),
];
/// Lettre accentuée, accent de `MORTES`, lettre nue, et les deux touches de composition.
const RECETTES: [(char, usize, char, &str); 17] = [
    ('é', 0, 'e', "'e"),
    ('è', 1, 'e', "`e"),
    ('ê', 2, 'e', "^e"),
    ('ë', 3, 'e', "\"e"),
    ('à', 1, 'a', "`a"),
    ('ç', 4, 'c', ",c"),
    ('ù', 1, 'u', "`u"),
    ('É', 0, 'E', "'E"),
    ('È', 1, 'E', "`E"),
    ('Ê', 2, 'E', "^E"),
    ('À', 1, 'A', "`A"),
    ('Ç', 4, 'C', ",C"),
    ('œ', 9, 'o', "oe"),
    ('Œ', 9, 'O', "OE"),
    ('«', 9, '<', "<<"),
    ('»', 9, '>', ">>"),
    ('€', 9, '=', "=e"),
];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Geste {
    pub maj: bool,
    pub altgr: bool,
    /// Rang dans `Carte::touches`.
    pub touche: usize,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Touche {
    pub rangee: u8,
    pub place: f64,
    /// Ce qu'elle écrit avec les touches tenues en ce moment.
    pub ecrit: String,
    /// Ce qui est gravé dessus.
    pub grave: String,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Carte {
    /// Le nom donné par Linux.
    pub nom: String,
    pub touches: Vec<Touche>,
    /// Le signe, puis les gestes dans l'ordre. Sans geste : ce clavier ne sait pas l'écrire.
    pub signes: Vec<(char, Vec<Geste>)>,
    /// Alt droite se tape d'abord, puis deux touches.
    pub compose: bool,
}

fn places() -> impl Iterator<Item = (u8, f64, u32)> {
    let suite = |(rangee, debut, code, n): (u8, f64, u32, u32)| {
        (0..n).map(move |i| (rangee, debut + f64::from(i), code + i))
    };
    PLACES.into_iter().chain([CHEVRON]).flat_map(suite)
}

fn mot(etat: &xkb::State, code: u32) -> String {
    let signe = etat.key_get_one_sym(code.into());
    let ecrit = etat.key_get_utf8(code.into());
    if !ecrit.is_empty() && !ecrit.chars().any(char::is_control) {
        return ecrit;
    }
    let morte = MORTES.iter().find(|(m, _)| *m == signe.raw()).map(|(_, s)| (*s).to_owned());
    morte.unwrap_or_else(|| {
        if xkb::keysym_get_name(signe).starts_with("dead_") { "◌".into() } else { String::new() }
    })
}

/// `tenues` : le masque des touches tenues. `groupe` : lequel des agencements est actif.
pub fn lire(agencement: &xkb::Keymap, tenues: u32, groupe: u32) -> Carte {
    let mut etat = xkb::State::new(agencement);
    let masque = |nom: &str| match agencement.mod_get_index(nom) {
        xkb::MOD_INVALID => 0,
        i => 1_u32.checked_shl(i).unwrap_or(0),
    };
    let (maj, altgr) = (masque(xkb::MOD_NAME_SHIFT), masque("Mod5"));
    etat.update_mask(0, 0, 0, 0, 0, groupe);
    let compose = etat.key_get_one_sym(ALT_DROITE.into()).raw() == xkb::keysyms::KEY_Multi_key;
    let mut touches: Vec<Touche> = places()
        .map(|(rangee, place, code)| {
            let nu = mot(&etat, code);
            let grave = if nu.chars().all(|c| c.is_ascii_alphabetic()) { nu.to_uppercase() } else { nu };
            Touche { rangee, place, ecrit: String::new(), grave }
        })
        .collect();
    // Tout ce qui s'écrit d'un geste, du plus simple au plus lourd.
    let mut gestes: Vec<(String, u32, Geste)> = Vec::new();
    for (m, a) in [(false, false), (true, false), (false, true), (true, true)] {
        let tenu = if m { maj } else { 0 } | if a { altgr } else { 0 };
        etat.update_mask(tenu, 0, 0, 0, 0, groupe);
        for (touche, (.., code)) in places().enumerate() {
            let signe = etat.key_get_one_sym(code.into()).raw();
            gestes.push((etat.key_get_utf8(code.into()), signe, Geste { maj: m, altgr: a, touche }));
        }
    }
    let ecrire = |c: char| {
        let mut octets = [0; 4];
        let voulu = &*c.encode_utf8(&mut octets);
        gestes.iter().find(|(e, ..)| e == voulu).map(|(.., g)| g.clone())
    };
    let recette = |c: char| -> Vec<Geste> {
        if let Some(g) = ecrire(c) {
            return vec![g];
        }
        let Some((_, accent, lettre, deux)) = RECETTES.iter().find(|r| r.0 == c) else { return Vec::new() };
        let mort = MORTES.get(*accent).and_then(|(m, _)| gestes.iter().find(|(_, s, _)| s == m));
        if let (Some((.., mort)), Some(lettre)) = (mort, ecrire(*lettre)) {
            return vec![mort.clone(), lettre];
        }
        let deux: Option<Vec<Geste>> = deux.chars().map(ecrire).collect();
        deux.filter(|_| compose).unwrap_or_default()
    };
    // Ce qui est gravé sur la touche ne s'explique pas.
    let direct = |g: &[Geste]| matches!(g, [g] if !g.maj && !g.altgr);
    let signes = SIGNES.chars().map(|c| (c, recette(c))).filter(|(_, g)| !direct(g)).collect();
    etat.update_mask(tenues, 0, 0, 0, 0, groupe);
    for (touche, (.., code)) in touches.iter_mut().zip(places()) {
        touche.ecrit = mot(&etat, code);
    }
    Carte { nom: agencement.layout_get_name(groupe).to_owned(), touches, signes, compose }
}

/// Le nom d'ABIB pour un agencement de la spec, celui de Linux pour les autres.
pub fn nom(linux: &str) -> String {
    let cle = match linux {
        "French (alt.)" => "clavier-azerty",
        "English (US)" => "clavier-qwerty",
        "English (intl., with AltGr dead keys)" => "clavier-accents",
        autre => return autre.to_owned(),
    };
    textes().dire(cle, &[])
}

impl Carte {
    fn en_mots(&self, gestes: &[Geste]) -> String {
        let t = textes();
        let maj = if t.langue == Langue::Francais { "Maj" } else { "Shift" };
        let un = |g: &Geste| {
            let touche = self.touches.get(g.touche).map_or("", |t| t.grave.as_str());
            let tenues = [(g.altgr, "AltGr"), (g.maj, maj)].into_iter().filter(|(tenue, _)| *tenue);
            tenues.map(|(_, mot)| mot).chain([touche]).collect::<Vec<_>>().join(" ")
        };
        match gestes {
            [] => t.dire("carte-absent", &[]),
            [g] => un(g),
            [a, b, ..] => t.dire("carte-puis", &[("un", un(a).into()), ("deux", un(b).into())]),
        }
    }

    pub fn feuille(self) -> Feuille {
        let t = textes();
        let rangees = self
            .signes
            .iter()
            .map(|(signe, gestes)| Rangee {
                gauche: signe.to_string(),
                milieu: self.en_mots(gestes),
                actes: vec![Acte::nouveau(
                    t.dire("raccourcis-titre", &[]),
                    Demande::Montrer(Onglet::Raccourcis),
                )],
                ..Rangee::default()
            })
            .collect();
        Feuille {
            onglet: Onglet::Carte,
            titre: nom(&self.nom),
            sous: t.dire(if self.compose { "carte-compose" } else { "carte-sous" }, &[]),
            rangees,
            carte: Some(self),
            ..Feuille::default()
        }
    }
}

#[cfg(test)]
mod essais {
    use super::*;

    fn agencement(noms: &str, variantes: &str, options: &str) -> xkb::Keymap {
        let contexte = xkb::Context::new(xkb::CONTEXT_NO_FLAGS);
        let options = Some(options.to_owned());
        xkb::Keymap::new_from_names(&contexte, "", "", noms, variantes, options, xkb::KEYMAP_COMPILE_NO_FLAGS)
            .expect("les agencements de Linux : paquet xkb-data ou xkeyboard-config")
    }

    fn dit(carte: &Carte, signe: char) -> String {
        carte.signes.iter().find(|(s, _)| *s == signe).map_or("direct".into(), |(_, g)| carte.en_mots(g))
    }

    /// SAI-S1 : chaque signe se tape sur les trois agencements, et la carte dit vrai.
    #[test]
    fn les_trois_agencements_ecrivent_tout_le_francais() {
        for (nom, variante, options) in
            [("fr", "oss", ""), ("us", "", "compose:ralt"), ("us", "altgr-intl", "")]
        {
            let carte = lire(&agencement(nom, variante, options), 0, 0);
            assert!(carte.signes.iter().all(|(_, g)| !g.is_empty()), "{nom} {variante} : {:?}", carte.signes);
            assert_ne!(super::nom(&carte.nom), carte.nom, "ABIB n'a pas de nom pour lui");
        }
        // L'AZERTY de base ne sait pas écrire É ni œ : c'est pour cela qu'ABIB prend la variante « oss ».
        let base = lire(&agencement("fr", "", ""), 0, 0);
        assert_eq!(dit(&base, 'œ'), textes().dire("carte-absent", &[]));
    }

    #[test]
    fn la_carte_suit_altgr_et_l_agencement_actif() {
        let deux = agencement("us,fr", ",oss", "compose:ralt");
        let voir = |tenues, groupe| {
            let carte = lire(&deux, tenues, groupe);
            (carte.nom.clone(), carte.touches[2].ecrit.clone(), carte.compose)
        };
        let altgr = 1 << deux.mod_get_index("Mod5");
        assert_eq!(voir(0, 0), ("English (US)".into(), "2".into(), true));
        assert_eq!(voir(0, 1), ("French (alt.)".into(), "é".into(), false));
        assert_eq!(voir(altgr, 1).1, "~");
        assert_eq!(voir(altgr | 1, 1).1, "É");
    }

    /// Les recettes de composition sont celles de la table du système, pas les nôtres.
    #[test]
    fn la_composition_dit_vrai() {
        let contexte = xkb::Context::new(xkb::CONTEXT_NO_FLAGS);
        let locale = std::ffi::OsStr::new("en_US.UTF-8");
        let table =
            xkb::compose::Table::new_from_locale(&contexte, locale, xkb::compose::COMPILE_NO_FLAGS).unwrap();
        for (signe, .., deux) in RECETTES {
            let mut etat = xkb::compose::State::new(&table, xkb::compose::STATE_NO_FLAGS);
            etat.feed(xkb::Keysym::new(xkb::keysyms::KEY_Multi_key));
            deux.chars().for_each(|c| {
                etat.feed(xkb::utf32_to_keysym(c.into()));
            });
            assert_eq!(etat.utf8().as_deref(), Some(signe.to_string().as_str()), "{signe} : {deux}");
        }
    }
}
