// SPDX-License-Identifier: GPL-3.0-or-later
//! Une surface par écran, tout au fond. Elle dessine quand quelque chose bouge, puis rend ses images et dort (ADR-085).
use std::path::{Path, PathBuf};
use std::process::{Child, Command};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use abib_machine::{configuration, poser};
use abib_mouvement::Mouvements;
use chrono::Timelike;
use cosmic_client_toolkit::cosmic_protocols::session_lock_layer::v1::client::cosmic_session_lock_layer_manager_v1::CosmicSessionLockLayerManagerV1;
use cosmic_client_toolkit::delegate_toplevel_info;
use cosmic_client_toolkit::toplevel_info::{ToplevelInfoHandler, ToplevelInfoState};
use sctk::compositor::{CompositorHandler, CompositorState};
use sctk::output::{OutputHandler, OutputInfo, OutputState};
use sctk::reexports::calloop::channel::{self, Sender};
use sctk::reexports::calloop::timer::{TimeoutAction, Timer};
use sctk::reexports::calloop::{EventLoop, LoopHandle};
use sctk::reexports::calloop_wayland_source::WaylandSource;
use sctk::reexports::client::globals::registry_queue_init;
use sctk::reexports::client::protocol::wl_output::{Transform, WlOutput};
use sctk::reexports::client::protocol::wl_pointer::WlPointer;
use sctk::reexports::client::protocol::wl_seat::WlSeat;
use sctk::reexports::client::protocol::wl_shm::Format;
use sctk::reexports::client::protocol::wl_surface::WlSurface;
use sctk::reexports::client::{Connection, QueueHandle, delegate_noop};
use sctk::reexports::protocols::wp::cursor_shape::v1::client::wp_cursor_shape_device_v1::{
    Shape, WpCursorShapeDeviceV1,
};
use sctk::registry::{ProvidesRegistryState, RegistryState, SimpleGlobal};
use sctk::seat::pointer::cursor_shape::CursorShapeManager;
use sctk::seat::pointer::{BTN_LEFT, PointerEvent, PointerEventKind, PointerHandler};
use sctk::seat::{Capability, SeatHandler, SeatState};
use sctk::shell::WaylandSurface;
use sctk::shell::wlr_layer::{
    Anchor, KeyboardInteractivity, Layer, LayerShell, LayerShellHandler, LayerSurface, LayerSurfaceConfigure,
    SurfaceKind,
};
use sctk::shm::slot::SlotPool;
use sctk::shm::{Shm, ShmHandler};
use sctk::{
    delegate_compositor, delegate_layer, delegate_output, delegate_pointer, delegate_registry, delegate_seat,
    delegate_shm, delegate_simple, registry_handlers,
};
use wayland_protocols::ext::foreign_toplevel_list::v1::client::ext_foreign_toplevel_handle_v1::ExtForeignToplevelHandleV1;
use wayland_protocols::wp::viewporter::client::wp_viewport::WpViewport;
use wayland_protocols::wp::viewporter::client::wp_viewporter::WpViewporter;

use crate::atelier;
use crate::couches::{Couches, LARGEUR_MAX, PIECES, Plan, recopier, vague};
use crate::guet::{Signe, guetter};
use crate::reglages::{Ciel, PAS, dossiers, mouvements, personnel, sombre, vivant};
use crate::scene::{Boite, Scene};
use abib_jetons::{Ambiance, Contraste, palette};

/// Les images restent prêtes un moment après le dernier geste, puis la mémoire se rend.
const VEILLE: Duration = Duration::from_secs(12);

type Fautes = Box<dyn std::error::Error>;

/// Ce que les fils de travail rapportent.
enum Nouvelle {
    Signe(Signe),
    /// Le premier décor d'un écran encore vide.
    Decor {
        ecran: u32,
        plan: Plan,
    },
    Pretes {
        ecran: u32,
        ciel: Ciel,
        taille: (u32, u32),
        avant: Option<Box<Couches>>,
        couches: Box<Couches>,
    },
    /// De quoi passer d'un thème à l'autre quand les pièces sont chez elles : les couches se liront au premier geste.
    Passage {
        ecran: u32,
        ciel: Ciel,
        taille: (u32, u32),
        avant: Plan,
        apres: Plan,
    },
    Ratee(u32, String),
}

struct Toile {
    ecran: u32,
    sortie: WlOutput,
    layer: LayerSurface,
    fenetre: Option<WpViewport>,
    logique: (u32, u32),
    points: (u32, u32),
    pool: Option<SlotPool>,
    scene: Option<Scene>,
    couches: Option<Box<Couches>>,
    ciel: Option<Ciel>,
    /// Les deux images entre lesquelles la vague passe.
    houle: Option<(Plan, Plan)>,
    /// Où étaient les pièces dans l'image gardée pour la Barre et l'écran de verrouillage.
    gardees: [(f64, f64); PIECES],
    demandee: bool,
    /// Quelque chose a bougé depuis la dernière image.
    sale: bool,
    /// L'écran n'a pas encore montré la dernière : en préparer une autre serait du travail perdu.
    image_attendue: bool,
    derniere: Option<Instant>,
    mesure: Vec<(Duration, Duration)>,
    /// L'image du nouveau moment, à garder pour le verrou quand la vague est passée.
    a_retenir: Option<(Tour, Ciel)>,
}

struct Monde {
    registre: RegistryState,
    sorties: OutputState,
    sieges: SeatState,
    composeur: CompositorState,
    calques: LayerShell,
    shm: Shm,
    vues: SimpleGlobal<WpViewporter, 1>,
    formes: Option<CursorShapeManager>,
    /// Le verrou ne peint pas de fond : il laisse voir celui qui le demande.
    sous_le_verrou: Option<CosmicSessionLockLayerManagerV1>,
    pointeur: Option<(WlPointer, Option<WpCursorShapeDeviceV1>)>,
    fenetres: Option<ToplevelInfoState>,
    vues_fenetres: Vec<(ExtForeignToplevelHandleV1, u32, Boite)>,
    toiles: Vec<Toile>,
    qh: QueueHandle<Self>,
    boucle: LoopHandle<'static, Self>,
    dire: Sender<Nouvelle>,
    /// Le programme de COSMIC, quand la personne a choisi son propre fond.
    autre: Option<Child>,
    /// Combien de fois `cosmic-bg` est tombé : chaque relance attend deux fois plus.
    chutes: u32,
    mouvements: Mouvements,
    etat: PathBuf,
    garde: Garde,
    mesurer: bool,
    /// Sans image, ce programme ne sert à rien : systemd met alors celui de COSMIC à sa place.
    panne: Option<String>,
}

pub(crate) fn vivre() -> Result<(), Fautes> {
    let conn = Connection::connect_to_env()?;
    let (globals, file) = registry_queue_init(&conn)?;
    let qh = file.handle();
    let mut boucle: EventLoop<'static, Monde> = EventLoop::try_new()?;
    WaylandSource::new(conn, file).insert(boucle.handle())?;
    let (dire, entendre) = channel::channel();
    boucle.handle().insert_source(entendre, |e, (), monde: &mut Monde| {
        if let channel::Event::Msg(n) = e {
            monde.entendre(n);
        }
    })?;
    // La lumière avance par pas de cinq minutes.
    let attendre = |pas: u32| {
        let ici = chrono::Local::now();
        let passees = (ici.minute() % pas) * 60 + ici.second();
        TimeoutAction::ToDuration(Duration::from_secs(u64::from(pas * 60 - passees + 1)))
    };
    boucle.handle().insert_source(Timer::immediate(), move |_, (), monde: &mut Monde| {
        monde.relire();
        attendre(PAS)
    })?;
    let etat = std::env::var_os("XDG_STATE_HOME")
        .map_or_else(
            || PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(".local/state"),
            PathBuf::from,
        )
        .join("abib/fond");
    let signes = dire.clone();
    std::thread::Builder::new().name("guet".into()).spawn(move || {
        let session = std::env::var_os("XDG_RUNTIME_DIR").map(PathBuf::from);
        let rendu = guetter(&dossiers(), session, |s| signes.send(Nouvelle::Signe(s)).is_ok());
        if let Err(e) = rendu {
            crate::journal(&format!("le guet s'arrête : {e}"));
        }
    })?;
    let registre = RegistryState::new(&globals);
    let mut monde = Monde {
        sorties: OutputState::new(&globals, &qh),
        sieges: SeatState::new(&globals, &qh),
        composeur: CompositorState::bind(&globals, &qh)?,
        calques: LayerShell::bind(&globals, &qh)?,
        shm: Shm::bind(&globals, &qh)?,
        vues: SimpleGlobal::bind(&globals, &qh)?,
        formes: CursorShapeManager::bind(&globals, &qh).ok(),
        sous_le_verrou: globals.bind(&qh, 1..=1, ()).ok(),
        pointeur: None,
        fenetres: ToplevelInfoState::try_new(&registre, &qh),
        vues_fenetres: Vec::new(),
        toiles: Vec::new(),
        boucle: boucle.handle(),
        dire,
        autre: None,
        chutes: 0,
        mouvements: mouvements(),
        etat,
        garde: Garde::default(),
        mesurer: std::env::var_os("ABIB_FOND_MESURE").is_some(),
        panne: None,
        registre,
        qh,
    };
    loop {
        boucle.dispatch(None, &mut monde)?;
        if let Some(panne) = monde.panne {
            return Err(panne.into());
        }
    }
}

/// Dort jusqu'à la fin d'un enfant, sans la ramasser : son numéro ne passe à personne d'autre avant `try_wait`.
fn attendre_la_fin(enfant: rustix::process::Pid) {
    use rustix::process::{WaitId, WaitIdOptions, waitid};
    let voulu = WaitIdOptions::EXITED | WaitIdOptions::NOWAIT;
    while waitid(WaitId::Pid(enfant), voulu).is_err_and(|e| e == rustix::io::Errno::INTR) {}
}

fn ciel() -> Ciel {
    let ici = chrono::Local::now();
    Ciel::maintenant(sombre(), ici.hour() * 60 + ici.minute())
}

/// Les points de l'écran, tournés comme lui, sans dépasser l'image d'origine.
fn points(info: Option<&OutputInfo>, logique: (u32, u32)) -> (u32, u32) {
    let mode = info.and_then(|i| {
        let (l, h) = i.modes.iter().find(|m| m.current)?.dimensions;
        let couche = matches!(
            i.transform,
            Transform::_90 | Transform::_270 | Transform::Flipped90 | Transform::Flipped270
        );
        let (l, h) = if couche { (h, l) } else { (l, h) };
        Some((u32::try_from(l).ok()?, u32::try_from(h).ok()?))
    });
    let (l, h) = mode.filter(|(l, h)| *l > 0 && *h > 0).unwrap_or(logique);
    let grand = l.max(h);
    if grand <= LARGEUR_MAX { (l, h) } else { (l * LARGEUR_MAX / grand, h * LARGEUR_MAX / grand) }
}

impl Monde {
    /// Un réglage a changé, ou l'heure.
    fn relire(&mut self) {
        self.mouvements = mouvements();
        for t in &mut self.toiles {
            if let Some(s) = t.scene.as_mut() {
                s.mouvements = self.mouvements;
                s.vivant = vivant();
            }
        }
        if personnel(sombre(), &self.etat) {
            self.toiles.clear();
            self.ceder();
            return;
        }
        self.chutes = 0;
        if let Some(mut autre) = self.autre.take() {
            // Déjà parti ou non, il ne doit rester ni programme ni trace.
            autre
                .kill()
                .and_then(|()| autre.wait())
                .map_or_else(|e| crate::journal(&format!("cosmic-bg : {e}")), |_| ());
        }
        let voulu = ciel();
        for sortie in self.sorties.outputs().collect::<Vec<_>>() {
            self.tendre(&sortie);
        }
        for i in 0..self.toiles.len() {
            if self.toiles.get(i).is_some_and(|t| t.ciel.is_some_and(|c| c != voulu)) {
                self.demander(i);
            }
        }
    }

    /// Un fond choisi par la personne revient à `cosmic-bg`. systemd ne voit que nous : c'est à nous de le relancer.
    fn ceder(&mut self) {
        if let Some(autre) = self.autre.as_mut() {
            if matches!(autre.try_wait(), Ok(None)) {
                return;
            }
            self.chutes = (self.chutes + 1).min(6);
        }
        self.autre = Command::new("/usr/bin/cosmic-bg")
            .spawn()
            .map_err(|e| crate::journal(&format!("cosmic-bg : {e}")))
            .ok();
        let Some(autre) = self.autre.as_ref().map(rustix::process::Pid::from_child) else { return };
        let (dire, attente) = (self.dire.clone(), Duration::from_secs(1 << self.chutes));
        std::thread::spawn(move || {
            attendre_la_fin(autre);
            std::thread::sleep(attente);
            // Plus personne n'écoute : le fond lui-même est parti.
            dire.send(Nouvelle::Signe(Signe::Reglage)).is_ok()
        });
    }

    fn tendre(&mut self, sortie: &WlOutput) {
        let Some(info) = self.sorties.info(sortie) else { return };
        if self.autre.is_some()
            || self.toiles.iter().any(|t| t.ecran == info.id)
            || personnel(sombre(), &self.etat)
        {
            return;
        }
        let surface = self.composeur.create_surface(&self.qh);
        let fenetre = self.vues.get().ok().map(|v| v.get_viewport(&surface, &self.qh, ()));
        let layer = self.calques.create_layer_surface(
            &self.qh,
            surface,
            Layer::Background,
            Some("abib-fond"),
            Some(sortie),
        );
        layer.set_anchor(Anchor::all());
        layer.set_exclusive_zone(-1);
        layer.set_keyboard_interactivity(KeyboardInteractivity::None);
        if let (Some(verrou), SurfaceKind::Wlr(ici)) = (&self.sous_le_verrou, layer.kind()) {
            verrou.set_show_on_lock(ici);
        }
        layer.commit();
        self.toiles.push(Toile {
            ecran: info.id,
            sortie: sortie.clone(),
            layer,
            fenetre,
            logique: (0, 0),
            points: (0, 0),
            pool: None,
            scene: None,
            couches: None,
            ciel: None,
            houle: None,
            gardees: [(0.0, 0.0); PIECES],
            demandee: false,
            sale: false,
            image_attendue: false,
            derniere: None,
            mesure: Vec::new(),
            a_retenir: None,
        });
    }

    /// Prépare les images dans un autre fil : l'écran n'attend jamais un décodage.
    fn demander(&mut self, i: usize) {
        let (voulu, noms) = (ciel(), self.noms());
        let Some(t) = self.toiles.get_mut(i).filter(|t| !t.demandee && t.points.0 > 0) else { return };
        t.demandee = true;
        let (ecran, taille, dire, etat) = (t.ecran, t.points, self.dire.clone(), self.etat.clone());
        // Il faut l'image d'avant pour en partir, si elle a déjà été rendue.
        let vide = t.scene.is_none();
        let chez_elles = t.scene.as_ref().is_some_and(|s| s.chez_elles() && !s.tient());
        let passe =
            t.ciel.filter(|c| chez_elles && autre(c, &voulu) && self.mouvements == Mouvements::Vivants);
        let ancien = t.ciel.filter(|c| *c != voulu && t.couches.is_none());
        // Relire les couches pour un geste ne change pas l'image gardée : elle montre peut-être une pièce posée ailleurs.
        let mut tour = (t.ciel != Some(voulu)).then(|| self.garde.demander());
        // Écrire l'image prendrait le processeur à la vague : elle attend sa fin.
        // Une taille qui change pendant la vague ne lui fait pas oublier l'image.
        if passe.is_some() {
            t.a_retenir = tour.take().map(|tour| (tour, voulu));
        } else if tour.is_some() {
            t.a_retenir = None;
        }
        let travail = move || {
            let racine = atelier::racine();
            if let Some(d_ou) = passe {
                let lu = std::thread::scope(|s| {
                    let avant =
                        s.spawn(|| atelier::entiere(&d_ou, &racine, taille).map_err(|e| e.to_string()));
                    let apres = atelier::entiere(&voulu, &racine, taille).map_err(|e| e.to_string())?;
                    #[expect(clippy::map_err_ignore, reason = "le fil arrêté a déjà dit sa panne au journal")]
                    Ok((avant.join().map_err(|_| "un décodage s'est arrêté".to_owned())??, apres))
                });
                let nouvelle = lu.map_or_else(
                    |e| Nouvelle::Ratee(ecran, e),
                    |(avant, apres)| Nouvelle::Passage { ecran, ciel: voulu, taille, avant, apres },
                );
                if dire.send(nouvelle).is_err() {
                    crate::journal("le passage n'a plus d'écran");
                }
                return;
            }
            let montrer = |decor: &image::RgbImage| {
                if vide && dire.send(Nouvelle::Decor { ecran, plan: Plan::de(decor) }).is_err() {
                    crate::journal("le décor n'a plus d'écran");
                }
            };
            let lu = ancien
                .map(|c| atelier::couches(&c, &racine, taille, |_| ()))
                .transpose()
                .and_then(|a| Ok((a, atelier::couches(&voulu, &racine, taille, montrer)?)));
            let nouvelle = match lu {
                Ok((avant, couches)) => Nouvelle::Pretes {
                    ecran,
                    ciel: voulu,
                    taille,
                    avant: avant.map(Box::new),
                    couches: Box::new(couches),
                },
                Err(e) => Nouvelle::Ratee(ecran, e.to_string()),
            };
            if dire.send(nouvelle).is_ok()
                && let Some(tour) = tour
            {
                tour.passer(|| retenir(&voulu, &etat, &noms));
            }
        };
        if let Err(e) = std::thread::Builder::new().name("atelier".into()).spawn(travail) {
            crate::journal(&format!("atelier : {e}"));
        }
    }

    fn entendre(&mut self, nouvelle: Nouvelle) {
        match nouvelle {
            Nouvelle::Signe(Signe::Reglage) => self.relire(),
            Nouvelle::Signe(Signe::Deverrouille) => {
                for i in 0..self.toiles.len() {
                    if let Some(s) = self.toiles.get_mut(i).and_then(|t| t.scene.as_mut()) {
                        s.monter();
                    }
                    self.reveiller(i);
                }
            }
            Nouvelle::Ratee(ecran, e) => {
                match self.toiles.iter_mut().find(|t| t.ecran == ecran) {
                    // Une image entière est déjà à l'écran : elle reste. Un décor sans logo ne suffit pas.
                    Some(t) if t.scene.is_some() => {
                        t.demandee = false;
                        crate::journal(&format!("les images du fond ne se lisent pas : {e}"));
                    }
                    _ => self.panne = Some(e),
                }
            }
            Nouvelle::Decor { ecran, plan } => {
                let taille = |p: &Plan| (u32::try_from(p.largeur), u32::try_from(p.hauteur));
                let vide = self.toiles.iter_mut().find(|t| t.ecran == ecran && t.scene.is_none());
                if let Some(t) = vide.filter(|t| taille(&plan) == (Ok(t.points.0), Ok(t.points.1)))
                    && let Err(e) = t.montrer(&self.shm, &self.qh, |toile| recopier(toile, &plan))
                {
                    crate::journal(&format!("le décor manque : {e}"));
                }
            }
            Nouvelle::Passage { ecran, ciel: lu, taille, avant, apres } => {
                let Some(i) = self.toiles.iter().position(|t| t.ecran == ecran) else { return };
                let Some(t) = self.toiles.get_mut(i) else { return };
                t.demandee = false;
                if taille == t.points
                    && let Some(s) = t.scene.as_mut()
                {
                    s.lancer_la_vague();
                    (t.couches, t.houle, t.ciel) = (None, Some((avant, apres)), Some(lu));
                    self.reveiller(i);
                }
                if taille != self.toiles.get(i).map_or(taille, |t| t.points) || lu != ciel() {
                    self.demander(i);
                }
            }
            Nouvelle::Pretes { ecran, ciel: lu, taille, avant, couches } => {
                let Some(i) = self.toiles.iter().position(|t| t.ecran == ecran) else { return };
                let mouvements = self.mouvements;
                let Some(t) = self.toiles.get_mut(i) else { return };
                t.demandee = false;
                if taille != t.points {
                    self.demander(i);
                    return;
                }
                t.recevoir(lu, avant, couches, mouvements);
                self.reveiller(i);
                if lu != ciel() {
                    self.demander(i);
                }
            }
        }
    }

    /// Une image de plus, s'il y a de quoi la dessiner. Sinon les couches se préparent d'abord.
    fn reveiller(&mut self, i: usize) {
        let Some(t) = self.toiles.get_mut(i) else { return };
        if t.couches.is_none() && t.houle.is_none() {
            if t.scene.as_ref().is_some_and(|s| !s.au_repos()) {
                self.demander(i);
            }
            return;
        }
        t.sale = true;
        if !t.image_attendue {
            t.derniere = None;
            self.dessiner(i);
        }
    }

    fn dessiner(&mut self, i: usize) {
        let (mesurer, ecran) = (self.mesurer, self.toiles.get(i).map(|t| t.ecran));
        let Some(t) = self.toiles.get_mut(i) else { return };
        if let Err(e) = t.peindre(&self.shm, &self.qh, mesurer) {
            crate::journal(&format!("une image du fond manque : {e}"));
            t.sale = false;
        }
        if t.image_attendue {
            return;
        }
        t.raconter();
        if let Some((tour, ciel)) = t.a_retenir.take_if(|(_, c)| t.ciel == Some(*c)) {
            self.retenir_a_part(tour, ciel);
        }
        let Some(t) = self.toiles.get_mut(i) else { return };
        // La vague est passée sans les couches, et une pièce a bougé pendant ce temps.
        if t.couches.is_none() && t.scene.as_ref().is_some_and(|s| !s.au_repos()) {
            self.demander(i);
            return;
        }
        self.garder_la_pose(i);
        let Some(t) = self.toiles.get_mut(i) else { return };
        // Au repos. Les couches attendent un peu le geste suivant.
        let depuis = Instant::now();
        t.derniere = Some(depuis);
        let veille =
            self.boucle.insert_source(Timer::from_duration(VEILLE), move |_, (), monde: &mut Self| {
                if let Some(t) =
                    monde.toiles.iter_mut().find(|t| Some(t.ecran) == ecran && t.derniere == Some(depuis))
                {
                    t.dormir();
                }
                TimeoutAction::Drop
            });
        if let Err(e) = veille {
            crate::journal(&format!("veille : {e}"));
        }
    }

    /// Une pièce déplacée se voit aussi dans la Barre, et sur l'écran de verrouillage. Une seule écriture par geste.
    fn garder_la_pose(&mut self, i: usize) {
        let noms = self.noms();
        let etat = self.etat.clone();
        let Some(t) = self.toiles.get_mut(i) else { return };
        let (Some(scene), Some(ciel)) = (t.scene.as_ref().filter(|s| !s.tient()), t.ciel) else { return };
        let posees = scene.posees();
        if posees == t.gardees {
            return;
        }
        let plan = if posees == <[(f64, f64); PIECES]>::default() {
            None
        } else {
            let Some(c) = t.couches.as_ref() else { return };
            Some(c.figer(&posees))
        };
        t.gardees = posees;
        let tour = self.garde.demander();
        std::thread::spawn(move || {
            tour.passer(|| match plan {
                None => retenir(&ciel, &etat, &noms),
                Some(p) => match atelier::garder_pose(&p, &etat) {
                    Ok(image) => montrer_ailleurs(&image, &etat, &noms),
                    Err(e) => crate::journal(&format!("la pièce posée ne se garde pas : {e}")),
                },
            });
        });
    }

    fn retenir_a_part(&self, tour: Tour, ciel: Ciel) {
        let (etat, noms) = (self.etat.clone(), self.noms());
        std::thread::spawn(move || tour.passer(|| retenir(&ciel, &etat, &noms)));
    }

    fn noms(&self) -> Vec<String> {
        self.sorties.outputs().filter_map(|o| self.sorties.info(&o).and_then(|i| i.name)).collect()
    }

    fn indice(&self, surface: &WlSurface) -> Option<usize> {
        self.toiles.iter().position(|t| t.layer.wl_surface() == surface)
    }

    fn curseur(&self, serie: u32, forme: Shape) {
        if let Some((_, Some(c))) = &self.pointeur {
            c.set_shape(serie, forme);
        }
    }

    fn fenetre_bougee(&mut self, fenetre: &ExtForeignToplevelHandleV1) {
        let Some(info) = self.fenetres.as_ref().and_then(|f| f.info(fenetre)) else { return };
        let lieux: Vec<_> = info
            .geometry
            .iter()
            .map(|(s, g)| (s.clone(), [g.x, g.y, g.x + g.width, g.y + g.height].map(f64::from)))
            .collect();
        for (sortie, boite) in lieux {
            let Some(i) = self.toiles.iter().position(|t| t.sortie == sortie) else { continue };
            let ecran = self.toiles.get(i).map_or(0, |t| t.ecran);
            let connue = self.vues_fenetres.iter_mut().find(|(f, e, _)| f == fenetre && *e == ecran);
            let bouge = match connue {
                Some((_, _, b)) => std::mem::replace(b, boite) != boite,
                None => {
                    self.vues_fenetres.push((fenetre.clone(), ecran, boite));
                    false
                }
            };
            if bouge && let Some(t) = self.toiles.get_mut(i) {
                let place = t.vers_l_image((boite[0], boite[1]));
                let fin = t.vers_l_image((boite[2], boite[3]));
                if let Some(s) = t.scene.as_mut() {
                    s.fenetre([place.0, place.1, fin.0, fin.1]);
                }
                self.reveiller(i);
            }
        }
    }
}

/// Une seule image se garde à la fois, et la dernière demandée gagne : deux fils se partageaient un fichier.
#[derive(Clone, Debug, Default)]
struct Garde(Arc<(AtomicU64, Mutex<()>)>);

struct Tour(Garde, u64);

impl Garde {
    /// Pris au moment de la demande, pas quand le fil commence.
    fn demander(&self) -> Tour {
        Tour(self.clone(), self.0.0.fetch_add(1, Ordering::SeqCst) + 1)
    }
}

impl Tour {
    fn passer(self, garder: impl FnOnce()) {
        let Self(garde, tour) = self;
        let (dernier, un_seul) = &*garde.0;
        let _tenu = un_seul.lock().unwrap_or_else(PoisonError::into_inner);
        if dernier.load(Ordering::SeqCst) == tour {
            garder();
        }
    }
}

/// Pour l'écran de verrouillage : la même image, au même moment. Un fond choisi n'arrive jamais jusqu'ici.
fn retenir(ciel: &Ciel, etat: &Path, ecrans: &[String]) {
    match atelier::garder(ciel, &atelier::racine(), etat) {
        Ok(image) => montrer_ailleurs(&image, etat, ecrans),
        Err(e) => crate::journal(&format!("l'écran de verrouillage garde l'ancienne image : {e}")),
    }
}

/// Nomme l'image à l'écran de verrouillage et à la Barre.
fn montrer_ailleurs(image: &Path, etat: &Path, ecrans: &[String]) {
    let nuit = sombre();
    if personnel(nuit, etat) {
        return;
    }
    let nom = format!("cosmic/com.system76.CosmicBackground.{}/v1/all", if nuit { "Dark" } else { "Light" });
    let voulu = format!(
        "(output: \"all\", source: Path(\"{}\"), filter_by_theme: false, rotation_frequency: 3600, filter_method: Lanczos, scaling_mode: Zoom, sampling_method: Alphanumeric)",
        image.display()
    );
    let actuel = std::fs::read_to_string(configuration().join(&nom)).unwrap_or_default();
    let ecrit = tenir_le_verrou(ecrans, image, etat)
        .and_then(|()| if actuel == voulu { Ok(()) } else { poser(&nom, &voulu) });
    if let Err(e) = ecrit {
        crate::journal(&format!("l'écran de verrouillage garde l'ancienne image : {e}"));
    }
}

/// La liste que tenait `cosmic-bg`, une image par écran. Sans elle, l'écran de verrouillage est gris.
fn tenir_le_verrou(ecrans: &[String], image: &Path, etat: &Path) -> std::io::Result<()> {
    let Some(racine) = etat.ancestors().nth(2) else { return Ok(()) };
    let dossier = racine.join("cosmic/com.system76.CosmicBackground/v1");
    let lignes: Vec<_> = ecrans.iter().map(|e| format!("({e:?}, Path({image:?}))")).collect();
    let (texte, liste) = (format!("[{}]", lignes.join(", ")), dossier.join("wallpapers"));
    if std::fs::read_to_string(&liste).is_ok_and(|t| t == texte) {
        return Ok(());
    }
    std::fs::create_dir_all(&dossier)?;
    let neuf = etat.join("ecrans.neuf");
    std::fs::write(&neuf, texte)?;
    std::fs::rename(neuf, liste)
}

impl Toile {
    fn vers_l_image(&self, (x, y): (f64, f64)) -> (f64, f64) {
        let part = |points: u32, logique: u32| f64::from(points) / f64::from(logique.max(1));
        (x * part(self.points.0, self.logique.0), y * part(self.points.1, self.logique.1))
    }

    fn recevoir(
        &mut self,
        ciel: Ciel,
        avant: Option<Box<Couches>>,
        couches: Box<Couches>,
        mouvements: Mouvements,
    ) {
        let places = self.scene.as_ref().map(Scene::places);
        let ancienne = avant.or_else(|| self.couches.take());
        // Une nouvelle heure se glisse sans bruit. Un nouveau thème ou une nouvelle matière arrive en vague.
        let autre = self.ciel.is_some_and(|c| autre(&c, &ciel));
        if self.scene.is_none() {
            let mut s = Scene::nouvelle(couches.boites, f64::from(self.points.1), mouvements);
            s.vivant = vivant();
            s.monter();
            self.scene = Some(s);
        } else if autre
            && mouvements == Mouvements::Vivants
            && let (Some(a), Some(p), Some(s)) = (ancienne, places, self.scene.as_mut())
        {
            self.houle = Some((a.figer(&p), couches.figer(&p)));
            s.lancer_la_vague();
        }
        // Sous une autre lumière, la pièce déplacée se garde de nouveau.
        if self.ciel != Some(ciel) {
            self.gardees = Default::default();
        }
        self.couches = Some(couches);
        self.ciel = Some(ciel);
    }

    /// Dessine l'instant présent, s'il a changé.
    fn peindre(&mut self, shm: &Shm, qh: &QueueHandle<Monde>, mesurer: bool) -> Result<(), Fautes> {
        if !self.sale || (self.couches.is_none() && self.houle.is_none()) {
            return Ok(());
        }
        let Some(mut scene) = self.scene.take() else { return Ok(()) };
        let (couches, houle) = (self.couches.take(), self.houle.take());
        let debut = Instant::now();
        let ecoule = self.derniere.map_or(Duration::from_millis(16), |d| debut - d);
        self.derniere = Some(debut);
        scene.avancer(ecoule);
        let montre = self.montrer(shm, qh, |toile| match (scene.vague(), houle.as_ref(), couches.as_ref()) {
            #[allow(clippy::cast_possible_truncation, reason = "entre 0 et 1")]
            (Some(front), Some((avant, apres)), _) => vague(toile, avant, apres, front as f32),
            (_, _, Some(c)) if scene.chez_elles() => recopier(toile, &c.finale),
            (_, _, Some(c)) => c.peindre(toile, &scene.places()),
            (_, Some((_, apres)), None) => recopier(toile, apres),
            (_, None, None) => {}
        });
        self.sale = !scene.au_repos();
        let en_vague = scene.vague().is_some();
        (self.scene, self.couches, self.houle) = (Some(scene), couches, houle.filter(|_| en_vague));
        if mesurer {
            self.mesure.push((ecoule, debut.elapsed()));
        }
        montre
    }

    /// Donne une image à l'écran, à sa taille en points.
    fn montrer(
        &mut self,
        shm: &Shm,
        qh: &QueueHandle<Monde>,
        remplir: impl FnOnce(&mut [u8]),
    ) -> Result<(), Fautes> {
        let (l, h) = (i32::try_from(self.points.0)?, i32::try_from(self.points.1)?);
        let taille = usize::try_from(l)? * usize::try_from(h)? * 4;
        if self.pool.is_none() {
            self.pool = Some(SlotPool::new(taille, shm)?);
        }
        let Some(pool) = self.pool.as_mut() else { return Ok(()) };
        let (tampon, toile) = pool.create_buffer(l, h, l * 4, Format::Xrgb8888)?;
        remplir(toile);
        let surface = self.layer.wl_surface();
        if let Some(v) = &self.fenetre {
            v.set_destination(i32::try_from(self.logique.0)?, i32::try_from(self.logique.1)?);
        }
        surface.frame(qh, surface.clone());
        self.image_attendue = true;
        surface.damage_buffer(0, 0, l, h);
        tampon.attach_to(surface)?;
        self.layer.commit();
        Ok(())
    }

    fn raconter(&mut self) {
        let vues = std::mem::take(&mut self.mesure);
        let ms = |d: Duration| d.as_secs_f64() * 1000.0;
        let (Some(calcul), Some(pire)) =
            (vues.iter().map(|(_, c)| *c).max(), vues.iter().skip(1).map(|(e, _)| *e).max())
        else {
            return;
        };
        let duree: Duration = vues.iter().skip(1).map(|(e, _)| *e).sum();
        let par_seconde = f64::from(u32::try_from(vues.len()).unwrap_or(0)) / duree.as_secs_f64().max(0.001);
        let mut calculs: Vec<_> = vues.iter().map(|(_, c)| *c).collect();
        calculs.sort_unstable();
        let milieu = calculs.get(calculs.len() / 2).copied().unwrap_or_default();
        crate::journal(&format!(
            "fond_mesure {} images, {par_seconde:.0} par seconde, la plus lente {:.0} ms, calcul {:.1} ms au milieu et {:.1} au pire",
            vues.len(),
            ms(pire),
            ms(milieu),
            ms(calcul)
        ));
    }

    /// Rend tout ce qui ne sert qu'au mouvement. L'écran garde sa dernière image.
    fn dormir(&mut self) {
        self.couches = None;
        self.houle = None;
    }
}

/// Un autre thème ou une autre matière, pas seulement une autre heure.
fn autre(a: &Ciel, b: &Ciel) -> bool {
    (a.matiere, a.teinte) != (b.matiere, b.teinte) || clair(a) != clair(b)
}

fn clair(ciel: &Ciel) -> bool {
    matches!(ciel.moment, "jour" | "aube")
}

impl CompositorHandler for Monde {
    fn scale_factor_changed(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &WlSurface, _: i32) {}
    fn transform_changed(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &WlSurface, _: Transform) {}
    fn frame(&mut self, _: &Connection, _: &QueueHandle<Self>, surface: &WlSurface, _: u32) {
        if let Some(i) = self.indice(surface) {
            if let Some(t) = self.toiles.get_mut(i) {
                t.image_attendue = false;
            }
            self.dessiner(i);
        }
    }
    fn surface_enter(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &WlSurface, _: &WlOutput) {}
    fn surface_leave(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &WlSurface, _: &WlOutput) {}
}

impl OutputHandler for Monde {
    fn output_state(&mut self) -> &mut OutputState {
        &mut self.sorties
    }
    fn new_output(&mut self, _: &Connection, _: &QueueHandle<Self>, sortie: WlOutput) {
        self.tendre(&sortie);
    }
    fn update_output(&mut self, _: &Connection, _: &QueueHandle<Self>, sortie: WlOutput) {
        let info = self.sorties.info(&sortie);
        let Some(i) = self.toiles.iter().position(|t| t.sortie == sortie) else { return };
        if let Some(t) = self.toiles.get_mut(i) {
            t.retailler(points(info.as_ref(), t.logique));
        }
        self.demander(i);
    }
    fn output_destroyed(&mut self, _: &Connection, _: &QueueHandle<Self>, sortie: WlOutput) {
        // Débranché en pleine vague, il devait encore donner l'image du verrou aux autres écrans.
        let restait = self.toiles.iter_mut().find(|t| t.sortie == sortie).and_then(|t| t.a_retenir.take());
        self.toiles.retain(|t| t.sortie != sortie);
        if let Some((tour, ciel)) = restait {
            self.retenir_a_part(tour, ciel);
        }
    }
}

impl Toile {
    /// Un écran d'une autre taille repart d'images neuves.
    fn retailler(&mut self, points: (u32, u32)) {
        if points != self.points {
            self.points = points;
            self.pool = None;
            self.scene = None;
            self.dormir();
        }
    }
}

impl LayerShellHandler for Monde {
    fn closed(&mut self, _: &Connection, _: &QueueHandle<Self>, layer: &LayerSurface) {
        self.toiles.retain(|t| &t.layer != layer);
    }
    fn configure(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        layer: &LayerSurface,
        voulu: LayerSurfaceConfigure,
        _: u32,
    ) {
        let Some(i) = self.toiles.iter().position(|t| &t.layer == layer) else { return };
        if let Some(t) = self.toiles.get_mut(i) {
            t.logique = voulu.new_size;
            t.retailler(points(self.sorties.info(&t.sortie).as_ref(), voulu.new_size));
            // Jamais de gris : la couleur du thème attend le décor.
            let nuit = if sombre() { Ambiance::Nuit } else { Ambiance::Jour };
            let [r, v, b] = palette(nuit, Contraste::Normal).fond.rvb();
            let unie = u32::from_be_bytes([255, r, v, b]).to_ne_bytes();
            if t.scene.is_none()
                && let Err(e) = t.montrer(&self.shm, &self.qh, |toile| toile.as_chunks_mut().0.fill(unie))
            {
                crate::journal(&format!("la couleur de départ manque : {e}"));
            }
        }
        self.demander(i);
    }
}

impl SeatHandler for Monde {
    fn seat_state(&mut self) -> &mut SeatState {
        &mut self.sieges
    }
    fn new_seat(&mut self, _: &Connection, _: &QueueHandle<Self>, _: WlSeat) {}
    fn new_capability(
        &mut self,
        _: &Connection,
        qh: &QueueHandle<Self>,
        siege: WlSeat,
        capacite: Capability,
    ) {
        if capacite == Capability::Pointer && self.pointeur.is_none() {
            self.pointeur = self.sieges.get_pointer(qh, &siege).ok().map(|p| {
                let forme = self.formes.as_ref().map(|f| f.get_shape_device(&p, qh));
                (p, forme)
            });
        }
    }
    fn remove_capability(&mut self, _: &Connection, _: &QueueHandle<Self>, _: WlSeat, capacite: Capability) {
        if capacite == Capability::Pointer
            && let Some((p, forme)) = self.pointeur.take()
        {
            if let Some(f) = forme {
                f.destroy();
            }
            p.release();
        }
    }
    fn remove_seat(&mut self, _: &Connection, _: &QueueHandle<Self>, _: WlSeat) {}
}

impl PointerHandler for Monde {
    fn pointer_frame(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        _: &WlPointer,
        evenements: &[PointerEvent],
    ) {
        for e in evenements {
            let Some(i) = self.indice(&e.surface) else { continue };
            let Some(t) = self.toiles.get_mut(i) else { continue };
            let place = t.vers_l_image(e.position);
            let Some(scene) = t.scene.as_mut() else { continue };
            // Sans mouvement, rien ne s'attrape : la main ne le promet pas.
            let dessous = t
                .couches
                .as_ref()
                .filter(|_| scene.mouvements == Mouvements::Vivants)
                .and_then(|c| c.sous(place.0, place.1, &scene.places()));
            let mut forme = None;
            match e.kind {
                PointerEventKind::Enter { serial } => {
                    scene.pointer(Some(place));
                    forme = Some((serial, Shape::Default));
                }
                PointerEventKind::Motion { .. } => scene.pointer(Some(place)),
                PointerEventKind::Leave { .. } => {
                    scene.lacher();
                    scene.pointer(None);
                }
                PointerEventKind::Press { button: BTN_LEFT, serial, .. } => {
                    if let Some(k) = dessous {
                        scene.prendre(k, place);
                        forme = Some((serial, Shape::Grabbing));
                    }
                }
                PointerEventKind::Release { button: BTN_LEFT, serial, .. } if scene.tient() => {
                    scene.lacher();
                    forme = Some((serial, Shape::Default));
                }
                _ => {}
            }
            // La main tient la pièce : elle bouge même quand son ressort est posé.
            if t.scene.as_ref().is_some_and(|s| !s.au_repos() || s.tient()) {
                self.reveiller(i);
            }
            if let Some((serie, forme)) = forme {
                self.curseur(serie, forme);
            }
        }
    }
}

impl ToplevelInfoHandler for Monde {
    #[allow(clippy::expect_used, reason = "n'est appelé que si la liste existe : c'est elle qui l'appelle")]
    fn toplevel_info_state(&mut self) -> &mut ToplevelInfoState {
        self.fenetres.as_mut().expect("la liste des fenêtres")
    }
    fn new_toplevel(&mut self, _: &Connection, _: &QueueHandle<Self>, f: &ExtForeignToplevelHandleV1) {
        self.fenetre_bougee(f);
    }
    fn update_toplevel(&mut self, _: &Connection, _: &QueueHandle<Self>, f: &ExtForeignToplevelHandleV1) {
        self.fenetre_bougee(f);
    }
    fn toplevel_closed(&mut self, _: &Connection, _: &QueueHandle<Self>, f: &ExtForeignToplevelHandleV1) {
        self.vues_fenetres.retain(|(g, ..)| g != f);
    }
}

impl ShmHandler for Monde {
    fn shm_state(&mut self) -> &mut Shm {
        &mut self.shm
    }
}

impl ProvidesRegistryState for Monde {
    fn registry(&mut self) -> &mut RegistryState {
        &mut self.registre
    }
    registry_handlers!(OutputState, SeatState);
}

impl AsMut<SimpleGlobal<WpViewporter, 1>> for Monde {
    fn as_mut(&mut self) -> &mut SimpleGlobal<WpViewporter, 1> {
        &mut self.vues
    }
}

delegate_compositor!(Monde);
delegate_output!(Monde);
delegate_layer!(Monde);
delegate_seat!(Monde);
delegate_pointer!(Monde);
delegate_shm!(Monde);
delegate_registry!(Monde);
delegate_simple!(Monde, WpViewporter, 1);
delegate_toplevel_info!(Monde);
delegate_noop!(Monde: ignore WpViewport);
delegate_noop!(Monde: ignore CosmicSessionLockLayerManagerV1);

#[cfg(test)]
#[allow(clippy::unwrap_used, reason = "essais")]
mod essais {
    use super::*;

    /// GOU-027 : l'écran de verrouillage était gris depuis que `cosmic-bg` ne tient plus cette liste.
    #[test]
    fn l_ecran_de_verrouillage_trouve_l_image_de_chaque_ecran() {
        let racine = std::env::temp_dir().join(format!("abib-verrou-{}", std::process::id()));
        let etat = racine.join("abib/fond");
        std::fs::create_dir_all(&etat).unwrap();
        let image = etat.join("abib-jour-soufre.jpg");
        tenir_le_verrou(&["eDP-1".into(), "DP-2".into()], &image, &etat).unwrap();
        let lu = std::fs::read_to_string(racine.join("cosmic/com.system76.CosmicBackground/v1/wallpapers"))
            .unwrap();
        let i = image.display();
        assert_eq!(lu, format!("[(\"eDP-1\", Path(\"{i}\")), (\"DP-2\", Path(\"{i}\"))]"));
        std::fs::remove_dir_all(racine).unwrap();
    }

    /// GOU-027 : l'image d'une heure passée arrivait après la pièce posée, et prenait sa place.
    #[test]
    fn une_image_se_garde_a_la_fois_et_la_derniere_demandee_gagne() {
        let garde = Garde::default();
        let ecrit = Mutex::new(Vec::new());
        let ici = std::sync::atomic::AtomicBool::new(false);
        let [un, deux, trois] = [1, 2, 3].map(|n| (n, garde.demander()));
        std::thread::scope(|s| {
            for (n, tour) in [trois, un, deux] {
                let (ecrit, ici) = (&ecrit, &ici);
                s.spawn(move || {
                    tour.passer(|| {
                        assert!(!ici.swap(true, Ordering::SeqCst), "deux à la fois");
                        std::thread::sleep(Duration::from_millis(20));
                        ecrit.lock().unwrap().push(n);
                        ici.store(false, Ordering::SeqCst);
                    });
                });
            }
        });
        assert_eq!(*ecrit.lock().unwrap(), [3]);
    }

    /// GOU-018 : `cosmic-bg` tombé restait « là » pour toujours, et l'écran sans fond.
    #[test]
    fn la_fin_d_un_enfant_se_voit_sans_le_ramasser() {
        let mut enfant = Command::new("/bin/sleep").arg("0.2").spawn().unwrap();
        assert!(enfant.try_wait().unwrap().is_none());
        attendre_la_fin(rustix::process::Pid::from_child(&enfant));
        assert!(enfant.try_wait().unwrap().is_some_and(|s| s.success()), "encore à ramasser");
    }
}
