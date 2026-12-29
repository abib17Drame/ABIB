// SPDX-License-Identifier: GPL-3.0-or-later
//! Un cadre posé avec l'enfant : horaires, durée par jour, âge des applications (FAM).
//!
//! `famille` répond à une demande autorisée par polkit. `famille-garde` tient les règles et ne tourne que s'il y en a.
//! Les règles et le temps restant se lisent par tous : l'enfant voit ce qui le concerne (FAM-001).
use std::collections::{BTreeMap, HashMap, HashSet};
use std::io::{BufRead, BufReader, Read, Write};
use std::path::Path;
use std::process::Command;
use std::time::Duration;

use chrono::{Local, TimeZone, Timelike};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::domaine::personne;
use crate::secours::outils::{deja_dit, faire, tenter};
use crate::{Issue, journal, rate};

const REGLES: &str = "/var/lib/abib/famille.json";
const ACCORDS: &str = "/var/lib/abib/famille-accords.json";
const COMPTE: &str = "/var/lib/abib/famille-compte.json";
const RESTES: &str = "/run/abib-famille";
const JOUR: u32 = 24 * 60;
/// FAM-003 : cinq minutes pour finir sa phrase.
const PREVENIR: i64 = 300;
/// Rouvrir l'écran donne une minute pour demander du temps, une fois toutes les cinq minutes.
const DEMANDER: i64 = 60;
const ENTRE_DEUX: i64 = 300;
/// Un saut d'horloge plus grand, sans preuve du réseau, n'est pas cru.
const SAUT: i64 = 600;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Regles {
    /// En minutes depuis minuit. Égales : toute la journée.
    debut: u32,
    fin: u32,
    /// Par jour. Zéro : pas de limite.
    minutes: u32,
    /// Zéro : toutes les applications.
    age: u32,
}

#[derive(Deserialize)]
#[serde(tag = "acte", rename_all = "lowercase")]
enum Demande {
    Regler { compte: String, regles: Regles },
    Retirer { compte: String },
    Accorder { compte: String, minutes: u32 },
}

type Table<T> = BTreeMap<String, T>;

#[derive(Debug, Default, Serialize, Deserialize)]
struct Compte {
    /// La dernière heure vue, en secondes. Le temps ne recule pas (FAM-002).
    vu: i64,
    /// Le jour, puis les secondes passées par compte.
    jour: String,
    passees: Table<i64>,
}

/// Absent, il n'y a pas de règle. Illisible, on ne sait pas : rien ne se décide là-dessus.
fn lire<T: Default + for<'a> Deserialize<'a>>(chemin: &str) -> Issue<T> {
    abib_etat::lire(Path::new(chemin)).map(Option::unwrap_or_default).map_err(rate("famille"))
}

/// Ce que dit le fichier, ou la dernière valeur lue s'il ne se lit plus : un cadre ne tombe pas sur une panne.
fn suivre<T: Default + for<'a> Deserialize<'a>>(chemin: &str, connu: &mut T) -> Issue<()> {
    lire(chemin).map(|neuf| *connu = neuf)
}

fn garder<T: Serialize>(chemin: &str, valeur: &T) -> Issue<()> {
    abib_etat::garder(Path::new(chemin), valeur).map_err(rate("famille"))
}

/// L'heure retenue. Reculée, elle continue depuis la dernière vue. Avancée d'un coup sans que le réseau la confirme,
/// elle ne l'est pas non plus.
fn heure(vue: i64, passe: i64, horloge: i64, reseau: bool) -> i64 {
    let attendue = vue + passe;
    if horloge < attendue || (horloge > attendue + SAUT && !reseau) { attendue } else { horloge }
}

/// Secondes qui restent. `None` : aucune limite en ce moment.
fn reste(r: Regles, passees: i64, minute: u32, seconde: u32, accord: i64) -> Option<i64> {
    let mut tout = None;
    let mut borner = |n: i64| tout = Some(tout.map_or(n, |t: i64| t.min(n)).max(0));
    if r.debut != r.fin {
        let dedans = if r.debut < r.fin {
            (r.debut..r.fin).contains(&minute)
        } else {
            minute >= r.debut || minute < r.fin
        };
        let avant = i64::from((r.fin + JOUR - minute) % JOUR) * 60 - i64::from(seconde);
        borner(if dedans { avant } else { 0 });
    }
    if r.minutes > 0 {
        borner(i64::from(r.minutes) * 60 - passees);
    }
    // Un accord prolonge. Il ne raccourcit jamais ce qui restait.
    tout.map(|n| n.max(accord))
}

/// Ce que chaque âge accepte, dans les mots des éditeurs d'applications (OARS). Les réglages prudents de l'ABIB, pas
/// une norme.
const AGES: [(&str, [u8; 4]); 14] = [
    // Rien, léger, modéré, fort : l'âge à partir duquel chaque degré passe.
    ("violence-cartoon", [0, 3, 7, 12]),
    ("violence-fantasy", [0, 7, 12, 12]),
    ("violence-realistic", [0, 12, 16, 16]),
    ("violence-bloodshed", [0, 12, 16, 18]),
    ("violence-sexual", [0, 18, 18, 18]),
    ("drugs-alcohol", [0, 12, 16, 16]),
    ("drugs-narcotics", [0, 16, 16, 18]),
    ("sex-nudity", [0, 12, 16, 18]),
    ("sex-themes", [0, 12, 16, 18]),
    ("language-profanity", [0, 7, 12, 16]),
    ("language-discrimination", [0, 12, 16, 18]),
    ("social-chat", [0, 7, 12, 16]),
    ("money-purchasing", [0, 12, 16, 16]),
    ("money-gambling", [0, 16, 18, 18]),
];

fn filtre(age: u32) -> Vec<String> {
    let degre = |ages: &[u8; 4]| {
        let passe = ages.iter().rposition(|a| u32::from(*a) <= age).unwrap_or(0);
        ["none", "mild", "moderate", "intense"].get(passe).copied().unwrap_or("none")
    };
    AGES.iter().map(|(quoi, ages)| format!("{quoi}={}", degre(ages))).collect()
}

/// FAM-004 : Flatpak lit ce filtre lui-même. Au-dessus de l'âge, il demande un administrateur sur place.
fn filtrer(compte: &str, age: u32) -> Issue<()> {
    let sections = if age == 0 { Vec::new() } else { filtre(age) };
    let mut mots = vec!["set-app-filter", compte];
    mots.extend(sections.iter().map(String::as_str));
    let faire = faire(Command::new("/usr/bin/malcontent-client"), &mots);
    faire.map(drop).map_err(deja_dit("rate-age"))
}

fn connu(compte: &str) -> Issue<()> {
    let passwd = std::fs::read_to_string(crate::PASSWD).map_err(rate("comptes"))?;
    let ici = crate::domaine::comptes(&passwd).iter().any(|(nom, n)| nom == compte && personne(*n));
    ici.then_some(()).ok_or("compte-inconnu")
}

fn agir(ligne: &str) -> Issue<Value> {
    let demande: Demande = serde_json::from_str(ligne).map_err(rate("demande"))?;
    let mut regles: Table<Regles> = lire(REGLES)?;
    let mut accords: Table<i64> = lire(ACCORDS)?;
    match demande {
        Demande::Regler { compte, regles: r } => {
            connu(&compte)?;
            if r.debut >= JOUR || r.fin >= JOUR || r.minutes > JOUR || r.age > 18 {
                return Err("rate");
            }
            filtrer(&compte, r.age)?;
            regles.insert(compte, r);
        }
        Demande::Retirer { compte } => {
            // Un compte déjà parti n'a plus de filtre à lever : ses règles partent quand même.
            if connu(&compte).is_ok() {
                filtrer(&compte, 0)?;
            }
            regles.remove(&compte);
            accords.remove(&compte);
        }
        Demande::Accorder { compte, minutes } => {
            if !regles.contains_key(&compte) || !(1..=240).contains(&minutes) {
                return Err("rate");
            }
            let vu: Compte = lire(COMPTE)?;
            let maintenant = chrono::Utc::now().timestamp().max(vu.vu);
            accords.insert(compte, maintenant + i64::from(minutes) * 60);
        }
    }
    ranger(&regles, &accords)?;
    Ok(json!({ "fait": true }))
}

/// Un compte supprimé emporte ses règles : le prochain du même prénom n'en hérite pas.
pub(crate) fn oublier(compte: &str) -> Issue<()> {
    let mut regles: Table<Regles> = lire(REGLES)?;
    let mut accords: Table<i64> = lire(ACCORDS)?;
    let ici = (regles.remove(compte).is_some(), accords.remove(compte).is_some());
    if ici == (false, false) { Ok(()) } else { ranger(&regles, &accords) }
}

fn ranger(regles: &Table<Regles>, accords: &Table<i64>) -> Issue<()> {
    garder(ACCORDS, accords)?;
    if regles.is_empty() {
        std::fs::remove_file(REGLES)
            .or_else(|e| if e.kind() == std::io::ErrorKind::NotFound { Ok(()) } else { Err(e) })
            .map_err(rate("famille"))?;
    } else {
        garder(REGLES, regles)?;
    }
    Ok(())
}

pub(crate) fn repondre() {
    let mut ligne = String::new();
    let lue = BufReader::new(std::io::stdin().take(4096)).read_line(&mut ligne);
    let issue = lue.map_err(rate("demande")).and_then(|_| agir(&ligne));
    let reponse = issue.unwrap_or_else(|cle| json!({ "erreur": cle }));
    if let Err(e) = writeln!(std::io::stdout(), "{reponse}") {
        journal(&format!("réponse : {e}"));
    }
}

#[derive(Debug, Default)]
struct Session {
    id: String,
    compte: String,
    numero: String,
    devant: bool,
    fermee: bool,
    texte: bool,
}

/// `loginctl show-session` : une propriété par ligne.
fn session(id: &str, texte: &str) -> Session {
    let p: HashMap<&str, &str> = texte.lines().filter_map(|l| l.split_once('=')).collect();
    let champ = |nom: &str| p.get(nom).copied().unwrap_or_default();
    Session {
        id: id.to_owned(),
        compte: champ("Name").to_owned(),
        numero: champ("User").to_owned(),
        devant: champ("State") == "active",
        fermee: champ("LockedHint") == "yes",
        texte: champ("Type") == "tty",
    }
}

fn sessions() -> Vec<Session> {
    let dire = |mots: &[&str]| faire(Command::new("/usr/bin/loginctl"), mots).unwrap_or_default();
    let liste = dire(&["list-sessions", "--no-legend"]);
    let ids = liste.lines().filter_map(|l| l.split_whitespace().next());
    let mots = ["Name", "User", "State", "LockedHint", "Type", "Class"].map(|p| format!("--property={p}"));
    let mots: Vec<&str> = mots.iter().map(String::as_str).collect();
    ids.map(|id| (id, dire(&[&["show-session", id], &mots[..]].concat())))
        .filter(|(_, t)| t.lines().any(|l| l == "Class=user"))
        .map(|(id, t)| session(id, &t))
        .collect()
}

/// Une console n'a pas d'écran de verrouillage. Ses programmes s'arrêtent sur place, avec ce qu'ils ont en mémoire, et
/// repartent quand le temps revient : rien n'est fermé (FAM-003).
fn geler(id: &str, oui: bool) {
    let signal = if oui { "--signal=SIGSTOP" } else { "--signal=SIGCONT" };
    tenter(Command::new("/usr/bin/loginctl"), &["kill-session", signal, id]);
}

/// Les consoles arrêtées. Un garde relancé ne sait pas ce que celui d'avant avait arrêté : une console jamais vue
/// compte comme arrêtée, et un signal de trop ne lui fait rien.
#[derive(Debug, Default)]
struct Geles {
    vues: HashSet<String>,
    arretees: HashSet<String>,
}

impl Geles {
    /// Faut-il la faire repartir ? `tenue` : ses règles la veulent encore fermée.
    fn relacher(&mut self, id: &str, tenue: bool) -> bool {
        if self.vues.insert(id.to_owned()) {
            self.arretees.insert(id.to_owned());
        }
        !tenue && self.arretees.remove(id)
    }
}

/// L'avis et la page parlent la langue de l'enfant : ils partent de sa session.
fn montrer(s: &Session, unite: &str) {
    let machine = format!("--machine={}@.host", s.numero);
    tenter(Command::new("/usr/bin/systemctl"), &["--user", &machine, "start", "--no-block", unite]);
}

#[derive(Debug, Default)]
struct Suivi {
    /// 0 rien, 1 cinq minutes, 2 une minute.
    dit: u8,
    /// Le temps rendu pour demander, jusqu'à quand, et le dernier.
    sursis: Option<i64>,
    dernier: i64,
}

#[derive(Debug, PartialEq, Eq)]
enum Acte {
    Rien,
    Prevenir,
    Proposer,
    Fermer,
}

impl Suivi {
    fn pas(&mut self, reste: Option<i64>, maintenant: i64) -> Acte {
        let Some(reste) = reste else {
            *self = Self { dernier: self.dernier, ..Self::default() };
            return Acte::Rien;
        };
        if reste > 0 {
            self.sursis = None;
            let palier = if reste <= 60 { 2 } else { u8::from(reste <= PREVENIR) };
            let neuf = palier > self.dit;
            self.dit = palier;
            return if neuf { Acte::Prevenir } else { Acte::Rien };
        }
        if let Some(fin) = self.sursis {
            if maintenant < fin {
                return Acte::Rien;
            }
            self.sursis = None;
            return Acte::Fermer;
        }
        // La fin annoncée ferme tout de suite. Rouvert après coup, l'écran laisse une minute.
        let annoncee = std::mem::take(&mut self.dit) > 0;
        if annoncee || maintenant - self.dernier < ENTRE_DEUX {
            return Acte::Fermer;
        }
        (self.sursis, self.dernier) = (Some(maintenant + DEMANDER), maintenant);
        Acte::Proposer
    }
}

fn boottime() -> i64 {
    rustix::time::clock_gettime(rustix::time::ClockId::Boottime).tv_sec
}

fn a_l_heure_du_reseau() -> bool {
    let mots = ["show", "--property=NTPSynchronized", "--value"];
    faire(Command::new("/usr/bin/timedatectl"), &mots).is_ok_and(|t| t.trim() == "yes")
}

pub(crate) fn tenir() {
    // Le compteur du jour, lui, se refait : perdu, il repart de zéro et cela se dit au journal.
    let mut compte: Compte = lire(COMPTE).unwrap_or_default();
    let (mut regles, mut accords) = (Table::<Regles>::new(), Table::<i64>::new());
    let mut geles = Geles::default();
    let mut suivis: HashMap<String, Suivi> = HashMap::new();
    let (mut avant, mut ecrit) = (boottime(), 0);
    if compte.vu == 0 {
        compte.vu = chrono::Utc::now().timestamp();
    }
    // Machine éteinte : le temps a passé sans être vu. Une seule fois, l'horloge peut avancer sans preuve.
    let mut premier = true;
    let mut refermee = 0;
    loop {
        let lues = suivre(REGLES, &mut regles).is_ok();
        if regles.is_empty() && lues {
            abib_etat::oter(RESTES);
            for s in sessions().iter().filter(|s| s.texte && geles.relacher(&s.id, false)) {
                geler(&s.id, false);
            }
            return;
        }
        // Raté, la dernière table connue sert encore. La panne est au journal.
        let _connus = suivre(ACCORDS, &mut accords);
        let passe = (boottime() - avant).max(0);
        avant += passe;
        let horloge = chrono::Utc::now().timestamp();
        let sure = premier || (horloge > compte.vu + passe + SAUT && a_l_heure_du_reseau());
        compte.vu = heure(compte.vu, passe, horloge, sure);
        premier = false;
        let Some(ici) = Local.timestamp_opt(compte.vu, 0).single() else { return };
        let jour = ici.format("%F").to_string();
        if jour != compte.jour {
            compte.jour = jour;
            compte.passees.clear();
        }
        let mut serre = false;
        // Chaque session peut se dire verrouillée sans l'être. On la verrouille alors pour de vrai, chaque minute :
        // un écran déjà fermé n'y voit rien.
        let refermer = compte.vu - refermee >= 60;
        if refermer {
            refermee = compte.vu;
        }
        for s in sessions() {
            let Some(r) = regles.get(&s.compte) else {
                // Ses règles sont parties, celles d'un autre restent (FAM-007).
                if s.texte && geles.relacher(&s.id, false) {
                    geler(&s.id, false);
                }
                continue;
            };
            let accord = accords.get(&s.compte).map_or(0, |fin| (fin - compte.vu).max(0));
            let passees = compte.passees.entry(s.compte.clone()).or_default();
            // Une veille, longue, n'est pas du temps passé devant l'écran.
            if s.devant && !s.fermee && accord == 0 {
                *passees += passe.min(60);
            }
            let reste = reste(*r, *passees, ici.hour() * 60 + ici.minute(), ici.second(), accord);
            let texte = reste.map_or_else(String::new, |n| n.to_string());
            if let Err(e) = abib_etat::ecrire(&Path::new(RESTES).join(&s.compte), texte.as_bytes()) {
                journal(&format!("temps restant : {e}"));
            }
            serre |= reste.is_some_and(|n| n < 2 * PREVENIR);
            if s.texte && geles.relacher(&s.id, reste == Some(0)) {
                geler(&s.id, false);
            }
            if refermer && s.fermee && s.devant && !s.texte {
                tenter(Command::new("/usr/bin/loginctl"), &["lock-session", &s.id]);
            }
            if s.fermee || !s.devant {
                continue;
            }
            match suivis.entry(s.compte.clone()).or_default().pas(reste, compte.vu) {
                Acte::Rien => {}
                Acte::Prevenir => montrer(&s, "abib-famille-avis.service"),
                Acte::Proposer => montrer(&s, "abib-famille-page.service"),
                Acte::Fermer => {
                    // Rien n'est fermé : les documents attendent derrière l'écran (FAM-003).
                    if s.texte {
                        geler(&s.id, true);
                        geles.arretees.insert(s.id.clone());
                    } else {
                        tenter(Command::new("/usr/bin/loginctl"), &["lock-session", &s.id]);
                    }
                }
            }
        }
        if compte.vu - ecrit >= 60 {
            ecrit = compte.vu;
            if let Err(e) = garder(COMPTE, &compte) {
                journal(e);
            }
        }
        std::thread::sleep(Duration::from_secs(if serre { 3 } else { 15 }));
    }
}

#[cfg(test)]
mod essais {
    use super::*;

    const SOIR: Regles = Regles { debut: 8 * 60, fin: 21 * 60, minutes: 120, age: 12 };

    #[test]
    fn fam_s2_reculer_l_horloge_ne_rend_rien() {
        assert_eq!(heure(1000, 15, 200, false), 1015, "reculée");
        assert_eq!(heure(1000, 15, 200, true), 1015, "même si le réseau le dit");
        assert_eq!(heure(1000, 15, 90_000, false), 1015, "avancée d'un jour pour vider le compteur");
        assert_eq!(heure(1000, 15, 90_000, true), 90_000, "l'heure du réseau est crue");
        assert_eq!(heure(1000, 15, 1016, false), 1016);
    }

    #[test]
    fn des_regles_illisibles_restent_celles_d_avant() {
        let f = std::env::temp_dir().join(format!("abib-famille-{}", std::process::id()));
        let (chemin, mut t) = (f.to_str().unwrap(), Table::<i64>::new());
        std::fs::write(&f, r#"{"awa":5}"#).unwrap();
        assert!(suivre(chemin, &mut t).is_ok());
        std::fs::write(&f, r#"{"awa":"#).unwrap();
        assert!(suivre(chemin, &mut t).is_err());
        assert_eq!(t.get("awa"), Some(&5));
        std::fs::remove_file(&f).unwrap();
        assert!(suivre(chemin, &mut t).is_ok() && t.is_empty(), "retirées pour de vrai");
    }

    #[test]
    fn fam_003_une_console_arretee_repart_toujours() {
        let mut g = Geles::default();
        // Un garde relancé pendant l'arrêt : trente minutes de plus la font repartir, une fois.
        assert!(!g.relacher("3", true));
        assert!(!g.relacher("3", true));
        assert!(g.relacher("3", false));
        assert!(!g.relacher("3", false));
        // Arrêtée par lui, puis règles retirées.
        g.arretees.insert("3".into());
        assert!(g.relacher("3", false));
    }

    #[test]
    fn la_plus_courte_des_limites_l_emporte() {
        assert_eq!(reste(SOIR, 0, 20 * 60 + 50, 0, 0), Some(600), "dix minutes avant 21 h");
        assert_eq!(reste(SOIR, 7000, 12 * 60, 0, 0), Some(200));
        assert_eq!(reste(SOIR, 0, 21 * 60, 0, 0), Some(0));
        assert_eq!(reste(SOIR, 0, 7 * 60, 0, 0), Some(0), "avant l'heure");
        assert_eq!(reste(Regles::default(), 90_000, 0, 0, 0), None);
        let nuit = Regles { debut: 18 * 60, fin: 60, ..Regles::default() };
        assert_eq!(reste(nuit, 0, 23 * 60 + 59, 0, 0), Some(61 * 60), "à cheval sur minuit");
    }

    #[test]
    fn fam_s1_trente_minutes_puis_la_regle_revient() {
        assert_eq!(reste(SOIR, 7200, 21 * 60 + 5, 0, 1800), Some(1800));
        assert_eq!(reste(SOIR, 7200, 21 * 60 + 35, 0, 0), Some(0));
        assert_eq!(reste(SOIR, 0, 12 * 60, 0, 60), Some(7200), "un accord ne raccourcit pas");
    }

    #[test]
    fn cinq_minutes_puis_une_puis_l_ecran_se_ferme() {
        let mut s = Suivi::default();
        assert_eq!(s.pas(Some(400), 10_000), Acte::Rien);
        assert_eq!(s.pas(Some(299), 10_100), Acte::Prevenir);
        assert_eq!(s.pas(Some(200), 10_200), Acte::Rien);
        assert_eq!(s.pas(Some(59), 10_340), Acte::Prevenir);
        assert_eq!(s.pas(Some(0), 10_400), Acte::Fermer);
        assert_eq!(s.pas(Some(0), 10_420), Acte::Proposer, "rouvert : une minute pour demander");
        assert_eq!(s.pas(Some(0), 10_440), Acte::Rien);
        assert_eq!(s.pas(Some(0), 10_481), Acte::Fermer);
        assert_eq!(s.pas(Some(0), 10_500), Acte::Fermer, "pas deux fois de suite");
        assert_eq!(s.pas(Some(1800), 10_600), Acte::Rien, "accordé");
    }

    #[test]
    fn l_age_borne_ce_que_disent_les_editeurs() {
        assert!(filtre(7).contains(&"violence-fantasy=mild".to_owned()));
        assert!(filtre(7).contains(&"money-gambling=none".to_owned()));
        assert!(filtre(16).contains(&"social-chat=intense".to_owned()));
    }
}
