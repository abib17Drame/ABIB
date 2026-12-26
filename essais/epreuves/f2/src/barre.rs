// SPDX-License-Identifier: GPL-3.0-or-later
//! L'état de la Barre, sans affichage ni système : ce fichier se teste seul.
use std::time::Duration;

use abib_jetons::{MARGE_BARRE, Ressort};
use abib_mouvement::{Coulee, Mobile, Mouvements, cascade};

pub const LARGEUR_SURFACE: f32 = 760.0;
pub const HAUTEUR_SURFACE: f32 = 460.0;
pub const TUILE: f64 = 40.0;
pub const LIGNE: f64 = 60.0;
pub const CHAMP: f64 = 72.0;
const PLACE: f64 = 54.0;
const DEBUT: f64 = 64.0;
const ETATS: f64 = 86.0;
const LARGEUR_RECHERCHE: f64 = 640.0;
pub const LIGNES: usize = 5;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Application {
    pub id: String,
    pub nom: String,
    pub cherche: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Applications,
    Recherche,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Zone {
    Cran,
    Place(usize),
    Ligne(usize),
    Champ,
}

#[derive(Debug)]
pub struct Place {
    pub application: usize,
    pub largeur: Mobile,
    pub appui: Mobile,
    pub leve: Mobile,
    pub fenetres: usize,
}

#[derive(Debug)]
pub struct Ligne {
    pub application: usize,
    pub y: Mobile,
    retard: Duration,
}

pub struct Barre {
    pub applications: Vec<Application>,
    pub places: Vec<Place>,
    pub lignes: Vec<Ligne>,
    pub mode: Mode,
    pub requete: String,
    pub choix: usize,
    pub active: Option<usize>,
    pub largeur: Mobile,
    pub hauteur: Mobile,
    /// 0 : applications, 100 : recherche.
    pub volet: Mobile,
    pub soufre: Coulee,
    pub soufre_lignes: Coulee,
    pub mouvements: Mouvements,
    /// Largeur du nom de l'application active, mesurée par l'affichage.
    pub largeur_nom: fn(&str) -> f64,
}

/// Minuscules sans accents : « Mémoire » se trouve avec « memoire » (LNG-007).
pub fn plier(texte: &str) -> String {
    texte
        .to_lowercase()
        .chars()
        .map(|c| match c {
            'à' | 'â' | 'ä' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'î' | 'ï' => 'i',
            'ô' | 'ö' => 'o',
            'ù' | 'û' | 'ü' => 'u',
            'ç' => 'c',
            c => c,
        })
        .collect()
}

impl Barre {
    pub fn nouvelle(
        applications: Vec<Application>,
        epinglees: &[usize],
        largeur_nom: fn(&str) -> f64,
    ) -> Self {
        let places = epinglees
            .iter()
            .map(|&application| Place {
                application,
                largeur: Mobile::pose(PLACE, Ressort::Vif),
                appui: Mobile::pose(100.0, Ressort::Vif),
                leve: Mobile::pose(0.0, Ressort::Vif),
                fenetres: 0,
            })
            .collect();
        let mut barre = Self {
            applications,
            places,
            lignes: Vec::new(),
            mode: Mode::Applications,
            requete: String::new(),
            choix: 0,
            active: None,
            largeur: Mobile::pose(0.0, Ressort::Vif),
            hauteur: Mobile::pose(64.0, Ressort::Vif),
            volet: Mobile::pose(0.0, Ressort::Souple),
            soufre: Coulee::pose(DEBUT, DEBUT),
            soufre_lignes: Coulee::pose(0.0, LIGNE),
            mouvements: Mouvements::Vivants,
            largeur_nom,
        };
        barre.viser();
        barre.largeur = Mobile::pose(barre.largeur.cible(), Ressort::Vif);
        barre
    }

    fn largeur_visee(&self, place: &Place) -> f64 {
        if Some(place.application) == self.active {
            let nom = &self.applications[place.application].nom;
            62.0 + (self.largeur_nom)(nom) + 6.0
        } else {
            PLACE
        }
    }

    fn viser(&mut self) {
        let mut x = DEBUT;
        let mut allume = None;
        for i in 0..self.places.len() {
            let largeur = self.largeur_visee(&self.places[i]);
            if Some(self.places[i].application) == self.active {
                allume = Some((x, x + largeur - 6.0));
            }
            self.places[i].largeur.viser(largeur, self.mouvements);
            x += largeur;
        }
        if let Some((debut, fin)) = allume {
            self.soufre.couler_vers(debut, fin, self.mouvements);
        } else {
            let (debut, _) = self.soufre.bords();
            self.soufre.couler_vers(debut, debut, self.mouvements);
        }
        let (largeur, hauteur) = match self.mode {
            Mode::Applications => (x + ETATS, 64.0),
            Mode::Recherche => {
                let lignes = f64::from(u8::try_from(self.lignes.len()).unwrap_or(u8::MAX));
                (LARGEUR_RECHERCHE, CHAMP + if self.lignes.is_empty() { 0.0 } else { lignes * LIGNE + 10.0 })
            }
        };
        self.largeur.viser(largeur, self.mouvements);
        self.hauteur.viser(hauteur, self.mouvements);
        self.volet.viser(if self.mode == Mode::Recherche { 100.0 } else { 0.0 }, self.mouvements);
    }

    pub fn basculer(&mut self) {
        match self.mode {
            Mode::Applications => {
                self.mode = Mode::Recherche;
                self.requete.clear();
                self.chercher();
            }
            Mode::Recherche => self.refermer(),
        }
    }

    pub fn refermer(&mut self) {
        self.mode = Mode::Applications;
        self.viser();
    }

    pub fn taper(&mut self, texte: &str) {
        self.requete.extend(texte.chars().filter(|c| !c.is_control()));
        self.chercher();
    }

    pub fn effacer(&mut self) {
        self.requete.pop();
        self.chercher();
    }

    pub fn chercher(&mut self) {
        let mots: Vec<String> = plier(&self.requete).split_whitespace().map(String::from).collect();
        let mut trouves: Vec<(u8, usize)> = if mots.is_empty() {
            self.places.iter().map(|p| (1, p.application)).take(LIGNES).collect()
        } else {
            let note = |a: &Application| {
                let nom = plier(&a.nom);
                let debute = |texte: &str, mot: &str| {
                    texte.split(|c: char| !c.is_alphanumeric()).any(|m| m.starts_with(mot))
                };
                if nom.starts_with(&mots.join(" ")) {
                    3
                } else if mots.iter().all(|m| debute(&nom, m)) {
                    2
                } else {
                    u8::from(mots.iter().all(|m| debute(&nom, m) || debute(&a.cherche, m)))
                }
            };
            self.applications.iter().enumerate().map(|(i, a)| (note(a), i)).filter(|(n, _)| *n > 0).collect()
        };
        // Tri stable : à note égale, l'ordre de la Barre ou de l'alphabet reste.
        trouves.sort_by_key(|(note, _)| std::cmp::Reverse(*note));
        trouves.truncate(LIGNES);
        let nombre = trouves.len();
        let mut anciennes = std::mem::take(&mut self.lignes);
        for (rang, (_, application)) in trouves.into_iter().enumerate() {
            // Le meilleur résultat est contre le champ, donc en bas.
            let y = f64::from(u8::try_from(nombre - 1 - rang).unwrap_or(0)) * LIGNE;
            let connue =
                anciennes.iter().position(|l| l.application == application).map(|i| anciennes.swap_remove(i));
            let mut ligne = connue.unwrap_or(Ligne {
                application,
                y: Mobile::pose(y + 46.0, Ressort::Vif),
                retard: cascade(rang),
            });
            ligne.y.viser(y, self.mouvements);
            self.lignes.push(ligne);
        }
        self.choix = 0;
        self.montrer_choix();
        self.viser();
    }

    fn montrer_choix(&mut self) {
        if let Some(ligne) = self.lignes.get(self.choix) {
            let y = ligne.y.cible();
            self.soufre_lignes.couler_vers(y, y + LIGNE, self.mouvements);
        }
    }

    /// `vers_le_champ` rapproche du meilleur résultat.
    pub fn deplacer(&mut self, vers_le_champ: bool) {
        self.choix = if vers_le_champ {
            self.choix.saturating_sub(1)
        } else {
            (self.choix + 1).min(self.lignes.len().saturating_sub(1))
        };
        self.montrer_choix();
    }

    pub fn choisie(&self) -> Option<usize> {
        self.lignes.get(self.choix).map(|l| l.application)
    }

    /// Les fenêtres ouvertes, dites par le compositeur.
    pub fn fenetres(&mut self, compte: &[(usize, usize)], active: Option<usize>) {
        for &(application, _) in compte {
            if !self.places.iter().any(|p| p.application == application) {
                self.places.push(Place {
                    application,
                    largeur: Mobile::pose(0.0, Ressort::Vif),
                    appui: Mobile::pose(100.0, Ressort::Vif),
                    leve: Mobile::pose(0.0, Ressort::Vif),
                    fenetres: 0,
                });
            }
        }
        for place in &mut self.places {
            place.fenetres = compte.iter().find(|c| c.0 == place.application).map_or(0, |c| c.1);
        }
        self.active = active;
        self.viser();
    }

    pub fn appuyer(&mut self, place: Option<usize>) {
        for (i, p) in self.places.iter_mut().enumerate() {
            p.appui.viser(if Some(i) == place { 82.0 } else { 100.0 }, self.mouvements);
        }
    }

    pub fn survoler(&mut self, zone: Option<Zone>) {
        for (i, p) in self.places.iter_mut().enumerate() {
            p.leve.viser(if zone == Some(Zone::Place(i)) { 5.0 } else { 0.0 }, self.mouvements);
        }
        if let Some(Zone::Ligne(i)) = zone {
            self.choix = i;
            self.montrer_choix();
        }
    }

    pub fn avancer(&mut self, ecoule: Duration) {
        for m in [&mut self.largeur, &mut self.hauteur, &mut self.volet] {
            m.avancer(ecoule);
        }
        self.soufre.avancer(ecoule);
        self.soufre_lignes.avancer(ecoule);
        for p in &mut self.places {
            p.largeur.avancer(ecoule);
            p.appui.avancer(ecoule);
            p.leve.avancer(ecoule);
        }
        for l in &mut self.lignes {
            let reste = ecoule.saturating_sub(l.retard);
            l.retard = l.retard.saturating_sub(ecoule);
            l.y.avancer(reste);
        }
    }

    pub fn au_repos(&self) -> bool {
        self.largeur.au_repos()
            && self.hauteur.au_repos()
            && self.volet.au_repos()
            && self.soufre.au_repos()
            && self.soufre_lignes.au_repos()
            && self.places.iter().all(|p| p.largeur.au_repos() && p.appui.au_repos() && p.leve.au_repos())
            && self.lignes.iter().all(|l| l.y.au_repos())
    }

    /// Gauche, haut, largeur et hauteur dans la surface.
    pub fn cadre(&self) -> (f64, f64, f64, f64) {
        let (l, h) = (self.largeur.valeur().max(64.0), self.hauteur.valeur().max(40.0));
        (
            (f64::from(LARGEUR_SURFACE) - l) / 2.0,
            f64::from(HAUTEUR_SURFACE) - f64::from(MARGE_BARRE) - h,
            l,
            h,
        )
    }

    /// Le cadre d'arrivée : seul endroit où la surface reçoit la souris.
    pub fn cadre_vise(&self) -> (f64, f64, f64, f64) {
        let (l, h) = (self.largeur.cible(), self.hauteur.cible());
        (
            (f64::from(LARGEUR_SURFACE) - l) / 2.0,
            f64::from(HAUTEUR_SURFACE) - f64::from(MARGE_BARRE) - h,
            l,
            h,
        )
    }

    pub fn zone(&self, x: f64, y: f64) -> Option<Zone> {
        let (gauche, haut, l, h) = self.cadre();
        let (x, y) = (x - gauche, y - haut);
        if x < 0.0 || y < 0.0 || x > l || y > h {
            return None;
        }
        if self.mode == Mode::Recherche {
            return self
                .lignes
                .iter()
                .position(|r| y >= 10.0 + r.y.cible() && y < 10.0 + r.y.cible() + LIGNE)
                .map(Zone::Ligne)
                .or(Some(Zone::Champ));
        }
        if x < DEBUT - 4.0 {
            return Some(Zone::Cran);
        }
        let mut debut = DEBUT;
        for (i, p) in self.places.iter().enumerate() {
            debut += p.largeur.valeur();
            if x < debut {
                return Some(Zone::Place(i));
            }
        }
        None
    }

    pub const DEBUT: f64 = DEBUT;
}

#[cfg(test)]
mod essais {
    use super::*;

    fn barre() -> Barre {
        let app = |id: &str, nom: &str, cherche: &str| Application {
            id: id.into(),
            nom: nom.into(),
            cherche: plier(cherche),
        };
        let applications = vec![
            app("fichiers", "Fichiers", "dossier"),
            app("editeur", "Éditeur de texte", "note écrire"),
            app("reglages", "Réglages", "panneau de configuration"),
            app("terminal", "Terminal", "console"),
        ];
        Barre::nouvelle(applications, &[0, 1], |nom| f64::from(u8::try_from(nom.len()).unwrap()) * 8.0)
    }

    fn poser(barre: &mut Barre) -> u32 {
        let mut images = 0;
        while !barre.au_repos() {
            barre.avancer(Duration::from_micros(16_667));
            images += 1;
            assert!(images < 600, "le mouvement ne s'arrête pas");
        }
        images
    }

    #[test]
    fn la_recherche_ignore_les_accents_et_met_le_meilleur_contre_le_champ() {
        let mut b = barre();
        b.basculer();
        b.taper("edit");
        assert_eq!(b.choisie(), Some(1));
        b.requete.clear();
        b.taper("panneau");
        assert_eq!(b.choisie(), Some(2));
        b.requete.clear();
        b.taper("e");
        let bas = b.lignes.iter().map(|l| l.y.cible()).fold(0.0, f64::max);
        assert_eq!(b.lignes[0].y.cible(), bas);
    }

    #[test]
    fn deux_cents_ouvertures_reviennent_au_meme_endroit() {
        let mut b = barre();
        let depart = b.cadre();
        for i in 0..200 {
            b.basculer();
            for _ in 0..(i % 9) {
                b.avancer(Duration::from_micros(16_667));
            }
            b.basculer();
        }
        poser(&mut b);
        assert_eq!(b.cadre(), depart);
        assert_eq!(b.mode, Mode::Applications);
    }

    #[test]
    fn la_barre_reste_dans_sa_surface() {
        let mut b = barre();
        b.basculer();
        while !b.au_repos() {
            b.avancer(Duration::from_micros(16_667));
            let (x, y, l, _) = b.cadre();
            assert!(x >= 0.0 && y >= 0.0 && x + l <= f64::from(LARGEUR_SURFACE));
        }
    }

    #[test]
    fn une_application_ouverte_prend_une_place_et_son_nom() {
        let mut b = barre();
        b.fenetres(&[(3, 2)], Some(3));
        poser(&mut b);
        assert_eq!(b.places.len(), 3);
        assert_eq!(b.places[2].fenetres, 2);
        assert!(b.places[2].largeur.valeur() > PLACE);
        let (x, y, ..) = b.cadre();
        assert_eq!(b.zone(x + DEBUT + 2.0 * PLACE + 10.0, y + 20.0), Some(Zone::Place(2)));
    }
}
