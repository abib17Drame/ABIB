// SPDX-License-Identifier: MPL-2.0
//! La fenêtre vivante : elle reçoit la souris, le clavier et le lecteur d'écran, et anime la page décrite.
use std::fmt::Debug;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use abib_jetons::{Ambiance, Contraste, Duree, Matiere, Palette, Ressort, Teinte, palette};
use abib_mouvement::{Coulee, Mobile, Mouvements};
use cosmic::app::{Core, Settings, Task};
use cosmic::iced::futures::channel::mpsc;
use cosmic::iced::keyboard::{self, Key, Modifiers, key::Named};
use cosmic::iced::platform_specific::runtime::wayland::layer_surface::{
    IcedOutput, SctkLayerSurfaceSettings,
};
use cosmic::iced::platform_specific::shell::commands::layer_surface::{
    Anchor, KeyboardInteractivity, Layer, get_layer_surface, set_keyboard_interactivity,
};
use cosmic::iced::widget::canvas::{Cache, Canvas};
use cosmic::iced::{Color, Event, Length, Limits, Size, Subscription, event, window};
use cosmic::{Application, Element, iced::clipboard};

use crate::acces::{self, DuLecteur};
use crate::decor::Decor;
use crate::dessin::{charger_polices, mesurer};
use crate::page::{BANDEAU, Bouton, Cadre, Forme, MARGE, Page, Piece, RUBRIQUE, Rubrique, TETE};
use crate::peinture::{Mur, Peinture, Plan};

/// La page montrée tient un secret, à masquer dès que l'écran est regardé.
pub(crate) static SURVEILLE: AtomicBool = AtomicBool::new(false);

pub(crate) const COTE: f64 = 226.0;
/// Largeur du panneau d'une fenêtre plein écran.
pub(crate) const PANNEAU: f64 = 500.0;
/// ISO-008.
const CLIC_VOLE: Duration = Duration::from_millis(500);
const LARGE_COTE: f64 = 206.0;
/// En dessous, les rubriques passent dans un menu en haut de la page.
const SERREE: f64 = 640.0;
pub(crate) const RANG_MENU: f64 = 40.0;
const MENU_HAUT: f64 = 340.0;
/// La page finit d'entrer : après, plus rien à dessiner.
pub(crate) const ENTREE: Duration = Duration::from_millis(700);

/// Ce qu'un fil du programme dit à la fenêtre.
pub struct Dire<M>(Arc<dyn Fn(M) + Send + Sync>);

impl<M> Clone for Dire<M> {
    fn clone(&self) -> Self {
        Self(Arc::clone(&self.0))
    }
}

impl<M> Debug for Dire<M> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Dire")
    }
}

impl<M> Dire<M> {
    pub fn nouvelle(faire: impl Fn(M) + Send + Sync + 'static) -> Self {
        Self(Arc::new(faire))
    }

    pub fn dire(&self, message: M) {
        (self.0)(message);
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Apparence {
    pub ambiance: Ambiance,
    pub contraste: Contraste,
    pub mouvements: Mouvements,
    /// Taille du texte, en pour cent.
    pub echelle: u16,
    /// La matière et la couleur choisies, les mêmes que celles de la Barre (GOU-008).
    pub matiere: Matiere,
    pub teinte: Teinte,
}

impl Apparence {
    fn palette(&self, ambiance: Ambiance) -> Palette {
        palette(ambiance, self.contraste).habillee(ambiance, self.contraste, self.matiere, self.teinte)
    }
}

impl Default for Apparence {
    fn default() -> Self {
        Self {
            ambiance: Ambiance::Jour,
            contraste: Contraste::Normal,
            mouvements: Mouvements::Vivants,
            echelle: 100,
            matiere: Matiere::default(),
            teinte: Teinte::default(),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Geste {
    Toucher,
    Choisir(usize),
    /// La part d'un curseur, de 0 à 100.
    Regler(u8),
    Ecrire(String),
    /// Entrée dans un champ.
    Valider,
    /// Clic secondaire, ou `Maj+Entrée`.
    Menu,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Suite<Q> {
    Rien,
    Fermer,
    /// Donne le clavier à cette pièce.
    Tenir(Q),
    Copier(String),
    /// Ouvre un menu sous la pièce touchée. Le choix revient par `Geste::Choisir`.
    Proposer(Q, Vec<String>),
}

impl<Q> Suite<Q> {
    /// La même suite, dans les mots de la fenêtre qui contient cette page.
    pub fn vers<R>(self, en: impl FnOnce(Q) -> R) -> Suite<R> {
        match self {
            Self::Rien => Suite::Rien,
            Self::Fermer => Suite::Fermer,
            Self::Tenir(q) => Suite::Tenir(en(q)),
            Self::Copier(texte) => Suite::Copier(texte),
            Self::Proposer(q, choix) => Suite::Proposer(en(q), choix),
        }
    }
}

pub trait Fenetre: Sized + 'static {
    type Quoi: Clone + PartialEq + Debug + Send + 'static;
    type Message: Clone + Debug + Send + 'static;
    /// Nom de l'application pour Wayland : celui du fichier `.desktop`.
    const ID: &'static str;
    /// Largeur et hauteur à l'ouverture.
    const TAILLE: (f64, f64) = (920.0, 680.0);

    fn ouvrir(dire: Dire<Self::Message>) -> Self;
    fn nom(&self) -> String;
    fn apparence(&self) -> Apparence {
        Apparence::default()
    }
    /// Le thème du système vient de changer, fenêtre ouverte (GOU-S1).
    fn nuit(&mut self, _sombre: bool) {}
    /// Change quand on change de page : la nouvelle entre alors en mouvement.
    fn lieu(&self) -> usize {
        0
    }
    fn rubriques(&self) -> Vec<Rubrique<Self::Quoi>> {
        Vec::new()
    }
    /// Le champ au-dessus des rubriques : sa valeur, son indice.
    fn recherche(&self) -> Option<(String, String, Self::Quoi)> {
        None
    }
    fn page(&self, page: &mut Page<Self::Quoi>);
    /// Lu à voix haute à chaque changement.
    fn annonce(&self) -> String {
        String::new()
    }
    fn geste(&mut self, quoi: Self::Quoi, geste: Geste) -> Suite<Self::Quoi>;
    fn recevoir(&mut self, message: Self::Message) -> Suite<Self::Quoi>;
    /// La personne ferme. `false` : la fenêtre reste.
    fn fermer(&mut self) -> bool {
        true
    }
    /// Une étape qu'on ne quitte pas : le premier démarrage.
    const PLEINE: bool = false;
    /// Une question de confiance, avec `PLEINE` : posée par-dessus tout, le reste assombri (ISO-009). Elle n'accepte
    /// aucun geste à son apparition (ISO-008).
    const VOILE: bool = false;
    /// Le ciel, de 0 l'aube à 3 la nuit. Sans valeur : celui de l'heure.
    fn ciel(&self) -> Option<f64> {
        None
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Endroit {
    Piece(usize),
    Menu(usize),
    Reduire,
    Agrandir,
    Fermer,
    Tete,
}

#[derive(Clone, Debug)]
pub enum Interne<M> {
    App(M),
    Image(Instant),
    Survol(f64, f64),
    Appui(f64, f64),
    Lache(f64, f64),
    Second(f64, f64),
    Molette(f64),
    Sortie,
    Touche(Key, Option<String>, Modifiers),
    Taille(window::Id, Size),
    Tenue(bool),
    Fermeture(window::Id),
    /// Le numéro de la demande, puis le texte.
    Colle(u64, Option<String>),
    AccesPret,
    /// L'écran commence ou finit d'être filmé.
    Regard,
    Acces(DuLecteur),
    /// La personne ne tape plus : une question de confiance peut prendre le clavier (INT-006).
    Silence,
}

/// Ce qu'une pièce est pour la personne : son geste, son mot, sa page. Un rang ne suffit pas, une autre pièce peut le
/// prendre entre l'appui et le relâchement.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Identite<Q> {
    quoi: Q,
    mot: String,
    lieu: usize,
}

pub(crate) struct Menu<Q> {
    pub quoi: Q,
    pub options: Vec<String>,
    pub ici: Option<usize>,
    /// Rang parmi les options gardées par le filtre.
    pub choix: usize,
    pub filtre: String,
    pub cadre: Cadre,
    pub ouverture: Mobile,
    pub defil: f64,
    /// Le soufre sous le choix, en pixels depuis la première ligne.
    pub soufre: Coulee,
    /// Le menu des rubriques, quand la fenêtre est étroite.
    pub rubriques: bool,
}

/// Minuscules sans accents : « Économie » se trouve avec « economie » (LNG-007).
#[must_use]
pub fn sans_accents(texte: &str) -> String {
    let pli = |c: char| match c {
        'à' | 'â' | 'ä' => 'a',
        'é' | 'è' | 'ê' | 'ë' => 'e',
        'î' | 'ï' => 'i',
        'ô' | 'ö' => 'o',
        'ù' | 'û' | 'ü' => 'u',
        'ç' => 'c',
        '’' => '\'',
        c => c,
    };
    texte.to_lowercase().chars().map(pli).collect()
}

impl<Q> Menu<Q> {
    pub(crate) fn gardees(&self) -> Vec<usize> {
        let cherche = sans_accents(&self.filtre);
        let garde = |i: &usize| self.options.get(*i).is_some_and(|o| sans_accents(o).contains(&cherche));
        (0..self.options.len()).filter(garde).collect()
    }
}

/// Un dessin par zone. Seule la zone qui bouge se refait : le reste garde son image d'avant.
#[derive(Default)]
pub(crate) struct Toiles {
    pub fond: Cache,
    pub tete: Cache,
    pub ascenseur: Cache,
    pub colonne: Cache,
    pub page: Cache,
}

impl Toiles {
    fn tout_refaire(&self) {
        for toile in [&self.fond, &self.tete, &self.ascenseur, &self.colonne, &self.page] {
            toile.clear();
        }
    }
}

/// Le passage d'un thème à l'autre.
struct Teintes {
    avant: Palette,
    cible: Palette,
    ici: Palette,
    ecoule: Duration,
}

impl Teintes {
    const fn pose(palette: Palette) -> Self {
        Self { avant: palette, cible: palette, ici: palette, ecoule: Duree::Longue.duree() }
    }

    fn viser(&mut self, cible: Palette, mouvements: Mouvements) {
        if cible == self.cible {
            return;
        }
        *self = match mouvements {
            Mouvements::Reduits => Self::pose(cible),
            Mouvements::Vivants => Self { avant: self.ici, cible, ici: self.ici, ecoule: Duration::ZERO },
        };
    }

    fn au_repos(&self) -> bool {
        self.ecoule >= Duree::Longue.duree()
    }

    fn avancer(&mut self, ecoule: Duration) {
        self.ecoule += ecoule;
        let part = self.ecoule.as_secs_f32() / Duree::Longue.duree().as_secs_f32();
        self.ici = if self.au_repos() { self.cible } else { self.avant.vers(&self.cible, part) };
    }
}

pub(crate) struct Vue<F: Fenetre> {
    core: Core,
    app: F,
    voie: mpsc::UnboundedSender<Interne<F::Message>>,
    pub nom: String,
    pub apparence: Apparence,
    pub taille: (f64, f64),
    /// Les rubriques d'abord, la page ensuite. Le même ordre au clavier.
    pub pieces: Vec<Piece<F::Quoi>>,
    pub n_cote: usize,
    pub haut_page: f64,
    pub haut_cote: f64,
    pub defil: Mobile,
    pub defil_cote: f64,
    pub soufre: Option<Coulee>,
    /// La position animée de chaque bascule.
    pub bascules: Vec<(F::Quoi, Mobile)>,
    pub entree: Duration,
    lieu: usize,
    pub tenue: Option<F::Quoi>,
    /// L'anneau n'apparaît qu'au clavier.
    pub anneau: bool,
    pub survol: Option<Endroit>,
    pub appui: Option<Endroit>,
    /// La pièce ou l'option enfoncée.
    vise: Option<Identite<F::Quoi>>,
    /// La pièce qui a ouvert le menu. Partie ou changée, elle l'emporte.
    ancre: Option<Identite<F::Quoi>>,
    /// Les collages demandés, chacun pour son champ.
    collages: Vec<(u64, Identite<F::Quoi>)>,
    collage: u64,
    pub enfonce: Mobile,
    /// Ce que la souris vient d'éclairer ou de quitter, et sa lumière de 0 à 1.
    lueurs: Vec<(Endroit, f32)>,
    teintes: Teintes,
    regarde: bool,
    pub toiles: Toiles,
    tire: Option<F::Quoi>,
    /// Rang du curseur de texte, en lettres, dans le champ tenu.
    pub curseur: usize,
    /// L'autre bout du texte choisi. Sans lui, rien n'est choisi.
    depart: Option<usize>,
    pub menu: Option<Menu<F::Quoi>>,
    pub active: bool,
    pub grande: bool,
    pub decor: Decor,
    /// Hauteur du panneau d'une fenêtre plein écran.
    pub panneau: Mobile,
    avant: Option<Instant>,
    /// La première image montrée. Rien n'est accepté avant, ni juste après.
    vue_depuis: Option<Instant>,
    lecteur: Option<accesskit_unix::Adapter>,
}

/// `depuis` : le temps écoulé depuis la première image. Avant elle, personne n'a rien pu lire.
fn trop_tot(depuis: Option<Duration>) -> bool {
    depuis.is_none_or(|d| d < CLIC_VOLE)
}

fn dans((x, y, l, h): Cadre, px: f64, py: f64) -> bool {
    px >= x && px < x + l && py >= y && py < y + h
}

fn lettres(texte: &str) -> usize {
    texte.chars().count()
}

/// `texte` coupé au rang de lettre `n`.
pub(crate) fn couper(texte: &str, n: usize) -> (&str, &str) {
    texte.split_at(texte.char_indices().nth(n).map_or(texte.len(), |(i, _)| i))
}

#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "borné entre 0 et 100")]
fn part(x: f64, large: f64) -> u8 {
    (x / large.max(1.0) * 100.0).round().clamp(0.0, 100.0) as u8
}

#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "un rang d'écran, positif et petit"
)]
fn rang(y: f64, pas: f64) -> usize {
    (y / pas).floor().max(0.0) as usize
}

fn compte(n: usize) -> f64 {
    f64::from(u32::try_from(n).unwrap_or(u32::MAX))
}

impl<F: Fenetre> Vue<F> {
    /// Le nom que lisent la capture, la liste des fenêtres et le lecteur d'écran. Il suit la page ouverte.
    /// `Core::set_title` ne fait rien : libcosmic demande le titre à `set_window_title`.
    fn titrer(&mut self) -> Task<Interne<F::Message>> {
        match self.core.main_window_id() {
            Some(id) if !F::VOILE && cosmic::ApplicationExt::title(self, id) != self.nom => {
                let nom = self.nom.clone();
                cosmic::ApplicationExt::set_window_title(self, nom, id)
            }
            _ => Task::none(),
        }
    }

    pub(crate) const fn palette(&self) -> &Palette {
        &self.teintes.ici
    }

    /// Un plein écran suit son ciel : panneau sombre la nuit, clair au lever du jour.
    fn ambiance(&self) -> Ambiance {
        match self.app.ciel().filter(|_| F::PLEINE) {
            Some(ciel) if ciel > 1.5 => Ambiance::Nuit,
            Some(_) => Ambiance::Jour,
            None => self.apparence.ambiance,
        }
    }

    /// La lumière du survol sur cet endroit, de 0 à 1.
    pub(crate) fn lueur(&self, ou: Endroit) -> f32 {
        self.lueurs.iter().find(|(e, _)| *e == ou).map_or(0.0, |(_, v)| *v)
    }

    fn eclairer(&mut self, ou: Option<Endroit>) {
        self.survol = ou;
        if let Some(ou) = ou
            && !self.lueurs.iter().any(|(e, _)| *e == ou)
        {
            self.lueurs.push((ou, 0.0));
        }
        if self.apparence.mouvements == Mouvements::Reduits {
            self.lueurs.retain_mut(|(e, v)| {
                *v = 1.0;
                Some(*e) == ou
            });
            self.toiles.tout_refaire();
        }
    }

    fn refaire_autour(&self, ou: Endroit) {
        match ou {
            Endroit::Piece(i) if i < self.n_cote => self.toiles.colonne.clear(),
            Endroit::Piece(_) => self.toiles.page.clear(),
            Endroit::Reduire | Endroit::Agrandir | Endroit::Fermer | Endroit::Tete => {
                self.toiles.tete.clear();
            }
            Endroit::Menu(_) => {}
        }
    }

    pub(crate) fn serree(&self) -> bool {
        self.taille.0 < SERREE
    }

    pub(crate) fn gauche(&self) -> f64 {
        if F::PLEINE {
            ((self.taille.0 - PANNEAU) / 2.0).max(0.0)
        } else if self.n_cote == 0 || self.serree() {
            0.0
        } else {
            COTE
        }
    }

    /// Où commence la page. En plein écran, un panneau centré qui change de taille avec son contenu.
    pub(crate) fn sommet(&self) -> f64 {
        if F::PLEINE { ((self.taille.1 - self.panneau.valeur()) / 2.0).max(0.0) } else { TETE }
    }

    /// Où la pièce se trouve dans la fenêtre, défilement compris.
    pub(crate) fn cadre(&self, i: usize) -> Cadre {
        let Some(piece) = self.pieces.get(i) else { return (0.0, 0.0, 0.0, 0.0) };
        let (x, y, l, h) = piece.cadre;
        if i < self.n_cote {
            (x, y + self.sommet() - self.defil_cote, l, h)
        } else {
            (x + self.gauche(), y + self.sommet() - self.defil.valeur(), l, h)
        }
    }

    /// Relit l'application et garde ce qui bouge en mouvement.
    fn rafraichir(&mut self) {
        SURVEILLE.store(false, Ordering::Relaxed);
        self.apparence = self.app.apparence();
        let ambiance = self.ambiance();
        self.teintes.viser(self.apparence.palette(ambiance), self.apparence.mouvements);
        self.nom = self.app.nom();
        let rubriques = self.app.rubriques();
        let mut pieces = Vec::new();
        self.n_cote = 0;
        self.haut_cote = 4.0;
        let faire = |forme, nom: String, cadre, quoi| Piece {
            forme,
            nom,
            detail: String::new(),
            cadre,
            quoi: Some(quoi),
            eteint: None,
            alerte: false,
        };
        let serree = self.serree();
        if !rubriques.is_empty() && !serree {
            if let Some((valeur, indice, quoi)) = self.app.recherche() {
                let forme = Forme::Champ { valeur, secret: false, indice: indice.clone() };
                pieces.push(faire(forme, indice, (10.0, 4.0, LARGE_COTE, RUBRIQUE), quoi));
                self.haut_cote += RUBRIQUE + 10.0;
            }
            for r in &rubriques {
                let cadre = (10.0, self.haut_cote, LARGE_COTE, RUBRIQUE);
                if r.ici {
                    let (a, b) = (self.haut_cote, self.haut_cote + RUBRIQUE);
                    match &mut self.soufre {
                        Some(soufre) => soufre.couler_vers(a, b, self.apparence.mouvements),
                        None => self.soufre = Some(Coulee::pose(a, b)),
                    }
                }
                pieces.push(faire(
                    Forme::Rubrique { ici: r.ici, icone: r.icone },
                    r.nom.clone(),
                    cadre,
                    r.quoi.clone(),
                ));
                self.haut_cote += RUBRIQUE + 2.0;
            }
            if !rubriques.iter().any(|r| r.ici) {
                self.soufre = None;
            }
            self.n_cote = pieces.len();
        }
        let large = if F::PLEINE { self.taille.0.min(PANNEAU) } else { self.taille.0 - self.gauche() };
        let mut page = Page::nouvelle(large, mesurer);
        if F::PLEINE {
            page.haut = MARGE;
        }
        if serree && !rubriques.is_empty() {
            let ici = rubriques.iter().position(|r| r.ici);
            let options: Vec<_> = rubriques.iter().map(|r| r.nom.clone()).collect();
            let valeur = ici.and_then(|i| options.get(i)).cloned().unwrap_or_default();
            if let Some(premiere) = rubriques.first() {
                let large = page.large - 2.0 * MARGE;
                let forme = Forme::Choix { valeur: valeur.clone(), options, ici };
                page.pieces.push(faire(
                    forme,
                    valeur,
                    (MARGE, page.haut, large, 40.0),
                    premiere.quoi.clone(),
                ));
                page.haut += 54.0;
            }
        }
        self.app.page(&mut page);
        self.haut_page = page.haut + 24.0;
        if self.panneau.cible() > 0.0 {
            self.panneau.viser(self.haut_page, self.apparence.mouvements);
        } else {
            self.panneau = Mobile::pose(self.haut_page, Ressort::Souple);
        }
        pieces.extend(page.pieces);
        self.pieces = pieces;
        let lieu = self.app.lieu();
        self.decor.viser(lieu, self.apparence.ambiance, self.app.ciel(), self.apparence.mouvements);
        if std::mem::replace(&mut self.lieu, lieu) != lieu {
            self.entree = Duration::ZERO;
            self.lueurs.clear();
            self.defil = Mobile::pose(0.0, Ressort::Souple);
        }
        if self.apparence.mouvements == Mouvements::Reduits {
            self.entree = ENTREE;
        }
        let vues: Vec<(F::Quoi, f64)> = self
            .pieces
            .iter()
            .filter_map(|p| match (&p.forme, &p.quoi) {
                (Forme::Bascule { oui, .. }, Some(q)) => Some((q.clone(), f64::from(u8::from(*oui)) * 20.0)),
                _ => None,
            })
            .collect();
        self.bascules.retain(|(q, _)| vues.iter().any(|(v, _)| v == q));
        for (quoi, cible) in vues {
            match self.bascules.iter_mut().find(|(q, _)| *q == quoi) {
                Some((_, m)) => m.viser(cible, self.apparence.mouvements),
                None => self.bascules.push((quoi, Mobile::pose(cible, Ressort::Vif))),
            }
        }
        if self.tenue.as_ref().is_some_and(|q| self.piece_de(q).is_none()) {
            self.tenue = None;
        }
        if !self.menu_vaut() {
            self.menu = None;
        }
        self.defiler(0.0);
        self.reveiller();
    }

    fn identite(&self, ou: Endroit) -> Option<Identite<F::Quoi>> {
        let (quoi, mot) = match ou {
            Endroit::Piece(i) => {
                let piece = self.pieces.get(i)?;
                (piece.quoi.clone()?, piece.nom.clone())
            }
            Endroit::Menu(rang) => {
                let menu = self.menu.as_ref()?;
                (menu.quoi.clone(), menu.options.get(*menu.gardees().get(rang)?)?.clone())
            }
            _ => return None,
        };
        Some(Identite { quoi, mot, lieu: self.lieu })
    }

    /// Les options montrées sont-elles encore celles de la page ?
    fn menu_vaut(&self) -> bool {
        let (Some(menu), Some(ancre)) = (&self.menu, &self.ancre) else { return true };
        if menu.rubriques {
            return self.serree() && self.app.rubriques().iter().map(|r| &r.nom).eq(menu.options.iter());
        }
        ancre.lieu == self.lieu
            && self.pieces.iter().filter(|p| p.quoi.as_ref() == Some(&ancre.quoi)).any(|p| match &p.forme {
                Forme::Choix { options, .. } if ancre.quoi == menu.quoi => {
                    *options == menu.options && p.eteint.is_none()
                }
                _ => p.nom == ancre.mot,
            })
    }

    fn piece_de(&self, quoi: &F::Quoi) -> Option<usize> {
        self.pieces.iter().position(|p| p.quoi.as_ref() == Some(quoi))
    }

    /// Hauteur du décor. Il se replie sous la poignée quand la page défile.
    pub(crate) fn bandeau(&self) -> f64 {
        if self.pieces.iter().any(|p| p.forme == Forme::Tete) {
            (BANDEAU - self.defil.valeur()).max(TETE)
        } else {
            self.sommet()
        }
    }

    fn visible(&self) -> f64 {
        if F::PLEINE { self.taille.1 } else { self.taille.1 - TETE }
    }

    fn defiler(&mut self, de: f64) {
        let max = (self.haut_page - self.visible()).max(0.0);
        self.defil.viser((self.defil.cible() + de).clamp(0.0, max), self.apparence.mouvements);
        self.reveiller();
    }

    fn montrer(&mut self, i: usize) {
        let Some(piece) = self.pieces.get(i) else { return };
        let (_, y, _, h) = piece.cadre;
        if i < self.n_cote {
            let max = (self.haut_cote - self.visible()).max(0.0);
            let bas = y + h + 12.0 - self.visible();
            self.defil_cote = self.defil_cote.clamp(bas.min(y), y.max(0.0)).clamp(0.0, max);
        } else {
            let cible = self.defil.cible();
            // Près du début, le titre revient avec la ligne.
            let haut = if y < 260.0 { 0.0 } else { y - 40.0 };
            let voulue = cible.clamp((y + h + 24.0 - self.visible()).min(haut), haut);
            self.defiler(voulue - cible);
        }
    }

    fn reveiller(&mut self) {
        let immobile = self.entree >= ENTREE
            && self.defil.au_repos()
            && self.enfonce.au_repos()
            && self.decor.au_repos()
            && self.panneau.au_repos()
            && self.teintes.au_repos()
            && self.lueurs.iter().all(|(e, v)| Some(*e) == self.survol && *v >= 1.0)
            && self.soufre.is_none_or(|s| s.au_repos())
            && self.bascules.iter().all(|(_, m)| m.au_repos())
            && self.menu.as_ref().is_none_or(|m| m.ouverture.au_repos() && m.soufre.au_repos())
            && !self.pieces.iter().any(|p| p.forme == Forme::Progres(None));
        if immobile || self.apparence.mouvements == Mouvements::Reduits && self.entree >= ENTREE {
            self.avant = None;
        } else {
            self.avant.get_or_insert_with(Instant::now);
        }
    }

    fn avancer(&mut self, maintenant: Instant) {
        let ecoule = self.avant.map_or(Duration::ZERO, |a| maintenant.saturating_duration_since(a));
        let ecoule = ecoule.min(Duration::from_millis(50));
        self.perimer();
        self.entree += ecoule;
        self.teintes.avancer(ecoule);
        let pas = ecoule.as_secs_f32() / Duree::Breve.duree().as_secs_f32();
        let survol = self.survol;
        self.lueurs.retain_mut(|(e, v)| {
            let ici = Some(*e) == survol;
            *v = (if ici { *v + pas } else { *v - pas }).clamp(0.0, 1.0);
            ici || *v > 0.0
        });
        self.defil.avancer(ecoule);
        self.enfonce.avancer(ecoule);
        self.decor.avancer(ecoule);
        self.panneau.avancer(ecoule);
        if let Some(soufre) = &mut self.soufre {
            soufre.avancer(ecoule);
        }
        for (_, m) in &mut self.bascules {
            m.avancer(ecoule);
        }
        if let Some(menu) = &mut self.menu {
            menu.ouverture.avancer(ecoule);
            menu.soufre.avancer(ecoule);
        }
        self.avant = Some(maintenant);
        self.reveiller();
    }

    /// Jette les dessins de ce qui bouge pendant cette image. Le vol du décor seul ne jette rien.
    fn perimer(&self) {
        if !self.teintes.au_repos() {
            return self.toiles.tout_refaire();
        }
        let entre = self.entree < ENTREE;
        let defile = !self.defil.au_repos();
        let panneau = F::PLEINE && !self.panneau.au_repos();
        let attend = self.pieces.iter().any(|p| p.forme == Forme::Progres(None));
        if entre || defile || panneau {
            self.toiles.tete.clear();
            self.toiles.ascenseur.clear();
        }
        if entre || defile || panneau || attend || self.bascules.iter().any(|(_, m)| !m.au_repos()) {
            self.toiles.page.clear();
        }
        if self.soufre.is_some_and(|s| !s.au_repos()) {
            self.toiles.colonne.clear();
        }
        for (ou, v) in &self.lueurs {
            if Some(*ou) != self.survol || *v < 1.0 {
                self.refaire_autour(*ou);
            }
        }
        if let Some(ou) = self.appui.filter(|_| !self.enfonce.au_repos()) {
            self.refaire_autour(ou);
        }
    }

    pub(crate) fn boutons_tete(&self) -> [(Endroit, Cadre); 3] {
        let place = |i: f64| (self.taille.0 - 18.0 - 28.0 - i * 35.0, 16.0, 28.0, 28.0);
        [(Endroit::Fermer, place(0.0)), (Endroit::Agrandir, place(1.0)), (Endroit::Reduire, place(2.0))]
    }

    fn endroit(&self, x: f64, y: f64) -> Option<Endroit> {
        if let Some(menu) = &self.menu {
            let (mx, my, _, _) = menu.cadre;
            let _ = mx;
            return dans(menu.cadre, x, y)
                .then(|| rang(y - my - 6.0 + menu.defil, RANG_MENU))
                .filter(|i| *i < menu.gardees().len())
                .map(Endroit::Menu);
        }
        if !F::PLEINE && y < TETE {
            let bouton = self.boutons_tete().into_iter().find(|(_, c)| dans(*c, x, y));
            return Some(bouton.map_or(Endroit::Tete, |(e, _)| e));
        }
        // Sous le décor, une ligne qui défile ne se touche plus.
        let cache = |i: usize| i >= self.n_cote && y < self.bandeau();
        let touchable = |i: &usize| self.pieces.get(*i).is_some_and(|p| p.quoi.is_some()) && !cache(*i);
        (0..self.pieces.len())
            .rev()
            .filter(touchable)
            .find(|i| {
                let (cx, cy, l, h) = self.cadre(*i);
                // CMO-004 : une pastille de 34 px se touche sur toute la hauteur de sa ligne.
                let marge = ((44.0 - h) / 2.0).max(0.0);
                dans((cx, cy - marge, l, h + 2.0 * marge), x, y)
            })
            .map(Endroit::Piece)
    }

    /// En plein écran, Entrée suit le bouton principal tant que rien n'est tenu. Une question de confiance se vise :
    /// une touche partie trop tôt n'accorde rien (ISO-009).
    fn principal(&self) -> Option<usize> {
        if !F::PLEINE || F::VOILE {
            return None;
        }
        let bouton = self.pieces.iter().position(|p| matches!(p.forme, Forme::Bouton(Bouton::Principal)));
        // Sans bouton principal, Entrée garde le choix déjà montré : la langue, sur la première carte (INS-S1).
        bouton.or_else(|| {
            self.pieces.iter().position(|p| p.forme == Forme::Option { ici: true } && p.eteint.is_none())
        })
    }

    fn suivre(&mut self, suite: Suite<F::Quoi>) -> Task<Interne<F::Message>> {
        let ancre = self.tenue.as_ref().and_then(|q| self.piece_de(q));
        self.rafraichir();
        match suite {
            Suite::Rien => {}
            Suite::Fermer => return self.quitter(),
            Suite::Tenir(quoi) => {
                if let Some(i) = self.piece_de(&quoi) {
                    self.tenir(i);
                }
            }
            Suite::Copier(texte) => return clipboard::write(texte),
            Suite::Proposer(quoi, options) => {
                self.ouvrir_menu(ancre.unwrap_or(self.n_cote), quoi, options, None, false);
            }
        }
        Task::none()
    }

    fn quitter(&mut self) -> Task<Interne<F::Message>> {
        if !self.app.fermer() {
            self.rafraichir();
            return Task::none();
        }
        if F::VOILE {
            return cosmic::iced::exit();
        }
        self.core.main_window_id().map_or_else(cosmic::iced::exit, window::close)
    }

    fn tenir(&mut self, i: usize) {
        let Some(piece) = self.pieces.get(i) else { return };
        if self.tenue != piece.quoi {
            self.tenue.clone_from(&piece.quoi);
            if let Forme::Champ { valeur, .. } = &piece.forme {
                (self.curseur, self.depart) = (lettres(valeur), None);
            }
        }
        self.montrer(i);
    }

    fn ouvrir_menu(
        &mut self,
        i: usize,
        quoi: F::Quoi,
        options: Vec<String>,
        ici: Option<usize>,
        rubriques: bool,
    ) {
        let (x, y, l, h) = self.cadre(i);
        let texte = options.iter().map(|o| mesurer(o, abib_jetons::Style::Texte)).fold(0.0, f64::max);
        let large = (texte + 60.0).max(l.min(320.0)).max(180.0).min(self.taille.0 - 16.0);
        let haut = (compte(options.len()) * RANG_MENU + 12.0).min(MENU_HAUT).min(self.taille.1 - 16.0);
        // Sous le contrôle, aligné sur son bord droit. Au-dessus s'il manque la place.
        let gauche = (x + l - large).clamp(8.0, (self.taille.0 - large - 8.0).max(8.0));
        let dessous = y + h + 6.0;
        let y = if dessous + haut > self.taille.1 - 8.0 { (y - haut - 6.0).max(8.0) } else { dessous };
        let mut ouverture = Mobile::pose(0.0, Ressort::Souple);
        ouverture.viser(100.0, self.apparence.mouvements);
        self.ancre = self.identite(Endroit::Piece(i));
        let choix = ici.unwrap_or(0);
        let soufre = Coulee::pose(compte(choix) * RANG_MENU, compte(choix + 1) * RANG_MENU);
        let cadre = (gauche, y, large, haut);
        let filtre = String::new();
        self.menu =
            Some(Menu { quoi, options, ici, choix, filtre, cadre, ouverture, defil: 0.0, soufre, rubriques });
        self.suivre_menu();
        self.reveiller();
    }

    fn suivre_menu(&mut self) {
        let Some(menu) = &mut self.menu else { return };
        let y = compte(menu.choix) * RANG_MENU;
        let vue = menu.cadre.3 - 12.0;
        menu.defil = menu.defil.clamp((y + RANG_MENU - vue).max(0.0), y);
        menu.soufre.couler_vers(y, y + RANG_MENU, self.apparence.mouvements);
    }

    fn choisir_menu(&mut self, rang: usize) -> Task<Interne<F::Message>> {
        let Some(menu) = self.menu.take() else { return Task::none() };
        let Some(i) = menu.gardees().get(rang).copied() else { return Task::none() };
        let suite = if menu.rubriques {
            let Some(r) = self.app.rubriques().into_iter().nth(i) else { return Task::none() };
            self.app.geste(r.quoi, Geste::Toucher)
        } else if menu.ici == Some(i) {
            Suite::Rien
        } else {
            self.app.geste(menu.quoi, Geste::Choisir(i))
        };
        self.suivre(suite)
    }

    fn activer(&mut self, i: usize) -> Task<Interne<F::Message>> {
        let Some(piece) = self.pieces.get(i) else { return Task::none() };
        let Some(quoi) = piece.quoi.clone().filter(|_| piece.eteint.is_none()) else { return Task::none() };
        match &piece.forme {
            Forme::Choix { options, ici, .. } => {
                let (options, ici) = (options.clone(), *ici);
                let rubriques = self.serree() && i == 0 && !self.app.rubriques().is_empty();
                self.ouvrir_menu(i, quoi, options, ici, rubriques);
                Task::none()
            }
            Forme::Champ { .. } | Forme::Curseur(..) => Task::none(),
            _ => {
                let suite = self.app.geste(quoi, Geste::Toucher);
                self.suivre(suite)
            }
        }
    }

    fn tirer(&mut self, x: f64) -> Task<Interne<F::Message>> {
        let Some(quoi) = self.tire.clone() else { return Task::none() };
        let Some(i) = self.piece_de(&quoi) else { return Task::none() };
        let valeur = part(x - self.cadre(i).0, crate::page::GLISSIERE);
        if matches!(self.pieces.get(i).map(|p| &p.forme), Some(Forme::Curseur(v, _)) if *v == valeur) {
            return Task::none();
        }
        let suite = self.app.geste(quoi, Geste::Regler(valeur));
        self.suivre(suite)
    }

    /// Le texte choisi, du premier au dernier rang. `None` : seulement un curseur.
    pub(crate) fn choisi(&self) -> Option<(usize, usize)> {
        let depart = self.depart?;
        (depart != self.curseur).then(|| (depart.min(self.curseur), depart.max(self.curseur)))
    }

    /// Pour le lecteur d'écran : d'où part le choix, où est le curseur.
    pub(crate) fn bouts(&self) -> (usize, usize) {
        (self.depart.unwrap_or(self.curseur), self.curseur)
    }

    /// Mène le curseur. Avec Majuscule, le texte parcouru est choisi.
    fn mener(&mut self, rang: usize, choisir: bool) {
        self.depart = choisir.then(|| self.depart.unwrap_or(self.curseur));
        self.curseur = rang;
    }

    /// Copie le texte choisi. Un secret ne va jamais au presse-papiers.
    fn copier(&self, forme: Option<&Forme>) -> Option<String> {
        let Some(Forme::Champ { valeur, secret: false, .. }) = forme else { return None };
        let (de, a) = self.choisi()?;
        Some(couper(couper(valeur, a).0, de).1.to_owned())
    }

    /// Le texte choisi part. Sans lui, `faire` dit ce qui part.
    fn effacer(&mut self, faire: impl FnOnce(&str, &str) -> (String, usize)) -> Task<Interne<F::Message>> {
        if self.choisi().is_some() {
            return self.ecrire(|a, b| (format!("{a}{b}"), lettres(a)));
        }
        self.ecrire(faire)
    }

    /// Remplace le texte du champ tenu et place le curseur. Le texte choisi part d'abord.
    fn ecrire(&mut self, faire: impl FnOnce(&str, &str) -> (String, usize)) -> Task<Interne<F::Message>> {
        let Some(i) = self.tenue.as_ref().and_then(|q| self.piece_de(q)) else { return Task::none() };
        let Some(Piece { forme: Forme::Champ { valeur, .. }, quoi: Some(quoi), eteint: None, .. }) =
            self.pieces.get(i)
        else {
            return Task::none();
        };
        let (de, a) = self.choisi().unwrap_or((self.curseur, self.curseur));
        let (texte, curseur) = faire(couper(valeur, de).0, couper(valeur, a).1);
        let change = texte != *valeur;
        let quoi = quoi.clone();
        (self.curseur, self.depart) = (curseur, None);
        if !change {
            return Task::none();
        }
        let suite = self.app.geste(quoi, Geste::Ecrire(texte));
        self.suivre(suite)
    }

    fn inserer(&mut self, texte: &str) -> Task<Interne<F::Message>> {
        let propre: String = texte.chars().filter(|c| !c.is_control()).collect();
        self.ecrire(|a, b| (format!("{a}{propre}{b}"), lettres(a) + lettres(&propre)))
    }

    /// L'ordre de tabulation : une seule étape pour toutes les rubriques, celle où l'on est.
    fn suivante(&mut self, avant: bool) {
        let arret =
            |p: &Piece<F::Quoi>| p.quoi.is_some() && !matches!(p.forme, Forme::Rubrique { ici: false, .. });
        let arrets: Vec<usize> =
            self.pieces.iter().enumerate().filter(|(_, p)| arret(p)).map(|(i, _)| i).collect();
        let tenue = self.tenue.as_ref().and_then(|q| self.piece_de(q));
        let place = tenue.and_then(|t| arrets.iter().position(|i| *i == t));
        let n = arrets.len();
        let voulue = match (place, avant) {
            (Some(p), true) => (p + 1) % n.max(1),
            (Some(p), false) => (p + n - 1) % n.max(1),
            (None, true) => arrets.iter().position(|i| *i >= self.n_cote).unwrap_or(0),
            (None, false) => n.saturating_sub(1),
        };
        if let Some(i) = arrets.get(voulue) {
            self.tenir(*i);
        }
    }

    /// Haut et bas dans les rubriques, les options et les listes.
    fn voisine(&mut self, bas: bool) -> Option<usize> {
        let ici = self.tenue.as_ref().and_then(|q| self.piece_de(q))?;
        let genre = std::mem::discriminant(&self.pieces.get(ici)?.forme);
        let pareille = |i: &usize| {
            self.pieces.get(*i).is_some_and(|p| p.quoi.is_some() && std::mem::discriminant(&p.forme) == genre)
        };
        if bas { (ici + 1..self.pieces.len()).find(pareille) } else { (0..ici).rev().find(pareille) }
    }

    fn touche_menu(&mut self, touche: &Key, texte: Option<&str>) -> Task<Interne<F::Message>> {
        let Some(menu) = &mut self.menu else { return Task::none() };
        let n = menu.gardees().len();
        match touche.as_ref() {
            Key::Named(Named::Escape | Named::Tab) => self.menu = None,
            Key::Named(Named::Enter) => {
                let choix = menu.choix;
                return self.choisir_menu(choix);
            }
            Key::Named(Named::ArrowDown) => menu.choix = (menu.choix + 1).min(n.saturating_sub(1)),
            Key::Named(Named::ArrowUp) => menu.choix = menu.choix.saturating_sub(1),
            Key::Named(Named::Home) => menu.choix = 0,
            Key::Named(Named::End) => menu.choix = n.saturating_sub(1),
            Key::Named(Named::Backspace) => {
                menu.filtre.pop();
                menu.choix = 0;
            }
            _ => {
                if let Some(t) = texte.filter(|t| !t.chars().any(char::is_control)) {
                    menu.filtre.push_str(t);
                    if menu.gardees().is_empty() {
                        menu.filtre.pop();
                    } else {
                        menu.choix = 0;
                    }
                }
            }
        }
        self.suivre_menu();
        self.reveiller();
        Task::none()
    }

    fn touche(&mut self, touche: &Key, texte: Option<&str>, avec: Modifiers) -> Task<Interne<F::Message>> {
        if F::VOILE && *touche == Key::Named(Named::Escape) {
            return self.quitter();
        }
        if self.menu.is_some() {
            return self.touche_menu(touche, texte);
        }
        let tenue = self.tenue.as_ref().and_then(|q| self.piece_de(q));
        let forme = tenue.and_then(|i| self.pieces.get(i)).map(|p| p.forme.clone());
        let champ = matches!(forme, Some(Forme::Champ { .. }));
        if avec.control() {
            return match touche.as_ref() {
                Key::Character("w" | "q") if !F::PLEINE => self.quitter(),
                Key::Character("f") => {
                    if let Some((_, _, quoi)) = self.app.recherche()
                        && let Some(i) = self.piece_de(&quoi)
                    {
                        self.anneau = true;
                        self.tenir(i);
                    }
                    Task::none()
                }
                Key::Character("v") if champ => {
                    let Some(champ) = tenue.and_then(|i| self.identite(Endroit::Piece(i))) else {
                        return Task::none();
                    };
                    self.collage += 1;
                    let n = self.collage;
                    self.collages.push((n, champ));
                    clipboard::read().map(move |t| cosmic::Action::App(Interne::Colle(n, t)))
                }
                Key::Character("a") => {
                    if let Some(Forme::Champ { valeur, .. }) = &forme {
                        (self.depart, self.curseur) = (Some(0), lettres(valeur));
                    }
                    Task::none()
                }
                Key::Character(lettre @ ("c" | "x")) if champ => {
                    let Some(texte) = self.copier(forme.as_ref()) else { return Task::none() };
                    let coupe = if lettre == "x" {
                        self.effacer(|a, b| (format!("{a}{b}"), lettres(a)))
                    } else {
                        Task::none()
                    };
                    Task::batch([clipboard::write(texte), coupe])
                }
                Key::Character("u") if champ => self.ecrire(|_, b| (b.to_owned(), 0)),
                Key::Named(Named::Backspace) if champ => self.effacer(|a, b| {
                    let garde = a.trim_end().rfind(' ').map_or("", |i| a.get(..=i).unwrap_or(""));
                    (format!("{garde}{b}"), lettres(garde))
                }),
                _ => Task::none(),
            };
        }
        self.anneau = self.anneau || !champ || matches!(touche, Key::Named(Named::Tab));
        match touche.as_ref() {
            Key::Named(Named::Tab) => self.suivante(!avec.shift()),
            Key::Named(Named::Escape) => {
                if let Some(Forme::Champ { valeur, .. }) = &forme
                    && !valeur.is_empty()
                {
                    return self.ecrire(|_, _| (String::new(), 0));
                }
                self.tenue = None;
            }
            // Maj+Entrée, Maj+F10 ou la touche Menu : ce que fait le clic droit.
            Key::Named(nom @ (Named::Enter | Named::F10 | Named::ContextMenu))
                if avec.shift() || nom == Named::ContextMenu =>
            {
                if let Some(quoi) = self.tenue.clone() {
                    let suite = self.app.geste(quoi, Geste::Menu);
                    return self.suivre(suite);
                }
            }
            Key::Named(Named::Enter) if champ => {
                if let Some(quoi) = self.tenue.clone() {
                    let suite = self.app.geste(quoi, Geste::Valider);
                    return self.suivre(suite);
                }
            }
            Key::Named(Named::Enter) if tenue.is_none() => {
                return self.principal().map_or_else(Task::none, |i| self.activer(i));
            }
            Key::Named(Named::Enter) | Key::Character(" ") if !champ => {
                return tenue.map_or_else(Task::none, |i| self.activer(i));
            }
            Key::Named(fleche @ (Named::ArrowUp | Named::ArrowDown)) => {
                let bas = fleche == Named::ArrowDown;
                if let Some(i) = self.voisine(bas) {
                    self.tenir(i);
                    if matches!(forme, Some(Forme::Rubrique { .. })) {
                        return self.activer(i);
                    }
                } else if matches!(forme, Some(Forme::Choix { .. })) {
                    return tenue.map_or_else(Task::none, |i| self.activer(i));
                } else {
                    self.defiler(if bas { 60.0 } else { -60.0 });
                }
            }
            Key::Named(sens @ (Named::ArrowLeft | Named::ArrowRight)) => {
                let plus = sens == Named::ArrowRight;
                match forme {
                    Some(Forme::Curseur(v, _)) => {
                        let v = if plus { v.saturating_add(5).min(100) } else { v.saturating_sub(5) };
                        if let Some(quoi) = self.tenue.clone() {
                            let suite = self.app.geste(quoi, Geste::Regler(v));
                            return self.suivre(suite);
                        }
                    }
                    Some(Forme::Champ { valeur, .. }) => {
                        let n = match self.choisi().filter(|_| !avec.shift()) {
                            // Sans Majuscule, la flèche va au bout du texte choisi, de son côté.
                            Some((de, a)) => {
                                if plus {
                                    a
                                } else {
                                    de
                                }
                            }
                            None if plus => self.curseur + 1,
                            None => self.curseur.saturating_sub(1),
                        };
                        self.mener(n.min(lettres(&valeur)), avec.shift());
                    }
                    _ => {}
                }
            }
            Key::Named(Named::PageDown) => self.defiler(self.visible() * 0.8),
            Key::Named(Named::PageUp) => self.defiler(self.visible() * -0.8),
            Key::Named(Named::Home) if champ => self.mener(0, avec.shift()),
            Key::Named(Named::End) if champ => {
                if let Some(Forme::Champ { valeur, .. }) = &forme {
                    self.mener(lettres(valeur), avec.shift());
                }
            }
            Key::Named(Named::Backspace) if champ => {
                return self.effacer(|a, b| {
                    let mut a = a.to_owned();
                    a.pop();
                    let n = lettres(&a);
                    (a + b, n)
                });
            }
            Key::Named(Named::Delete) if champ => {
                return self.effacer(|a, b| (format!("{a}{}", couper(b, 1).1), lettres(a)));
            }
            _ if champ => {
                if let Some(texte) = texte {
                    return self.inserer(texte);
                }
            }
            // Taper n'importe où cherche.
            _ => {
                let lisible = |t: &&str| t.chars().all(|c| !c.is_control() && !c.is_whitespace());
                if let Some(texte) = texte.filter(|t| !t.is_empty()).filter(lisible)
                    && let Some((_, _, quoi)) = self.app.recherche()
                    && let Some(i) = self.piece_de(&quoi)
                {
                    self.tenir(i);
                    return self.inserer(texte);
                }
            }
        }
        Task::none()
    }

    fn appuyer(&mut self, x: f64, y: f64) -> Task<Interne<F::Message>> {
        let ou = self.endroit(x, y);
        if self.menu.is_some() && ou.is_none() {
            self.menu = None;
            return Task::none();
        }
        self.appui = ou;
        self.vise = ou.and_then(|o| self.identite(o));
        self.anneau = false;
        self.enfonce = Mobile::pose(0.0, Ressort::Net);
        self.enfonce.viser(100.0, self.apparence.mouvements);
        let fenetre = self.core.main_window_id();
        match ou {
            Some(Endroit::Tete) => return fenetre.map_or_else(Task::none, window::drag),
            Some(Endroit::Piece(i)) => {
                self.tenir(i);
                match self.pieces.get(i).map(|p| (&p.forme, p.eteint.is_none())) {
                    Some((Forme::Curseur(..), true)) => {
                        self.tire.clone_from(&self.tenue);
                        return self.tirer(x);
                    }
                    Some((Forme::Champ { valeur, secret, .. }, true)) => {
                        let vu = if *secret { "•".repeat(lettres(valeur)) } else { valeur.clone() };
                        let x = x - self.cadre(i).0 - 14.0;
                        let large = |n: &usize| mesurer(couper(&vu, *n).0, abib_jetons::Style::Texte);
                        let rang = (0..lettres(&vu)).find(|n| large(&(n + 1)) > x + 4.0);
                        (self.curseur, self.depart) = (rang.unwrap_or(lettres(&vu)), None);
                    }
                    _ => {}
                }
            }
            None => self.tenue = None,
            _ => {}
        }
        Task::none()
    }

    fn lacher(&mut self, x: f64, y: f64) -> Task<Interne<F::Message>> {
        let (appui, vise) = (self.appui.take(), self.vise.take());
        self.enfonce.viser(0.0, self.apparence.mouvements);
        if self.tire.take().is_some() {
            return Task::none();
        }
        let ou = self.endroit(x, y);
        let meme = match (&vise, ou) {
            // La même pièce, même si la page l'a poussée d'un rang. Jamais une autre qui a pris sa place.
            (Some(_), Some(o)) => {
                matches!(o, Endroit::Menu(_)) == matches!(appui, Some(Endroit::Menu(_)))
                    && self.identite(o) == vise
            }
            _ => ou == appui && ou.is_none_or(|o| self.identite(o).is_none()),
        };
        if !meme {
            return Task::none();
        }
        let fenetre = self.core.main_window_id();
        match (ou, fenetre) {
            (Some(Endroit::Piece(i)), _) => self.activer(i),
            (Some(Endroit::Menu(i)), _) => self.choisir_menu(i),
            (Some(Endroit::Fermer), _) => self.quitter(),
            (Some(Endroit::Agrandir), Some(id)) => {
                self.grande = !self.grande;
                window::toggle_maximize(id)
            }
            (Some(Endroit::Reduire), Some(id)) => window::minimize(id, true),
            _ => Task::none(),
        }
    }

    /// Un geste parti vers une autre fenêtre ne doit pas tomber sur cette question (ISO-008).
    fn trop_tot(&self) -> bool {
        F::VOILE && trop_tot(self.vue_depuis.map(|t| t.elapsed()))
    }

    fn traiter(&mut self, message: Interne<F::Message>) -> Task<Interne<F::Message>> {
        match message {
            Interne::Appui(..)
            | Interne::Lache(..)
            | Interne::Second(..)
            | Interne::Touche(..)
            | Interne::Acces(DuLecteur::Toucher(_))
                if self.trop_tot() => {}
            Interne::App(message) => {
                let suite = self.app.recevoir(message);
                return self.suivre(suite);
            }
            Interne::Silence => {
                // Le clavier arrive à l'instant : une touche déjà partie ne répond à rien (ISO-008).
                self.vue_depuis = Some(Instant::now());
                if let Some(id) = self.core.main_window_id() {
                    return set_keyboard_interactivity(id, KeyboardInteractivity::Exclusive);
                }
            }
            Interne::Image(t) => {
                self.vue_depuis.get_or_insert_with(Instant::now);
                self.avancer(t);
            }
            Interne::Survol(x, _) if self.tire.is_some() => return self.tirer(x),
            Interne::Survol(x, y) => {
                let ou = self.endroit(x, y);
                if ou == self.survol {
                    return Task::none();
                }
                self.eclairer(ou);
                if let (Some(Endroit::Menu(i)), Some(menu)) = (self.survol, &mut self.menu) {
                    menu.choix = i;
                    let y = compte(i) * RANG_MENU;
                    menu.soufre.couler_vers(y, y + RANG_MENU, self.apparence.mouvements);
                }
            }
            Interne::Sortie => self.eclairer(None),
            Interne::Appui(x, y) => return self.appuyer(x, y),
            Interne::Lache(x, y) => return self.lacher(x, y),
            Interne::Second(x, y) => {
                if let Some(Endroit::Piece(i)) = self.endroit(x, y)
                    && self.menu.is_none()
                {
                    self.tenir(i);
                    if let Some(quoi) = self.tenue.clone() {
                        let suite = self.app.geste(quoi, Geste::Menu);
                        return self.suivre(suite);
                    }
                }
            }
            Interne::Molette(de) => {
                if let Some(menu) = &mut self.menu {
                    let max = (compte(menu.gardees().len()) * RANG_MENU + 12.0 - menu.cadre.3).max(0.0);
                    menu.defil = (menu.defil + de).clamp(0.0, max);
                } else if matches!(self.survol, Some(Endroit::Piece(i)) if i < self.n_cote) {
                    let max = (self.haut_cote - self.visible()).max(0.0);
                    self.defil_cote = (self.defil_cote + de).clamp(0.0, max);
                } else {
                    self.defiler(de);
                }
            }
            Interne::Touche(touche, texte, avec) => return self.touche(&touche, texte.as_deref(), avec),
            Interne::Taille(id, taille) if self.core.main_window_id() == Some(id) => {
                let e = f64::from(self.apparence.echelle) / 100.0;
                self.taille = (f64::from(taille.width) / e, f64::from(taille.height) / e);
                self.menu = None;
                self.rafraichir();
            }
            Interne::Taille(..) => {}
            Interne::Regard => {
                self.regarde = !self.regarde;
                self.rafraichir();
            }
            Interne::Tenue(oui) => {
                // Demandé avant que la fenêtre existe, le plein écran se perd chez certains compositeurs.
                let entrer = F::PLEINE && !F::VOILE && oui && !self.active;
                self.active = oui;
                if let Some(id) = self.core.main_window_id().filter(|_| entrer) {
                    return window::set_mode(id, window::Mode::Fullscreen);
                }
            }
            Interne::Fermeture(id) if self.core.main_window_id() == Some(id) => return self.quitter(),
            Interne::Fermeture(_) => {}
            Interne::Colle(n, texte) => {
                let rang = self.collages.iter().position(|(m, _)| *m == n);
                let champ = rang.map(|r| self.collages.swap_remove(r).1);
                let tenue = self.tenue.as_ref().and_then(|q| self.piece_de(q));
                let ici = tenue.and_then(|i| self.identite(Endroit::Piece(i)));
                // Un mot de passe demandé pour un champ ne tombe jamais dans un autre.
                if let Some(texte) = texte.filter(|_| champ.is_some() && champ == ici) {
                    return self.inserer(&texte);
                }
            }
            Interne::AccesPret => {
                let voie = self.voie.clone();
                self.lecteur = Some(acces::brancher(move |d| drop(voie.unbounded_send(Interne::Acces(d)))));
            }
            Interne::Acces(DuLecteur::Lire) => {}
            Interne::Acces(DuLecteur::Toucher(n)) => {
                self.anneau = true;
                return match acces::endroit(self.pieces.len(), n) {
                    Some(Endroit::Menu(i)) => self.choisir_menu(i),
                    Some(Endroit::Piece(i)) => {
                        self.tenir(i);
                        self.activer(i)
                    }
                    Some(Endroit::Fermer) => self.quitter(),
                    _ => Task::none(),
                };
            }
            Interne::Acces(DuLecteur::Tenir(n)) => {
                if let Some(Endroit::Piece(i)) = acces::endroit(self.pieces.len(), n) {
                    self.anneau = true;
                    self.tenir(i);
                }
            }
            Interne::Acces(DuLecteur::Valeur(n, valeur)) => {
                if let Some(Endroit::Piece(i)) = acces::endroit(self.pieces.len(), n)
                    && let Some(quoi) = self.pieces.get(i).and_then(|p| p.quoi.clone())
                {
                    let suite = self.app.geste(quoi, Geste::Regler(valeur));
                    return self.suivre(suite);
                }
            }
        }
        self.reveiller();
        Task::none()
    }

    fn dire_a_voix(&mut self) {
        let Some(mut lecteur) = self.lecteur.take() else { return };
        lecteur.update_if_active(|| acces::arbre(self, &self.app.annonce()));
        lecteur.update_window_focus_state(self.active);
        self.lecteur = Some(lecteur);
    }
}

impl<F: Fenetre> Application for Vue<F> {
    type Executor = cosmic::executor::Default;
    type Flags = ();
    type Message = Interne<F::Message>;
    const APP_ID: &'static str = F::ID;

    fn core(&self) -> &Core {
        &self.core
    }

    fn core_mut(&mut self) -> &mut Core {
        &mut self.core
    }

    fn init(mut core: Core, (): ()) -> (Self, Task<Self::Message>) {
        core.window.show_headerbar = false;
        core.set_auto_blur(Default::default());
        core.window.content_container = false;
        core.window.show_context = false;
        let (voie, recus) = mpsc::unbounded();
        let vers = voie.clone();
        let app = F::ouvrir(Dire(Arc::new(move |m| drop(vers.unbounded_send(Interne::App(m))))));
        let mut vue = Self {
            core,
            lieu: app.lieu(),
            app,
            voie,
            nom: String::new(),
            apparence: Apparence::default(),
            taille: F::TAILLE,
            pieces: Vec::new(),
            n_cote: 0,
            haut_page: 0.0,
            haut_cote: 0.0,
            defil: Mobile::pose(0.0, Ressort::Souple),
            defil_cote: 0.0,
            soufre: None,
            bascules: Vec::new(),
            entree: Duration::ZERO,
            tenue: None,
            anneau: false,
            survol: None,
            appui: None,
            vise: None,
            ancre: None,
            collages: Vec::new(),
            collage: 0,
            enfonce: Mobile::pose(0.0, Ressort::Net),
            lueurs: Vec::new(),
            teintes: Teintes::pose(*palette(Ambiance::Jour, Contraste::Normal)),
            regarde: false,
            toiles: Toiles::default(),
            tire: None,
            curseur: 0,
            depart: None,
            menu: None,
            active: !F::PLEINE,
            grande: F::PLEINE,
            decor: Decor::pose(0, Ambiance::Jour),
            panneau: Mobile::pose(0.0, Ressort::Souple),
            avant: None,
            vue_depuis: None,
            lecteur: None,
        };
        if F::VOILE {
            vue.core.set_main_window_id(Some(window::Id::unique()));
            let voie = vue.voie.clone();
            std::thread::spawn(move || {
                crate::silence::attendre();
                #[expect(
                    clippy::let_underscore_must_use,
                    reason = "la voie est fermée : personne n'attend plus"
                )]
                let _ = voie.unbounded_send(Interne::Silence);
            });
        }
        vue.apparence = vue.app.apparence();
        vue.decor = Decor::pose(vue.lieu, vue.apparence.ambiance);
        vue.decor.poser_ciel(vue.app.ciel());
        vue.teintes = Teintes::pose(vue.apparence.palette(vue.ambiance()));
        vue.rafraichir();
        let titre = vue.titrer();
        let pleine = match vue.core.main_window_id() {
            Some(id) if F::VOILE => poser_devant(id),
            Some(id) if F::PLEINE => window::set_mode(id, window::Mode::Fullscreen),
            _ => Task::none(),
        };
        let ecoute = Task::stream(cosmic::iced::futures::StreamExt::map(recus, cosmic::Action::App));
        (vue, Task::batch([titre, pleine, ecoute, Task::done(cosmic::Action::App(Interne::AccesPret))]))
    }

    fn update(&mut self, message: Self::Message) -> Task<Self::Message> {
        if matches!(message, Interne::Regard) && self.regarde == crate::regarde() {
            return Task::none();
        }
        let voix = !matches!(message, Interne::Image(_) | Interne::Survol(..) | Interne::Sortie);
        // Un curseur que l'on tire change la page.
        let change = voix || self.tire.is_some();
        let suite = self.traiter(message);
        if change {
            self.toiles.tout_refaire();
        }
        if voix {
            self.dire_a_voix();
        }
        let titre = self.titrer();
        Task::batch([suite, titre])
    }

    fn system_theme_mode_update(
        &mut self,
        _: &[&'static str],
        mode: &cosmic::cosmic_theme::ThemeMode,
    ) -> Task<Self::Message> {
        self.app.nuit(mode.is_dark);
        self.rafraichir();
        self.toiles.tout_refaire();
        Task::none()
    }

    fn on_close_requested(&self, id: window::Id) -> Option<Self::Message> {
        Some(Interne::Fermeture(id))
    }

    fn subscription(&self) -> Subscription<Self::Message> {
        let mut tout = vec![event::listen_with(|evenement, _, id| match evenement {
            Event::Window(window::Event::Opened { size, .. } | window::Event::Resized(size)) => {
                Some(Interne::Taille(id, size))
            }
            Event::Window(window::Event::Focused) => Some(Interne::Tenue(true)),
            Event::Window(window::Event::Unfocused) => Some(Interne::Tenue(false)),
            Event::Keyboard(keyboard::Event::KeyPressed { key, text, modifiers, .. }) => {
                Some(Interne::Touche(key, text.map(|t| t.to_string()), modifiers))
            }
            _ => None,
        })];
        if SURVEILLE.load(Ordering::Relaxed) {
            // Dix fois par seconde : la Barre laisse 250 ms avant de prendre une image.
            tout.push(cosmic::iced::time::every(Duration::from_millis(100)).map(|_| Interne::Regard));
        }
        if self.avant.is_some() {
            tout.push(window::frames().map(|(_, instant)| Interne::Image(instant)));
        }
        Subscription::batch(tout)
    }

    fn style(&self) -> Option<cosmic::iced::theme::Style> {
        let encre = self.palette().encre.rvba(1.0).into();
        Some(cosmic::iced::theme::Style {
            background_color: Color::TRANSPARENT,
            text_color: encre,
            icon_color: encre,
        })
    }

    fn view(&self) -> Element<'_, Self::Message> {
        // Dans un même plan, le texte passe devant les formes. Chaque plan a donc sa toile.
        let toile =
            |plan| Element::from(Canvas::new(Peinture(self, plan)).width(Length::Fill).height(Length::Fill));
        let mut plans: Vec<_> = Plan::TOUS.map(toile).into();
        plans.insert(1, Element::new(Mur(self)));
        cosmic::iced::widget::Stack::with_children(plans).into()
    }
}

/// Par-dessus les fenêtres et la Barre. Une application isolée n'a pas accès à cette couche.
fn poser_devant<M: Send + 'static>(id: window::Id) -> Task<M> {
    get_layer_surface(SctkLayerSurfaceSettings {
        id,
        layer: Layer::Overlay,
        // Montrée tout de suite, au clavier seulement après un silence : une phrase en cours ne perd rien (INT-S3).
        keyboard_interactivity: KeyboardInteractivity::None,
        anchor: Anchor::all(),
        output: IcedOutput::Active,
        namespace: "abib-accord".into(),
        size: Some((None, None)),
        exclusive_zone: -1,
        size_limits: Limits::NONE,
        ..Default::default()
    })
}

/// Ouvre la fenêtre et rend la main quand elle se ferme.
pub fn lancer<F: Fenetre>() -> cosmic::iced::Result {
    crate::rendu::choisir();
    charger_polices();
    let (l, h) = F::TAILLE;
    let taille = Size::new(crate::dessin::px(l), crate::dessin::px(h));
    let reglages = Settings::default()
        .antialiasing(true)
        .client_decorations(!F::PLEINE)
        .size(taille)
        .size_limits(Limits::NONE.min_width(320.0).min_height(320.0))
        .no_main_window(F::VOILE)
        .transparent(true);
    cosmic::app::run::<Vue<F>>(reglages, ())
}

#[cfg(test)]
#[allow(clippy::unwrap_used, reason = "essai")]
mod essais {
    use super::*;
    use crate::page::Bouton;

    /// Une question du portail : un seul bouton, qui accorde.
    struct Question(usize);

    impl Fenetre for Question {
        type Quoi = ();
        type Message = ();
        const ID: &'static str = "sn.abib.Essai";
        const PLEINE: bool = true;
        const VOILE: bool = true;

        fn ouvrir(_: Dire<()>) -> Self {
            Self(0)
        }
        fn nom(&self) -> String {
            "Question".into()
        }
        fn page(&self, page: &mut Page<()>) {
            page.boutons([("Accorder".to_owned(), Bouton::Principal, ())]);
        }
        fn geste(&mut self, (): (), _: Geste) -> Suite<()> {
            self.0 += 1;
            Suite::Rien
        }
        fn recevoir(&mut self, (): ()) -> Suite<()> {
            Suite::Rien
        }
    }

    #[test]
    fn lng_007_un_menu_se_filtre_sans_accent() {
        let menu = |filtre: &str| Menu {
            quoi: (),
            options: ["Économie", "Équilibre", "Français"].map(String::from).to_vec(),
            ici: None,
            choix: 0,
            filtre: filtre.to_owned(),
            cadre: (0.0, 0.0, 0.0, 0.0),
            ouverture: Mobile::pose(0.0, Ressort::Vif),
            defil: 0.0,
            soufre: Coulee::pose(0.0, 0.0),
            rubriques: false,
        };
        assert_eq!(menu("economie").gardees(), [0]);
        assert_eq!(menu("FRANCAIS").gardees(), [2]);
        assert_eq!(menu("é").gardees(), [0, 1]);
    }

    /// ISO-S4 : le second clic d'un double-clic tombe sur la question qui vient d'apparaître. Il ne compte pas.
    #[test]
    fn iso_s4_un_clic_vole_n_accorde_rien() {
        let (mut vue, _) = Vue::<Question>::init(Core::default(), ());
        let bouton = vue.pieces.iter().position(|p| p.quoi.is_some()).unwrap();
        let noeud = (0..10_000)
            .map(accesskit::NodeId)
            .find(|n| acces::endroit(vue.pieces.len(), *n) == Some(Endroit::Piece(bouton)))
            .unwrap();
        let toucher = || Interne::Acces(DuLecteur::Toucher(noeud));
        let _ = vue.update(toucher());
        assert_eq!(vue.app.0, 0, "avant la première image, personne n'a rien lu");
        let _ = vue.update(Interne::Image(Instant::now()));
        let _ = vue.update(toucher());
        let _ = vue.update(Interne::Touche(Key::Named(Named::Enter), None, Modifiers::empty()));
        assert_eq!(vue.app.0, 0, "le clic volé et la touche volée se perdent");
        vue.vue_depuis = Instant::now().checked_sub(CLIC_VOLE);
        let _ = vue.update(toucher());
        assert_eq!(vue.app.0, 1, "après une demi-seconde, le geste est voulu");
        vue.tenue = None;
        let _ = vue.update(Interne::Touche(Key::Named(Named::Enter), None, Modifiers::empty()));
        assert_eq!(vue.app.0, 1, "Entrée sans viser n'accorde rien");
    }

    /// La première carte de la clé : des langues, et aucun bouton principal.
    struct Langues(Vec<u8>);

    impl Fenetre for Langues {
        type Quoi = u8;
        type Message = ();
        const ID: &'static str = "sn.abib.Essai";
        const PLEINE: bool = true;

        fn ouvrir(_: Dire<()>) -> Self {
            Self(Vec::new())
        }
        fn nom(&self) -> String {
            "Langues".into()
        }
        fn page(&self, page: &mut Page<u8>) {
            page.option("English", "", false, 1);
            page.option("Français", "", true, 2);
            page.boutons([("Lecteur d'écran".to_owned(), Bouton::Lien, 3)]);
        }
        fn geste(&mut self, quoi: u8, _: Geste) -> Suite<u8> {
            self.0.push(quoi);
            Suite::Rien
        }
        fn recevoir(&mut self, (): ()) -> Suite<u8> {
            Suite::Rien
        }
    }

    /// GOU-008, GOU-010 : une fenêtre prend la couleur choisie, et garde le bleu et le rouge.
    #[test]
    fn gou_s6_une_fenetre_porte_l_ambiance_et_la_couleur_choisies() {
        let sans = Apparence::default();
        let avec = Apparence { matiere: Matiere::Braise, teinte: Teinte::Rose, ..sans };
        for ambiance in [Ambiance::Jour, Ambiance::Nuit] {
            let (avant, apres) = (sans.palette(ambiance), avec.palette(ambiance));
            assert_eq!(apres.ici, Teinte::Rose.couleur());
            assert_ne!(apres.barre, avant.barre);
            assert_eq!((apres.sort, apres.irreversible), (avant.sort, avant.irreversible));
        }
    }

    #[test]
    fn gou_s1_une_fenetre_ouverte_suit_le_theme() {
        let (mut vue, _) = Vue::<Mouvante>::init(Core::default(), ());
        for (is_dark, ambiance) in [(true, Ambiance::Nuit), (false, Ambiance::Jour)] {
            let mode = cosmic::cosmic_theme::ThemeMode { is_dark, ..Default::default() };
            let _ = vue.system_theme_mode_update(&["is_dark"], &mode);
            assert_eq!(vue.apparence.ambiance, ambiance);
        }
    }

    /// Ctrl+A puis une lettre remplace tout : une ancienne adresse ne reste pas devant la neuve.
    #[test]
    fn a11_001_le_texte_choisi_se_remplace() {
        for secret in [0, 1] {
            let mut vue = mouvante();
            vue.app.champs[secret] = "ancien".into();
            vue.rafraichir();
            let i = vue.piece_de(&Quoi::Champ(secret)).unwrap();
            vue.tenir(i);
            let mut frapper = |touche: Key, avec: Modifiers| {
                let texte = if let Key::Character(c) = &touche { Some(c.to_string()) } else { None };
                let _ = vue.touche(&touche, texte.as_deref(), avec);
                (vue.app.champs[secret].clone(), vue.choisi())
            };
            let lettre = |l: &str| Key::Character(l.into());
            let (rien, maj) = (Modifiers::empty(), Modifiers::SHIFT);
            assert_eq!(frapper(lettre("a"), Modifiers::CTRL), ("ancien".into(), Some((0, 6))));
            assert_eq!(frapper(lettre("n"), rien), ("n".into(), None));
            assert_eq!(frapper(lettre("é"), rien), ("né".into(), None));
            assert_eq!(frapper(Key::Named(Named::ArrowLeft), maj).1, Some((1, 2)));
            assert_eq!(frapper(Key::Named(Named::Delete), rien), ("n".into(), None));
            assert_eq!(frapper(Key::Named(Named::Home), maj).1, Some((0, 1)));
            assert_eq!(frapper(Key::Named(Named::ArrowRight), rien), ("n".into(), None));
            assert_eq!(frapper(lettre("a"), Modifiers::CTRL).1, Some((0, 1)));
            assert_eq!(frapper(Key::Named(Named::Backspace), rien), (String::new(), None));
            assert_eq!(frapper(Key::Named(Named::Backspace), rien), (String::new(), None));
        }
    }

    #[test]
    fn un_secret_choisi_ne_se_copie_pas() {
        let mut vue = mouvante();
        vue.app.champs = ["secret".into(), "Awa Diop".into()];
        vue.rafraichir();
        (vue.depart, vue.curseur) = (Some(0), 3);
        let copie = |i| {
            let i = vue.piece_de(&Quoi::Champ(i)).unwrap();
            vue.copier(Some(&vue.pieces[i].forme))
        };
        assert_eq!((copie(0), copie(1)), (None, Some("Awa".into())));
    }

    #[test]
    fn ins_s1_entree_garde_la_langue_deja_montree() {
        let (mut vue, _) = Vue::<Langues>::init(Core::default(), ());
        let _ = vue.update(Interne::Touche(Key::Named(Named::Enter), None, Modifiers::empty()));
        assert_eq!(vue.app.0, [2]);
    }

    /// Une page dont l'état change pendant un geste.
    #[derive(Default)]
    struct Mouvante {
        sombre: bool,
        autre: bool,
        faits: Vec<Quoi>,
        champs: [String; 2],
    }

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    enum Quoi {
        A,
        B,
        Champ(usize),
        Choix,
    }

    impl Fenetre for Mouvante {
        type Quoi = Quoi;
        type Message = bool;
        const ID: &'static str = "sn.abib.Essai";

        fn ouvrir(_: Dire<bool>) -> Self {
            Self::default()
        }
        fn nom(&self) -> String {
            "Mouvante".into()
        }
        fn apparence(&self) -> Apparence {
            let ambiance = if self.sombre { Ambiance::Nuit } else { Ambiance::Jour };
            Apparence { ambiance, ..Apparence::default() }
        }
        fn nuit(&mut self, sombre: bool) {
            self.sombre = sombre;
        }
        fn page(&self, page: &mut Page<Quoi>) {
            let quoi = if self.autre { Quoi::B } else { Quoi::A };
            page.boutons([("Agir".to_owned(), Bouton::Principal, quoi)]);
            page.champ("Secret", &self.champs[0], "", true, Quoi::Champ(0));
            page.champ("Nom", &self.champs[1], "", false, Quoi::Champ(1));
            page.ligne(crate::page::Ligne::nouvelle(
                "Lequel".to_owned(),
                crate::page::Controle::Choix(
                    if self.autre { ["Deux", "Un"] } else { ["Un", "Deux"] }.map(String::from).to_vec(),
                    Some(0),
                ),
                Quoi::Choix,
            ));
        }
        fn geste(&mut self, quoi: Quoi, geste: Geste) -> Suite<Quoi> {
            match (quoi, geste) {
                (Quoi::Champ(i), Geste::Ecrire(t)) => self.champs[i] = t,
                _ => self.faits.push(quoi),
            }
            Suite::Rien
        }
        fn recevoir(&mut self, autre: bool) -> Suite<Quoi> {
            self.autre = autre;
            Suite::Rien
        }
    }

    fn mouvante() -> Vue<Mouvante> {
        let (mut vue, _) = Vue::<Mouvante>::init(Core::default(), ());
        vue.rafraichir();
        vue
    }

    #[test]
    fn un_bouton_qui_en_remplace_un_autre_pendant_l_appui_ne_part_pas() {
        let mut vue = mouvante();
        let (x, y, l, h) = vue.cadre(vue.piece_de(&Quoi::A).unwrap());
        let (x, y) = (x + l / 2.0, y + h / 2.0);
        let _ = vue.update(Interne::Appui(x, y));
        let _ = vue.update(Interne::App(true));
        let _ = vue.update(Interne::Lache(x, y));
        assert!(vue.app.faits.is_empty(), "ni A, ni B");
        let _ = vue.update(Interne::Appui(x, y));
        let _ = vue.update(Interne::Lache(x, y));
        assert_eq!(vue.app.faits, [Quoi::B], "un vrai clic compte toujours");
    }

    #[test]
    fn un_collage_en_retard_ne_change_pas_de_champ() {
        let mut vue = mouvante();
        let coller = |vue: &mut Vue<Mouvante>, champ: usize| {
            vue.tenir(vue.piece_de(&Quoi::Champ(champ)).unwrap());
            let _ = vue.update(Interne::Touche(Key::Character("v".into()), None, Modifiers::CTRL));
            vue.collage
        };
        let premier = coller(&mut vue, 0);
        vue.tenir(vue.piece_de(&Quoi::Champ(1)).unwrap());
        let _ = vue.update(Interne::Colle(premier, Some("secret".into())));
        assert_eq!(vue.app.champs, ["", ""]);
        let second = coller(&mut vue, 1);
        let _ = vue.update(Interne::Colle(second, Some("Awa".into())));
        let _ = vue.update(Interne::Colle(second, Some("encore".into())));
        assert_eq!(vue.app.champs, ["", "Awa"], "une réponse sert une fois");
    }

    #[test]
    fn un_menu_dont_la_liste_change_se_referme() {
        let mut vue = mouvante();
        let _ = vue.activer(vue.piece_de(&Quoi::Choix).unwrap());
        assert!(vue.menu.is_some());
        let _ = vue.update(Interne::App(false));
        assert!(vue.menu.is_some(), "la même page le garde");
        let _ = vue.update(Interne::App(true));
        assert!(vue.menu.is_none());
    }
}
