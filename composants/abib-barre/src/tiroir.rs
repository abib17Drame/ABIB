// SPDX-License-Identifier: GPL-3.0-or-later
//! Les volets de la Barre autres que la Recherche : leur place, leur taille, leur état. Sans affichage.
use std::time::Duration;

use abib_jetons::Ressort;
use abib_mouvement::{Mobile, Mouvements};
use chrono::{Datelike, Months, NaiveDate};

use crate::barre::{Mode, Zone};
use crate::feuille::Feuille;
use crate::menu::Geste;
use crate::systeme::{Bascule, Curseur, Fin, Systeme};
use crate::textes::TEXTES;

pub const MARGE: f64 = 16.0;
const LARGEUR: f64 = 400.0;
const CURSEUR: f64 = 60.0;
const TUILE: f64 = 84.0;
const ECART: f64 = 10.0;
const ROND: f64 = 44.0;
const CROIX: f64 = 36.0;
const JOUR: f64 = 42.0;
pub const LIGNE_MENU: f64 = 38.0;
const LARGEUR_MENU: f64 = 340.0;
const TETE: f64 = 58.0;
/// La grille va toujours jusqu'à six semaines : le volet ne change pas de taille d'un mois à l'autre.
const SEMAINES: u8 = 6;

/// Gauche, haut, largeur, hauteur dans le volet.
pub type Cadre = (f64, f64, f64, f64);

pub const FINS: [Fin; 4] = [Fin::Veille, Fin::Verrou, Fin::Redemarrer, Fin::Eteindre];

pub struct Tiroir {
    pub systeme: Systeme,
    pub curseurs: [Mobile; 2],
    /// De 0, éteinte, à 100, allumée. Dans l'ordre de `Bascule`.
    pub allumees: [Mobile; 6],
    /// Rang de l'élément tenu au clavier.
    pub vise: Option<usize>,
    pub menu: Vec<(Geste, String)>,
    pub menu_nom: String,
    pub feuille: Feuille,
    /// La largeur d'un mot, donnée par l'affichage.
    pub mesure: fn(&str) -> f64,
    pub decalage: i32,
    pub aujourdhui: NaiveDate,
}

const fn rang(quoi: Bascule) -> usize {
    quoi as usize
}

impl Tiroir {
    pub fn nouveau(aujourdhui: NaiveDate, mesure: fn(&str) -> f64) -> Self {
        Self {
            systeme: Systeme::default(),
            curseurs: [Mobile::pose(0.0, Ressort::Vif), Mobile::pose(0.0, Ressort::Vif)],
            allumees: std::array::from_fn(|_| Mobile::pose(0.0, Ressort::Net)),
            vise: None,
            menu: Vec::new(),
            menu_nom: String::new(),
            feuille: Feuille::default(),
            mesure,
            decalage: 0,
            aujourdhui,
        }
    }

    pub fn recevoir(&mut self, systeme: Systeme, mouvements: Mouvements) {
        self.systeme = systeme;
        for quoi in [Curseur::Lumiere, Curseur::Son] {
            if let Some(valeur) = self.valeur(quoi) {
                self.curseur(quoi).viser(f64::from(valeur), mouvements);
            }
        }
        for quoi in self.bascules() {
            self.allumees[rang(quoi)].viser(if self.allumee(quoi) { 100.0 } else { 0.0 }, mouvements);
        }
    }

    fn curseur(&mut self, quoi: Curseur) -> &mut Mobile {
        &mut self.curseurs[usize::from(quoi == Curseur::Son)]
    }

    pub fn valeur(&self, quoi: Curseur) -> Option<u8> {
        match quoi {
            Curseur::Lumiere => self.systeme.lumiere,
            Curseur::Son => self.systeme.son.map(|(v, muet)| if muet { 0 } else { v }),
        }
    }

    pub fn allumee(&self, quoi: Bascule) -> bool {
        let s = &self.systeme;
        match quoi {
            Bascule::Wifi => s.wifi.as_ref().is_some_and(|w| w.0),
            Bascule::Bluetooth => s.bluetooth == Some(true),
            Bascule::Silence => s.silence,
            Bascule::Nuit => s.nuit,
            Bascule::Energie => s.energie.is_some_and(|e| e != 1),
            Bascule::Calme => s.calme,
        }
    }

    /// Nom, puis état en toutes lettres.
    pub fn mots(&self, quoi: Bascule) -> (String, &'static str) {
        let t = &*TEXTES;
        let etat = if self.allumee(quoi) { t.active } else { t.coupe };
        match quoi {
            Bascule::Wifi => {
                let nom = self.systeme.wifi.as_ref().and_then(|w| w.1.clone());
                (nom.unwrap_or_else(|| t.wifi.to_owned()), etat)
            }
            Bascule::Bluetooth => ("Bluetooth".to_owned(), etat),
            Bascule::Silence => (t.silence.to_owned(), etat),
            Bascule::Nuit => (t.nuit.to_owned(), etat),
            Bascule::Energie => (t.energie_nom.to_owned(), t.energie[self.systeme.energie.unwrap_or(1)]),
            Bascule::Calme => (t.calme.to_owned(), t.calme_etats[usize::from(self.allumee(quoi))]),
        }
    }

    /// Seulement ce que cette machine sait faire.
    pub fn bascules(&self) -> Vec<Bascule> {
        let s = &self.systeme;
        [
            (Bascule::Wifi, s.wifi.is_some()),
            (Bascule::Bluetooth, s.bluetooth.is_some()),
            (Bascule::Silence, true),
            (Bascule::Nuit, true),
            (Bascule::Energie, s.energie.is_some()),
            (Bascule::Calme, true),
        ]
        .into_iter()
        .filter_map(|(quoi, la)| la.then_some(quoi))
        .collect()
    }

    /// Chaque élément qui se touche, dans l'ordre du clavier. La souris, le dessin et le lecteur d'écran lisent la
    /// même liste.
    pub fn disposition(&self, mode: Mode) -> Vec<(Zone, Cadre)> {
        let mut tout = Vec::new();
        match mode {
            Mode::Applications | Mode::Recherche => {}
            Mode::Tiroir => tout = self.feuille.disposition(self.mesure),
            Mode::Reglages => {
                let mut y = MARGE;
                for quoi in [Curseur::Lumiere, Curseur::Son] {
                    if self.valeur(quoi).is_some() {
                        tout.push((Zone::Curseur(quoi), (MARGE, y, LARGEUR - 2.0 * MARGE, CURSEUR)));
                        y += CURSEUR + ECART;
                    }
                }
                let bascules = self.bascules();
                let rang = colonnes(bascules.len());
                let large = (LARGEUR - 2.0 * MARGE - (petit(rang) - 1.0) * ECART) / petit(rang);
                for (i, quoi) in bascules.iter().enumerate() {
                    let (colonne, ligne) = (petit(i % rang), petit(i / rang));
                    let ou = (MARGE + colonne * (large + ECART), y + ligne * (TUILE + ECART), large, TUILE);
                    tout.push((Zone::Bascule(*quoi), ou));
                }
                y += petit(bascules.len().div_ceil(rang)) * (TUILE + ECART);
                let ronds = [Zone::TousLesReglages, Zone::Fin(Fin::Verrou), Zone::Arret, Zone::Fermer];
                for (i, zone) in ronds.into_iter().enumerate() {
                    let x = LARGEUR - MARGE - (4.0 - petit(i)) * (ROND + 4.0) + 4.0;
                    tout.push((zone, (x, y + 4.0, ROND, ROND)));
                }
            }
            Mode::Arret => {
                for (i, fin) in FINS.into_iter().enumerate() {
                    tout.push((Zone::Fin(fin), (MARGE + petit(i) * (114.0 + ECART), MARGE, 114.0, 104.0)));
                }
                let droite = self.taille(mode).0 - MARGE;
                tout.push((Zone::Fermer, (droite - CROIX, 126.0, CROIX, CROIX)));
            }
            Mode::Menu => {
                for i in 0..self.menu.len() {
                    let y = MARGE + LIGNE_MENU * petit(i + 1);
                    tout.push((Zone::Menu(i), (8.0, y, LARGEUR_MENU - 16.0, LIGNE_MENU)));
                }
                tout.push((Zone::Fermer, (LARGEUR_MENU - 12.0 - CROIX, MARGE - 2.0, CROIX, CROIX)));
            }
            Mode::Agenda => {
                let droite = MARGE + 7.0 * JOUR;
                tout.push((Zone::Mois(-1), (droite - 122.0, MARGE, CROIX, CROIX)));
                tout.push((Zone::Mois(1), (droite - 80.0, MARGE, CROIX, CROIX)));
                tout.push((Zone::Fermer, (droite - 38.0, MARGE, CROIX, CROIX)));
            }
        }
        tout
    }

    pub fn taille(&self, mode: Mode) -> (f64, f64) {
        match mode {
            Mode::Arret => (2.0 * MARGE + 4.0 * 114.0 + 3.0 * ECART, 172.0),
            Mode::Tiroir => self.feuille.taille(),
            Mode::Menu => (LARGEUR_MENU, MARGE + LIGNE_MENU * petit(self.menu.len() + 1) + 8.0),
            Mode::Agenda => (2.0 * MARGE + 7.0 * JOUR, TETE + f64::from(SEMAINES + 1) * JOUR + MARGE),
            _ => {
                let bas = self.disposition(mode).iter().map(|(_, c)| c.1 + c.3).fold(0.0, f64::max);
                (LARGEUR, bas + 12.0)
            }
        }
    }

    pub fn mois(&self) -> NaiveDate {
        let premier = self.aujourdhui.with_day(1).unwrap_or(self.aujourdhui);
        let ecart = Months::new(self.decalage.unsigned_abs());
        if self.decalage < 0 { premier.checked_sub_months(ecart) } else { premier.checked_add_months(ecart) }
            .unwrap_or(premier)
    }

    /// Chaque jour du mois et sa case.
    pub fn jours(&self) -> Vec<(u32, Cadre)> {
        let premier = self.mois();
        let debut = premier.weekday().num_days_from_monday();
        premier
            .iter_days()
            .take_while(|j| j.month() == premier.month())
            .map(|jour| {
                let case = debut + jour.day0();
                let (colonne, ligne) = (f64::from(case % 7), f64::from(case / 7 + 1));
                (jour.day(), (MARGE + colonne * JOUR, TETE + ligne * JOUR, JOUR, JOUR))
            })
            .collect()
    }

    /// Le curseur suit la main sans attendre le système, qui corrigera s'il refuse.
    pub fn tirer(&mut self, quoi: Curseur, valeur: u8, mouvements: Mouvements) {
        self.curseur(quoi).viser(f64::from(valeur), mouvements);
        match quoi {
            Curseur::Lumiere => self.systeme.lumiere = Some(valeur),
            Curseur::Son => self.systeme.son = Some((valeur, false)),
        }
    }

    pub fn avancer(&mut self, ecoule: Duration) {
        for m in self.curseurs.iter_mut().chain(&mut self.allumees) {
            m.avancer(ecoule);
        }
    }

    pub fn au_repos(&self) -> bool {
        self.curseurs.iter().chain(&self.allumees).all(Mobile::au_repos)
    }
}

/// Quatre bascules font un carré : sur trois colonnes, la dernière resterait seule avec deux trous.
const fn colonnes(bascules: usize) -> usize {
    if bascules == 4 { 2 } else { 3 }
}

fn petit(n: usize) -> f64 {
    f64::from(u8::try_from(n).unwrap_or(u8::MAX))
}

#[cfg(test)]
mod essais {
    use super::*;

    #[test]
    fn quatre_bascules_ne_laissent_pas_de_trou() {
        for n in 3..=6 {
            let reste = n % colonnes(n);
            assert!(reste == 0 || n == 5, "{n} bascules");
        }
    }

    fn tiroir() -> Tiroir {
        Tiroir::nouveau(NaiveDate::from_ymd_opt(2026, 12, 26).unwrap(), |_| 100.0)
    }

    #[test]
    fn une_machine_de_bureau_ne_montre_que_ce_qu_elle_a() {
        let mut t = tiroir();
        assert_eq!(t.bascules(), [Bascule::Silence, Bascule::Nuit, Bascule::Calme]);
        assert!(!t.disposition(Mode::Reglages).iter().any(|(z, _)| matches!(z, Zone::Curseur(_))));
        let bas = t.taille(Mode::Reglages).1;
        t.recevoir(
            Systeme { lumiere: Some(40), son: Some((60, false)), energie: Some(0), ..Systeme::default() },
            Mouvements::Vivants,
        );
        assert!(t.taille(Mode::Reglages).1 > bas);
        assert!(t.allumee(Bascule::Energie));
    }

    #[test]
    fn rien_ne_se_chevauche_ni_ne_deborde() {
        let mut t = tiroir();
        t.systeme = Systeme {
            lumiere: Some(1),
            son: Some((1, false)),
            wifi: Some((true, None)),
            bluetooth: Some(true),
            energie: Some(1),
            ..Systeme::default()
        };
        t.menu = (0..9).map(|i| (Geste::Montrer(i), String::new())).collect();
        for mode in [Mode::Reglages, Mode::Arret, Mode::Agenda, Mode::Menu] {
            let (l, h) = t.taille(mode);
            assert!(h <= crate::barre::HAUTEUR_GOUTTE, "{mode:?} : {h}");
            let tout = t.disposition(mode);
            for (i, (_, a)) in tout.iter().enumerate() {
                assert!(a.0 >= 0.0 && a.1 >= 0.0 && a.0 + a.2 <= l && a.1 + a.3 <= h, "{mode:?} {a:?}");
                for (_, b) in &tout[i + 1..] {
                    assert!(a.0 + a.2 <= b.0 || b.0 + b.2 <= a.0 || a.1 + a.3 <= b.1 || b.1 + b.3 <= a.1);
                }
            }
        }
    }

    #[test]
    fn le_mois_commence_le_bon_jour_et_passe_l_annee() {
        let mut t = tiroir();
        let jours = t.jours();
        assert_eq!(jours.len(), 31);
        // Le 1er décembre 2026 est un mardi.
        assert!((jours[0].1.0 - (MARGE + JOUR)).abs() < 0.1);
        t.decalage = 2;
        assert_eq!((t.mois().year(), t.mois().month(), t.jours().len()), (2027, 2, 28));
        t.decalage = -12;
        assert_eq!((t.mois().year(), t.mois().month()), (2025, 12));
    }
}
