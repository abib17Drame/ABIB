// SPDX-License-Identifier: GPL-3.0-or-later
//! Une phrase devient une demande typée, sans modèle (ASS, niveau 0). La grammaire est stricte : un mot de trop, et
//! l'on ne sait pas (ASS-007). Ni horloge, ni disque, ni D-Bus ici : tout vient du `Contexte`.
use abib_machine::Reglage;
use abib_textes::Textes;
use chrono::{DateTime, Local, NaiveDateTime, NaiveTime, TimeDelta, TimeZone};
use serde::{Deserialize, Serialize};

use crate::domaine::{Savoir, plier};

/// Un pas, quand la personne ne dit pas combien.
const PAS: i32 = 20;
const LONGUEUR_MAX: usize = 120;
const DUREE_MAX: i64 = 31_536_000;
/// Les pages des Réglages que l'on ouvre par leur nom.
const PAGES: [(&str, &str); 24] = [
    ("reseau", "reseau"),
    ("wifi", "reseau"),
    ("network", "reseau"),
    ("ecran", "ecran"),
    ("display", "ecran"),
    ("son", "son"),
    ("sound", "son"),
    ("imprimante", "imprimantes"),
    ("imprimantes", "imprimantes"),
    ("printer", "imprimantes"),
    ("printers", "imprimantes"),
    ("clavier", "clavier"),
    ("keyboard", "clavier"),
    ("energie", "energie"),
    ("batterie", "energie"),
    ("power", "energie"),
    ("battery", "energie"),
    ("apparence", "apparence"),
    ("appearance", "apparence"),
    ("comptes", "comptes"),
    ("accounts", "comptes"),
    ("stockage", "stockage"),
    ("storage", "stockage"),
    ("applications", "applications"),
];

/// Tout ce qui peut être demandé. La liste est fermée : aucune commande libre (C6).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase", deny_unknown_fields)]
pub(crate) enum Demande {
    /// `fin` : une condition du contrat Échéances. Sans elle, le réglage reste.
    Regler {
        cle: String,
        valeur: String,
        fin: Option<String>,
    },
    /// L'identifiant d'une application installée, ou `page:son`.
    Ouvrir {
        quoi: String,
    },
    Chercher {
        texte: String,
    },
    Diagnostiquer {
        sujet: String,
    },
    /// Montre les états passés. La personne choisit lequel reprendre.
    Restaurer {
        texte: String,
    },
    Couper {
        application: String,
        fin: Option<String>,
    },
    Rappeler {
        texte: String,
        quand: String,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Application {
    pub(crate) cle: String,
    pub(crate) nom: String,
}

pub(crate) struct Contexte<'a> {
    pub(crate) applications: &'a [Application],
    pub(crate) maintenant: NaiveDateTime,
    /// La valeur actuelle d'un réglage. `None` : cette machine ne l'a pas.
    pub(crate) lire: &'a dyn Fn(Reglage) -> Option<String>,
    pub(crate) savoir: &'a Savoir,
}

/// Un mot plié, et sa place dans la phrase écrite.
#[derive(Clone, Debug)]
struct Mot {
    plat: String,
    debut: usize,
    fin: usize,
}

fn decouper(texte: &str) -> Vec<Mot> {
    let mut mots: Vec<Mot> = Vec::new();
    for (i, c) in texte.char_indices() {
        if !c.is_alphanumeric() {
            continue;
        }
        let fin = i + c.len_utf8();
        match mots.last_mut().filter(|m| m.fin == i) {
            Some(mot) => mot.fin = fin,
            None => mots.push(Mot { plat: String::new(), debut: i, fin }),
        }
    }
    for mot in &mut mots {
        plier(texte.get(mot.debut..mot.fin).unwrap_or_default()).trim().clone_into(&mut mot.plat);
    }
    mots
}

/// Combien de mots la phrase prend au début de `mots`. `None` : ce n'est pas elle.
fn debute(mots: &[Mot], phrase: &str) -> Option<usize> {
    let voulus: Vec<&str> = phrase.split(' ').collect();
    (mots.len() >= voulus.len() && mots.iter().zip(&voulus).all(|(m, v)| m.plat == *v))
        .then_some(voulus.len())
}

/// La plus longue phrase de la liste qui ouvre `mots`.
fn premiere(mots: &[Mot], phrases: &[&str]) -> Option<usize> {
    phrases.iter().filter_map(|p| debute(mots, p)).max()
}

fn apres(mots: &[Mot], n: usize) -> &[Mot] {
    mots.get(n..).unwrap_or_default()
}

fn plat(mots: &[Mot], i: usize) -> &str {
    mots.get(i).map_or("", |m| m.plat.as_str())
}

fn sans_politesse(mut mots: &[Mot]) -> &[Mot] {
    const AVANT: [&str; 13] = [
        "s il te plait",
        "s il vous plait",
        "stp",
        "svp",
        "please",
        "peux tu",
        "tu peux",
        "pouvez vous",
        "can you",
        "could you",
        "je veux",
        "je voudrais",
        "i want to",
    ];
    const FIN: [&str; 6] = ["s il te plait", "s il vous plait", "stp", "svp", "please", "merci"];
    while let Some(n) = premiere(mots, &AVANT) {
        mots = apres(mots, n);
    }
    while let Some(n) = FIN.iter().find_map(|p| {
        let depart = mots.len().checked_sub(p.split(' ').count())?;
        debute(apres(mots, depart), p)
    }) {
        mots = mots.get(..mots.len() - n).unwrap_or_default();
    }
    mots
}

const ARTICLES: [&str; 14] =
    ["le", "la", "les", "l", "mon", "ma", "mes", "the", "my", "du", "de", "des", "d", "a"];

fn sans_articles(mut mots: &[Mot]) -> &[Mot] {
    while ARTICLES.contains(&plat(mots, 0)) {
        mots = apres(mots, 1);
    }
    mots
}

/// Une heure du mur : « 18 h », « 18h30 », « 18:00 », « 6 pm », « midi ». Un nombre seul n'en est pas une.
fn heure(texte: &str, mots: &[Mot]) -> Option<(NaiveTime, usize)> {
    let entre = |mot: &str| mot.parse::<u32>().ok().filter(|m| mot.len() <= 2 && *m < 60);
    let minutes = |mot: &str| entre(mot).filter(|_| mot.len() == 2);
    let premier = plat(mots, 0);
    match premier {
        "midi" | "noon" => return Some((NaiveTime::from_hms_opt(12, 0, 0)?, 1)),
        "minuit" | "midnight" => return Some((NaiveTime::MIN, 1)),
        _ => {}
    }
    let chiffres = premier.bytes().take_while(u8::is_ascii_digit).count();
    let (nombre, colle) = premier.split_at_checked(chiffres).filter(|_| (1..=2).contains(&chiffres))?;
    let nombre: u32 = nombre.parse().ok()?;
    let douze =
        |h: u32, moitie: &str| (1..=12).contains(&h).then_some(h % 12 + if moitie == "pm" { 12 } else { 0 });
    let (h, m, pris) = if colle.is_empty() {
        let suivant = plat(mots, 1);
        // « 18:00 » : les deux points se lisent dans la phrase écrite.
        let points = mots.first().zip(mots.get(1)).and_then(|(a, b)| texte.get(a.fin..b.debut)) == Some(":");
        match suivant {
            // « 18 h 5 » se dit et s'écrit. « 18:5 » est une faute de frappe.
            "h" | "heure" | "heures" => match entre(plat(mots, 2)) {
                Some(m) => (nombre, m, 3),
                None => (nombre, 0, 2),
            },
            "am" | "pm" => (douze(nombre, suivant)?, 0, 2),
            _ if points => {
                let m = minutes(suivant)?;
                match plat(mots, 2) {
                    moitie @ ("am" | "pm") => (douze(nombre, moitie)?, m, 3),
                    _ => (nombre, m, 2),
                }
            }
            _ => return None,
        }
    } else if let Some(reste) = colle.strip_prefix('h') {
        (nombre, if reste.is_empty() { 0 } else { minutes(reste)? }, 1)
    } else if colle == "am" || colle == "pm" {
        (douze(nombre, colle)?, 0, 1)
    } else {
        return None;
    };
    Some((NaiveTime::from_hms_opt(h, m, 0)?, pris))
}

/// « 18 h », « demain à 9 h », « 9 am tomorrow », « demain matin » : la condition du contrat et les mots pris.
fn instant(texte: &str, mots: &[Mot], maintenant: NaiveDateTime) -> Option<(String, usize)> {
    let demain = |h: NaiveTime| {
        let jour = maintenant.date().succ_opt()?;
        Some(format!("date:{}", jour.and_time(h).format("%Y-%m-%dT%H:%M")))
    };
    if let Some(n) = premiere(mots, &["demain matin", "tomorrow morning"]) {
        // La même heure que « Jusqu'à demain matin » dans la Barre. L'effet montre l'heure exacte.
        return Some((demain(NaiveTime::from_hms_opt(7, 0, 0)?)?, n));
    }
    if let Some(n) = premiere(mots, &["demain", "tomorrow", "demain a", "tomorrow at"]) {
        let (h, pris) = heure(texte, apres(mots, n))?;
        return Some((demain(h)?, n + pris));
    }
    let (h, pris) = heure(texte, mots)?;
    if ["demain", "tomorrow"].contains(&plat(mots, pris)) {
        return Some((demain(h)?, pris + 1));
    }
    Some((format!("heure:{}", h.format("%H:%M")), pris))
}

fn unite(mot: &str) -> Option<i64> {
    Some(match mot {
        "s" | "seconde" | "secondes" | "second" | "seconds" => 1,
        "min" | "mn" | "minute" | "minutes" => 60,
        "h" | "heure" | "heures" | "hour" | "hours" => 3600,
        "jour" | "jours" | "day" | "days" => 86_400,
        _ => return None,
    })
}

fn nombre(mot: &str) -> Option<i64> {
    const MOTS: [(&str, i64); 26] = [
        ("un", 1),
        ("une", 1),
        ("a", 1),
        ("an", 1),
        ("one", 1),
        ("deux", 2),
        ("two", 2),
        ("trois", 3),
        ("three", 3),
        ("quatre", 4),
        ("four", 4),
        ("cinq", 5),
        ("five", 5),
        ("six", 6),
        ("sept", 7),
        ("seven", 7),
        ("huit", 8),
        ("eight", 8),
        ("dix", 10),
        ("ten", 10),
        ("quinze", 15),
        ("fifteen", 15),
        ("vingt", 20),
        ("twenty", 20),
        ("trente", 30),
        ("thirty", 30),
    ];
    let ecrit = MOTS.iter().find(|(m, _)| *m == mot).map(|(_, n)| *n);
    ecrit.or_else(|| mot.bytes().all(|c| c.is_ascii_digit()).then(|| mot.parse().ok()).flatten())
}

/// « 2 heures », « 10min », « 1h30 », « une demi-heure ». En secondes, avec les mots pris.
fn duree(mots: &[Mot]) -> Option<(i64, usize)> {
    const TOUTES: [(&str, i64); 6] = [
        ("une demi heure", 1800),
        ("half an hour", 1800),
        ("un quart d heure", 900),
        ("a quarter of an hour", 900),
        ("une heure et demie", 5400),
        ("an hour and a half", 5400),
    ];
    if let Some((s, n)) = TOUTES.iter().find_map(|(p, s)| Some((*s, debute(mots, p)?))) {
        return Some((s, n));
    }
    let premier = plat(mots, 0);
    let chiffres = premier.bytes().take_while(u8::is_ascii_digit).count();
    let (secondes, pris) = match premier.split_at_checked(chiffres) {
        Some((n, colle)) if chiffres > 0 && !colle.is_empty() => {
            let n: i64 = n.parse().ok()?;
            match colle.strip_prefix('h').filter(|m| !m.is_empty() && m.bytes().all(|c| c.is_ascii_digit())) {
                Some(m) => (n.checked_mul(3600)? + m.parse::<i64>().ok().filter(|m| *m < 60)? * 60, 1),
                None => (n.checked_mul(unite(colle)?)?, 1),
            }
        }
        _ => {
            let u = unite(plat(mots, 1))?;
            let base = nombre(premier)?.checked_mul(u)?;
            let m = plat(mots, 2);
            // « 2 h 30 », « 2 h 5 » et « 2 heures 30 minutes ».
            match ((1..=2).contains(&m.len()) && u == 3600)
                .then(|| m.parse::<i64>().ok())
                .flatten()
                .filter(|m| *m < 60)
            {
                Some(m) => (base + m * 60, 3 + usize::from(unite(plat(mots, 3)) == Some(60))),
                None => (base, 2),
            }
        }
    };
    (1..=DUREE_MAX).contains(&secondes).then_some((secondes, pris))
}

/// La fin d'un réglage : « jusqu'à 18 h », « pendant 2 heures ».
fn jusque(texte: &str, mots: &[Mot], maintenant: NaiveDateTime) -> Option<(String, usize)> {
    if let Some(n) = premiere(mots, &["jusqu a", "jusqu au", "until", "till"]) {
        let suite = apres(mots, n);
        let session = ["la deconnexion", "deconnexion", "la fin de la session", "i log out", "logout"];
        if let Some(p) = premiere(suite, &session) {
            return Some(("session".into(), n + p));
        }
        return instant(texte, suite, maintenant).map(|(c, p)| (c, n + p));
    }
    let n = premiere(mots, &["pendant", "pour", "durant", "for"])?;
    duree(apres(mots, n)).map(|(s, p)| (format!("duree:{s}"), n + p))
}

/// Le moment d'un rappel : « dans 10 minutes », « à 18 h », « demain à 9 h ».
fn a_quand(texte: &str, mots: &[Mot], maintenant: NaiveDateTime) -> Option<(String, usize)> {
    if let Some(n) = premiere(mots, &["dans", "in"]) {
        return duree(apres(mots, n)).map(|(s, p)| (format!("duree:{s}"), n + p));
    }
    if ["demain", "tomorrow"].contains(&plat(mots, 0)) {
        return instant(texte, mots, maintenant);
    }
    let n = premiere(mots, &["a", "at"])?;
    instant(texte, apres(mots, n), maintenant).map(|(c, p)| (c, n + p))
}

type Lecteur = fn(&str, &[Mot], NaiveDateTime) -> Option<(String, usize)>;

/// Retire le moment de la phrase. `Err` : il y en a deux, on ne choisit pas.
fn extraire(
    texte: &str,
    mots: &[Mot],
    maintenant: NaiveDateTime,
    lire: Lecteur,
) -> Result<(Option<String>, Vec<Mot>), ()> {
    let (mut trouve, mut reste, mut i) = (None, Vec::new(), 0);
    while let Some(mot) = mots.get(i) {
        match lire(texte, apres(mots, i), maintenant) {
            Some(_) if trouve.is_some() => return Err(()),
            Some((condition, pris)) => {
                trouve = Some(condition);
                i += pris;
            }
            None => {
                reste.push(mot.clone());
                i += 1;
            }
        }
    }
    Ok((trouve, reste))
}

/// Les mots de la personne, tels qu'elle les a écrits. Seul un moment retiré au milieu laisse une couture.
fn ecrit(texte: &str, mots: &[Mot], tous: &[Mot]) -> String {
    let mut morceaux: Vec<(usize, usize)> = Vec::new();
    for mot in mots {
        let voisin = tous.iter().position(|t| t.debut == mot.debut).and_then(|i| tous.get(i.checked_sub(1)?));
        match morceaux.last_mut().filter(|m| voisin.is_some_and(|v| v.fin == m.1)) {
            Some(morceau) => morceau.1 = mot.fin,
            None => morceaux.push((mot.debut, mot.fin)),
        }
    }
    let lire = |(a, b): &(usize, usize)| texte.get(*a..*b).unwrap_or_default();
    morceaux.iter().map(lire).collect::<Vec<_>>().join(" ")
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Verbe {
    Baisser,
    Monter,
    Mettre,
    Allumer,
    Eteindre,
    Couper,
}

const VERBES: [(Verbe, &[&str]); 6] = [
    (
        Verbe::Baisser,
        &[
            "baisse",
            "baisser",
            "diminue",
            "diminuer",
            "reduis",
            "reduire",
            "lower",
            "decrease",
            "reduce",
            "dim",
            "turn down",
        ],
    ),
    (Verbe::Monter, &["monte", "monter", "augmente", "augmenter", "raise", "increase", "turn up"]),
    (Verbe::Mettre, &["mets", "mettre", "regle", "regler", "set", "passe"]),
    (
        Verbe::Allumer,
        &["allume", "allumer", "active", "activer", "remets", "remettre", "enable", "turn on", "switch on"],
    ),
    (
        Verbe::Eteindre,
        &["eteins", "eteindre", "desactive", "desactiver", "disable", "turn off", "switch off"],
    ),
    (Verbe::Couper, &["coupe", "couper", "bloque", "bloquer", "cut", "cut off", "block", "mute"]),
];

const OBJETS: [(Reglage, &[&str]); 8] = [
    (
        Reglage::Lumiere,
        &[
            "lumiere",
            "luminosite",
            "lumiere de l ecran",
            "luminosite de l ecran",
            "brightness",
            "screen brightness",
            "light",
        ],
    ),
    (Reglage::Volume, &["son", "volume", "volume du son", "sound"]),
    (Reglage::Wifi, &["wifi", "wi fi"]),
    (Reglage::Bluetooth, &["bluetooth"]),
    (Reglage::Reseau, &["reseau", "internet", "network", "connexion"]),
    (Reglage::Nuit, &["nuit", "mode nuit", "mode sombre", "theme sombre", "dark mode", "night mode"]),
    (Reglage::Silence, &["silence", "mode silence", "mode silencieux", "ne pas deranger", "do not disturb"]),
    (
        Reglage::Energie,
        &["economie d energie", "economiseur de batterie", "mode economie", "battery saver", "power saver"],
    ),
];

/// « turn the sound down » se lit « turn down the sound ».
fn particule(mots: &[Mot]) -> Vec<Mot> {
    let mut mots = mots.to_vec();
    if ["turn", "switch"].contains(&plat(&mots, 0))
        && let Some(i) = mots.iter().position(|m| ["up", "down", "on", "off"].contains(&m.plat.as_str()))
    {
        let mot = mots.remove(i);
        mots.insert(1, mot);
    }
    mots
}

fn regler(cle: Reglage, valeur: impl ToString, fin: Option<String>) -> Demande {
    Demande::Regler { cle: cle.nom().into(), valeur: valeur.to_string(), fin }
}

fn pour_un_reglage(mots: &[Mot], fin: Option<String>, contexte: &Contexte<'_>) -> Option<Demande> {
    let silence =
        ["ne me derange pas", "ne me derangez pas", "ne pas deranger", "do not disturb", "don t disturb me"];
    if premiere(mots, &silence) == Some(mots.len()) {
        return Some(regler(Reglage::Silence, true, fin));
    }
    let mots = particule(mots);
    let (verbe, n) =
        VERBES.iter().filter_map(|(v, p)| Some((*v, premiere(&mots, p)?))).max_by_key(|(_, n)| *n)?;
    let suite = sans_articles(apres(&mots, n));
    let objet = OBJETS.iter().filter_map(|(r, p)| Some((*r, premiere(suite, p)?))).max_by_key(|(_, n)| *n);
    let Some((reglage, n)) = objet else {
        return (verbe == Verbe::Couper).then(|| couper(suite, fin, contexte)).flatten();
    };
    let reste = apres(suite, n);
    let curseur = matches!(reglage, Reglage::Lumiere | Reglage::Volume);
    match (verbe, curseur) {
        (Verbe::Baisser | Verbe::Monter | Verbe::Mettre, true) => {
            let actuelle: i32 = (contexte.lire)(reglage)?.parse().ok()?;
            let dite = plat(reste, 1).parse::<i32>().ok().filter(|v| (0..=100).contains(v));
            let unite = premiere(apres(reste, 2), &["pour cent", "percent", "points"]).unwrap_or(0);
            let entiere = reste.len() == 2 + unite;
            let sens = if verbe == Verbe::Monter { 1 } else { -1 };
            let voulue = match (plat(reste, 0), dite) {
                ("a" | "to" | "at", Some(v)) if entiere => v,
                ("de" | "by", Some(v)) if entiere && verbe != Verbe::Mettre => actuelle + sens * v,
                ("", None) if verbe != Verbe::Mettre => actuelle + sens * PAS,
                _ => return None,
            };
            Some(regler(reglage, voulue.clamp(if reglage == Reglage::Lumiere { 5 } else { 0 }, 100), fin))
        }
        // Tout le reste se dit sans complément : un mot de trop, et l'on ne sait pas.
        _ if !reste.is_empty() => None,
        (Verbe::Allumer, true) if reglage == Reglage::Volume => Some(regler(Reglage::Muet, false, fin)),
        (Verbe::Couper | Verbe::Eteindre, true) if reglage == Reglage::Volume => {
            Some(regler(Reglage::Muet, true, fin))
        }
        (Verbe::Allumer | Verbe::Mettre, false) if reglage == Reglage::Energie => {
            Some(regler(reglage, "power-saver", fin))
        }
        (Verbe::Eteindre, false) if reglage == Reglage::Energie => Some(regler(reglage, "balanced", fin)),
        // « mets le Wi-Fi » ne dit pas quoi en faire. « mets le mode nuit », si.
        (Verbe::Mettre, false) if matches!(reglage, Reglage::Nuit | Reglage::Silence) => {
            Some(regler(reglage, true, fin))
        }
        (Verbe::Allumer, false) => Some(regler(reglage, true, fin)),
        (Verbe::Eteindre, false) => Some(regler(reglage, false, fin)),
        (Verbe::Couper, false) if matches!(reglage, Reglage::Reseau | Reglage::Wifi | Reglage::Bluetooth) => {
            // « coupe internet à Firefox » parle de l'application.
            Some(regler(reglage, false, fin))
        }
        _ => None,
    }
}

/// « Firefox », « le réseau de Firefox » ou « Firefox's network ».
fn couper(mots: &[Mot], fin: Option<String>, contexte: &Contexte<'_>) -> Option<Demande> {
    let application = trouver(mots, contexte.applications)?;
    Some(Demande::Couper { application, fin })
}

fn reseau_d_une_application(mots: &[Mot], fin: Option<&String>, contexte: &Contexte<'_>) -> Option<Demande> {
    let (_, verbes) = VERBES.iter().find(|(v, _)| *v == Verbe::Couper)?;
    let suite = sans_articles(apres(mots, premiere(mots, verbes)?));
    let noms =
        ["reseau", "internet", "connexion", "acces reseau", "acces internet", "network", "network access"];
    let suite = apres(suite, premiere(suite, &noms)?);
    let lien = premiere(suite, &["de", "d", "a", "pour", "of", "for", "to"])?;
    couper(sans_articles(apres(suite, lien)), fin.cloned(), contexte)
}

/// Une seule application porte ce nom, ou commence par lui. Sinon on ne choisit pas.
fn trouver(mots: &[Mot], applications: &[Application]) -> Option<String> {
    let tape = mots.iter().map(|m| m.plat.as_str()).collect::<Vec<_>>().join(" ");
    if tape.is_empty() {
        return None;
    }
    let nom = |a: &Application| plier(&a.nom).trim().to_owned();
    let court = |a: &Application| a.cle.rsplit('.').next().unwrap_or_default().to_lowercase();
    let seule = |garder: &dyn Fn(&Application) -> bool| {
        let mut trouvees = applications.iter().filter(|a| garder(a));
        trouvees.next().filter(|_| trouvees.next().is_none()).map(|a| a.cle.clone())
    };
    seule(&|a| nom(a) == tape)
        .or_else(|| seule(&|a| court(a) == tape))
        .or_else(|| seule(&|a| nom(a).starts_with(&format!("{tape} "))))
}

fn ouvrir(mots: &[Mot], contexte: &Contexte<'_>) -> Option<Demande> {
    let verbes = ["ouvre", "ouvrir", "lance", "lancer", "demarre", "open", "launch", "start"];
    let suite = sans_articles(apres(mots, premiere(mots, &verbes)?));
    // Nos pages d'abord : une application qui s'appellerait « Réglages du son » ne prend pas leur place.
    let quoi = page(suite).map(|p| format!("page:{p}")).or_else(|| trouver(suite, contexte.applications))?;
    Some(Demande::Ouvrir { quoi })
}

/// « les réglages du son », « sound settings ».
fn page(suite: &[Mot]) -> Option<&'static str> {
    let reglages = ["reglages", "parametres", "settings"];
    let sujet = match suite {
        [sujet, mot] if reglages.contains(&mot.plat.as_str()) => &sujet.plat,
        [mot, reste @ ..] if reglages.contains(&mot.plat.as_str()) => match sans_articles(reste) {
            [sujet] => &sujet.plat,
            _ => return None,
        },
        _ => return None,
    };
    PAGES.iter().find(|(m, _)| m == sujet).map(|(_, page)| *page)
}

/// La demande que porte la phrase, contrôlée. `None` : on ne sait pas.
pub(crate) fn comprendre(texte: &str, contexte: &Contexte<'_>) -> Option<Demande> {
    let tous = decouper(texte);
    let mots = sans_politesse(&tous);
    let demande = lire(texte, mots, contexte)?;
    valide(&demande, contexte).then_some(demande)
}

fn lire(texte: &str, mots: &[Mot], contexte: &Contexte<'_>) -> Option<Demande> {
    const RAPPELS: [&str; 3] = ["rappelle moi", "rappelez moi", "remind me"];
    const PERDUS: [&str; 13] = [
        "je ne trouve plus",
        "je ne trouve pas",
        "je trouve plus",
        "ou est",
        "ou sont",
        "cherche",
        "chercher",
        "retrouve",
        "find",
        "search for",
        "where is",
        "where are",
        "i can t find",
    ];
    const RETOURS: [&str; 9] = [
        "reviens a",
        "revenir a",
        "restaure",
        "restaurer",
        "recupere",
        "recuperer",
        "restore",
        "go back to",
        "recover",
    ];
    // Un rappel ouvre la phrase, ou suit son moment : « demain à 9 h, rappelle-moi d'appeler ».
    if mots.iter().enumerate().any(|(i, _)| premiere(apres(mots, i), &RAPPELS).is_some()) {
        let (quand, reste) = extraire(texte, mots, contexte.maintenant, a_quand).ok()?;
        let suite = apres(&reste, premiere(&reste, &RAPPELS)?);
        let suite = apres(suite, premiere(suite, &["de", "d", "que", "qu", "to", "that"]).unwrap_or(0));
        return Some(Demande::Rappeler { texte: ecrit(texte, suite, mots), quand: quand? });
    }
    if let Some(n) = premiere(mots, &PERDUS) {
        return Some(Demande::Chercher { texte: ecrit(texte, sans_articles(apres(mots, n)), mots) });
    }
    if let Some(n) = premiere(mots, &RETOURS) {
        let mut suite = sans_articles(apres(mots, n));
        while let Some(n) = premiere(
            suite,
            &[
                "version",
                "ancienne",
                "precedente",
                "hier",
                "previous",
                "old",
                "yesterday",
                "yesterday s",
                "version of",
            ],
        ) {
            suite = sans_articles(apres(suite, n));
        }
        return Some(Demande::Restaurer { texte: ecrit(texte, suite, mots) });
    }
    if let Some(demande) = ouvrir(mots, contexte) {
        return Some(demande);
    }
    let (fin, reste) = extraire(texte, mots, contexte.maintenant, jusque).ok()?;
    if let Some(demande) = reseau_d_une_application(&reste, fin.as_ref(), contexte)
        .or_else(|| pour_un_reglage(&reste, fin, contexte))
    {
        return Some(demande);
    }
    diagnostiquer(texte, mots, contexte)
}

/// Une plainte, jamais un ordre mal compris : « ne baisse pas la lumière » ne cherche aucune panne.
fn diagnostiquer(texte: &str, mots: &[Mot], contexte: &Contexte<'_>) -> Option<Demande> {
    let autres = ["ouvre", "lance", "demarre", "open", "launch", "rappelle", "remind", "supprime", "delete"];
    let ordre = |i: usize| {
        let suite = apres(mots, i);
        VERBES.iter().any(|(_, p)| premiere(suite, p).is_some()) || autres.contains(&plat(suite, 0))
    };
    if mots.len() < 3 || (0..mots.len()).any(ordre) {
        return None;
    }
    let panne = contexte.savoir.comprendre(texte).into_iter().next()?;
    Some(Demande::Diagnostiquer { sujet: panne.id.clone() })
}

/// Les secondes qui séparent deux heures d'ici. Une nuit de changement d'heure n'en compte pas autant que les autres.
fn ecart(de: NaiveDateTime, a: NaiveDateTime) -> Option<i64> {
    let ici = |n: NaiveDateTime| {
        let heure = |n| Local.from_local_datetime(&n).earliest();
        // Une heure sautée au printemps : l'horloge montre déjà la suivante.
        heure(n).or_else(|| heure(n + TimeDelta::hours(1)))
    };
    Some((ici(a)? - ici(de)?).num_seconds())
}

/// La prochaine fois qu'il sera cette heure-là.
fn prochaine(heure: &str, maintenant: NaiveDateTime) -> Option<NaiveDateTime> {
    let jour = maintenant.date().and_time(NaiveTime::parse_from_str(heure, "%H:%M").ok()?);
    Some(if jour > maintenant { jour } else { jour + TimeDelta::days(1) })
}

fn seconde(condition: &str, maintenant: NaiveDateTime) -> Option<i64> {
    let (genre, valeur) = condition.split_once(':')?;
    match genre {
        "duree" => valeur.parse().ok().filter(|s| (1..=DUREE_MAX).contains(s)),
        "heure" => ecart(maintenant, prochaine(valeur, maintenant)?),
        "date" => {
            let quand = NaiveDateTime::parse_from_str(valeur, "%Y-%m-%dT%H:%M").ok()?;
            ecart(maintenant, quand).filter(|s| (1..=DUREE_MAX).contains(s))
        }
        _ => None,
    }
}

/// « À 18 h » devient un moment daté dès la proposition. Acceptée trop tard, elle est refusée au lieu de viser demain.
pub(crate) fn dater(demande: Demande, maintenant: NaiveDateTime) -> Demande {
    let date = |condition: String| {
        let quand = condition.strip_prefix("heure:").and_then(|h| prochaine(h, maintenant));
        quand.map_or(condition, |q| format!("date:{}", q.format("%Y-%m-%dT%H:%M")))
    };
    match demande {
        Demande::Regler { cle, valeur, fin } => Demande::Regler { cle, valeur, fin: fin.map(date) },
        Demande::Couper { application, fin } => Demande::Couper { application, fin: fin.map(date) },
        Demande::Rappeler { texte, quand } => Demande::Rappeler { texte, quand: date(quand) },
        autre => autre,
    }
}

/// Les pages que l'on ouvre par leur nom, une fois chacune.
pub(crate) fn pages() -> impl Iterator<Item = &'static str> {
    PAGES.iter().map(|(_, page)| *page).collect::<std::collections::BTreeSet<_>>().into_iter()
}

/// Perdre un de ces mots dit le contraire.
const NEGATIONS: [&str; 38] = [
    "ne", "n", "pas", "jamais", "sans", "aucun", "aucune", "sauf", "rien", "evite", "eviter", "not", "never",
    "no", "nobody", "none", "nothing", "neither", "nor", "avoid", "dont", "cannot", "cant", "without",
    "except", "unless", "wont", "shouldnt", "couldnt", "wouldnt", "isnt", "arent", "wasnt", "doesnt",
    "didnt", "havent", "hasnt", "mustnt",
];

/// Combien de négations. « Shouldn't », « won't », « can't » : l'anglais les finit toutes par un `t` seul.
fn negations(mots: &[Mot]) -> usize {
    let abrege = |a: &str| a.ends_with('n');
    let finit = |i: usize| i.checked_sub(1).and_then(|i| mots.get(i)).is_some_and(|m| abrege(&m.plat));
    let nie = |(i, m): &(usize, &Mot)| NEGATIONS.contains(&m.plat.as_str()) || (m.plat == "t" && finit(*i));
    mots.iter().enumerate().filter(nie).count()
}

/// La phrase nie quelque chose, et cette demande agit : « Ne coupe pas Firefox » ne le coupe jamais. On ne sait pas
/// ce qui est nié, alors on ne sait pas (ASS-007). « Ne me dérange pas » est la seule négation qui demande un réglage.
pub(crate) fn contredit(phrase: &str, demande: &Demande) -> bool {
    let agit = match demande {
        Demande::Regler { cle, valeur, .. } if cle == Reglage::Silence.nom() && valeur == "true" => {
            !decouper(phrase).iter().any(|m| m.plat.starts_with("derang") || m.plat == "disturb")
        }
        Demande::Regler { .. }
        | Demande::Couper { .. }
        | Demande::Ouvrir { .. }
        | Demande::Restaurer { .. } => true,
        Demande::Chercher { .. } | Demande::Diagnostiquer { .. } | Demande::Rappeler { .. } => false,
    };
    agit && negations(&decouper(phrase)) > 0
}

/// `texte` ne dit que des mots et des signes de `phrase`, en dit au moins un, et garde ses négations (ASS-003).
pub(crate) fn contient(phrase: &str, texte: &str) -> bool {
    let (dits, repris) = (decouper(phrase), decouper(texte));
    let signes = |c: char| c.is_alphanumeric() || c == ' ' || phrase.contains(c);
    texte.chars().all(signes)
        && negations(&dits) == negations(&repris)
        && !repris.is_empty()
        && repris.iter().all(|m| dits.iter().any(|d| d.plat == m.plat))
}

/// Le contrôle, séparé de la compréhension : bornes, réglage et application présents. Il sert aussi au moment d'agir.
pub(crate) fn valide(demande: &Demande, contexte: &Contexte<'_>) -> bool {
    let connue = |cle: &str| contexte.applications.iter().any(|a| a.cle == cle);
    let mots =
        |t: &str| !t.trim().is_empty() && t.chars().count() <= LONGUEUR_MAX && !t.contains(char::is_control);
    let quand = |c: &str| seconde(c, contexte.maintenant).is_some();
    match demande {
        Demande::Regler { cle, valeur, fin } => {
            let Some(reglage) = Reglage::trouver(cle) else { return false };
            let bonne = match reglage {
                Reglage::Lumiere => valeur.parse::<u8>().is_ok_and(|v| (5..=100).contains(&v)),
                Reglage::Volume => valeur.parse::<u8>().is_ok_and(|v| v <= 100),
                Reglage::Energie => ["power-saver", "balanced", "performance"].contains(&valeur.as_str()),
                // Une sortie se choisit dans une liste, pas dans une phrase.
                Reglage::Sortie => false,
                _ => ["true", "false"].contains(&valeur.as_str()),
            };
            // Déjà ainsi : il n'y a rien à proposer.
            let change = (contexte.lire)(reglage).is_some_and(|v| v != *valeur);
            bonne && change && fin.as_deref().is_none_or(|f| f == "session" || quand(f))
        }
        Demande::Ouvrir { quoi } => match quoi.strip_prefix("page:") {
            Some(page) => PAGES.iter().any(|(_, p)| *p == page),
            None => connue(quoi),
        },
        Demande::Chercher { texte } | Demande::Restaurer { texte } => mots(texte),
        Demande::Diagnostiquer { sujet } => contexte.savoir.panne(sujet).is_some(),
        // Le Témoin compte en secondes : une coupure ne sait pas attendre la fin d'une session.
        Demande::Couper { application, fin } => connue(application) && fin.as_deref().is_none_or(quand),
        Demande::Rappeler { texte, quand: moment } => mots(texte) && quand(moment),
    }
}

/// Les secondes d'une coupure. Zéro : jusqu'à nouvel ordre, et seulement si la personne n'a dit aucune fin.
pub(crate) fn secondes(fin: Option<&str>, maintenant: NaiveDateTime) -> Option<u32> {
    fin.map_or(Some(0), |f| u32::try_from(seconde(f, maintenant)?).ok().filter(|s| *s > 0))
}

/// La proposition du modèle est-elle celle de la phrase ? Il lit mieux que nous des mots libres, mais il se trompe
/// aussi d'action : ce que la phrase nomme, et ce que nos règles y lisent, l'emportent toujours (ASS-004).
pub(crate) fn concorde(phrase: &str, demande: &Demande, contexte: &Contexte<'_>) -> bool {
    if let Some(lue) = comprendre(phrase, contexte) {
        return match (&lue, demande) {
            (Demande::Regler { cle, valeur, .. }, Demande::Regler { cle: c, valeur: v, .. }) => {
                (cle, valeur) == (c, v)
            }
            (Demande::Couper { application, .. }, Demande::Couper { application: a, .. }) => application == a,
            (Demande::Ouvrir { quoi }, Demande::Ouvrir { quoi: q }) => quoi == q,
            (lue, _) => std::mem::discriminant(lue) == std::mem::discriminant(demande),
        };
    }
    let mots = decouper(phrase);
    let dit = |p: &[&str]| (0..mots.len()).any(|i| premiere(apres(&mots, i), p).is_some());
    match demande {
        // Couper le réseau demande de la nommer.
        Demande::Couper { application, .. } => {
            let nom = contexte.applications.iter().find(|a| a.cle == *application).map(|a| plier(&a.nom));
            nom.is_some_and(|n| n.split_whitespace().any(|n| n.len() > 2 && mots.iter().any(|m| m.plat == n)))
        }
        Demande::Regler { cle, valeur, .. } => {
            let Some(voulu) = Reglage::trouver(cle) else { return false };
            let sien = if voulu == Reglage::Muet { Reglage::Volume } else { voulu };
            let nommes: Vec<Reglage> = OBJETS.iter().filter(|(_, p)| dit(p)).map(|(r, _)| *r).collect();
            let avant =
                (contexte.lire)(voulu).and_then(|v| v.parse::<i32>().ok()).zip(valeur.parse::<i32>().ok());
            let sens = |verbe: Verbe| VERBES.iter().any(|(v, p)| *v == verbe && dit(p));
            let contraire =
                avant.is_some_and(|(a, v)| (sens(Verbe::Baisser) && v > a) || (sens(Verbe::Monter) && v < a));
            (nommes.is_empty() || nommes.contains(&sien)) && !contraire
        }
        _ => true,
    }
}

/// Ce qui va se passer, écrit par le système depuis la demande contrôlée, jamais depuis la phrase (ASS-004).
pub(crate) fn effet(
    demande: &Demande,
    contexte: &Contexte<'_>,
    t: &Textes,
    instant: DateTime<Local>,
) -> String {
    let quand = |c: &str| {
        let s = TimeDelta::seconds(seconde(c, contexte.maintenant).unwrap_or(0));
        // Une durée finit entre deux minutes : on montre la minute.
        t.quand(instant + s, instant.date_naive())
    };
    let nom = |cle: &str| {
        contexte.applications.iter().find(|a| a.cle == cle).map_or(cle, |a| a.nom.as_str()).to_owned()
    };
    let avec_fin = |dit: String, fin: Option<&str>| match fin {
        None => dit,
        Some("session") => format!("{dit}, {}", t.dire("demande-session", &[])),
        Some(f) => format!("{dit}, {}", t.dire("demande-jusqua", &[("quand", quand(f).into())])),
    };
    match demande {
        Demande::Regler { cle, valeur, fin } => {
            let reglage = t.dire(&format!("demande-reglage-{cle}"), &[]);
            let montrer = |v: &str| match v {
                "true" => t.dire("valeur-oui", &[]),
                "false" => t.dire("valeur-non", &[]),
                v if v.bytes().all(|c| c.is_ascii_digit()) => {
                    t.dire("demande-pour-cent", &[("n", v.to_owned().into())])
                }
                v => t.dire(&format!("valeur-{v}"), &[]),
            };
            let avant = Reglage::trouver(cle).and_then(|r| (contexte.lire)(r)).unwrap_or_default();
            let valeurs = [
                ("reglage", reglage.into()),
                ("avant", montrer(&avant).into()),
                ("apres", montrer(valeur).into()),
            ];
            avec_fin(t.dire("demande-regler", &valeurs), fin.as_deref())
        }
        Demande::Ouvrir { quoi } => match quoi.strip_prefix("page:") {
            Some(page) => {
                t.dire("demande-page", &[("nom", t.dire(&format!("demande-page-{page}"), &[]).into())])
            }
            None => t.dire("demande-ouvrir", &[("nom", nom(quoi).into())]),
        },
        Demande::Chercher { texte } => t.dire("demande-chercher", &[("texte", texte.clone().into())]),
        Demande::Diagnostiquer { sujet } => {
            let titre =
                crate::aide::pages(t.langue).into_iter().find(|p| p.id == sujet).map_or("", |p| p.titre);
            t.dire("demande-diagnostiquer", &[("titre", titre.into())])
        }
        Demande::Restaurer { texte } => t.dire("demande-restaurer", &[("texte", texte.clone().into())]),
        Demande::Couper { application, fin } => {
            avec_fin(t.dire("demande-couper", &[("nom", nom(application).into())]), fin.as_deref())
        }
        Demande::Rappeler { texte, quand: moment } => {
            t.dire("demande-rappeler", &[("texte", texte.clone().into()), ("quand", quand(moment).into())])
        }
    }
}

impl Demande {
    /// Ce que l'interface doit ouvrir elle-même : le genre et la cible. `None` : un service agit.
    pub(crate) fn a_ouvrir(&self) -> Option<(&'static str, String)> {
        Some(match self {
            Self::Ouvrir { quoi } => match quoi.strip_prefix("page:") {
                Some(page) => ("page", page.to_owned()),
                None => ("application", quoi.clone()),
            },
            Self::Chercher { texte } => ("chercher", texte.clone()),
            Self::Restaurer { texte } => ("fil", texte.clone()),
            Self::Diagnostiquer { sujet } => ("aide", sujet.clone()),
            Self::Regler { .. } | Self::Couper { .. } | Self::Rappeler { .. } => return None,
        })
    }
}

#[cfg(test)]
#[path = "demande_essais.rs"]
pub(crate) mod essais;

#[cfg(test)]
mod negations {
    use super::{Demande, contredit};

    #[test]
    fn nier_en_anglais_ou_en_francais_n_agit_jamais() {
        let couper = Demande::Couper { application: "org.mozilla.firefox".into(), fin: None };
        for phrase in [
            "you shouldn't block Firefox",
            "I won’t block Firefox",
            "I can't let you block Firefox",
            "nobody should block Firefox",
            "no need to block Firefox",
            "évite de couper Firefox",
            "ne coupe pas Firefox",
        ] {
            assert!(contredit(phrase, &couper), "{phrase}");
        }
        for phrase in ["block Firefox", "coupe Firefox", "coupe internet à Firefox"] {
            assert!(!contredit(phrase, &couper), "{phrase}");
        }
    }
}
