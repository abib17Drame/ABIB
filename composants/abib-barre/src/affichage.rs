// SPDX-License-Identifier: GPL-3.0-or-later
//! La surface Wayland, les événements et ce qu'ils déclenchent.
use std::collections::HashMap;
use std::time::{Duration, Instant};

use abib_mouvement::Mouvements;
use cosmic::Element;
use cosmic::app::{Core, Settings, Task};
use cosmic::cctk::sctk::reexports::calloop::channel::{Sender, channel};
use cosmic::desktop::{DesktopEntryData, fde, load_applications};
use cosmic::iced::event::PlatformSpecific;
use cosmic::iced::event::wayland::{self, OutputEvent};
use cosmic::iced::futures::{SinkExt, Stream, channel::mpsc};
use cosmic::iced::platform_specific::runtime::wayland::layer_surface::{
    IcedOutput, SctkLayerSurfaceSettings,
};
use cosmic::iced::platform_specific::shell::commands::layer_surface::{
    Anchor, KeyboardInteractivity, Layer, destroy_layer_surface, get_layer_surface, set_anchor,
    set_exclusive_zone, set_input_zone, set_size,
};
use cosmic::iced::widget::{canvas::Canvas, stack};
use cosmic::iced::{Color, Event, Length, Limits, Rectangle, Subscription, event, stream, window};

use crate::acces::{self, DuLecteur};
use crate::barre::{Application, BANDE, Barre, HAUTEUR_SURFACE, Mode, Zone, plier};
use crate::carte::{self, Carte};
use crate::clavier::{self, Commande, Frappe, Nouvelle};
use crate::dessin::{Icone, Peinture, charger_polices, largeur_nom};
use crate::etats::Etats;
use crate::fenetres::{Fenetre, Gestes, suivre};
use crate::feuille::{Demande, Onglet};
use crate::fichiers::{self, Index};
use crate::fin::Arret;
use crate::services::{self, Recu};
use crate::signal;
use crate::systeme::{self, Curseur, Ordre, Systeme};

/// Dans l'ordre voulu par la spec de la Barre. Une application absente ne laisse pas de trou.
const EPINGLEES: &[&str] = &[
    "com.system76.CosmicFiles",
    "org.mozilla.firefox",
    "com.system76.CosmicEdit",
    "org.gnome.TextEditor",
    "com.system76.CosmicTerm",
    "io.github.abib17drame.Abib.Reglages",
    "foot",
    "debian-xterm",
];

const PLACES: &str = "abib/barre";
const COTE: &str = "abib/barre-cote";

fn ancre(en_haut: bool) -> Anchor {
    Anchor::LEFT | Anchor::RIGHT | if en_haut { Anchor::TOP } else { Anchor::BOTTOM }
}

/// La hauteur de la surface, et celle que les fenêtres laissent à la Barre.
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "quelques centaines de pixels")]
fn tailles(echelle: f64) -> (u32, i32) {
    let reservee = BANDE + 8.0;
    ((f64::from(HAUTEUR_SURFACE) * echelle).round() as u32, (reservee * echelle).round() as i32)
}

const PERTE_QUI_DURE: Duration = Duration::from_millis(120);

#[derive(Clone, Debug)]
pub enum Message {
    Image(Instant),
    /// La zone, la position dans la goutte, et la position le long de la bande quand le pointeur est dessus.
    Survol(Option<Zone>, f64, Option<f64>),
    Appui(Zone, f64),
    Clic(Option<Zone>),
    Menu(Option<Zone>),
    Index(std::sync::Arc<std::sync::Mutex<Index>>),
    VoieIndex(std::sync::mpsc::Sender<()>),
    Clavier(Nouvelle),
    /// Le compositeur ne donne plus la liste des fenêtres.
    SansFenetres,
    Voie(Sender<Commande>),
    Systeme(Systeme),
    VoieSysteme(std::sync::mpsc::Sender<Ordre>),
    Fenetres(Vec<Fenetre>, Gestes),
    Seconde,
    /// Le compositeur vient de répondre.
    Pouls,
    Largeur(window::Id, f32),
    /// Le fond d'écran a pu changer.
    Fond,
    FondLu(Option<crate::matiere::Image>),
    /// Une application a été installée ou retirée.
    Applications(Vec<DesktopEntryData>),
    Acces(DuLecteur),
    AccesPret(mpsc::Sender<Message>),
    FocusPerdu(u32),
    Recu(Box<Recu>),
    VoieServices(tokio::sync::mpsc::UnboundedSender<Demande>),
    Defiler(bool),
    FinAnnonce(u32),
    /// Les 10 s laissées aux applications sont passées.
    FinAttente(u32),
    Ecran(OutputEvent, crate::prise::Ecran),
    /// La souris a quitté la Barre.
    Sortie,
    /// Un appui à côté du volet ouvert.
    Dehors,
    Zone(crate::zoneur::GesteZone),
    /// Une image ou un film est rangé, ou n'a pas pu l'être.
    Prise(Result<crate::prise::Rangee, String>),
}

pub struct Bureau {
    core: Core,
    id: window::Id,
    /// Pour demander et rendre le clavier.
    voie: Option<Sender<Commande>>,
    pub ouverte: bool,
    /// Derrière les fenêtres, un voile par écran : le fond du bureau ne dit rien quand on le touche.
    dehors: Vec<window::Id>,
    /// Le volet des réglages est ouvert, le système se relit chaque seconde.
    suivi: bool,
    systeme: Option<std::sync::mpsc::Sender<Ordre>>,
    pub services: Option<tokio::sync::mpsc::UnboundedSender<Demande>>,
    /// La dernière feuille demandée. Une autre qui arrive en retard se perd.
    pub attendue: std::cell::RefCell<Option<Demande>>,
    /// Les fenêtres que le menu ouvert nomme. Un rang de la liste vivante peut changer de fenêtre.
    pub nommees: Vec<String>,
    pub moment: Option<crate::pages::Provisoire>,
    /// Compte les annonces : la fin d'une ancienne ne ferme pas la suivante.
    pub annonces: u32,
    relire: Option<std::sync::mpsc::Sender<()>>,
    /// Arrivé pendant une recherche : posé à la fermeture, pour que rien ne bouge sous les yeux (REC-003).
    index: Option<Index>,
    /// Le curseur tenu à la souris.
    pub tenu: Option<Curseur>,
    pub barre: Barre,
    pub arret: Arret,
    pub prise: crate::prise::Prise,
    /// L'application que systemd protège en ce moment.
    devant: Option<usize>,
    entrees: Vec<DesktopEntryData>,
    icones: Vec<Option<Icone>>,
    pub fenetres: Vec<Fenetre>,
    pub gestes: Option<Gestes>,
    pub carte: Option<Carte>,
    /// Les pixels de la matière, gardés tant que rien ne bouge.
    toile: crate::matiere::Toile,
    fond: Option<crate::matiere::Image>,
    facteur: f32,
    heure: String,
    etats: Etats,
    avant: Option<Instant>,
    demande: Option<Instant>,
    images: u32,
    /// Change à chaque prise ou perte de focus.
    focus: u32,
    lecteur: Option<accesskit_unix::Adapter>,
    /// La personne a bougé dans la liste depuis sa dernière frappe.
    parcouru: bool,
}

pub fn lancer() -> cosmic::iced::Result {
    charger_polices();
    let reglages = Settings::default()
        .antialiasing(true)
        .client_decorations(false)
        .no_main_window(true)
        .exit_on_close(false)
        .transparent(true);
    cosmic::app::run::<Bureau>(reglages, ())
}

fn relire_le_fond_apres(delai: Duration) -> Task<Message> {
    Task::perform(tokio::time::sleep(delai), |()| cosmic::Action::App(Message::Fond))
}

fn heure() -> String {
    chrono::Local::now().format("%H:%M").to_string()
}

fn lire_les_entrees() -> Vec<DesktopEntryData> {
    let mut entrees: Vec<_> =
        load_applications(&fde::get_languages_from_env(), false, Some("COSMIC")).collect();
    entrees.sort_by_key(|e| plier(&e.name));
    entrees
}

fn application(e: &DesktopEntryData) -> Application {
    Application {
        id: e.id.clone(),
        nom: e.name.clone(),
        cherche: plier(&format!(
            "{} {} {}",
            e.id,
            e.categories.join(" "),
            crate::trouve::noms_d_ailleurs(&e.id)
        )),
    }
}

/// Où Flatpak pose les applications : pour tous, et pour cette personne.
fn depots() -> Vec<std::path::PathBuf> {
    let maison = std::env::var_os("HOME").map(|m| std::path::Path::new(&m).join(".local/share/flatpak"));
    std::iter::once("/var/lib/flatpak".into()).chain(maison).collect()
}

/// La bibliothèque ne regarde que les dossiers d'icônes présents à son départ : celui de Flatpak naît avec la première
/// application.
fn icone_de_flatpak(nom: &str) -> Option<std::path::PathBuf> {
    let tailles = ["scalable", "512x512", "256x256", "128x128", "64x64", "48x48"];
    depots().into_iter().find_map(|d| {
        tailles.iter().find_map(|t| {
            let base = d.join("exports/share/icons/hicolor").join(t).join("apps");
            ["svg", "png"].map(|e| base.join(format!("{nom}.{e}"))).into_iter().find(|c| c.exists())
        })
    })
}

fn icone(entree: &DesktopEntryData) -> Option<Icone> {
    let chemin = match &entree.icon {
        fde::IconSource::Name(nom) => cosmic::widget::icon::from_name(nom.as_str())
            .size(64)
            .path()
            .or_else(|| icone_de_flatpak(nom.as_str()))?,
        fde::IconSource::Path(chemin) => chemin.clone(),
    };
    Some(Icone::lire(chemin))
}

/// Une unité systemd par application : c'est ce que le Témoin compte et coupe (F5).
async fn ouvrir(entree: &DesktopEntryData, chemins: &[&str]) -> Result<(), String> {
    let lancement = cosmic_launch::Launcher::new(entree);
    let issue = match zbus::connection::Builder::session()
        .method_timeout(std::time::Duration::from_secs(25))
        .build()
        .await
    {
        Ok(session) => lancement.spawn(&session, chemins).await,
        Err(erreur) => {
            eprintln!("session D-Bus absente, lancement direct : {erreur}");
            lancement.spawn_detached(chemins).await
        }
    };
    issue.map_err(|erreur| format!("{erreur:?}"))
}

impl Bureau {
    pub fn trouver(&self, application: &str) -> Option<usize> {
        let voulue = application.to_lowercase();
        self.entrees.iter().position(|e| {
            e.id.to_lowercase() == voulue || e.wm_class.as_ref().is_some_and(|c| c.to_lowercase() == voulue)
        })
    }

    /// Une application vient d'arriver ou de partir.
    fn relire_les_applications(&mut self, neuves: Vec<DesktopEntryData>) {
        let choisies = systeme::preference(PLACES);
        let voulues: Vec<&str> =
            choisies.as_ref().map_or_else(|| EPINGLEES.to_vec(), |t| t.lines().collect());
        self.barre.relire(neuves.iter().map(application).collect(), &voulues);
        for neuve in neuves {
            let image = icone(&neuve);
            // Les mêmes rangs que dans la Barre.
            match self.entrees.iter().position(|e| e.id == neuve.id) {
                Some(i) => {
                    self.entrees[i] = neuve;
                    self.icones[i] = image;
                }
                None => {
                    self.entrees.push(neuve);
                    self.icones.push(image);
                }
            }
        }
        self.barre.web = self.barre.applications.iter().any(|a| a.id.to_lowercase().contains("firefox"));
        eprintln!("applications relues : {}", self.entrees.len());
    }

    pub fn commander(&self, ordre: Ordre) {
        if let Some(systeme) = &self.systeme {
            #[expect(clippy::let_underscore_must_use, reason = "la voie est fermée : personne n'attend plus")]
            let _ = systeme.send(ordre);
        }
    }

    pub fn ouvrir_reglages(&self) -> Task<Message> {
        self.trouver("io.github.abib17drame.Abib.Reglages")
            .map_or_else(Task::none, |i| self.toucher_ou_ouvrir(i))
    }

    pub fn lancer_application(&self, i: usize) -> Task<Message> {
        let entree = self.entrees[i].clone();
        Task::perform(
            async move {
                let vide: &[&str] = &[];
                if let Err(erreur) = ouvrir(&entree, vide).await {
                    eprintln!("{} ne démarre pas : {erreur:?}", entree.name);
                }
            },
            |()| cosmic::action::none(),
        )
    }

    /// Une place : ouvrir, ramener, passer à la fenêtre suivante, ou réduire si elle est déjà devant.
    fn toucher(&self, i: usize) -> Task<Message> {
        let siennes: Vec<_> =
            self.fenetres.iter().filter(|f| self.trouver(&f.application) == Some(i)).collect();
        let Some(gestes) = self.gestes.as_ref().filter(|_| !siennes.is_empty()) else {
            return self.lancer_application(i);
        };
        match siennes.iter().position(|f| f.active && !f.reduite) {
            None => gestes.activer(siennes[0]),
            Some(_) if siennes.len() == 1 => gestes.reduire(siennes[0]),
            Some(rang) => gestes.activer(siennes[(rang + 1) % siennes.len()]),
        }
        Task::none()
    }

    pub fn garder_epinglees(&self) {
        let places = self.barre.places.iter().filter(|p| p.epinglee);
        let noms: Vec<_> = places.map(|p| self.entrees[p.application].id.as_str()).collect();
        systeme::poser(PLACES, &noms.join("\n"));
    }

    pub fn changer_de_cote(&mut self) -> Task<Message> {
        self.barre.en_haut = !self.barre.en_haut;
        systeme::poser(COTE, if self.barre.en_haut { "haut" } else { "bas" });
        set_anchor(self.id, ancre(self.barre.en_haut))
    }

    /// La surface suit la taille du texte (A11-005).
    fn dimensionner(&self) -> Task<Message> {
        let (haut, reservee) = tailles(self.barre.echelle());
        Task::batch([set_size(self.id, None, Some(haut)), set_exclusive_zone(self.id, reservee)])
    }

    /// Les Réglages ont changé le texte, le contraste ou les mouvements.
    pub fn apparaitre(&mut self) -> Task<Message> {
        let (taille, contraste) = Systeme::apparence();
        self.barre.apparaitre(taille, contraste);
        self.barre.mouvements = if Systeme::calme() { Mouvements::Reduits } else { Mouvements::Vivants };
        self.habiller();
        // Le fond d'écran prépare d'abord sa nouvelle image.
        Task::batch([self.dimensionner(), self.accorder(), relire_le_fond_apres(Duration::from_secs(2))])
    }

    /// L'ambiance, la couleur et la lumière du moment.
    fn habiller(&mut self) {
        use chrono::Timelike;
        (self.barre.matiere, self.barre.teinte) = Systeme::habit();
        self.barre.vivant = Systeme::vivant();
        let maintenant = chrono::Local::now();
        self.barre.minutes = maintenant.hour() * 60 + maintenant.minute();
    }

    /// L'image que le bord de la Barre courbe. Lue à part : la décoder prend plus qu'une image d'animation.
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "des pixels d'écran")]
    fn relire_le_fond(&mut self) -> Task<Message> {
        let Some(((l, h), facteur)) = self.sous_la_barre() else { return Task::none() };
        self.facteur = facteur as f32;
        let vrais = |n: f64| (n * facteur).round() as u32;
        let voulu = Systeme::fond().map(|source| crate::matiere::Derriere {
            source,
            ecran: (vrais(l), vrais(h)),
            hauteur: vrais(f64::from(tailles(self.barre.echelle()).0)),
            en_haut: self.barre.en_haut,
        });
        if voulu.as_ref() == self.fond.as_ref().map(|f| &f.0) {
            return Task::none();
        }
        let Some(voulu) = voulu.filter(|v| v.ecran.0 > 0 && v.ecran.1 > 0) else {
            return Task::done(cosmic::Action::App(Message::FondLu(None)));
        };
        Task::perform(
            async move { tokio::task::spawn_blocking(move || voulu.lire()).await.ok().flatten() },
            |lu| cosmic::Action::App(Message::FondLu(lu)),
        )
    }

    pub fn reveiller(&mut self) {
        self.avant.get_or_insert_with(Instant::now);
    }

    /// Après chaque changement de forme : la souris traverse tout ce qui n'est pas la Barre.
    pub fn accorder(&mut self) -> Task<Message> {
        if !self.barre.au_repos() {
            self.avant.get_or_insert_with(Instant::now);
        }
        #[allow(clippy::cast_possible_truncation, reason = "des pixels d'écran")]
        let zones = self
            .barre
            .sensible()
            .into_iter()
            .map(|(x, y, l, h)| {
                Rectangle { x: x as f32, y: y as f32, width: l as f32, height: h as f32 }
                    * self.barre.echelle() as f32
            })
            .collect();
        let ouverte = self.barre.mode != Mode::Applications || self.zone_ouverte();
        // Seulement au changement : rendre deux fois lâcherait un clavier que le fil vient de prendre.
        if std::mem::replace(&mut self.ouverte, ouverte) != ouverte
            && let Some(voie) = &self.voie
        {
            #[expect(clippy::let_underscore_must_use, reason = "la voie est fermée : personne n'attend plus")]
            let _ = voie.send(if ouverte { Commande::Prendre } else { Commande::Rendre });
            if !ouverte {
                if let Some(index) = self.index.take() {
                    self.barre.index = index;
                }
                if let Some(relire) = &self.relire {
                    #[expect(
                        clippy::let_underscore_must_use,
                        reason = "la voie est fermée : personne n'attend plus"
                    )]
                    let _ = relire.send(());
                }
            }
        }
        let voiles = self.tendre_les_voiles();
        let suivi = self.barre.mode == Mode::Reglages;
        if std::mem::replace(&mut self.suivi, suivi) != suivi {
            self.commander(Ordre::Suivre(suivi));
        }
        let forme = set_input_zone(self.id, Some(zones));
        if self.arret.au_choix() && self.barre.mode != Mode::Menu {
            // Le menu s'est refermé sans choix : la demande est oubliée.
            return Task::batch([forme, voiles, self.renoncer()]);
        }
        Task::batch([forme, voiles])
    }

    /// Un volet ouvert se ferme d'un appui sur le fond du bureau. Une fenêtre touchée le ferme déjà, par le clavier perdu.
    fn tendre_les_voiles(&mut self) -> Task<Message> {
        let voulus = self.barre.mode != Mode::Applications && !self.zone_ouverte();
        if voulus != self.dehors.is_empty() {
            return Task::none();
        }
        if !voulus {
            return Task::batch(std::mem::take(&mut self.dehors).into_iter().map(destroy_layer_surface));
        }
        let mut sorties = self.sorties();
        if sorties.is_empty() {
            sorties.push(IcedOutput::Active);
        }
        Task::batch(sorties.into_iter().map(|output| {
            let id = window::Id::unique();
            self.dehors.push(id);
            get_layer_surface(SctkLayerSurfaceSettings {
                id,
                layer: Layer::Bottom,
                keyboard_interactivity: KeyboardInteractivity::None,
                anchor: Anchor::all(),
                output,
                namespace: "abib-dehors".into(),
                size: Some((None, None)),
                size_limits: Limits::NONE,
                exclusive_zone: -1,
                ..Default::default()
            })
        }))
    }

    /// Une fois par lettre, sans retarder ce qui s'affiche déjà (REC-002).
    fn faire_comprendre(&mut self) {
        let texte = self.barre.requete.clone();
        let demande = Demande::Comprendre(texte.clone());
        if !self.services.as_ref().is_some_and(|voie| voie.send(demande).is_ok()) {
            self.barre.comprendre(&texte, None);
        }
    }

    fn agir(&mut self) -> Task<Message> {
        if let Some(quoi) = self.barre.choisie() {
            return self.faire(quoi);
        }
        self.barre.refermer();
        self.accorder()
    }

    pub fn toucher_ou_ouvrir(&self, i: usize) -> Task<Message> {
        match self.fenetres.iter().find(|f| self.trouver(&f.application) == Some(i)).zip(self.gestes.as_ref())
        {
            Some((fenetre, gestes)) => {
                gestes.activer(fenetre);
                Task::none()
            }
            None => self.lancer_application(i),
        }
    }

    fn traiter(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Image(maintenant) => {
                if let Some(debut) = self.demande.take() {
                    println!("premiere_image_ms {:.1}", debut.elapsed().as_secs_f64() * 1000.0);
                }
                self.images += 1;
                let ecoule = self.avant.map_or(Duration::ZERO, |a| maintenant.saturating_duration_since(a));
                if self.barre.allure.compter(ecoule) {
                    eprintln!("matiere : la machine perd des images, l'effet s'allège");
                }
                self.barre.avancer(ecoule.min(Duration::from_millis(100)));
                self.avant = (!self.barre.au_repos()).then_some(maintenant);
                if self.avant.is_none() {
                    println!("repos_apres_images {}", std::mem::take(&mut self.images));
                }
            }
            Message::Survol(..) if self.barre.cachee => return self.chercher_la_barre(true),
            Message::Sortie => {
                self.barre.survoler(None);
                self.barre.soulever(None);
                self.reveiller();
                return self.chercher_la_barre(false);
            }
            Message::Ecran(evenement, ecran) => {
                self.suivre_les_ecrans(evenement, ecran);
                return Task::batch([self.dimensionner(), self.accorder(), self.relire_le_fond()]);
            }
            Message::Zone(geste) => return self.regler_la_zone(Err(geste)),
            Message::Dehors if self.barre.mode != Mode::Applications => {
                if self.barre.mode == Mode::Menu {
                    self.barre.mode = Mode::Applications;
                }
                return self.fermer_le_volet();
            }
            Message::Dehors => {}
            Message::Prise(issue) => return self.dire_la_prise(issue),
            Message::Clavier(Nouvelle::Frappe(frappe)) if self.zone_ouverte() => {
                return self.regler_la_zone(Ok(&frappe));
            }
            Message::Survol(_, x, _) if self.tenu.is_some() => self.tirer(x),
            Message::Survol(zone, _, bande) => {
                self.barre.survoler(zone);
                self.barre.soulever(bande);
                if !self.barre.au_repos() {
                    self.avant.get_or_insert_with(Instant::now);
                }
            }
            Message::Appui(Zone::Curseur(quoi), x) => {
                self.tenu = Some(quoi);
                self.tirer(x);
            }
            Message::Appui(zone, _) => {
                self.barre.appuyer(if let Zone::Place(i) = zone { Some(i) } else { None });
                self.avant.get_or_insert_with(Instant::now);
            }
            Message::Menu(zone) => return self.ouvrir_menu(zone),
            Message::VoieIndex(voie) => self.relire = Some(voie),
            Message::Index(neuf) => {
                self.index = neuf.lock().ok().map(|mut i| std::mem::take(&mut *i));
                if !self.ouverte {
                    self.barre.index = self.index.take().unwrap_or_default();
                }
            }
            Message::Clic(_) if self.tenu.take().is_some() => {}
            Message::Clic(zone) => {
                self.barre.appuyer(None);
                self.avant.get_or_insert_with(Instant::now);
                match zone {
                    Some(Zone::Cran | Zone::Suite) => {
                        self.barre.basculer();
                        return self.accorder();
                    }
                    Some(Zone::Place(i)) => return self.toucher(self.barre.places[i].application),
                    Some(Zone::Ligne(i)) => {
                        self.barre.choix = i;
                        return self.agir();
                    }
                    Some(zone) => return self.toucher_volet(zone),
                    None => {}
                }
            }
            Message::Voie(voie) => self.voie = Some(voie),
            Message::VoieSysteme(voie) => self.systeme = Some(voie),
            Message::Systeme(systeme) => {
                self.barre.recevoir(systeme);
                return self.accorder();
            }
            Message::Clavier(Nouvelle::Frappe(frappe)) if self.barre.mode == Mode::Recherche => {
                self.parcouru = matches!(frappe, Frappe::Haut | Frappe::Bas);
                let ecrite = matches!(frappe, Frappe::Effacer | Frappe::Texte(_));
                match frappe {
                    Frappe::Echap => self.barre.refermer(),
                    // La phrase est encore lue : agir avant d'en montrer l'effet serait deviner (ASS-004).
                    Frappe::Valider if self.barre.lignes.is_empty() && self.barre.attend() => {}
                    Frappe::Valider => return self.agir(),
                    Frappe::Haut => self.barre.deplacer(false),
                    Frappe::Bas => self.barre.deplacer(true),
                    Frappe::Effacer => self.barre.effacer(),
                    Frappe::Texte(texte) => self.barre.taper(&texte),
                    // Vers la droite : le menu du résultat choisi, comme un clic secondaire.
                    Frappe::Droite => return self.ouvrir_menu(Some(Zone::Ligne(self.barre.choix))),
                    Frappe::Gauche | Frappe::Suivant | Frappe::Precedent | Frappe::Moment => {}
                }
                if ecrite && self.barre.attend() {
                    self.faire_comprendre();
                }
                return self.accorder();
            }
            Message::Clavier(Nouvelle::Frappe(frappe)) if self.barre.mode == Mode::Tiroir => {
                return self.frapper_feuille(&frappe);
            }
            Message::Clavier(Nouvelle::Frappe(frappe)) if self.ouverte => return self.frapper_volet(&frappe),
            Message::Clavier(Nouvelle::Ordre(ordre)) if ordre == "basculer" => {
                self.demande = Some(Instant::now());
                self.barre.basculer();
                return self.accorder();
            }
            Message::Clavier(Nouvelle::Ordre(ordre)) if ordre == "etat" => {
                println!("etat {:?} {:?} {}", self.barre.mode, self.barre.requete, self.fenetres.len());
            }
            Message::Clavier(Nouvelle::Ordre(ordre)) if ordre == "reglages" => {
                return self.toucher_volet(Zone::Etats);
            }
            Message::Clavier(Nouvelle::Ordre(ordre)) if ordre == "cote" => {
                return Task::batch([self.changer_de_cote(), self.accorder()]);
            }
            Message::Clavier(Nouvelle::Ordre(ordre)) if ordre == "agenda" => {
                return self.toucher_volet(Zone::Heure);
            }
            Message::Clavier(Nouvelle::Ordre(ordre)) if ordre == "arret" => {
                return self.toucher_volet(Zone::Arret);
            }
            Message::Clavier(Nouvelle::Ordre(ordre)) => return self.ordonner(&ordre),
            Message::VoieServices(voie) => self.services = Some(voie),
            Message::Recu(recu) => return self.recevoir(*recu),
            Message::Defiler(bas) => {
                self.barre.tiroir.feuille.defiler(bas);
                self.demander_apercu();
                self.reveiller();
            }
            Message::FinAnnonce(rang) if rang == self.annonces => {
                self.barre.annoncer(None);
                return self.accorder();
            }
            Message::FinAnnonce(_) => {}
            Message::FinAttente(rang) => {
                let suite = self.arret.delai(rang);
                return self.suivre_l_arret(suite);
            }
            Message::Clavier(Nouvelle::Carte(carte)) => {
                if self.barre.mode == Mode::Tiroir && self.barre.tiroir.feuille.onglet == Onglet::Carte {
                    self.barre.feuille(carte.clone().feuille());
                }
                self.carte = Some(*carte);
                self.reveiller();
                return self.accorder();
            }
            Message::Clavier(Nouvelle::Agencement(nom)) => {
                let titre = carte::nom(&nom);
                // Un clavier virtuel n'a pas toujours de nom : une annonce vide n'apprend rien.
                if !titre.trim().is_empty() {
                    return self.recevoir(Recu::Phrase(titre));
                }
            }
            Message::Clavier(Nouvelle::Tenu(pris)) => {
                self.focus = self.focus.wrapping_add(1);
                let instant = self.focus;
                if !pris && self.ouverte {
                    // Brancher un clavier retire puis rend le focus : on attend qu'une perte dure.
                    return Task::perform(tokio::time::sleep(PERTE_QUI_DURE), move |()| {
                        cosmic::Action::App(Message::FocusPerdu(instant))
                    });
                }
            }
            Message::FocusPerdu(instant) if instant == self.focus && self.ouverte => {
                println!("focus_perdu");
                self.barre.refermer();
                let zone = self.quitter_la_zone();
                return Task::batch([self.accorder(), zone]);
            }
            // La dernière liste ne vaut plus rien : une fin demandée le dira (SES-007).
            Message::SansFenetres => {
                self.fenetres.clear();
                self.gestes = None;
            }
            Message::Fenetres(mut fenetres, gestes) => {
                for f in &mut fenetres {
                    if let Some(entree) = self.trouver(&f.application).and_then(|i| self.entrees.get(i)) {
                        f.titre = crate::fenetres::titre_d_ici(&f.titre, &entree.name);
                    }
                }
                let mut compte: HashMap<usize, usize> = HashMap::new();
                for i in fenetres.iter().filter_map(|f| self.trouver(&f.application)) {
                    *compte.entry(i).or_default() += 1;
                }
                let active = fenetres
                    .iter()
                    .find(|f| f.active && !f.reduite)
                    .and_then(|f| self.trouver(&f.application));
                let mut compte: Vec<_> = compte.into_iter().collect();
                compte.sort_unstable();
                self.barre.titres =
                    fenetres.iter().map(|f| (self.trouver(&f.application), f.titre.clone())).collect();
                self.barre.fenetres(&compte, active);
                let h = self.sous_la_barre().map_or(0.0, |((_, h), _)| h);
                let haut =
                    if self.barre.en_haut { 0.0 } else { h - f64::from(tailles(self.barre.echelle()).0) };
                let e = self.barre.echelle();
                self.barre.derriere = fenetres
                    .iter()
                    .filter(|f| !f.reduite)
                    .flat_map(|f| &f.places)
                    .map(|p| (p.0 / e, (p.1 - haut) / e, p.2 / e, p.3 / e))
                    .collect();
                self.fenetres = fenetres;
                let bord = if self.barre.en_haut { 0.0 } else { h - BANDE * e };
                gestes.cadrer(self.fenetres.iter().filter_map(|f| {
                    let (x, y, l, h) = self.barre.icone_de(self.trouver(&f.application)?)?;
                    Some((f, (x * e, bord + y * e, l * e, h * e)))
                }));
                self.gestes = Some(gestes);
                // Fermée puis rouverte, une application a une autre unité.
                self.devant = self.devant.filter(|a| compte.iter().any(|(b, _)| a == b));
                if active.is_some() && self.devant != active {
                    self.devant = active;
                    if let Some(entree) = active.and_then(|a| self.entrees.get(a)) {
                        self.commander(Ordre::Devant(entree.id.clone()));
                    }
                }
                let suite = self.arret.restent(self.fenetres.len());
                let arret = self.suivre_l_arret(suite);
                return Task::batch([self.accorder(), arret]);
            }
            Message::Pouls => crate::pouls::vivre(),
            Message::Seconde => {
                self.heure = heure();
                self.etats = Etats::lire();
                self.barre.tiroir.aujourdhui = chrono::Local::now().date_naive();
                self.habiller();
                return self.relire_le_fond();
            }
            Message::Fond => return self.relire_le_fond(),
            Message::FondLu(lu) => self.fond = lu,
            Message::Applications(neuves) => {
                self.relire_les_applications(neuves);
                return self.accorder();
            }
            // Le compositeur répète la taille à chaque réglage de la surface : y répondre ferait une boucle.
            Message::Largeur(id, _) if id != self.id => {}
            Message::Largeur(_, largeur) if !self.barre.autre_largeur(largeur.into()) => {}
            Message::Largeur(_, largeur) => {
                self.barre.mesurer_ecran(largeur.into());
                return Task::batch([self.dimensionner(), self.accorder(), self.relire_le_fond()]);
            }
            Message::AccesPret(mut sortie) => {
                self.lecteur = Some(acces::brancher(move |demande| {
                    #[expect(
                        clippy::let_underscore_must_use,
                        reason = "une demande de trop se perd, la Barre ne se fige pas"
                    )]
                    let _ = sortie.try_send(Message::Acces(demande));
                }));
            }
            Message::Acces(DuLecteur::Lire) => {}
            Message::Acces(DuLecteur::Toucher(cible)) => {
                let zone = acces::zone(&self.barre, cible);
                return self.traiter(Message::Clic(zone));
            }
            Message::Acces(DuLecteur::Regler(cible, plus)) => {
                if let Some(Zone::Curseur(quoi)) = acces::zone(&self.barre, cible) {
                    self.d_un_cran(quoi, plus);
                }
            }
            Message::Clavier(Nouvelle::Frappe(_)) | Message::FocusPerdu(_) => {}
        }
        Task::none()
    }

    /// Ne construit l'arbre que si un lecteur d'écran écoute.
    fn dire_a_voix(&mut self) {
        let (barre, parcouru) = (&self.barre, self.parcouru);
        if let Some(lecteur) = &mut self.lecteur {
            let etat = format!("{}, {}", self.heure, self.etats.en_mots());
            lecteur.update_if_active(|| acces::arbre(barre, &etat, parcouru));
            lecteur.update_window_focus_state(barre.mode != Mode::Applications);
        }
    }
}

fn depuis_un_fil(
    travail: impl FnOnce(mpsc::Sender<Message>) + Send + 'static,
) -> impl Stream<Item = Message> {
    stream::channel(32, move |sortie| async move {
        std::thread::spawn(move || travail(sortie));
        std::future::pending::<()>().await;
    })
}

fn dire(sortie: &mut mpsc::Sender<Message>, message: Message) {
    #[expect(clippy::let_underscore_must_use, reason = "la voie est fermée : personne n'attend plus")]
    let _ = cosmic::iced::futures::executor::block_on(sortie.send(message));
}

/// Ordres et frappes passent par la même file : une lettre n'arrive jamais avant l'ordre qui ouvre la Recherche.
fn flux_clavier() -> impl Stream<Item = Message> {
    depuis_un_fil(|mut sortie| {
        let (voie, commandes) = channel();
        dire(&mut sortie, Message::Voie(voie.clone()));
        std::thread::spawn(move || {
            if let Err(erreur) = signal::ecouter(|ordre| drop(voie.send(Commande::Ordre(ordre)))) {
                eprintln!("ordres : {erreur}");
                std::process::exit(1);
            }
        });
        if let Err(erreur) = clavier::tenir(commandes, move |n| dire(&mut sortie, Message::Clavier(n))) {
            // Sans clavier, la Barre ne sert à rien : systemd la relance.
            eprintln!("clavier : {erreur}");
            std::process::exit(1);
        }
    })
}

fn flux_fenetres() -> impl Stream<Item = Message> {
    depuis_un_fil(|mut sortie| {
        let suivi = suivre(|liste, gestes| {
            dire(&mut sortie, Message::Fenetres(liste, gestes));
            abib_machine::vues::noter_ouvertes();
        });
        if let Err(erreur) = suivi {
            eprintln!("fenêtres : {erreur}");
            dire(&mut sortie, Message::SansFenetres);
        }
    })
}

/// L'heure ne réveille la Barre qu'au changement de minute (BUR-009).
fn flux_heure() -> impl Stream<Item = Message> {
    depuis_un_fil(|mut sortie| {
        loop {
            let seconde = chrono::Timelike::second(&chrono::Local::now());
            std::thread::sleep(Duration::from_secs(u64::from(60 - seconde.min(59))));
            dire(&mut sortie, Message::Seconde);
        }
    })
}

/// Dit quand un fichier de ces dossiers change. Le fil dort entre deux changements.
fn guetter(dossiers: &[std::path::PathBuf], mut dire: impl FnMut(&str)) -> std::io::Result<()> {
    use rustix::fs::inotify::{self, CreateFlags, WatchFlags};
    let fil = inotify::init(CreateFlags::CLOEXEC)?;
    let quoi = WatchFlags::MOVED_TO
        | WatchFlags::CLOSE_WRITE
        | WatchFlags::CREATE
        | WatchFlags::DELETE
        | WatchFlags::ATTRIB;
    for dossier in dossiers {
        inotify::add_watch(&fil, dossier, quoi)?;
    }
    let mut tampon = [std::mem::MaybeUninit::uninit(); 4096];
    let mut lecteur = inotify::Reader::new(&fil, &mut tampon);
    loop {
        let nom = lecteur.next()?.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        dire(&nom);
    }
}

/// Le fond d'écran nomme son image dans les réglages : elle change avec l'heure, le thème, ou une pièce déplacée.
fn flux_fond() -> impl Stream<Item = Message> {
    depuis_un_fil(|mut sortie| {
        let dossiers = ["Light", "Dark"].map(|theme| {
            abib_machine::configuration().join(format!("cosmic/com.system76.CosmicBackground.{theme}/v1"))
        });
        let suivi = dossiers.iter().try_for_each(std::fs::create_dir_all).and_then(|()| {
            guetter(&dossiers, |nom| {
                if nom == "all" {
                    dire(&mut sortie, Message::Fond);
                }
            })
        });
        if let Err(e) = suivi {
            eprintln!("le fond d'écran n'est plus suivi : {e}");
        }
    })
}

/// Flatpak touche `.changed` quand une application arrive ou part.
fn flux_applications() -> impl Stream<Item = Message> {
    depuis_un_fil(|mut sortie| {
        let presents: Vec<_> = depots().into_iter().filter(|d| d.is_dir()).collect();
        let (signaler, signes) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let suivi = guetter(&presents, |nom| {
                if nom == ".changed" {
                    #[expect(
                        clippy::let_underscore_must_use,
                        reason = "la voie est fermée : personne n'attend plus"
                    )]
                    let _ = signaler.send(());
                }
            });
            if let Err(e) = suivi {
                eprintln!("les applications installées ne sont plus suivies : {e}");
            }
        });
        while signes.recv().is_ok() {
            // Plusieurs arrivent souvent à la suite : une seule lecture.
            while signes.recv_timeout(Duration::from_secs(2)).is_ok() {}
            dire(&mut sortie, Message::Applications(lire_les_entrees()));
        }
    })
}

fn flux_pouls() -> impl Stream<Item = Message> {
    depuis_un_fil(|mut sortie| {
        crate::pouls::tenir(|| {
            dire(&mut sortie, Message::Pouls);
            true
        });
    })
}

fn flux_index() -> impl Stream<Item = Message> {
    depuis_un_fil(|mut sortie| {
        let (voie, demandes) = std::sync::mpsc::channel();
        dire(&mut sortie, Message::VoieIndex(voie));
        fichiers::suivre(&demandes, |index| {
            dire(&mut sortie, Message::Index(std::sync::Arc::new(std::sync::Mutex::new(index))));
        });
    })
}

/// Les services d'ABIB et PipeWire. Leur absence ne ferme pas la Barre (ARC-004).
fn flux_services() -> impl Stream<Item = Message> {
    depuis_un_fil(|mut sortie| {
        let (voie, demandes) = tokio::sync::mpsc::unbounded_channel();
        let (dire_capture, captures) = tokio::sync::mpsc::unbounded_channel();
        dire(&mut sortie, Message::VoieServices(voie));
        std::thread::spawn(move || {
            crate::captures::tenir(|vues| drop(dire_capture.send(vues)));
        });
        let sortie = std::cell::RefCell::new(sortie);
        let rendre = |recu| dire(&mut sortie.borrow_mut(), Message::Recu(Box::new(recu)));
        match tokio::runtime::Builder::new_current_thread().enable_all().build() {
            Ok(moteur) => {
                if let Err(erreur) = moteur.block_on(services::servir(demandes, captures, rendre)) {
                    eprintln!("services : {erreur}");
                }
            }
            Err(erreur) => eprintln!("services : {erreur}"),
        }
    })
}

fn flux_systeme() -> impl Stream<Item = Message> {
    depuis_un_fil(|mut sortie| {
        let (voie, ordres) = std::sync::mpsc::channel();
        dire(&mut sortie, Message::VoieSysteme(voie));
        crate::prise::nettoyer();
        systeme::servir(&ordres, |lu| dire(&mut sortie, Message::Systeme(lu)));
    })
}

/// Garde ouverte la voie par laquelle le lecteur d'écran parle à la Barre.
fn flux_acces() -> impl Stream<Item = Message> {
    stream::channel(32, |mut sortie: mpsc::Sender<Message>| async move {
        let voie = sortie.clone();
        #[expect(clippy::let_underscore_must_use, reason = "la voie est fermée : personne n'attend plus")]
        let _ = sortie.send(Message::AccesPret(voie)).await;
        std::future::pending::<()>().await;
    })
}

impl cosmic::Application for Bureau {
    type Executor = cosmic::executor::Default;
    type Flags = ();
    type Message = Message;
    const APP_ID: &'static str = "io.github.abib17drame.Abib.Barre";

    fn core(&self) -> &Core {
        &self.core
    }

    fn core_mut(&mut self) -> &mut Core {
        &mut self.core
    }

    fn init(mut core: Core, (): ()) -> (Self, Task<Message>) {
        // Sa surface dépasse de loin ce qu'elle peint : un flou derrière elle couvrirait la moitié de l'écran (GOU-021).
        core.set_auto_blur(Default::default());
        let entrees = lire_les_entrees();
        let applications: Vec<_> = entrees.iter().map(application).collect();
        let choisies = systeme::preference(PLACES);
        let voulues: Vec<&str> =
            choisies.as_ref().map_or_else(|| EPINGLEES.to_vec(), |t| t.lines().collect());
        let epinglees: Vec<_> =
            voulues.iter().filter_map(|id| applications.iter().position(|a| a.id == *id)).collect();
        let en_haut = systeme::preference(COTE).is_some_and(|t| t.trim() == "haut");
        let web = applications.iter().any(|a| a.id.to_lowercase().contains("firefox"));
        let icones = entrees.iter().map(icone).collect();
        let id = window::Id::unique();
        let mut barre = Barre::nouvelle(applications, &epinglees, largeur_nom);
        barre.en_haut = en_haut;
        barre.web = web;
        barre.nuit(Systeme::nuit(), true);
        if Systeme::calme() {
            barre.mouvements = Mouvements::Reduits;
        }
        let (taille, contraste) = Systeme::apparence();
        barre.apparaitre(taille, contraste);
        barre.vider();
        let (haut, reservee) = tailles(barre.echelle());
        let mut bureau = Self {
            core,
            id,
            voie: None,
            ouverte: false,
            dehors: Vec::new(),
            suivi: false,
            systeme: None,
            services: None,
            attendue: std::cell::RefCell::default(),
            nommees: Vec::new(),
            moment: None,
            annonces: 0,
            relire: None,
            index: None,
            tenu: None,
            barre,
            arret: Arret::default(),
            prise: crate::prise::Prise::default(),
            devant: None,
            entrees,
            icones,
            fenetres: Vec::new(),
            gestes: None,
            carte: None,
            toile: crate::matiere::Toile::default(),
            fond: None,
            facteur: 1.0,
            heure: heure(),
            etats: Etats::lire(),
            avant: None,
            demande: None,
            images: 0,
            focus: 0,
            lecteur: None,
            parcouru: false,
        };
        let surface = get_layer_surface(SctkLayerSurfaceSettings {
            id,
            layer: Layer::Top,
            keyboard_interactivity: KeyboardInteractivity::None,
            input_zone: None,
            anchor: ancre(en_haut),
            output: IcedOutput::Active,
            namespace: "abib-barre".into(),
            size: Some((None, Some(haut))),
            exclusive_zone: reservee,
            size_limits: Limits::NONE,
            ..Default::default()
        });
        bureau.habiller();
        (bureau, surface)
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        let change =
            !matches!(message, Message::Image(_) | Message::Survol(..) | Message::Seconde | Message::Pouls);
        let suite = self.traiter(message);
        if change {
            self.dire_a_voix();
        }
        suite
    }

    fn subscription(&self) -> Subscription<Message> {
        let tailles = event::listen_with(|evenement, _, id| match evenement {
            Event::Window(window::Event::Opened { size, .. } | window::Event::Resized(size)) => {
                Some(Message::Largeur(id, size.width))
            }
            Event::PlatformSpecific(PlatformSpecific::Wayland(wayland::Event::Output(quoi, sortie))) => {
                crate::prise::ecran(&quoi, sortie).map(|e| Message::Ecran(quoi, e))
            }
            _ => None,
        });
        let mut tout = vec![
            tailles,
            Subscription::run(flux_clavier),
            Subscription::run(flux_fenetres),
            Subscription::run(flux_heure),
            Subscription::run(flux_fond),
            Subscription::run(flux_applications),
            Subscription::run(flux_pouls),
            Subscription::run(flux_acces),
            Subscription::run(flux_systeme),
            Subscription::run(flux_services),
            Subscription::run(flux_index),
        ];
        if self.avant.is_some() {
            tout.push(window::frames().map(|(_, instant)| Message::Image(instant)));
        }
        Subscription::batch(tout)
    }

    /// Le thème change dans les Réglages : la Barre suit aussitôt, même fermée.
    fn system_theme_mode_update(
        &mut self,
        _: &[&'static str],
        mode: &cosmic::cosmic_theme::ThemeMode,
    ) -> Task<Message> {
        self.barre.nuit(mode.is_dark, false);
        Task::batch([self.accorder(), relire_le_fond_apres(Duration::from_millis(1200))])
    }

    fn style(&self) -> Option<cosmic::iced::theme::Style> {
        let theme = cosmic::theme::active();
        let encre = theme.cosmic().on_bg_color().into();
        Some(cosmic::iced::theme::Style {
            background_color: Color::TRANSPARENT,
            text_color: encre,
            icon_color: encre,
        })
    }

    fn view(&self) -> Element<'_, Message> {
        self.view_window(self.id)
    }

    fn view_window(&self, id: window::Id) -> Element<'_, Message> {
        if let Some(zoneur) = self.voile(id) {
            let voile = crate::zoneur::Voile { zoneur, palette: self.barre.palette() };
            return Canvas::new(voile).width(Length::Fill).height(Length::Fill).into();
        }
        if self.dehors.contains(&id) {
            let vide = cosmic::iced::widget::Space::new().width(Length::Fill).height(Length::Fill);
            return cosmic::iced::widget::mouse_area(vide)
                .on_press(Message::Dehors)
                .on_right_press(Message::Dehors)
                .into();
        }
        if id != self.id {
            return cosmic::iced::widget::Space::new().into();
        }
        let matiere = Canvas::new(crate::matiere::Matiere {
            barre: &self.barre,
            toile: &self.toile,
            fond: self.fond.as_ref().map(|f| &f.1),
            facteur: self.facteur,
        });
        let dessus = Canvas::new(Peinture {
            barre: &self.barre,
            icones: &self.icones,
            heure: &self.heure,
            etats: &self.etats,
        });
        // Deux couches : au processeur, une image passe toujours sur les formes de sa propre couche.
        stack![
            matiere.width(Length::Fill).height(Length::Fill),
            dessus.width(Length::Fill).height(Length::Fill)
        ]
        .into()
    }
}
