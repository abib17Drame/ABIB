// SPDX-License-Identifier: GPL-3.0-or-later
//! La surface Wayland, les événements et ce qu'ils déclenchent.
use std::collections::HashMap;
use std::time::{Duration, Instant};

use abib_jetons::MARGE_BARRE;
use cosmic::Element;
use cosmic::app::{Core, Settings, Task};
use cosmic::desktop::{DesktopEntryData, fde, load_applications};
use cosmic::iced::event::{
    PlatformSpecific,
    wayland::{self, LayerEvent},
};
use cosmic::iced::futures::{SinkExt, Stream, channel::mpsc};
use cosmic::iced::keyboard::{self, Key, key::Named};
use cosmic::iced::platform_specific::runtime::wayland::layer_surface::{
    IcedOutput, SctkLayerSurfaceSettings,
};
use cosmic::iced::platform_specific::shell::commands::layer_surface::{
    Anchor, KeyboardInteractivity, Layer, destroy_layer_surface, get_layer_surface, set_input_zone,
};
use cosmic::iced::widget::canvas::Canvas;
use cosmic::iced::{Color, Event, Length, Limits, Rectangle, Subscription, event, stream, window};

use crate::acces::{self, Demande};
use crate::barre::{Application, Barre, HAUTEUR_SURFACE, Mode, Zone, plier};
use crate::dessin::{Icone, Peinture, charger_polices, largeur_nom};
use crate::etats::Etats;
use crate::fenetres::{Fenetre, Gestes, suivre};
use crate::signal;

/// Dans l'ordre voulu par la spec de la Barre. Une application absente ne laisse pas de trou.
const EPINGLEES: &[&str] = &[
    "com.system76.CosmicFiles",
    "org.mozilla.firefox",
    "com.system76.CosmicEdit",
    "com.system76.CosmicTerm",
    "com.system76.CosmicSettings",
    "foot",
    "debian-xterm",
];

const PERTE_QUI_DURE: Duration = Duration::from_millis(120);

#[derive(Clone, Debug)]
pub enum Message {
    Image(Instant),
    Survol(Option<Zone>),
    Appui(Zone),
    Clic(Option<Zone>),
    Touche(Key, Option<String>),
    Ordre(String),
    Fenetres(Vec<Fenetre>, Gestes),
    Seconde,
    Largeur(window::Id, f32),
    Acces(Demande),
    AccesPret(mpsc::Sender<Message>),
    Focus(window::Id, bool),
    FocusPerdu(u32),
}

struct Bureau {
    core: Core,
    id: window::Id,
    /// Surface d'un pixel qui tient le clavier tant que la Recherche est ouverte.
    clavier: Option<window::Id>,
    barre: Barre,
    entrees: Vec<DesktopEntryData>,
    icones: Vec<Option<Icone>>,
    fenetres: Vec<Fenetre>,
    gestes: Option<Gestes>,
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

fn heure() -> String {
    chrono::Local::now().format("%H:%M").to_string()
}

fn icone(entree: &DesktopEntryData) -> Option<Icone> {
    let chemin = match &entree.icon {
        fde::IconSource::Name(nom) => cosmic::widget::icon::from_name(nom.as_str()).size(64).path()?,
        fde::IconSource::Path(chemin) => chemin.clone(),
    };
    Some(Icone::lire(chemin))
}

/// Une unité systemd par application : c'est ce que le Témoin compte et coupe (F5).
async fn ouvrir(entree: &DesktopEntryData, chemins: &[&str]) -> Result<(), String> {
    let lancement = cosmic_launch::Launcher::new(entree);
    let issue = match zbus::Connection::session().await {
        Ok(session) => lancement.spawn(&session, chemins).await,
        Err(erreur) => {
            eprintln!("session D-Bus absente, lancement direct : {erreur}");
            lancement.spawn_detached(chemins).await
        }
    };
    issue.map_err(|erreur| format!("{erreur:?}"))
}

/// cosmic-comp 1.12 n'accorde pas le clavier à une surface qui le demande après coup si aucune fenêtre n'est ouverte
/// (`refresh_focus` s'arrête quand la pile de focus est vide). Il l'accorde à une surface qui naît en le demandant.
fn prendre_le_clavier(id: window::Id) -> Task<Message> {
    get_layer_surface(SctkLayerSurfaceSettings {
        id,
        layer: Layer::Top,
        keyboard_interactivity: KeyboardInteractivity::Exclusive,
        input_zone: Some(Vec::new()),
        anchor: Anchor::BOTTOM,
        output: IcedOutput::Active,
        namespace: "abib-clavier".into(),
        size: Some((Some(1), Some(1))),
        exclusive_zone: -1,
        size_limits: Limits::NONE,
        ..Default::default()
    })
}

impl Bureau {
    fn trouver(&self, application: &str) -> Option<usize> {
        let voulue = application.to_lowercase();
        self.entrees.iter().position(|e| {
            e.id.to_lowercase() == voulue || e.wm_class.as_ref().is_some_and(|c| c.to_lowercase() == voulue)
        })
    }

    fn lancer_application(&self, i: usize) -> Task<Message> {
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

    /// Après chaque changement de forme : la souris traverse tout ce qui n'est pas la Barre.
    fn accorder(&mut self) -> Task<Message> {
        if !self.barre.au_repos() {
            self.avant.get_or_insert_with(Instant::now);
        }
        let (x, y, l, h) = self.barre.cadre_vise();
        #[allow(clippy::cast_possible_truncation, reason = "des pixels d'écran")]
        let zone = Rectangle { x: x as f32, y: y as f32, width: l as f32, height: h as f32 };
        let clavier = match (self.barre.mode, self.clavier) {
            (Mode::Recherche, None) => {
                let id = window::Id::unique();
                self.clavier = Some(id);
                prendre_le_clavier(id)
            }
            (Mode::Applications, Some(id)) => {
                self.clavier = None;
                destroy_layer_surface(id)
            }
            _ => Task::none(),
        };
        Task::batch([set_input_zone(self.id, Some(vec![zone])), clavier])
    }

    fn agir(&mut self) -> Task<Message> {
        let choisie = self.barre.choisie();
        self.barre.refermer();
        let suite = self.accorder();
        Task::batch([suite, choisie.map_or_else(Task::none, |i| self.toucher_ou_ouvrir(i))])
    }

    fn toucher_ou_ouvrir(&self, i: usize) -> Task<Message> {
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
                self.barre.avancer(ecoule.min(Duration::from_millis(100)));
                self.avant = (!self.barre.au_repos()).then_some(maintenant);
                if self.avant.is_none() {
                    println!("repos_apres_images {}", std::mem::take(&mut self.images));
                }
            }
            Message::Survol(zone) => {
                self.barre.survoler(zone);
                if !self.barre.au_repos() {
                    self.avant.get_or_insert_with(Instant::now);
                }
            }
            Message::Appui(zone) => {
                self.barre.appuyer(if let Zone::Place(i) = zone { Some(i) } else { None });
                self.avant.get_or_insert_with(Instant::now);
            }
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
                    Some(Zone::Champ) | None => {}
                }
            }
            Message::Touche(touche, texte) if self.barre.mode == Mode::Recherche => {
                self.parcouru = matches!(touche, Key::Named(Named::ArrowUp | Named::ArrowDown));
                match touche {
                    Key::Named(Named::Escape) => self.barre.refermer(),
                    Key::Named(Named::Enter) => return self.agir(),
                    Key::Named(Named::ArrowUp) => self.barre.deplacer(false),
                    Key::Named(Named::ArrowDown) => self.barre.deplacer(true),
                    Key::Named(Named::Backspace) => self.barre.effacer(),
                    _ => self.barre.taper(texte.as_deref().unwrap_or_default()),
                }
                return self.accorder();
            }
            Message::Ordre(ordre) if ordre == "basculer" => {
                self.demande = Some(Instant::now());
                self.barre.basculer();
                return self.accorder();
            }
            Message::Ordre(ordre) if ordre == "etat" => {
                println!("etat {:?} {:?} {}", self.barre.mode, self.barre.requete, self.fenetres.len());
            }
            Message::Ordre(ordre) => eprintln!("ordre inconnu : {ordre}"),
            Message::Focus(id, pris) if self.clavier == Some(id) => {
                self.focus = self.focus.wrapping_add(1);
                let instant = self.focus;
                if !pris && self.barre.mode == Mode::Recherche {
                    // Brancher un clavier retire puis rend le focus : on attend qu'une perte dure.
                    return Task::perform(tokio::time::sleep(PERTE_QUI_DURE), move |()| {
                        cosmic::Action::App(Message::FocusPerdu(instant))
                    });
                }
            }
            Message::FocusPerdu(instant) if instant == self.focus && self.barre.mode == Mode::Recherche => {
                println!("focus_perdu");
                self.barre.refermer();
                return self.accorder();
            }
            Message::Fenetres(fenetres, gestes) => {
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
                self.barre.fenetres(&compte, active);
                self.fenetres = fenetres;
                self.gestes = Some(gestes);
                return self.accorder();
            }
            Message::Seconde => {
                self.heure = heure();
                self.etats = Etats::lire();
            }
            // Le compositeur répète la taille à chaque réglage de la surface : y répondre ferait une boucle.
            Message::Largeur(id, _) if id != self.id => {}
            Message::Largeur(_, largeur) if (f64::from(largeur) - self.barre.ecran).abs() < 0.5 => {}
            Message::Largeur(_, largeur) => {
                self.barre.mesurer_ecran(largeur.into());
                return self.accorder();
            }
            Message::AccesPret(mut sortie) => {
                self.lecteur = Some(acces::brancher(move |demande| {
                    let _ = sortie.try_send(Message::Acces(demande));
                }));
            }
            Message::Acces(Demande::Lire) => {}
            Message::Acces(Demande::Toucher(cible)) => {
                let zone = acces::zone(&self.barre, cible);
                return self.traiter(Message::Clic(zone));
            }
            Message::Touche(..) | Message::Focus(..) | Message::FocusPerdu(_) => {}
        }
        Task::none()
    }

    /// Ne construit l'arbre que si un lecteur d'écran écoute.
    fn dire_a_voix(&mut self) {
        let (barre, parcouru) = (&self.barre, self.parcouru);
        if let Some(lecteur) = &mut self.lecteur {
            let etat = format!("{}, {}", self.heure, self.etats.en_mots());
            lecteur.update_if_active(|| acces::arbre(barre, &etat, parcouru));
            lecteur.update_window_focus_state(barre.mode == Mode::Recherche);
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
    let _ = cosmic::iced::futures::executor::block_on(sortie.send(message));
}

fn flux_ordres() -> impl Stream<Item = Message> {
    depuis_un_fil(|mut sortie| {
        if let Err(erreur) = signal::ecouter(|ordre| dire(&mut sortie, Message::Ordre(ordre))) {
            eprintln!("ordres : {erreur}");
            std::process::exit(1);
        }
    })
}

fn flux_fenetres() -> impl Stream<Item = Message> {
    depuis_un_fil(|mut sortie| {
        if let Err(erreur) = suivre(|liste, gestes| dire(&mut sortie, Message::Fenetres(liste, gestes))) {
            eprintln!("fenêtres : {erreur}");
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

/// Garde ouverte la voie par laquelle le lecteur d'écran parle à la Barre.
fn flux_acces() -> impl Stream<Item = Message> {
    stream::channel(32, |mut sortie: mpsc::Sender<Message>| async move {
        let voie = sortie.clone();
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

    fn init(core: Core, (): ()) -> (Self, Task<Message>) {
        let langues = fde::get_languages_from_env();
        let mut entrees: Vec<_> = load_applications(&langues, false, Some("COSMIC")).collect();
        entrees.sort_by_key(|e| plier(&e.name));
        let applications = entrees
            .iter()
            .map(|e| Application {
                id: e.id.clone(),
                nom: e.name.clone(),
                cherche: plier(&format!("{} {}", e.id, e.categories.join(" "))),
            })
            .collect::<Vec<_>>();
        let epinglees: Vec<_> =
            EPINGLEES.iter().filter_map(|id| applications.iter().position(|a| a.id == *id)).collect();
        let icones = entrees.iter().map(icone).collect();
        let id = window::Id::unique();
        let bureau = Self {
            core,
            id,
            clavier: None,
            barre: Barre::nouvelle(applications, &epinglees, largeur_nom),
            entrees,
            icones,
            fenetres: Vec::new(),
            gestes: None,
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
            anchor: Anchor::BOTTOM | Anchor::LEFT | Anchor::RIGHT,
            output: IcedOutput::Active,
            namespace: "abib-barre".into(),
            #[allow(
                clippy::cast_possible_truncation,
                clippy::cast_sign_loss,
                reason = "constantes positives"
            )]
            size: Some((None, Some(HAUTEUR_SURFACE as u32))),
            exclusive_zone: 64 + i32::from(MARGE_BARRE) + 8,
            size_limits: Limits::NONE,
            ..Default::default()
        });
        (bureau, surface)
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        let change = !matches!(message, Message::Image(_) | Message::Survol(_) | Message::Seconde);
        let suite = self.traiter(message);
        if change {
            self.dire_a_voix();
        }
        suite
    }

    fn subscription(&self) -> Subscription<Message> {
        let clavier = event::listen_with(|evenement, _, id| match evenement {
            Event::Keyboard(keyboard::Event::KeyPressed { key, text, .. }) => {
                Some(Message::Touche(key, text.map(|t| t.to_string())))
            }
            Event::Window(window::Event::Opened { size, .. } | window::Event::Resized(size)) => {
                Some(Message::Largeur(id, size.width))
            }
            Event::PlatformSpecific(PlatformSpecific::Wayland(wayland::Event::Layer(quoi, ..))) => match quoi
            {
                LayerEvent::Focused => Some(Message::Focus(id, true)),
                LayerEvent::Unfocused => Some(Message::Focus(id, false)),
                _ => None,
            },
            _ => None,
        });
        let mut tout = vec![
            clavier,
            Subscription::run(flux_ordres),
            Subscription::run(flux_fenetres),
            Subscription::run(flux_heure),
            Subscription::run(flux_acces),
        ];
        if self.avant.is_some() {
            tout.push(window::frames().map(|(_, instant)| Message::Image(instant)));
        }
        Subscription::batch(tout)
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
        if id != self.id {
            return cosmic::iced::widget::Space::new().into();
        }
        Canvas::new(Peinture {
            barre: &self.barre,
            icones: &self.icones,
            heure: &self.heure,
            etats: &self.etats,
        })
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
    }
}
