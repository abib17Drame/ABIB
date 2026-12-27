// SPDX-License-Identifier: GPL-3.0-or-later
#![cfg(test)]
#![allow(clippy::unwrap_used, clippy::indexing_slicing, reason = "essai")]
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};

use chrono::{NaiveDate, TimeDelta};

use crate::domaine::{Alentour, Moment};
use crate::moteur::{Monde, Moteur, Refus, Suite};

struct Faux {
    moment: Moment,
    autour: Alentour,
    valeurs: RefCell<BTreeMap<String, String>>,
    absents: Vec<&'static str>,
    /// La lumière la plus basse que la machine accepte.
    plancher: u8,
}

impl Monde for Faux {
    fn moment(&self) -> Moment {
        self.moment.clone()
    }
    fn alentour(&self) -> Alentour {
        self.autour.clone()
    }
    fn lire(&self, reglage: &str) -> Option<String> {
        self.valeurs.borrow().get(reglage).cloned()
    }
    fn ecrire(&self, reglage: &str, valeur: &str) -> Result<(), String> {
        if self.absents.contains(&valeur) {
            return Err("absente".into());
        }
        let bornee = valeur.parse().map_or_else(|_| valeur.into(), |v: u8| v.max(self.plancher).to_string());
        self.valeurs.borrow_mut().insert(reglage.into(), bornee);
        Ok(())
    }
}

fn chemin() -> PathBuf {
    static NUMERO: AtomicU32 = AtomicU32::new(0);
    let n = NUMERO.fetch_add(1, Ordering::Relaxed);
    let dossier = std::env::temp_dir().join(format!("abib-echeance-{}-{n}", std::process::id()));
    // Un numéro de programme se redonne : sans cela, l'essai relirait l'état laissé par un ancien.
    let _ = std::fs::remove_dir_all(&dossier);
    dossier.join("etat.json")
}

fn faux(valeurs: &[(&str, &str)]) -> Faux {
    Faux {
        moment: Moment {
            utc: 1_800_000_000,
            marche: 100,
            demarrage: "a".into(),
            locale: NaiveDate::from_ymd_opt(2027, 1, 15).unwrap().and_hms_opt(14, 0, 0).unwrap(),
        },
        autour: Alentour::default(),
        valeurs: RefCell::new(valeurs.iter().map(|(c, v)| ((*c).into(), (*v).into())).collect()),
        absents: Vec::new(),
        plancher: 0,
    }
}

fn moteur(valeurs: &[(&str, &str)]) -> Moteur<Faux> {
    Moteur::ouvrir(faux(valeurs), chemin()).unwrap()
}

fn passer(m: &mut Moteur<Faux>, secondes: i64) -> Vec<Suite> {
    let moment = &mut m.monde.moment;
    moment.utc += secondes;
    moment.marche += secondes;
    moment.locale += TimeDelta::seconds(secondes);
    m.battre()
}

fn demande(paires: &[(&str, &str)]) -> Vec<(String, String)> {
    paires.iter().map(|(c, v)| ((*c).into(), (*v).into())).collect()
}

#[test]
fn ech_s1_le_cours() {
    let mut m = moteur(&[("silence", "false"), ("lumiere", "40"), ("volume", "30"), ("muet", "false")]);
    m.monde.autour.peripheriques = vec!["HDMI-A-1".into()];
    m.appliquer(
        demande(&[("silence", "true"), ("lumiere", "100"), ("volume", "80")]),
        "peripherique:HDMI-A-1",
    )
    .unwrap();
    assert!(passer(&mut m, 3000).is_empty());
    m.monde.autour.peripheriques.clear();
    assert_eq!(passer(&mut m, 1), [Suite::SonCoupe(1)]);
    let lu = |r| m.monde.lire(r).unwrap();
    assert_eq!((lu("silence"), lu("lumiere"), lu("volume")), ("false".into(), "40".into(), "30".into()));
    assert_eq!(lu("muet"), "true", "ECH-007 : le son attend un geste");
}

#[test]
fn ech_s2_reprise_en_main() {
    let mut m = moteur(&[("lumiere", "50")]);
    m.appliquer(demande(&[("lumiere", "100")]), "duree:3600").unwrap();
    passer(&mut m, 600);
    m.monde.ecrire("lumiere", "60").unwrap();
    assert!(passer(&mut m, 1).is_empty() && m.registre.echeances.is_empty());
    passer(&mut m, 3600);
    assert_eq!(m.monde.lire("lumiere").unwrap(), "60");
}

#[test]
fn ech_s3_batterie_vide() {
    let lieu = chemin();
    let mut m = Moteur::ouvrir(faux(&[("silence", "false")]), lieu.clone()).unwrap();
    m.appliquer(demande(&[("silence", "true")]), "heure:18:00").unwrap();
    let mut monde = faux(&[("silence", "true")]);
    monde.moment.demarrage = "b".into();
    monde.moment.marche = 5;
    monde.moment.utc += 5 * 3600;
    monde.moment.locale += TimeDelta::hours(5);
    let mut m = Moteur::ouvrir(monde, lieu).unwrap();
    assert_eq!(m.reprendre(), [Suite::Retabli(1)]);
    assert_eq!(m.monde.lire("silence").unwrap(), "false");
}

#[test]
fn ech_s4_casque_absent() {
    let mut m = moteur(&[("sortie", "enceinte"), ("silence", "false")]);
    m.appliquer(demande(&[("sortie", "casque"), ("silence", "true")]), "duree:60").unwrap();
    m.monde.absents.push("enceinte");
    let suites = passer(&mut m, 61);
    assert_eq!(suites, [Suite::Echec(1, "sortie".into(), "absente".into()), Suite::Retabli(1)]);
    assert_eq!(m.monde.lire("silence").unwrap(), "false", "l'échec de l'un n'arrête pas les autres");
}

#[test]
fn ech_s5_empilement() {
    let mut m = moteur(&[("lumiere", "50")]);
    m.appliquer(demande(&[("lumiere", "80")]), "duree:7200").unwrap();
    m.appliquer(demande(&[("lumiere", "100")]), "duree:3600").unwrap();
    passer(&mut m, 3601);
    assert_eq!(m.monde.lire("lumiere").unwrap(), "50");
    assert!(m.registre.echeances.is_empty());
}

#[test]
fn ech_s6_voyage() {
    let mut m = moteur(&[("lumiere", "50"), ("silence", "false")]);
    m.appliquer(demande(&[("lumiere", "80")]), "duree:7200").unwrap();
    m.appliquer(demande(&[("silence", "true")]), "heure:18:00").unwrap();
    // On atterrit une heure plus à l'est, puis l'horloge est corrigée de travers.
    m.monde.moment.locale += TimeDelta::hours(1);
    m.monde.moment.utc += 86_400;
    passer(&mut m, 7100);
    assert_eq!(m.monde.lire("lumiere").unwrap(), "80");
    passer(&mut m, 101);
    assert_eq!(m.monde.lire("lumiere").unwrap(), "50");
    assert_eq!(m.monde.lire("silence").unwrap(), "true");
    passer(&mut m, 3600);
    assert_eq!(m.monde.lire("silence").unwrap(), "false");
}

#[test]
fn ech_s7_conversation_privee() {
    let mut m = moteur(&[("sortie", "enceinte"), ("muet", "false")]);
    m.monde.autour.peripheriques = vec!["casque".into()];
    m.appliquer(demande(&[("sortie", "casque")]), "peripherique:casque").unwrap();
    m.monde.autour.peripheriques.clear();
    assert_eq!(passer(&mut m, 1), [Suite::SonCoupe(1)]);
    assert_eq!(m.monde.lire("muet").unwrap(), "true");
}

/// La sortie d'avant a disparu avec l'appareil : le silence n'est dû qu'une fois.
#[test]
fn ech_007_le_son_rendu_a_la_main_le_reste() {
    let mut m = moteur(&[("sortie", "hdmi"), ("muet", "false")]);
    m.monde.autour.peripheriques = vec!["casque".into()];
    m.appliquer(demande(&[("sortie", "casque")]), "peripherique:casque").unwrap();
    m.monde.autour.peripheriques.clear();
    m.monde.absents.push("hdmi");
    passer(&mut m, 1);
    assert_eq!(m.monde.lire("muet").unwrap(), "true");
    // Personne n'a touché au son : le retour s'essaie encore, en silence.
    assert!(passer(&mut m, 10).is_empty() && !m.registre.echeances.is_empty());
    m.monde.ecrire("muet", "false").unwrap();
    for _ in 0..3 {
        passer(&mut m, 10);
        assert_eq!(m.monde.lire("muet").unwrap(), "false");
    }
    assert!(m.registre.echeances.is_empty());
}

#[test]
fn une_fin_qui_surprend_s_annonce_une_fois() {
    let mut m = moteur(&[("muet", "false"), ("silence", "false")]);
    m.appliquer(demande(&[("muet", "true")]), "duree:120").unwrap();
    m.appliquer(demande(&[("silence", "true")]), "duree:120").unwrap();
    assert!(passer(&mut m, 30).is_empty());
    assert_eq!(passer(&mut m, 40), [Suite::Bientot(1)]);
    assert!(passer(&mut m, 10).is_empty());
}

#[test]
fn un_refus_ne_laisse_rien_de_change() {
    let mut m = moteur(&[("lumiere", "50"), ("sortie", "enceinte")]);
    m.monde.absents.push("casque");
    let refus = m.appliquer(demande(&[("lumiere", "90"), ("sortie", "casque")]), "duree:60");
    assert_eq!(refus, Err(Refus::Reglage("sortie".into())));
    assert_eq!(m.monde.lire("lumiere").unwrap(), "50");
    assert!(m.registre.echeances.is_empty());
    assert_eq!(m.appliquer(demande(&[("lumiere", "9")]), "duree:-3"), Err(Refus::Condition));
}

#[test]
fn ctr_s2_configuration_venue_du_futur() {
    let lieu = chemin();
    let mut m = Moteur::ouvrir(faux(&[("nuit", "false")]), lieu.clone()).unwrap();
    m.appliquer(demande(&[("nuit", "true")]), "session").unwrap();
    let texte = std::fs::read_to_string(&lieu).unwrap();
    std::fs::write(
        &lieu,
        texte.replacen('{', "{\"motif\": \"cours\",", 1).replace("\"schema\": 1", "\"schema\": 2"),
    )
    .unwrap();
    let mut m = Moteur::ouvrir(faux(&[("nuit", "true"), ("calme", "false")]), lieu.clone()).unwrap();
    m.appliquer(demande(&[("calme", "true")]), "duree:60").unwrap();
    let texte = std::fs::read_to_string(&lieu).unwrap();
    assert!(texte.contains("\"motif\": \"cours\"") && texte.contains("\"schema\": 2"), "{texte}");
}

#[test]
fn ech_007_sans_silence_prouve_rien_ne_passe_aux_enceintes() {
    let mut m = moteur(&[("sortie", "enceinte"), ("muet", "false"), ("lumiere", "50")]);
    m.monde.autour.peripheriques = vec!["casque".into()];
    m.appliquer(demande(&[("sortie", "casque"), ("lumiere", "90")]), "peripherique:casque").unwrap();
    m.monde.autour.peripheriques.clear();
    m.monde.absents.push("true");
    assert_eq!(passer(&mut m, 1), [Suite::Echec(1, "muet".into(), "absente".into())]);
    let lu = |m: &Moteur<Faux>, r| m.monde.lire(r).unwrap();
    assert_eq!((lu(&m, "sortie"), lu(&m, "lumiere")), ("casque".into(), "50".into()));
    assert!(passer(&mut m, 1).is_empty(), "l'échec ne se redit pas chaque seconde");
    m.monde.absents.clear();
    assert_eq!(passer(&mut m, 1), [Suite::SonCoupe(1)]);
    assert_eq!((lu(&m, "sortie"), lu(&m, "muet")), ("enceinte".into(), "true".into()));
}

#[test]
fn ech_007_un_casque_debranche_n_est_pas_un_geste() {
    let mut m = moteur(&[("sortie", "enceinte"), ("muet", "false")]);
    m.monde.autour.peripheriques = vec!["casque".into()];
    m.appliquer(demande(&[("sortie", "casque")]), "peripherique:casque").unwrap();
    // Le serveur de son change de sortie avant que nous le sachions.
    m.monde.autour.peripheriques.clear();
    m.monde.ecrire("sortie", "enceinte").unwrap();
    assert_eq!(passer(&mut m, 1), [Suite::SonCoupe(1)]);
}

#[test]
fn ech_005_ce_qui_n_a_pas_pu_revenir_revient_plus_tard() {
    let lieu = chemin();
    let mut m = Moteur::ouvrir(faux(&[("sortie", "enceinte")]), lieu.clone()).unwrap();
    m.appliquer(demande(&[("sortie", "casque")]), "duree:60").unwrap();
    m.monde.absents.push("enceinte");
    passer(&mut m, 61);
    assert!(std::fs::read_to_string(&lieu).unwrap().contains("enceinte"), "la valeur à rendre reste écrite");
    assert!(passer(&mut m, 5).is_empty());
    m.monde.absents.clear();
    assert_eq!(passer(&mut m, 5), [Suite::Retabli(1)]);
    assert!(m.registre.echeances.is_empty());
}

#[test]
fn ech_006_un_refus_garde_l_echeance_d_avant() {
    let lieu = chemin();
    let mut m = Moteur::ouvrir(faux(&[("lumiere", "50"), ("sortie", "enceinte")]), lieu.clone()).unwrap();
    m.appliquer(demande(&[("lumiere", "80")]), "duree:600").unwrap();
    m.monde.absents.push("casque");
    assert!(m.appliquer(demande(&[("lumiere", "90"), ("sortie", "casque")]), "duree:60").is_err());
    assert_eq!(m.monde.lire("lumiere").unwrap(), "80");
    let relu = Moteur::ouvrir(faux(&[]), lieu).unwrap();
    let e = &relu.registre.echeances[&1];
    assert_eq!((e.reglages[0].permanente.as_str(), e.reglages[0].provisoire.as_str()), ("50", "80"));
    assert_eq!(e.condition.reste(&m.monde.moment()), Some(600));
}

#[test]
fn ech_003_un_geste_juste_avant_la_fin_gagne() {
    let mut m = moteur(&[("volume", "30")]);
    m.appliquer(demande(&[("volume", "80")]), "duree:60").unwrap();
    m.monde.ecrire("volume", "45").unwrap();
    passer(&mut m, 61);
    assert_eq!(m.monde.lire("volume").unwrap(), "45");
}

#[test]
fn ech_007_une_panne_de_lecture_n_est_pas_un_depart() {
    let mut m = moteur(&[("silence", "false")]);
    m.monde.autour.applications = vec!["zoom".into()];
    m.appliquer(demande(&[("silence", "true")]), "application:zoom").unwrap();
    m.monde.autour.applications.clear();
    m.monde.autour.inconnu.applications = true;
    assert!(passer(&mut m, 1).is_empty());
    m.monde.autour.applications = vec!["zoom".into()];
    m.monde.autour.inconnu.applications = false;
    assert!(passer(&mut m, 1).is_empty() && !m.registre.echeances.is_empty());
    m.monde.autour.applications.clear();
    assert_eq!(passer(&mut m, 1), [Suite::Retabli(1)]);
}

#[test]
fn ech_001_une_valeur_bornee_par_la_machine_reste_provisoire() {
    let mut m = moteur(&[("lumiere", "60")]);
    m.monde.plancher = 5;
    m.appliquer(demande(&[("lumiere", "0")]), "duree:600").unwrap();
    assert!(passer(&mut m, 1).is_empty() && !m.registre.echeances.is_empty());
    passer(&mut m, 600);
    assert_eq!(m.monde.lire("lumiere").unwrap(), "60");
}
