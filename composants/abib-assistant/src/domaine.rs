// SPDX-License-Identifier: GPL-3.0-or-later
//! Le diagnostic : des mesures, des seuils, une conclusion. Écrit en données dans `pannes.json`, sans modèle.
use std::collections::BTreeMap;

use serde::Deserialize;

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Valeur {
    Nombre(f64),
    Mot(String),
}

impl Valeur {
    pub(crate) fn oui_non(vrai: bool) -> Self {
        Self::Mot(if vrai { "oui" } else { "non" }.into())
    }
}

pub(crate) type Mesures = BTreeMap<String, Valeur>;

#[derive(Debug, Deserialize)]
#[serde(untagged)]
enum Borne {
    Nombre(f64),
    Mot(String),
}

/// `[mesure, comparaison]` ou `[mesure, comparaison, borne]`.
#[derive(Debug, Deserialize)]
#[serde(untagged)]
enum Condition {
    Bornee(String, String, Borne),
    Seule(String, String),
}

impl Condition {
    fn mesure(&self) -> &str {
        let (Self::Bornee(m, ..) | Self::Seule(m, _)) = self;
        m
    }

    /// Une mesure absente ne prouve rien : seule `absent` s'en contente (DIA-002).
    fn tient(&self, mesures: &Mesures) -> bool {
        let lue = mesures.get(self.mesure());
        match self {
            Self::Seule(_, c) if c == "absent" => lue.is_none(),
            Self::Seule(..) => lue.is_some(),
            Self::Bornee(_, c, borne) => match (lue, borne) {
                (Some(Valeur::Nombre(v)), Borne::Nombre(b)) => match c.as_str() {
                    "<" => v < b,
                    ">" => v > b,
                    "=" => (v - b).abs() < f64::EPSILON,
                    _ => false,
                },
                (Some(Valeur::Mot(v)), Borne::Mot(b)) => match c.as_str() {
                    "=" => v == b,
                    "!=" => v != b,
                    "contient" => v.contains(b.as_str()),
                    _ => false,
                },
                _ => false,
            },
        }
    }
}

#[derive(Debug, Deserialize)]
pub(crate) struct Regle {
    pub(crate) id: String,
    si: Vec<Condition>,
    /// `aide`, `ouvrir`, `regler`, `relancer` ou `fermer`. La liste est fermée.
    pub(crate) action: String,
    /// `$mesure` prend la valeur lue.
    cible: String,
    pub(crate) annulable: bool,
}

#[cfg(test)]
impl Regle {
    pub(crate) fn cible(&self) -> &str {
        &self.cible
    }
}

#[derive(Debug, Deserialize)]
pub(crate) struct Panne {
    pub(crate) id: String,
    mots: Vec<String>,
    /// Ce que l'on montre quand rien n'est trouvé.
    pub(crate) controles: Vec<String>,
    pub(crate) regles: Vec<Regle>,
}

#[derive(Debug, Deserialize)]
pub(crate) struct Savoir {
    pub(crate) unites: BTreeMap<String, String>,
    pub(crate) pannes: Vec<Panne>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Cause {
    pub(crate) regle: String,
    pub(crate) action: String,
    pub(crate) cible: String,
    pub(crate) annulable: bool,
}

pub(crate) fn savoir() -> Result<Savoir, serde_json::Error> {
    serde_json::from_str(include_str!("../pannes.json"))
}

/// Minuscules, sans accent ni ponctuation, bordé d'espaces.
pub(crate) fn plier(texte: &str) -> String {
    let lettre = |c: char| match c {
        'à' | 'â' | 'ä' => 'a',
        'é' | 'è' | 'ê' | 'ë' => 'e',
        'î' | 'ï' => 'i',
        'ô' | 'ö' => 'o',
        'ù' | 'û' | 'ü' => 'u',
        'ç' => 'c',
        c if c.is_alphanumeric() => c,
        _ => ' ',
    };
    let plat: String = texte.to_lowercase().chars().map(lettre).collect();
    let plat = format!(" {} ", plat.split_whitespace().collect::<Vec<_>>().join(" "));
    // « Wi-Fi » et « wifi » sont le même mot.
    plat.replace(" wi fi ", " wifi ")
}

impl Savoir {
    pub(crate) fn panne(&self, id: &str) -> Option<&Panne> {
        self.pannes.iter().find(|p| p.id == id)
    }

    /// Les pannes dont parle une phrase, la plus probable d'abord. Vide : on ne sait pas (ASS-007).
    pub(crate) fn comprendre(&self, texte: &str) -> Vec<&Panne> {
        let phrase = plier(texte);
        let poids = |p: &Panne| {
            let vus = p.mots.iter().map(|m| plier(m));
            // Un mot plus long est plus précis : « écran externe » l'emporte sur « écran ». Le pluriel compte.
            vus.filter(|m| phrase.contains(m.as_str()) || phrase.contains(&format!("{}s ", m.trim_end())))
                .map(|m| m.trim().len())
                .sum::<usize>()
        };
        let mut trouvees: Vec<(usize, &Panne)> =
            self.pannes.iter().map(|p| (poids(p), p)).filter(|(n, _)| *n > 0).collect();
        trouvees.sort_by_key(|(n, _)| std::cmp::Reverse(*n));
        trouvees.into_iter().map(|(_, p)| p).collect()
    }
}

impl Panne {
    /// Tout ce qu'il faut mesurer pour juger cette panne.
    pub(crate) fn besoins(&self) -> Vec<&str> {
        let cibles = self.regles.iter().filter_map(|r| r.cible.strip_prefix('$'));
        let conditions = self.regles.iter().flat_map(|r| r.si.iter().map(Condition::mesure));
        let mut noms: Vec<&str> =
            self.controles.iter().map(String::as_str).chain(conditions).chain(cibles).collect();
        noms.sort_unstable();
        noms.dedup();
        noms
    }

    /// Les causes, dans l'ordre des règles. Une action sans cible connue devient une aide.
    pub(crate) fn juger(&self, mesures: &Mesures) -> Vec<Cause> {
        let cause = |r: &Regle| {
            let cible = match r.cible.strip_prefix('$') {
                None => Some(r.cible.clone()),
                Some(m) => match mesures.get(m) {
                    Some(Valeur::Mot(v)) => Some(v.clone()),
                    _ => None,
                },
            };
            let (action, cible, annulable) = match cible {
                Some(c) => (r.action.clone(), c, r.annulable),
                None => ("aide".to_owned(), self.id.clone(), true),
            };
            Cause { regle: r.id.clone(), action, cible, annulable }
        };
        self.regles.iter().filter(|r| r.si.iter().all(|c| c.tient(mesures))).map(cause).collect()
    }
}

/// `some avg60` d'un fichier `/proc/pressure/*`, en pour cent.
pub(crate) fn pression(texte: &str) -> Option<f64> {
    texte
        .lines()
        .find(|l| l.starts_with("some"))?
        .split(' ')
        .find_map(|m| m.strip_prefix("avg60="))?
        .parse()
        .ok()
}

/// Une valeur en Ko de `/proc/meminfo`.
pub(crate) fn meminfo(texte: &str, cle: &str) -> Option<f64> {
    texte
        .lines()
        .find_map(|l| l.strip_prefix(cle)?.strip_prefix(':'))?
        .split_whitespace()
        .next()?
        .parse()
        .ok()
}

/// Temps occupé et temps total de `/proc/stat`.
pub(crate) fn temps(texte: &str) -> Option<(f64, f64)> {
    let nombres: Vec<f64> =
        texte.lines().next()?.split_whitespace().skip(1).take(8).filter_map(|m| m.parse().ok()).collect();
    let total: f64 = nombres.iter().sum();
    let repos: f64 = nombres.iter().skip(3).take(2).sum();
    (total > 0.0).then_some((total - repos, total))
}

/// L'identifiant d'une application dans le nom de son unité systemd.
pub(crate) fn application(unite: &str) -> Option<String> {
    let nom = unite.strip_prefix("app-")?;
    let nom = nom
        .strip_suffix(".scope")
        .or_else(|| nom.strip_suffix(".service"))
        .or_else(|| nom.strip_suffix(".slice"))?;
    let nom = nom.replace("\\x2d", "\u{1}");
    let nom = nom.split('@').next().unwrap_or(&nom);
    let morceaux: Vec<&str> =
        nom.split('-').filter(|m| !m.is_empty() && !m.bytes().all(|o| o.is_ascii_digit())).collect();
    // « app-cosmic-org.mozilla.firefox-1234.scope » : l'identifiant est le dernier morceau pointé.
    let choisi = morceaux.iter().rev().find(|m| m.contains('.')).or_else(|| morceaux.last())?;
    Some(choisi.replace('\u{1}', "-"))
}

#[cfg(test)]
mod essais {
    use super::*;

    #[test]
    fn une_phrase_trouve_sa_panne() {
        let s = savoir().unwrap();
        let cas = [
            ("Mon ordinateur est lent", "lenteur"),
            ("pourquoi ça rame autant ?", "lenteur"),
            ("je n'entends plus le son", "pas-de-son"),
            ("mon écran externe ne marche pas", "ecran-externe"),
            ("My keyboard types the wrong letters", "clavier-inattendu"),
            ("l'imprimante n'imprime pas", "imprimante"),
            ("no internet at home", "sans-internet"),
        ];
        for (phrase, panne) in cas {
            assert_eq!(s.comprendre(phrase).first().map(|p| p.id.as_str()), Some(panne), "{phrase}");
        }
        assert!(s.comprendre("quel temps à Dakar demain").is_empty());
    }

    #[test]
    fn sans_mesure_aucune_conclusion() {
        for p in &savoir().unwrap().pannes {
            let absentes = p.juger(&Mesures::new());
            let bon = p
                .regles
                .iter()
                .filter(|r| r.si.iter().all(|c| matches!(c, Condition::Seule(_, a) if a == "absent")))
                .count();
            assert_eq!(absentes.len(), bon, "{}", p.id);
        }
    }

    #[test]
    fn les_actions_sont_connues_et_chaque_comparaison_aussi() {
        let s = savoir().unwrap();
        assert_eq!(s.pannes.len(), 20);
        for p in &s.pannes {
            assert!(p.controles.len() >= 2, "{}", p.id);
            for r in &p.regles {
                assert!(["aide", "ouvrir", "regler", "relancer", "fermer"].contains(&r.action.as_str()));
                assert!(r.action != "fermer" || !r.annulable, "fermer ne s'annule pas");
                for c in &r.si {
                    let bon = match c {
                        Condition::Seule(_, c) => ["absent", "present"].contains(&c.as_str()),
                        Condition::Bornee(_, c, Borne::Nombre(_)) => ["<", ">", "="].contains(&c.as_str()),
                        Condition::Bornee(_, c, Borne::Mot(_)) => {
                            ["=", "!=", "contient"].contains(&c.as_str())
                        }
                    };
                    assert!(bon, "{} {}", p.id, r.id);
                }
            }
        }
    }

    #[test]
    fn le_nom_d_une_application_vient_de_son_unite() {
        let cas = [
            ("app-cosmic-org.mozilla.firefox-1234.scope", "org.mozilla.firefox"),
            ("app-flatpak-org.gnome.Maps-77.scope", "org.gnome.Maps"),
            ("app-org.kde.foo\\x2dbar@9f8a.service", "org.kde.foo-bar"),
            ("app-foot-12.scope", "foot"),
        ];
        for (unite, nom) in cas {
            assert_eq!(application(unite).as_deref(), Some(nom));
        }
        assert_eq!(application("dbus.service"), None);
    }
}
