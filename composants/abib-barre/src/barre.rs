// SPDX-License-Identifier: GPL-3.0-or-later
//! L'état de la Barre, sans affichage ni système : ce fichier se teste seul.
use std::time::Duration;

use abib_jetons::{Contraste, MARGE_BARRE, Ressort};
use abib_mouvement::{Coulee, Mobile, Mouvements, cascade};
pub use abib_widgets::sans_accents as plier;

use crate::feuille::{Annonce, Onglet, Signes};
use crate::fichiers::Index;
use crate::systeme::{Bascule, Curseur, Fin};
use crate::textes::TEXTES;
use crate::tiroir::Tiroir;
use crate::trouve::{self, Trouve};

/// Avant que le compositeur ait dit la largeur de l'écran.
pub const LARGEUR_PREVUE: f64 = 1366.0;
const HAUTEUR_PREVUE: f64 = 768.0;
pub const HAUTEUR_SURFACE: f32 = 460.0;
pub const TUILE: f64 = 40.0;
pub const LIGNE: f64 = 60.0;
pub const CHAMP: f64 = 72.0;
/// À droite du champ, la place de la croix.
pub const CROIX: f64 = 60.0;
const PLACE: f64 = 54.0;
/// Largeur sous laquelle une icône ne se reconnaît plus.
const PLACE_MIN: f64 = 32.0;
const DEBUT: f64 = 64.0;
/// L'épaisseur du bord qui fait revenir la Barre cachée.
const BORD: f64 = 2.0;
pub const ETATS: f64 = 146.0;
const LARGEUR_RECHERCHE: f64 = 640.0;
/// La plus petite largeur et la hauteur en plus quand un avis arrive.
pub const ANNONCE: (f64, f64) = (460.0, 76.0);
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
    Reglages,
    Agenda,
    Arret,
    Menu,
    Tiroir,
}

impl Mode {
    pub const VOLETS: [Self; 6] =
        [Self::Recherche, Self::Reglages, Self::Agenda, Self::Arret, Self::Menu, Self::Tiroir];
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Zone {
    Cran,
    Place(usize),
    Ligne(usize),
    Champ,
    /// Les applications qui ne tiennent pas : ouvre la Recherche.
    Suite,
    Etats,
    Heure,
    Curseur(Curseur),
    Bascule(Bascule),
    TousLesReglages,
    Arret,
    Fin(Fin),
    Mois(i32),
    Menu(usize),
    Rangee(usize),
    Acte(usize),
    Onglet(Onglet),
    /// Arrêter le film de l'écran.
    Film,
    Annonce,
    FermerAnnonce,
    /// La croix d'un volet. `Échap` fait pareil, mais rien ne le dit à la souris.
    Fermer,
    /// Dans un volet, entre ses éléments.
    Vide,
}

#[derive(Debug)]
pub struct Place {
    pub application: usize,
    pub largeur: Mobile,
    pub appui: Mobile,
    pub leve: Mobile,
    pub fenetres: usize,
    pub epinglee: bool,
}

/// La réponse de l'Assistant à la phrase tapée.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum Comprise {
    /// Un mot seul est une recherche, pas une demande.
    #[default]
    Rien,
    Attendue,
    /// Numéro, effet exact, et ce que cela change : écrits par le service, jamais par un modèle.
    Sue(u32, String, String),
}

#[derive(Debug)]
pub struct Ligne {
    pub quoi: Trouve,
    pub y: Mobile,
    retard: Duration,
}

pub struct Barre {
    pub applications: Vec<Application>,
    pub places: Vec<Place>,
    pub lignes: Vec<Ligne>,
    pub mode: Mode,
    pub requete: String,
    /// Le résultat du calcul tapé, s'il y en a un.
    pub resultat: Option<String>,
    pub comprise: Comprise,
    pub choix: usize,
    pub survol: Option<Zone>,
    pub active: Option<usize>,
    pub largeur: Mobile,
    pub hauteur: Mobile,
    /// Un par entrée de `Mode::VOLETS` : 0 caché, 100 montré.
    pub volets: [Mobile; 6],
    /// La Barre est en haut : les volets descendent, le champ reste contre elle (BUR-010).
    pub en_haut: bool,
    pub index: Index,
    /// Application et titre de chaque fenêtre, dans l'ordre du compositeur.
    pub titres: Vec<(Option<usize>, String)>,
    /// Un navigateur est là pour chercher sur le web.
    pub web: bool,
    pub tiroir: Tiroir,
    pub signes: Signes,
    /// Rien ne se dessine : l'écran est en train d'être pris (AUD-008).
    pub cachee: bool,
    /// La personne filme son écran.
    pub film: bool,
    pub annonce: Option<Annonce>,
    /// 0 cachée, 100 montrée.
    pub vue_annonce: Mobile,
    pub soufre: Coulee,
    pub soufre_lignes: Coulee,
    pub mouvements: Mouvements,
    /// La largeur de l'écran, comptée à la taille d'origine du texte.
    pub ecran: f64,
    /// Largeur et hauteur de l'écran, en vrais pixels.
    surface: (f64, f64),
    /// La taille du texte voulue, 1 pour 100 %.
    pub voulue: f64,
    pub contraste: Contraste,
    /// D'où vient le menu ouvert, et ce qui y était tenu : `Échap` y retourne (INT-004).
    avant_menu: (Mode, Option<usize>),
    /// Nombre d'applications qui ne tiennent pas.
    pub reste: usize,
    /// Largeur du nom de l'application active, mesurée par l'affichage.
    pub largeur_nom: fn(&str) -> f64,
}

impl Place {
    fn ouverte(application: usize) -> Self {
        Self {
            application,
            largeur: Mobile::pose(0.0, Ressort::Vif),
            appui: Mobile::pose(100.0, Ressort::Vif),
            leve: Mobile::pose(0.0, Ressort::Vif),
            fenetres: 0,
            epinglee: false,
        }
    }

    /// Ouverte sans être épinglée, puis fermée : elle se replie et disparaît.
    fn partante(&self) -> bool {
        !self.epinglee && self.fenetres == 0
    }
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
                epinglee: true,
            })
            .collect();
        let mut barre = Self {
            applications,
            places,
            lignes: Vec::new(),
            mode: Mode::Applications,
            requete: String::new(),
            resultat: None,
            comprise: Comprise::Rien,
            choix: 0,
            survol: None,
            active: None,
            largeur: Mobile::pose(0.0, Ressort::Vif),
            hauteur: Mobile::pose(64.0, Ressort::Vif),
            volets: std::array::from_fn(|_| Mobile::pose(0.0, Ressort::Souple)),
            en_haut: false,
            index: Index::default(),
            titres: Vec::new(),
            web: false,
            tiroir: Tiroir::nouveau(chrono::Local::now().date_naive(), largeur_nom),
            signes: Signes::default(),
            cachee: false,
            film: false,
            annonce: None,
            vue_annonce: Mobile::pose(0.0, Ressort::Souple),
            soufre: Coulee::pose(DEBUT, DEBUT),
            soufre_lignes: Coulee::pose(0.0, LIGNE),
            mouvements: Mouvements::Vivants,
            ecran: LARGEUR_PREVUE,
            surface: (LARGEUR_PREVUE, HAUTEUR_PREVUE),
            voulue: 1.0,
            contraste: Contraste::Normal,
            avant_menu: (Mode::Applications, None),
            reste: 0,
            largeur_nom,
        };
        barre.viser();
        barre.largeur = Mobile::pose(barre.largeur.cible(), Ressort::Vif);
        barre
    }

    fn largeur_active(&self, application: usize) -> f64 {
        62.0 + (self.largeur_nom)(&self.applications[application].nom) + 6.0
    }

    /// Les marques à gauche du réseau : le mot, l'onglet qu'il ouvre, et si des données sortent.
    pub fn marques(&self) -> Vec<(String, Zone, bool)> {
        let s = &self.signes;
        let textes = crate::services::textes();
        let mut tout = Vec::new();
        let mut captures = s.captures.clone();
        if self.film {
            tout.push((textes.dire("prise-arreter", &[]), Zone::Film, true));
            let deja = textes.dire("capture-ecran", &[]);
            captures.retain(|c| *c != deja);
        }
        tout.extend(captures.into_iter().map(|c| (c, Zone::Onglet(Onglet::Sort), true)));
        if s.captures_inconnues {
            tout.push((textes.dire("capture-inconnue", &[]), Zone::Onglet(Onglet::Sort), false));
        }
        for (nom, octets) in &s.envois {
            let nom = match nom.as_str() {
                "systeme" => textes.dire("sort-systeme", &[]),
                id => self
                    .applications
                    .iter()
                    .find(|a| a.id.eq_ignore_ascii_case(id))
                    .map_or(id, |a| &a.nom)
                    .to_owned(),
            };
            tout.push((format!("↗ {nom} {}", textes.taille(*octets)), Zone::Onglet(Onglet::Sort), true));
        }
        if s.temoin_arrete {
            tout.push((textes.dire("sort-arrete-court", &[]), Zone::Onglet(Onglet::Sort), false));
        }
        if s.echeances > 0 {
            tout.push((format!("╱╱ {}", s.echeances), Zone::Onglet(Onglet::Echeances), false));
        }
        if s.avis > 0 {
            tout.push((format!("● {}", s.avis), Zone::Onglet(Onglet::Avis), false));
        }
        tout
    }

    pub fn largeur_marque(&self, mot: &str) -> f64 {
        (self.largeur_nom)(mot) + 20.0
    }

    /// La place du réseau, de l'heure et des marques.
    pub fn etats(&self) -> f64 {
        ETATS + self.marques().iter().map(|(mot, ..)| self.largeur_marque(mot)).sum::<f64>()
    }

    pub fn signaler(&mut self, signes: Signes) {
        self.signes = signes;
        if self.signes.regarde() && !self.arret_annonce() {
            self.annonce = None;
        }
        self.viser();
    }

    /// L'arrêt en cours est montré, avec sa croix qui annule.
    pub fn arret_annonce(&self) -> bool {
        self.annonce.as_ref().is_some_and(|a| a.id == crate::fin::ANNONCE)
    }

    /// Rien ne remplace l'annonce d'un arrêt : la croix qui annule doit rester sous la main, même pendant un partage
    /// (SES-007). Elle ne nomme personne.
    pub fn annoncer(&mut self, annonce: Option<Annonce>) {
        let arret = annonce.as_ref().is_some_and(|a| a.id == crate::fin::ANNONCE);
        if self.arret_annonce() && !arret {
            return;
        }
        self.annonce = annonce.filter(|_| arret || !self.signes.regarde());
        self.viser();
    }

    /// L'arrêt est parti, annulé, ou demande autrement.
    pub fn retirer_l_arret(&mut self) {
        if self.arret_annonce() {
            self.annonce = None;
            self.viser();
        }
    }

    pub fn feuille(&mut self, feuille: crate::feuille::Feuille) {
        self.tiroir.feuille.remplacer(feuille);
        self.viser();
    }

    pub fn mesurer_ecran(&mut self, largeur: f64) {
        self.surface.0 = largeur;
        self.ecran = (largeur / self.echelle()).max(320.0);
        self.viser();
    }

    /// Vrai si l'écran a une autre largeur que celle déjà connue.
    pub fn autre_largeur(&self, largeur: f64) -> bool {
        (largeur - self.surface.0).abs() >= 0.5
    }

    pub fn mesurer_hauteur(&mut self, hauteur: f64) {
        self.surface.1 = hauteur;
        self.mesurer_ecran(self.surface.0);
    }

    /// Tout grandit avec le texte (A11-005), tant que le plus grand volet tient dans l'écran.
    pub fn echelle(&self) -> f64 {
        let large = self.surface.0 / (LARGEUR_RECHERCHE + 2.0 * f64::from(MARGE_BARRE));
        let haut = self.surface.1 / f64::from(HAUTEUR_SURFACE);
        self.voulue.min(large).min(haut).max(self.voulue.min(1.0))
    }

    /// Le texte et le contraste choisis dans les Réglages.
    pub fn apparaitre(&mut self, voulue: f64, contraste: Contraste) {
        self.voulue = voulue.clamp(0.9, 2.0);
        self.contraste = contraste;
        self.mesurer_ecran(self.surface.0);
    }

    /// L'opacité d'un texte secondaire. En contraste élevé, il reste à 7 au moins (JET-005).
    pub fn pale(&self, part: f32) -> f32 {
        if self.contraste == Contraste::Eleve { part.max(0.85) } else { part }
    }

    fn viser(&mut self) {
        let active = self.active.filter(|a| self.places.iter().any(|p| p.application == *a));
        let nom = active.map_or(0.0, |a| self.largeur_active(a));
        let nombre = |n: usize| f64::from(u32::try_from(n).unwrap_or(u32::MAX));
        let autres = self.places.iter().filter(|p| !p.partante()).count() - usize::from(active.is_some());
        let libre = self.ecran - 2.0 * f64::from(MARGE_BARRE) - DEBUT - self.etats() - nom;
        // Les noms se resserrent d'abord, puis une dernière place dit combien manquent (BUR-006).
        let place = (libre / nombre(autres.max(1))).clamp(PLACE_MIN, PLACE);
        let mut montrables = autres;
        while montrables > 0
            && nombre(montrables) * place + if montrables < autres { PLACE } else { 0.0 } > libre + 0.5
        {
            montrables -= 1;
        }
        self.reste = autres - montrables;
        let mut x = DEBUT;
        let mut allume = None;
        for p in &mut self.places {
            let largeur = if Some(p.application) == active {
                allume = Some((x, x + nom - 6.0));
                nom
            } else if montrables > 0 && !p.partante() {
                montrables -= 1;
                place
            } else {
                0.0
            };
            p.largeur.viser(largeur, self.mouvements);
            x += largeur;
        }
        if self.reste > 0 {
            x += PLACE;
        }
        if let Some((debut, fin)) = allume {
            self.soufre.couler_vers(debut, fin, self.mouvements);
        } else {
            let (debut, _) = self.soufre.bords();
            self.soufre.couler_vers(debut, debut, self.mouvements);
        }
        let (largeur, hauteur) = match self.mode {
            Mode::Applications if self.annonce.is_some() => {
                ((x + self.etats()).max(ANNONCE.0), 64.0 + ANNONCE.1)
            }
            Mode::Applications => (x + self.etats(), 64.0),
            Mode::Recherche => {
                let lignes = f64::from(u8::try_from(self.lignes.len()).unwrap_or(u8::MAX));
                (LARGEUR_RECHERCHE, CHAMP + if self.lignes.is_empty() { 0.0 } else { lignes * LIGNE + 10.0 })
            }
            autre => self.tiroir.taille(autre),
        };
        let montree = self.mode == Mode::Applications && self.annonce.is_some();
        self.vue_annonce.viser(if montree { 100.0 } else { 0.0 }, self.mouvements);
        self.largeur.viser(largeur, self.mouvements);
        self.hauteur.viser(hauteur, self.mouvements);
        for (volet, mode) in self.volets.iter_mut().zip(Mode::VOLETS) {
            volet.viser(if self.mode == mode { 100.0 } else { 0.0 }, self.mouvements);
        }
    }

    pub fn basculer(&mut self) {
        match self.mode {
            Mode::Recherche => self.refermer(),
            _ => {
                self.mode = Mode::Recherche;
                self.requete.clear();
                self.chercher();
            }
        }
    }

    /// Ouvre un volet, ou le referme s'il est déjà là.
    pub fn aller(&mut self, mode: Mode) {
        self.mode = if self.mode == mode { Mode::Applications } else { mode };
        self.tiroir.vise = None;
        self.tiroir.decalage = 0;
        self.viser();
    }

    /// Un menu, posé sur ce qui est ouvert.
    pub fn ouvrir_le_menu(&mut self, menu: Vec<(crate::menu::Geste, String)>, nom: String) {
        if self.mode != Mode::Menu {
            self.avant_menu = (self.mode, self.tiroir.vise);
        }
        (self.tiroir.menu, self.tiroir.menu_nom) = (menu, nom);
        self.mode = Mode::Applications;
        self.aller(Mode::Menu);
    }

    /// `Échap` ferme un niveau à la fois : la phrase tapée ou le réglage tenu sont encore là (INT-004).
    pub fn quitter_le_menu(&mut self) {
        (self.mode, self.tiroir.vise) = std::mem::replace(&mut self.avant_menu, (Mode::Applications, None));
        self.viser();
    }

    /// Tout clair ou tout sombre, en fondu avec l'interrupteur « Nuit » (ADR-044).
    pub fn palette(&self) -> abib_jetons::Palette {
        use abib_jetons::{Ambiance, palette};
        let part = crate::dessin::px(self.tiroir.allumees[Bascule::Nuit as usize].valeur() / 100.0);
        let jour = palette(Ambiance::Jour, self.contraste);
        jour.vers(palette(Ambiance::Nuit, self.contraste), part)
    }

    /// Le haut du dégradé. En contraste élevé, la Barre est unie : tout son texte y reste à 7 (JET-005).
    pub fn haut_de_laque(&self, p: &abib_jetons::Palette) -> abib_jetons::Couleur {
        if self.contraste == Contraste::Eleve { p.barre } else { p.barre_forme }
    }

    /// Le thème a changé ailleurs. `d_un_coup` : à l'ouverture, sans éclair de l'autre thème.
    pub fn nuit(&mut self, sombre: bool, d_un_coup: bool) {
        self.tiroir.systeme.nuit = sombre;
        let voulu = if d_un_coup { Mouvements::Reduits } else { self.mouvements };
        self.tiroir.allumees[Bascule::Nuit as usize].viser(if sombre { 100.0 } else { 0.0 }, voulu);
    }

    pub fn recevoir(&mut self, systeme: crate::systeme::Systeme) {
        self.mouvements = if systeme.calme { Mouvements::Reduits } else { Mouvements::Vivants };
        self.tiroir.recevoir(systeme, self.mouvements);
        self.viser();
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
        let phrase = self.requete.split_whitespace().count() > 1;
        self.comprise = if phrase { Comprise::Attendue } else { Comprise::Rien };
        self.composer();
        self.choix = 0;
        self.montrer_choix();
    }

    /// La réponse à une phrase qui n'est plus tapée ne sert à rien. Les lignes déjà là gardent leur place (REC-003).
    pub fn comprendre(&mut self, texte: &str, sue: Option<(u32, String, String)>) {
        if self.comprise != Comprise::Attendue || self.requete != texte {
            return;
        }
        self.comprise = sue.map_or(Comprise::Rien, |(n, effet, change)| Comprise::Sue(n, effet, change));
        if self.mode == Mode::Recherche {
            // Sans reclasser : les fenêtres et les fichiers ont pu changer pendant que l'Assistant lisait.
            let mut lignes: Vec<Trouve> = self.lignes.iter().map(|l| l.quoi).collect();
            if matches!(self.comprise, Comprise::Sue(..)) {
                lignes.push(Trouve::Proposition);
            }
            if self.web && self.resultat.is_none() {
                lignes.push(Trouve::Web);
            }
            self.placer(lignes);
            self.montrer_choix();
        }
    }

    /// L'Assistant lit encore la phrase.
    pub fn attend(&self) -> bool {
        self.comprise == Comprise::Attendue
    }

    fn composer(&mut self) {
        let mots: Vec<String> = plier(&self.requete).split_whitespace().map(String::from).collect();
        self.resultat = crate::calcul::calculer(&self.requete, TEXTES.virgule);
        let mut trouves: Vec<(u8, Trouve)> = if mots.is_empty() {
            self.places.iter().map(|p| (1, Trouve::Application(p.application))).take(LIGNES).collect()
        } else {
            // Ce que l'on tape se découpe comme les noms : « bloc-notes » trouve Bloc-notes.
            let pliee = plier(&self.requete);
            let nets: Vec<&str> =
                pliee.split(|c: char| !c.is_alphanumeric()).filter(|m| !m.is_empty()).collect();
            let debute = |texte: &str, mot: &str| {
                texte.split(|c: char| !c.is_alphanumeric()).any(|m| m.starts_with(mot))
            };
            let tous = |vrai: &dyn Fn(&str) -> bool| !nets.is_empty() && nets.iter().all(|m| vrai(m));
            let note = |a: &Application| {
                let nom = plier(&a.nom);
                if nom.starts_with(&mots.join(" ")) {
                    4
                } else if tous(&|m| debute(&nom, m)) {
                    3
                } else if tous(&|m| debute(&nom, m) || debute(&a.cherche, m)) {
                    2
                } else {
                    u8::from(mots.iter().all(|m| nom.split(' ').any(|n| trouve::presque(m, n))))
                }
            };
            let applications = self
                .applications
                .iter()
                .enumerate()
                .map(|(i, a)| (note(a), Trouve::Application(i)))
                .filter(|(n, _)| *n > 0);
            let calcul = self.resultat.iter().map(|_| (5, Trouve::Calcul));
            let fenetres = self.titres.iter().enumerate().filter_map(|(i, (_, titre))| {
                let titre = plier(titre);
                tous(&|m| debute(&titre, m)).then_some((2, Trouve::Fenetre(i)))
            });
            let fichiers = self.index.chercher(&mots, 3).into_iter().map(|(n, i)| (n, Trouve::Fichier(i)));
            calcul
                .chain(applications)
                .chain(trouve::reglages(&plier(&self.requete), &self.tiroir))
                .chain(trouve::pages(&plier(&self.requete)))
                .chain(fenetres)
                .chain(fichiers)
                .collect()
        };
        // Tri stable : à note égale, l'ordre de la Barre ou de l'alphabet reste.
        trouves.sort_by_key(|(note, _)| std::cmp::Reverse(*note));
        // Le web, toujours le plus loin du champ (REC-004).
        let web = self.web && !mots.is_empty() && self.resultat.is_none();
        let phrase = self.comprise != Comprise::Rien;
        trouves.truncate(LIGNES - usize::from(web) - usize::from(phrase));
        if matches!(self.comprise, Comprise::Sue(..)) {
            trouves.push((0, Trouve::Proposition));
        }
        // La ligne du web attend la proposition : arrivée avant, elle devrait lui céder sa place.
        if web && self.comprise != Comprise::Attendue {
            trouves.push((0, Trouve::Web));
        }
        self.placer(trouves.into_iter().map(|(_, quoi)| quoi).collect());
    }

    fn placer(&mut self, voulues: Vec<Trouve>) {
        let nombre = voulues.len();
        let mut anciennes = std::mem::take(&mut self.lignes);
        for (rang, quoi) in voulues.into_iter().enumerate() {
            // Le meilleur résultat est contre le champ.
            let place = if self.en_haut { rang } else { nombre - 1 - rang };
            let y = f64::from(u8::try_from(place).unwrap_or(0)) * LIGNE;
            let connue = anciennes
                .iter()
                .position(|l| l.quoi.numero() == quoi.numero())
                .map(|i| anciennes.swap_remove(i));
            let mut ligne = connue.unwrap_or(Ligne {
                quoi,
                y: Mobile::pose(if self.en_haut { y - 46.0 } else { y + 46.0 }, Ressort::Vif),
                retard: cascade(rang),
            });
            ligne.quoi = quoi;
            ligne.y.viser(y, self.mouvements);
            self.lignes.push(ligne);
        }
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

    pub fn choisie(&self) -> Option<Trouve> {
        self.lignes.get(self.choix).map(|l| l.quoi)
    }

    pub fn nom(&self, quoi: Trouve) -> String {
        match quoi {
            Trouve::Application(i) => self.applications[i].nom.clone(),
            Trouve::Fenetre(i) => self.titres.get(i).map(|(_, titre)| titre.clone()).unwrap_or_default(),
            Trouve::Fichier(i) => self.index.fichiers.get(i).map(|f| f.nom.to_string()).unwrap_or_default(),
            Trouve::Calcul => format!("= {}", self.resultat.as_deref().unwrap_or_default()),
            Trouve::Proposition => match &self.comprise {
                Comprise::Sue(_, effet, _) => effet.clone(),
                _ => String::new(),
            },
            autre => trouve::nom(autre, &self.tiroir),
        }
    }

    /// « Rien pour … », quand la machine n'a rien. La ligne du web ne compte pas.
    pub fn rien(&self) -> Option<String> {
        // Tant que l'Assistant lit la phrase, « rien » serait peut-être faux.
        let vide = self.comprise != Comprise::Attendue
            && !self.requete.trim().is_empty()
            && self.lignes.iter().all(|l| l.quoi == Trouve::Web);
        vide.then(|| format!("{} «\u{a0}{}\u{a0}»", TEXTES.rien, self.requete.trim()))
    }

    /// La nature en toutes lettres, le chemin d'un fichier, la valeur d'un réglage.
    pub fn nature(&self, quoi: Trouve) -> String {
        match quoi {
            Trouve::Fichier(i) => self.index.ou(i),
            Trouve::Proposition => match &self.comprise {
                Comprise::Sue(.., change) => change.clone(),
                _ => String::new(),
            },
            autre => trouve::nature(autre, &self.tiroir),
        }
    }

    pub fn epingler(&mut self, application: usize) {
        if let Some(place) = self.places.iter_mut().find(|p| p.application == application) {
            place.epinglee = !place.epinglee;
        } else {
            let mut place = Place::ouverte(application);
            place.epinglee = true;
            self.places.push(place);
        }
        self.viser();
    }

    /// Les fenêtres ouvertes, dites par le compositeur.
    pub fn fenetres(&mut self, compte: &[(usize, usize)], active: Option<usize>) {
        for &(application, _) in compte {
            if !self.places.iter().any(|p| p.application == application) {
                self.places.push(Place::ouverte(application));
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
        self.survol = zone;
        for (i, p) in self.places.iter_mut().enumerate() {
            p.leve.viser(if zone == Some(Zone::Place(i)) { 5.0 } else { 0.0 }, self.mouvements);
        }
        if let Some(Zone::Ligne(i)) = zone {
            self.choix = i;
            self.montrer_choix();
        }
    }

    pub fn avancer(&mut self, ecoule: Duration) {
        self.tiroir.avancer(ecoule);
        for m in
            [&mut self.largeur, &mut self.hauteur, &mut self.vue_annonce].into_iter().chain(&mut self.volets)
        {
            m.avancer(ecoule);
        }
        self.soufre.avancer(ecoule);
        self.soufre_lignes.avancer(ecoule);
        for p in &mut self.places {
            p.largeur.avancer(ecoule);
            p.appui.avancer(ecoule);
            p.leve.avancer(ecoule);
        }
        self.places.retain(|p| !(p.partante() && p.largeur.au_repos()));
        for l in &mut self.lignes {
            let reste = ecoule.saturating_sub(l.retard);
            l.retard = l.retard.saturating_sub(ecoule);
            l.y.avancer(reste);
        }
    }

    pub fn au_repos(&self) -> bool {
        self.largeur.au_repos()
            && self.hauteur.au_repos()
            && self.vue_annonce.au_repos()
            && self.volets.iter().all(Mobile::au_repos)
            && self.tiroir.au_repos()
            && self.soufre.au_repos()
            && self.soufre_lignes.au_repos()
            && self.places.iter().all(|p| p.largeur.au_repos() && p.appui.au_repos() && p.leve.au_repos())
            && self.lignes.iter().all(|l| l.y.au_repos())
    }

    fn sommet(&self, h: f64) -> f64 {
        let marge = f64::from(MARGE_BARRE);
        if self.en_haut { marge } else { f64::from(HAUTEUR_SURFACE) - marge - h }
    }

    /// Où commence la première ligne de la Recherche.
    pub fn debut_lignes(&self) -> f64 {
        if self.en_haut { CHAMP } else { 10.0 }
    }

    /// Gauche, haut, largeur et hauteur dans la surface.
    pub fn cadre(&self) -> (f64, f64, f64, f64) {
        let (l, h) = (self.largeur.valeur().max(64.0), self.hauteur.valeur().max(40.0));
        ((self.ecran - l) / 2.0, self.sommet(h), l, h)
    }

    /// Le cadre d'arrivée : seul endroit où la surface reçoit la souris.
    pub fn cadre_vise(&self) -> (f64, f64, f64, f64) {
        let (l, h) = (self.largeur.cible(), self.hauteur.cible());
        ((self.ecran - l) / 2.0, self.sommet(h), l, h)
    }

    /// Ce qui reçoit la souris. Cachée, la Barre garde le bord de l'écran : le toucher la fait revenir.
    pub fn sensible(&self) -> (f64, f64, f64, f64) {
        if self.cachee {
            let y = if self.en_haut { 0.0 } else { f64::from(HAUTEUR_SURFACE) - BORD };
            return (0.0, y, self.ecran, BORD);
        }
        self.cadre_vise()
    }

    pub fn zone(&self, x: f64, y: f64) -> Option<Zone> {
        let (gauche, haut, l, h) = self.cadre();
        let (x, y) = (x - gauche, y - haut);
        if x < 0.0 || y < 0.0 || x > l || y > h {
            return None;
        }
        if self.mode == Mode::Recherche {
            let champ = if self.en_haut { 0.0 } else { h - CHAMP };
            if x > l - CROIX && (champ..champ + CHAMP).contains(&y) {
                return Some(Zone::Fermer);
            }
            return self
                .lignes
                .iter()
                .position(|r| (0.0..LIGNE).contains(&(y - self.debut_lignes() - r.y.cible())))
                .map(Zone::Ligne)
                .or(Some(Zone::Champ));
        }
        if self.mode != Mode::Applications {
            let dedans = |c: &crate::tiroir::Cadre| x >= c.0 && x < c.0 + c.2 && y >= c.1 && y < c.1 + c.3;
            let touchee = self.tiroir.disposition(self.mode).into_iter().find(|(_, c)| dedans(c));
            return Some(touchee.map_or(Zone::Vide, |(zone, _)| zone));
        }
        if self.annonce.is_some() && y < h - 64.0 {
            return Some(if x > l - 56.0 { Zone::FermerAnnonce } else { Zone::Annonce });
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
        if self.reste > 0 && x < debut + PLACE {
            return Some(Zone::Suite);
        }
        let mut marque = l - self.etats() + 8.0;
        for (mot, zone, _) in self.marques() {
            let suite = marque + self.largeur_marque(&mot);
            if (marque..suite).contains(&x) {
                return Some(zone);
            }
            marque = suite;
        }
        (x > l - ETATS).then_some(if x > l - 70.0 { Zone::Heure } else { Zone::Etats })
    }

    pub const DEBUT: f64 = DEBUT;
}

#[cfg(test)]
mod essais {
    use super::*;

    /// A11-005 : à 200 %, la Barre grandit avec le texte, et son plus grand volet reste dans l'écran.
    #[test]
    fn a11_005_la_barre_suit_la_taille_du_texte() {
        let mut b = barre();
        for (large, haut) in [(1280.0, 720.0), (1366.0, 768.0), (3840.0, 2160.0)] {
            b.mesurer_ecran(large);
            b.mesurer_hauteur(haut);
            for voulue in [0.9, 1.0, 1.5, 2.0] {
                b.apparaitre(voulue, Contraste::Normal);
                let e = b.echelle();
                assert!(
                    e <= voulue && f64::from(HAUTEUR_SURFACE) * e <= haut + 0.5,
                    "{large} {voulue} : {e}"
                );
                b.aller(Mode::Recherche);
                let (x, _, l, _) = b.cadre_vise();
                assert!(x >= 0.0 && (x + l) * e <= large + 0.5, "{large} {voulue} : {x} {l}");
                b.refermer();
            }
            assert!(b.echelle() >= if large > 3000.0 { 2.0 } else { 1.5 });
        }
    }

    /// JET-005 et A11-004 : les textes pâles de la Barre, sur ses deux couleurs, le jour et la nuit.
    #[test]
    fn les_textes_pales_restent_lisibles() {
        let mut b = barre();
        for (contraste, seuil) in [(Contraste::Normal, 4.5), (Contraste::Eleve, 7.0)] {
            b.apparaitre(1.0, contraste);
            for nuit in [false, true] {
                b.nuit(nuit, true);
                let p = b.palette();
                for fond in [p.barre, b.haut_de_laque(&p)] {
                    let vu = fond.vers(p.barre_texte, b.pale(crate::dessin::DISCRET)).contraste(fond);
                    assert!(vu >= seuil, "{contraste:?} nuit {nuit} : {vu}");
                    assert!(p.barre_sort.contraste(fond) >= seuil, "{contraste:?} nuit {nuit} : envoi");
                }
            }
        }
    }

    /// INT-S2 : `Échap` ferme le menu, et la phrase tapée est encore là.
    #[test]
    fn int_s2_echap_ferme_un_niveau_a_la_fois() {
        let mut b = barre();
        b.basculer();
        b.taper("term");
        b.ouvrir_le_menu(vec![(crate::menu::Geste::Cote, "Ouvrir".into())], "Terminal".into());
        // Un menu refait sur place ne perd pas d'où il vient.
        b.ouvrir_le_menu(vec![(crate::menu::Geste::Cote, "Ouvrir".into())], "Terminal".into());
        b.quitter_le_menu();
        assert!(b.mode == Mode::Recherche && b.requete == "term" && !b.lignes.is_empty());
        b.aller(Mode::Reglages);
        b.tiroir.vise = Some(2);
        b.ouvrir_le_menu(vec![(crate::menu::Geste::Cote, "Une heure".into())], "Wi-Fi".into());
        b.quitter_le_menu();
        assert!(b.mode == Mode::Reglages && b.tiroir.vise == Some(2));
    }

    /// Chaque volet montre comment il se ferme, à la souris seule.
    #[test]
    fn chaque_volet_a_sa_croix() {
        let mut b = barre();
        b.tiroir.menu = vec![(crate::menu::Geste::Cote, "Ouvrir".into())];
        for mode in [Mode::Reglages, Mode::Agenda, Mode::Arret, Mode::Menu, Mode::Tiroir] {
            let tout = b.tiroir.disposition(mode);
            assert_eq!(tout.iter().filter(|(z, _)| *z == Zone::Fermer).count(), 1, "{mode:?}");
            assert_eq!(tout.last().unwrap().0, Zone::Fermer, "{mode:?} : la dernière au clavier");
        }
        b.basculer();
        b.avancer(std::time::Duration::from_secs(5));
        let (x, y, l, h) = b.cadre();
        assert_eq!(b.zone(x + l - 30.0, y + h - CHAMP / 2.0), Some(Zone::Fermer));
        assert_eq!(b.zone(x + l / 2.0, y + h - CHAMP / 2.0), Some(Zone::Champ));
    }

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
        assert_eq!(b.choisie(), Some(Trouve::Application(1)));
        b.requete.clear();
        b.taper("panneau");
        assert_eq!(b.choisie(), Some(Trouve::Application(2)));
        b.requete.clear();
        b.taper("e");
        let bas = b.lignes.iter().map(|l| l.y.cible()).fold(0.0, f64::max);
        assert_eq!(b.lignes[0].y.cible(), bas);
    }

    /// Les noms de Windows et de macOS mènent à l'application d'ici, vers son vrai identifiant (MIG-004).
    #[test]
    fn mig_s2_les_noms_d_ailleurs_menent_a_l_application_d_ici() {
        let origine = include_str!("../../../image/racine/usr/share/abib/applications-origine");
        let flatpaks = origine.lines().filter(|l| !l.starts_with('#') && !l.is_empty());
        let ids: Vec<&str> =
            ["com.system76.CosmicFiles", "com.system76.CosmicEdit", "com.system76.CosmicTerm"]
                .into_iter()
                .chain(["org.libreoffice.LibreOffice.writer", "org.libreoffice.LibreOffice.calc"])
                .chain(flatpaks)
                .collect();
        let applications = ids
            .iter()
            .map(|id| Application {
                id: (*id).into(),
                nom: "x".into(),
                cherche: plier(trouve::noms_d_ailleurs(id)),
            })
            .collect();
        let mut b = Barre::nouvelle(applications, &[], |_| 8.0);
        b.basculer();
        for (tape, id) in [
            ("Finder", "com.system76.CosmicFiles"),
            ("Explorateur", "com.system76.CosmicFiles"),
            ("ce pc", "com.system76.CosmicFiles"),
            ("Bloc-notes", "com.system76.CosmicEdit"),
            ("PowerShell", "com.system76.CosmicTerm"),
            ("Chrome", "org.mozilla.firefox"),
            ("Word", "org.libreoffice.LibreOffice.writer"),
            ("Excel", "org.libreoffice.LibreOffice.calc"),
            ("Outlook", "org.mozilla.thunderbird"),
            ("Acrobat", "org.gnome.Papers"),
        ] {
            b.requete.clear();
            b.taper(tape);
            let Some(Trouve::Application(i)) = b.choisie() else { panic!("{tape} ne trouve rien") };
            assert_eq!(ids[i], id, "{tape}");
        }
    }

    /// REC-S2 et ASS-012 : la proposition s'ajoute à la suite, et ne répond qu'à la phrase encore tapée.
    #[test]
    fn une_proposition_s_ajoute_sans_rien_deplacer() {
        let mut b = barre();
        b.web = true;
        b.basculer();
        b.taper("editeur de");
        assert_eq!((b.comprise.clone(), b.lignes.len()), (Comprise::Attendue, 1));
        b.comprendre("editeur", Some((1, "périmée".into(), String::new())));
        assert_eq!(b.comprise, Comprise::Attendue);
        b.comprendre("editeur de", Some((2, "Couper le réseau de Firefox".into(), "s'annule".into())));
        let ordre: Vec<_> = b.lignes.iter().map(|l| l.quoi).collect();
        assert_eq!(ordre, [Trouve::Application(1), Trouve::Proposition, Trouve::Web]);
        assert_eq!(b.choisie(), Some(Trouve::Application(1)));
        assert_eq!(b.nom(Trouve::Proposition), "Couper le réseau de Firefox");
        // Une fenêtre s'ouvre pendant que l'Assistant lit : elle ne passe pas devant ce qui est montré (REC-003).
        b.requete.clear();
        b.taper("rapport final");
        let avant: Vec<_> = b.lignes.iter().map(|l| l.quoi).collect();
        b.titres.push((None, "Rapport final de vente".into()));
        b.comprendre("rapport final", None);
        let apres: Vec<_> = b.lignes.iter().map(|l| l.quoi).collect();
        assert_eq!(apres.get(..avant.len()), Some(avant.as_slice()));
        assert!(!apres.contains(&Trouve::Fenetre(0)));
        b.titres.clear();
        // Une phrase que rien d'autre ne trouve : Entrée confirme la proposition.
        b.requete.clear();
        b.taper("coupe firefox");
        assert!(b.lignes.is_empty() && b.rien().is_none());
        b.comprendre("coupe firefox", Some((3, "x".into(), String::new())));
        assert_eq!(b.choisie(), Some(Trouve::Proposition));
        b.taper(" z");
        assert_eq!(b.choisie(), None, "continuer à taper retire la proposition");
        b.comprendre("coupe firefox z", None);
        assert!(b.rien().is_some());
        b.requete.clear();
        b.taper("firefox");
        assert_eq!(b.comprise, Comprise::Rien, "un mot seul est une recherche");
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
            assert!(x >= 0.0 && y >= 0.0 && x + l <= b.ecran);
        }
    }

    #[test]
    fn une_application_non_epinglee_rend_sa_place_en_se_fermant() {
        let applications = ["Fichiers", "Terminal"]
            .map(|n| Application { id: n.into(), nom: n.into(), cherche: String::new() })
            .to_vec();
        let mut b = Barre::nouvelle(applications, &[0], |_| 60.0);
        b.fenetres(&[(1, 1)], Some(1));
        poser(&mut b);
        assert_eq!(b.places.len(), 2);
        b.fenetres(&[], None);
        poser(&mut b);
        assert_eq!(b.places.iter().map(|p| p.application).collect::<Vec<_>>(), [0]);
    }

    #[test]
    fn trente_applications_tiennent_a_1366_et_soixante_disent_leur_reste() {
        for (nombre, reste) in [(30, false), (60, true)] {
            let applications = (0..nombre)
                .map(|i| Application {
                    id: i.to_string(),
                    nom: format!("Application {i}"),
                    cherche: String::new(),
                })
                .collect();
            let mut b = Barre::nouvelle(applications, &[], |_| 90.0);
            b.fenetres(&(0..nombre).map(|i| (i, 1)).collect::<Vec<_>>(), Some(27));
            poser(&mut b);
            let (x, _, l, _) = b.cadre();
            assert!(x >= f64::from(MARGE_BARRE) - 0.5 && x + l <= b.ecran, "{nombre} : {x} {l}");
            assert_eq!(b.reste > 0, reste);
            let visibles = b.places.iter().filter(|p| p.largeur.valeur() > 1.0).count();
            assert_eq!(visibles + b.reste, nombre);
            assert!(b.places[27].largeur.valeur() > 100.0, "l'application active reste visible");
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
