// SPDX-License-Identifier: MPL-2.0
//! Les textes visibles. Un fichier Fluent par composant et par langue, inclus dans le programme.
#![cfg_attr(
    test,
    allow(clippy::let_underscore_must_use, reason = "un essai range ses restes sans s'y arrêter")
)]
use std::sync::OnceLock;

use chrono::{DateTime, Datelike, Local, NaiveDate};
pub use fluent_bundle::FluentValue;
use fluent_bundle::concurrent::FluentBundle;
use fluent_bundle::{FluentArgs, FluentResource};
use unic_langid::LanguageIdentifier;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Langue {
    Francais,
    Anglais,
}

impl Langue {
    /// D'après la session. Une langue que l'on n'a pas donne l'anglais.
    pub fn du_systeme() -> Self {
        let lue = |v: &&str| std::env::var(v).ok().filter(|t| !t.is_empty());
        let texte = ["LC_ALL", "LC_MESSAGES", "LANG"].iter().find_map(lue).unwrap_or_default();
        if texte.starts_with("fr") { Self::Francais } else { Self::Anglais }
    }
}

/// « 8 412 fichiers » : les milliers séparés, comme chaque langue les écrit.
fn milliers(valeur: &FluentValue<'_>, signe: char) -> Option<String> {
    let FluentValue::Number(n) = valeur else { return None };
    let texte = n.as_string().into_owned();
    if texte.len() < 4 || !texte.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let mut groupe = String::new();
    for (i, c) in texte.chars().enumerate() {
        if i > 0 && (texte.len() - i).is_multiple_of(3) {
            groupe.push(signe);
        }
        groupe.push(c);
    }
    Some(groupe)
}

#[allow(missing_debug_implementations, reason = "FluentBundle ne sait pas s'écrire")]
pub struct Textes {
    paquet: FluentBundle<FluentResource>,
    pub langue: Langue,
}

impl Textes {
    /// `fr` et `en` : le contenu des deux fichiers.
    pub fn nouveau(langue: Langue, fr: &str, en: &str) -> Self {
        let (code, texte, autre) = match langue {
            Langue::Francais => ("fr", fr, en),
            Langue::Anglais => ("en", en, fr),
        };
        let langues: Vec<LanguageIdentifier> = code.parse().into_iter().collect();
        let mut paquet = FluentBundle::new_concurrent(langues);
        // Les marques d'isolement gênent les noms de fichiers copiés, et ces deux langues vont de gauche à droite.
        paquet.set_use_isolating(false);
        paquet.set_formatter(Some(match langue {
            Langue::Francais => |v, _| milliers(v, '\u{202f}'),
            Langue::Anglais => |v, _| milliers(v, ','),
        }));
        let lire =
            |texte: &str| FluentResource::try_new(texte.to_owned()).unwrap_or_else(|(partiel, _)| partiel);
        // L'autre langue dessous : une phrase oubliée s'affiche quand même en toutes lettres (LNG-006).
        paquet.add_resource_overriding(lire(autre));
        paquet.add_resource_overriding(lire(texte));
        Self { paquet, langue }
    }

    /// Une clé absente des deux langues rend la clé : l'écran reste utilisable et le manque se voit.
    pub fn dire(&self, cle: &str, valeurs: &[(&str, FluentValue<'_>)]) -> String {
        let Some(modele) = self.paquet.get_message(cle).and_then(|m| m.value()) else {
            return cle.to_owned();
        };
        let arguments: FluentArgs<'_> = valeurs.iter().map(|(n, v)| (*n, v.clone())).collect();
        self.paquet.format_pattern(modele, Some(&arguments), &mut Vec::new()).into_owned()
    }

    /// « 14:02 », « hier 18:40 », « 3 mars 9:10 » : la date dit ce qu'il faut, pas plus.
    pub fn quand(&self, instant: DateTime<Local>, aujourdhui: NaiveDate) -> String {
        let (jour, heure) = (instant.date_naive(), instant.format("%-H:%M").to_string());
        let francais = self.langue == Langue::Francais;
        if jour == aujourdhui {
            heure
        } else if jour.succ_opt() == Some(aujourdhui) {
            format!("{} {heure}", if francais { "hier" } else { "yesterday" })
        } else {
            let annee =
                if jour.year() == aujourdhui.year() { String::new() } else { format!(" {}", jour.year()) };
            let mois = self.mois(jour.month0());
            if francais {
                format!("{} {mois}{annee}, {heure}", jour.day())
            } else {
                format!("{mois} {}{annee}, {heure}", jour.day())
            }
        }
    }

    pub fn mois(&self, rang: u32) -> &'static str {
        const FR: [&str; 12] = [
            "janvier",
            "février",
            "mars",
            "avril",
            "mai",
            "juin",
            "juillet",
            "août",
            "septembre",
            "octobre",
            "novembre",
            "décembre",
        ];
        const EN: [&str; 12] = [
            "January",
            "February",
            "March",
            "April",
            "May",
            "June",
            "July",
            "August",
            "September",
            "October",
            "November",
            "December",
        ];
        let table = if self.langue == Langue::Francais { FR } else { EN };
        usize::try_from(rang).ok().and_then(|r| table.get(r)).copied().unwrap_or_default()
    }

    /// « 340 Ko », « 1,2 Go ». Base mille, comme les disques et les opérateurs.
    pub fn taille(&self, octets: u64) -> String {
        const FR: [&str; 5] = ["octets", "Ko", "Mo", "Go", "To"];
        const EN: [&str; 5] = ["bytes", "KB", "MB", "GB", "TB"];
        let francais = self.langue == Langue::Francais;
        let unites = if francais { FR } else { EN };
        let (mut dixiemes, mut rang) = (octets.saturating_mul(10), 0);
        while dixiemes >= 9_995 && rang + 1 < unites.len() {
            dixiemes = (dixiemes + 500) / 1000;
            rang += 1;
        }
        let (entier, reste) = (dixiemes / 10, dixiemes % 10);
        let unite = unites.get(rang).copied().unwrap_or_default();
        if entier < 10 && reste > 0 && rang > 0 {
            format!("{entier}{}{reste}\u{a0}{unite}", if francais { ',' } else { '.' })
        } else {
            format!("{}\u{a0}{unite}", (dixiemes + 5) / 10)
        }
    }
}

/// Les textes d'un composant, chargés au premier appel. À écrire une fois par composant.
#[macro_export]
macro_rules! textes {
    ($nom:literal) => {
        pub(crate) fn textes() -> &'static $crate::Textes {
            static LUS: std::sync::OnceLock<$crate::Textes> = std::sync::OnceLock::new();
            $crate::charger(
                &LUS,
                include_str!(concat!("../../../textes/fr/", $nom, ".ftl")),
                include_str!(concat!("../../../textes/en/", $nom, ".ftl")),
            )
        }
    };
}

#[doc(hidden)]
pub fn charger(place: &'static OnceLock<Textes>, fr: &str, en: &str) -> &'static Textes {
    place.get_or_init(|| Textes::nouveau(Langue::du_systeme(), fr, en))
}

#[cfg(test)]
#[allow(clippy::unwrap_used, reason = "essai")]
mod essais {
    use chrono::TimeZone;

    use super::*;

    fn textes(langue: Langue) -> Textes {
        let fr = "n = { $n ->\n    [one] un paragraphe\n   *[other] { $n } paragraphes\n}\n";
        Textes::nouveau(
            langue,
            fr,
            "n = { $n ->\n    [one] one paragraph\n   *[other] { $n } paragraphs\n}\n",
        )
    }

    #[test]
    fn lng_006_une_phrase_absente_se_lit_dans_l_autre_langue() {
        let t = Textes::nouveau(Langue::Francais, "a = oui", "a = yes\nb = only here");
        assert_eq!((t.dire("a", &[]), t.dire("b", &[])), ("oui".to_owned(), "only here".to_owned()));
        assert_eq!(t.dire("c", &[]), "c");
    }

    #[test]
    fn les_milliers_se_separent() {
        for (langue, attendu) in
            [(Langue::Francais, "8\u{202f}412 en 999"), (Langue::Anglais, "8,412 en 999")]
        {
            let t = Textes::nouveau(langue, "a = { $n } en { $m }", "a = { $n } en { $m }");
            assert_eq!(t.dire("a", &[("n", 8412.into()), ("m", 999.into())]), attendu);
        }
    }

    #[test]
    fn les_pluriels_suivent_la_langue() {
        let (fr, en) = (textes(Langue::Francais), textes(Langue::Anglais));
        let dire = |t: &Textes, n: u32| t.dire("n", &[("n", n.into())]);
        assert_eq!((dire(&fr, 0), dire(&fr, 3)), ("un paragraphe".into(), "3 paragraphes".into()));
        assert_eq!((dire(&en, 0), dire(&en, 1)), ("0 paragraphs".into(), "one paragraph".into()));
        assert_eq!(fr.dire("absente", &[]), "absente");
    }

    #[test]
    fn les_dates_et_les_tailles() {
        let t = textes(Langue::Francais);
        let jour = NaiveDate::from_ymd_opt(2027, 3, 2).unwrap();
        let a = |j, h| Local.with_ymd_and_hms(2027, 3, j, h, 5, 0).unwrap();
        assert_eq!(t.quand(a(2, 9), jour), "9:05");
        assert_eq!(t.quand(a(1, 18), jour), "hier 18:05");
        assert_eq!(t.quand(Local.with_ymd_and_hms(2026, 8, 9, 7, 0, 0).unwrap(), jour), "9 août 2026, 7:00");
        let tailles = [
            (0, "0\u{a0}octets"),
            (999, "999\u{a0}octets"),
            (340_000, "340\u{a0}Ko"),
            (1_240_000, "1,2\u{a0}Mo"),
        ];
        for (n, dit) in tailles {
            assert_eq!(t.taille(n), dit);
        }
        assert_eq!(textes(Langue::Anglais).taille(99_960_000_000), "100\u{a0}GB");
    }
}
