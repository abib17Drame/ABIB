// SPDX-License-Identifier: MPL-2.0
#![cfg(test)]

use std::time::Duration;

use abib_jetons::Ressort;
use abib_mouvement::{Coulee, Mobile, Mouvements, cascade};

const VIVANTS: Mouvements = Mouvements::Vivants;

fn lance(ressort: Ressort) -> Mobile {
    let mut m = Mobile::pose(0.0, ressort);
    m.viser(1000.0, VIVANTS);
    m
}

#[test]
fn mou_010_meme_trajectoire_a_toute_cadence() {
    for ressort in Ressort::TOUS {
        let trajectoires = [1_u32, 30, 60, 144, 1000].map(|images| {
            let mut m = lance(*ressort);
            for _ in 0..images {
                m.avancer(Duration::from_secs_f64(0.15) / images);
            }
            m
        });
        for m in trajectoires {
            // Une durée s'arrondit à la nanoseconde : mille pas dérivent d'une fraction de micromètre.
            assert!((m.valeur() - trajectoires[0].valeur()).abs() < 0.01, "{ressort:?}");
            assert!((m.vitesse() - trajectoires[0].vitesse()).abs() < 0.5, "{ressort:?}");
        }
    }
}

#[test]
fn mou_001_se_retourne_sans_saut_de_position_ni_de_vitesse() {
    for ressort in Ressort::TOUS {
        for ms in 1..400 {
            let mut m = lance(*ressort);
            m.avancer(Duration::from_millis(ms));
            let avant = m;
            m.viser(0.0, VIVANTS);
            m.avancer(Duration::from_micros(10));
            assert!((m.valeur() - avant.valeur()).abs() < 0.5, "{ressort:?} à {ms} ms");
            assert!((m.vitesse() - avant.vitesse()).abs() < 40.0, "{ressort:?} à {ms} ms");
        }
    }
}

#[test]
fn mou_004_se_pose_exactement_puis_ne_calcule_plus() {
    for ressort in Ressort::TOUS {
        let mut m = lance(*ressort);
        let mut ecoule = Duration::ZERO;
        while !m.au_repos() {
            m.avancer(Duration::from_millis(16));
            ecoule += Duration::from_millis(16);
            assert!(ecoule < 4 * ressort.reponse(), "{ressort:?} bouge encore après quatre périodes");
        }
        let pose = m;
        m.avancer(Duration::from_secs(3600));
        assert_eq!(m, pose);
        assert!((m.valeur() - 1000.0).abs() < f64::EPSILON);
    }
}

#[test]
fn depassement_conforme_aux_jetons() {
    for (ressort, attendu) in [(Ressort::Net, 0.0), (Ressort::Souple, 5.0), (Ressort::Vif, 54.3)] {
        let mut m = lance(ressort);
        let mut sommet = 0.0_f64;
        for _ in 0..2000 {
            m.avancer(Duration::from_micros(500));
            sommet = sommet.max(m.valeur());
        }
        assert!((sommet - 1000.0 - attendu).abs() < 0.2, "{ressort:?} : {sommet}");
    }
}

#[test]
fn mou_003_reduits_change_directement() {
    let mut m = lance(Ressort::Vif);
    m.avancer(Duration::from_millis(50));
    m.viser(-20.0, Mouvements::Reduits);
    assert!(m.au_repos());
    assert!((m.valeur() + 20.0).abs() < f64::EPSILON);
}

#[test]
fn mou_011_suit_le_doigt_puis_garde_son_elan() {
    let mut m = Mobile::pose(0.0, Ressort::Vif);
    m.suivre(120.0, 900.0);
    assert!((m.valeur() - 120.0).abs() < f64::EPSILON);
    m.viser(120.0, VIVANTS);
    m.avancer(Duration::from_millis(30));
    assert!(m.valeur() > 130.0, "l'élan est perdu : {}", m.valeur());
}

#[test]
fn une_image_en_retard_ne_fait_pas_exploser_le_ressort() {
    let mut m = lance(Ressort::Vif);
    m.avancer(Duration::from_secs(5));
    assert!(m.au_repos());
}

#[test]
fn le_soufre_s_etire_puis_se_rassemble() {
    let (mut c, mut plus_long) = (Coulee::pose(0.0, 100.0), 0.0_f64);
    c.couler_vers(300.0, 400.0, VIVANTS);
    while !c.au_repos() {
        c.avancer(Duration::from_millis(8));
        let (a, b) = c.bords();
        assert!(b > a, "le soufre a disparu en route");
        plus_long = plus_long.max(b - a);
    }
    assert!(plus_long > 130.0, "pas d'étirement : {plus_long}");
    assert_eq!(c.bords(), (300.0, 400.0));
}

#[test]
fn le_soufre_se_retourne_en_route_sans_saut() {
    let mut c = Coulee::pose(0.0, 100.0);
    c.couler_vers(300.0, 400.0, VIVANTS);
    c.avancer(Duration::from_millis(60));
    let avant = c.bords();
    c.couler_vers(0.0, 100.0, VIVANTS);
    assert_eq!(c.bords(), avant);
}

#[test]
fn cascade_bornee_a_six_rangs() {
    assert_eq!(cascade(0), Duration::ZERO);
    assert_eq!(cascade(3), Duration::from_millis(54));
    assert_eq!(cascade(5), cascade(4000));
}
