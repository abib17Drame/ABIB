// SPDX-License-Identifier: GPL-3.0-or-later
//! Le clavier de la Recherche, sur son propre fil et sa propre connexion Wayland.
//!
//! Il prend la main dès l'ordre reçu, avant que la Barre dessine quoi que ce soit : les lettres tapées pendant ce
//! temps attendent dans la file au lieu de partir à la fenêtre d'avant (REC-001).
use std::time::{Duration, Instant};

use cctk::cosmic_protocols::keyboard_layout::v1::client::zcosmic_keyboard_layout_v1::ZcosmicKeyboardLayoutV1;
use cctk::keyboard_layout::{KeyboardLayoutHandler, KeyboardLayoutState};
use cctk::sctk::compositor::{CompositorHandler, CompositorState, Region};
use cctk::sctk::output::{OutputHandler, OutputState};
use cctk::sctk::reexports::calloop::channel::{Channel, Event};
use cctk::sctk::reexports::calloop::{EventLoop, LoopHandle};
use cctk::sctk::reexports::calloop_wayland_source::WaylandSource;
use cctk::sctk::registry::{ProvidesRegistryState, RegistryState};
use cctk::sctk::seat::keyboard::{KeyEvent, KeyboardHandler, Keymap, Keysym, Modifiers, RawModifiers};
use cctk::sctk::seat::{Capability, SeatHandler, SeatState};
use cctk::sctk::shell::WaylandSurface;
use cctk::sctk::shell::wlr_layer::{
    Anchor, KeyboardInteractivity, Layer, LayerShell, LayerShellHandler, LayerSurface, LayerSurfaceConfigure,
};
use cctk::sctk::shm::{Shm, ShmHandler, slot::SlotPool};
use cctk::wayland_client::globals::registry_queue_init;
use cctk::wayland_client::protocol::{
    wl_keyboard::WlKeyboard, wl_output::Transform, wl_output::WlOutput, wl_seat::WlSeat, wl_shm::Format,
    wl_surface::WlSurface,
};
use cctk::wayland_client::{Connection, QueueHandle};
use cosmic::cctk;
use xkbcommon::xkb;

use crate::carte::{self, Carte};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Frappe {
    Echap,
    Valider,
    Haut,
    Bas,
    Gauche,
    Droite,
    Suivant,
    Precedent,
    Effacer,
    /// `Maj+Entrée` : pour un moment (ECH-001).
    Moment,
    Texte(String),
}

#[derive(Debug)]
pub enum Commande {
    Ordre(String),
    Prendre,
    Rendre,
}

#[derive(Clone, Debug)]
pub enum Nouvelle {
    Ordre(String),
    Frappe(Frappe),
    Tenu(bool),
    /// L'agencement ou les touches tenues ont changé.
    Carte(Box<Carte>),
    /// Le nom Linux de l'agencement qui vient de devenir actif (SAI-006).
    Agencement(String),
}

pub const ORDRES_QUI_OUVRENT: [&str; 11] = [
    "basculer",
    "reglages",
    "agenda",
    "arret",
    "fil",
    "fil-systeme",
    "echeances",
    "avis",
    "raccourcis",
    "capture",
    "copies",
];

struct Clavier {
    registre: RegistryState,
    ecrans: OutputState,
    sieges: SeatState,
    compositeur: CompositorState,
    couches: LayerShell,
    memoire: Shm,
    reserve: SlotPool,
    poignee: QueueHandle<Self>,
    boucle: LoopHandle<'static, Self>,
    clavier: Option<WlKeyboard>,
    /// Un pixel transparent : cosmic-comp 1.12 n'accorde le clavier qu'à une surface qui naît en le demandant.
    surface: Option<LayerSurface>,
    demande: Option<Instant>,
    maj: bool,
    agencements: KeyboardLayoutState,
    agencement: Option<xkb::Keymap>,
    tenues: u32,
    groupe: u32,
    /// Le dernier nom dit. Vide au démarrage : personne n'a rien changé.
    nom: String,
    dire: Box<dyn FnMut(Nouvelle)>,
}

fn frappe(touche: Keysym, texte: Option<String>) -> Option<Frappe> {
    Some(match touche {
        Keysym::Escape => Frappe::Echap,
        Keysym::Return | Keysym::KP_Enter => Frappe::Valider,
        Keysym::Up | Keysym::KP_Up => Frappe::Haut,
        Keysym::Down | Keysym::KP_Down => Frappe::Bas,
        Keysym::Left | Keysym::KP_Left => Frappe::Gauche,
        Keysym::Right | Keysym::KP_Right => Frappe::Droite,
        Keysym::Tab => Frappe::Suivant,
        Keysym::ISO_Left_Tab => Frappe::Precedent,
        Keysym::BackSpace | Keysym::Delete => Frappe::Effacer,
        _ => Frappe::Texte(texte.filter(|t| !t.chars().all(char::is_control))?),
    })
}

impl Clavier {
    fn prendre(&mut self) {
        if self.surface.is_some() {
            return;
        }
        self.demande = Some(Instant::now());
        let surface = self.compositeur.create_surface(&self.poignee);
        let couche =
            self.couches.create_layer_surface(&self.poignee, surface, Layer::Top, Some("abib-clavier"), None);
        couche.set_anchor(Anchor::BOTTOM);
        couche.set_size(1, 1);
        couche.set_exclusive_zone(-1);
        couche.set_keyboard_interactivity(KeyboardInteractivity::Exclusive);
        // Aucune zone de souris : le pixel ne doit pas voler un clic.
        if let Ok(vide) = Region::new(&self.compositeur) {
            couche.set_input_region(Some(vide.wl_region()));
        }
        couche.commit();
        self.surface = Some(couche);
    }

    fn est_a_nous(&self, surface: &WlSurface) -> bool {
        self.surface.as_ref().is_some_and(|s| s.wl_surface() == surface)
    }

    fn recevoir(&mut self, commande: Commande) {
        match commande {
            Commande::Ordre(ordre) => {
                if ORDRES_QUI_OUVRENT.contains(&ordre.as_str()) {
                    self.prendre();
                }
                (self.dire)(Nouvelle::Ordre(ordre));
            }
            Commande::Prendre => self.prendre(),
            Commande::Rendre => self.surface = None,
        }
    }

    fn cartographier(&mut self) {
        if let (Some(a), Some(_)) = (&self.agencement, &self.surface) {
            let carte = carte::lire(a, self.tenues, self.groupe);
            (self.dire)(Nouvelle::Carte(Box::new(carte)));
        }
    }

    fn activer(&mut self, groupe: u32) {
        self.groupe = groupe;
        let Some(a) = &self.agencement else { return };
        let nom = a.layout_get_name(groupe).to_owned();
        if nom != self.nom && !std::mem::replace(&mut self.nom, nom.clone()).is_empty() {
            (self.dire)(Nouvelle::Agencement(nom));
        }
    }

    fn frapper(&mut self, touche: KeyEvent) {
        if self.maj && matches!(touche.keysym, Keysym::Return | Keysym::KP_Enter) {
            (self.dire)(Nouvelle::Frappe(Frappe::Moment));
        } else if let Some(frappe) = frappe(touche.keysym, touche.utf8) {
            (self.dire)(Nouvelle::Frappe(frappe));
        }
    }
}

impl KeyboardHandler for Clavier {
    fn enter(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        _: &WlKeyboard,
        surface: &WlSurface,
        _: u32,
        _: &[u32],
        _: &[Keysym],
    ) {
        if self.est_a_nous(surface) {
            if let Some(debut) = self.demande.take() {
                // L'heure sert à l'épreuve : elle la compare à celle des touches (REC-001).
                let heure = std::time::UNIX_EPOCH.elapsed().unwrap_or_default().as_secs_f64();
                println!("clavier_ms {:.1} a {heure:.4}", debut.elapsed().as_secs_f64() * 1000.0);
            }
            (self.dire)(Nouvelle::Tenu(true));
            self.cartographier();
        }
    }
    fn leave(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &WlKeyboard, surface: &WlSurface, _: u32) {
        if self.est_a_nous(surface) {
            (self.dire)(Nouvelle::Tenu(false));
        }
    }
    fn press_key(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &WlKeyboard, _: u32, touche: KeyEvent) {
        self.frapper(touche);
    }
    fn repeat_key(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        _: &WlKeyboard,
        _: u32,
        touche: KeyEvent,
    ) {
        self.frapper(touche);
    }
    fn release_key(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &WlKeyboard, _: u32, _: KeyEvent) {}
    fn update_modifiers(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        _: &WlKeyboard,
        _: u32,
        touches: Modifiers,
        brutes: RawModifiers,
        groupe: u32,
    ) {
        self.maj = touches.shift;
        self.tenues = brutes.depressed | brutes.latched | brutes.locked;
        self.activer(groupe);
        self.cartographier();
    }
    fn update_keymap(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &WlKeyboard, neuf: Keymap<'_>) {
        let contexte = xkb::Context::new(xkb::CONTEXT_NO_FLAGS);
        let (format, rien) = (xkb::KEYMAP_FORMAT_TEXT_V1, xkb::KEYMAP_COMPILE_NO_FLAGS);
        self.agencement = xkb::Keymap::new_from_string(&contexte, neuf.as_string(), format, rien);
        self.activer(self.groupe);
        self.cartographier();
    }
}

impl KeyboardLayoutHandler for Clavier {
    fn group(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        _: &WlKeyboard,
        _: &ZcosmicKeyboardLayoutV1,
        groupe: u32,
    ) {
        self.activer(groupe);
    }
}

impl SeatHandler for Clavier {
    fn seat_state(&mut self) -> &mut SeatState {
        &mut self.sieges
    }
    fn new_seat(&mut self, _: &Connection, _: &QueueHandle<Self>, _: WlSeat) {}
    fn new_capability(
        &mut self,
        _: &Connection,
        poignee: &QueueHandle<Self>,
        siege: WlSeat,
        quoi: Capability,
    ) {
        if quoi == Capability::Keyboard && self.clavier.is_none() {
            let repetition = Box::new(|etat: &mut Self, _: &WlKeyboard, touche| etat.frapper(touche));
            match self.sieges.get_keyboard_with_repeat(poignee, &siege, None, self.boucle.clone(), repetition)
            {
                Ok(clavier) => {
                    // Le compositeur dit l'agencement actif même quand la Barre n'a pas le clavier.
                    let _ = self.agencements.get_keyboard_layout(&clavier, poignee);
                    self.clavier = Some(clavier);
                }
                Err(erreur) => eprintln!("clavier refusé : {erreur}"),
            }
        }
    }
    fn remove_capability(&mut self, _: &Connection, _: &QueueHandle<Self>, _: WlSeat, quoi: Capability) {
        if quoi == Capability::Keyboard
            && let Some(clavier) = self.clavier.take()
        {
            clavier.release();
        }
    }
    fn remove_seat(&mut self, _: &Connection, _: &QueueHandle<Self>, _: WlSeat) {}
}

impl LayerShellHandler for Clavier {
    fn closed(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &LayerSurface) {
        self.surface = None;
        (self.dire)(Nouvelle::Tenu(false));
    }
    fn configure(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        couche: &LayerSurface,
        _: LayerSurfaceConfigure,
        _: u32,
    ) {
        match self.reserve.create_buffer(1, 1, 4, Format::Argb8888) {
            Ok((image, pixel)) => {
                pixel.fill(0);
                if image.attach_to(couche.wl_surface()).is_ok() {
                    couche.commit();
                }
            }
            Err(erreur) => eprintln!("clavier sans surface : {erreur}"),
        }
    }
}

impl CompositorHandler for Clavier {
    fn scale_factor_changed(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &WlSurface, _: i32) {}
    fn transform_changed(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &WlSurface, _: Transform) {}
    fn frame(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &WlSurface, _: u32) {}
    fn surface_enter(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &WlSurface, _: &WlOutput) {}
    fn surface_leave(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &WlSurface, _: &WlOutput) {}
}

impl OutputHandler for Clavier {
    fn output_state(&mut self) -> &mut OutputState {
        &mut self.ecrans
    }
    fn new_output(&mut self, _: &Connection, _: &QueueHandle<Self>, _: WlOutput) {}
    fn update_output(&mut self, _: &Connection, _: &QueueHandle<Self>, _: WlOutput) {}
    fn output_destroyed(&mut self, _: &Connection, _: &QueueHandle<Self>, _: WlOutput) {}
}

impl ShmHandler for Clavier {
    fn shm_state(&mut self) -> &mut Shm {
        &mut self.memoire
    }
}

impl ProvidesRegistryState for Clavier {
    fn registry(&mut self) -> &mut RegistryState {
        &mut self.registre
    }
    cctk::sctk::registry_handlers!(OutputState, SeatState);
}

cctk::sctk::delegate_compositor!(Clavier);
cctk::sctk::delegate_keyboard!(Clavier);
cctk::delegate_keyboard_layout!(Clavier);
cctk::sctk::delegate_layer!(Clavier);
cctk::sctk::delegate_output!(Clavier);
cctk::sctk::delegate_registry!(Clavier);
cctk::sctk::delegate_seat!(Clavier);
cctk::sctk::delegate_shm!(Clavier);

/// Bloque son fil.
pub fn tenir(
    commandes: Channel<Commande>,
    dire: impl FnMut(Nouvelle) + 'static,
) -> Result<(), Box<dyn std::error::Error>> {
    let connexion = Connection::connect_to_env()?;
    let (globaux, file) = registry_queue_init(&connexion)?;
    let poignee = file.handle();
    let mut boucle: EventLoop<'static, Clavier> = EventLoop::try_new()?;
    WaylandSource::new(connexion, file).insert(boucle.handle())?;
    boucle
        .handle()
        .insert_source(commandes, |evenement, (), etat: &mut Clavier| {
            if let Event::Msg(commande) = evenement {
                etat.recevoir(commande);
            }
        })
        .map_err(|erreur| erreur.error)?;
    let memoire = Shm::bind(&globaux, &poignee)?;
    let registre = RegistryState::new(&globaux);
    let mut etat = Clavier {
        agencements: KeyboardLayoutState::new(&registre, &poignee),
        registre,
        ecrans: OutputState::new(&globaux, &poignee),
        sieges: SeatState::new(&globaux, &poignee),
        compositeur: CompositorState::bind(&globaux, &poignee)?,
        couches: LayerShell::bind(&globaux, &poignee)?,
        reserve: SlotPool::new(256, &memoire)?,
        memoire,
        boucle: boucle.handle(),
        poignee,
        clavier: None,
        surface: None,
        demande: None,
        maj: false,
        agencement: None,
        tenues: 0,
        groupe: 0,
        nom: String::new(),
        dire: Box::new(dire),
    };
    loop {
        boucle.dispatch(None::<Duration>, &mut etat)?;
    }
}

#[cfg(test)]
mod essais {
    use super::*;

    #[test]
    fn une_touche_muette_n_ecrit_rien_et_un_accent_compose_passe() {
        assert_eq!(frappe(Keysym::Shift_L, None), None);
        assert_eq!(frappe(Keysym::Tab, Some("\t".into())), Some(Frappe::Suivant));
        assert_eq!(frappe(Keysym::Delete, Some("\u{7f}".into())), Some(Frappe::Effacer));
        assert_eq!(frappe(Keysym::ecircumflex, Some("ê".into())), Some(Frappe::Texte("ê".into())));
        assert_eq!(frappe(Keysym::KP_Enter, Some("\r".into())), Some(Frappe::Valider));
    }
}
