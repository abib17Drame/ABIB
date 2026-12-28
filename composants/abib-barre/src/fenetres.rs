// SPDX-License-Identifier: GPL-3.0-or-later
//! Les fenêtres ouvertes, lues sur une connexion Wayland à part.
use cctk::cosmic_protocols::toplevel_info::v1::client::zcosmic_toplevel_handle_v1::{
    State, ZcosmicToplevelHandleV1,
};
use cctk::cosmic_protocols::toplevel_management::v1::client::zcosmic_toplevel_manager_v1::{
    ZcosmicToplelevelManagementCapabilitiesV1, ZcosmicToplevelManagerV1,
};
use cctk::sctk::output::{OutputHandler, OutputState};
use cctk::sctk::registry::{ProvidesRegistryState, RegistryState};
use cctk::sctk::seat::{Capability, SeatHandler, SeatState};
use cctk::toplevel_info::{ToplevelInfoHandler, ToplevelInfoState};
use cctk::toplevel_management::{ToplevelManagerHandler, ToplevelManagerState};
use cctk::wayland_client::globals::registry_queue_init;
use cctk::wayland_client::protocol::{wl_output::WlOutput, wl_seat::WlSeat};
use cctk::wayland_client::{Connection, QueueHandle, WEnum};
use cctk::wayland_protocols::ext::foreign_toplevel_list::v1::client::ext_foreign_toplevel_handle_v1::ExtForeignToplevelHandleV1;
use cosmic::cctk;

#[derive(Clone, Debug)]
pub struct Fenetre {
    pub application: String,
    pub titre: String,
    pub active: bool,
    pub reduite: bool,
    /// Le nom du protocole des captures, et les écrans où elle est.
    pub identifiant: String,
    pub ecrans: Vec<String>,
    poignee: Option<ZcosmicToplevelHandleV1>,
}

/// Le titre d'une fenêtre, avec le nom qu'ABIB donne à l'application. Celles du bureau y écrivent la marque de leur auteur.
pub fn titre_d_ici(titre: &str, nom: &str) -> String {
    const MARQUE: &str = "COSMIC";
    let (debut, fin) = titre.rsplit_once(" — ").map_or((None, titre), |(d, f)| (Some(d), f));
    match debut {
        _ if !fin.contains(MARQUE) => titre.to_owned(),
        Some(debut) if !debut.trim().is_empty() => debut.to_owned(),
        _ => nom.to_owned(),
    }
}

/// De quoi agir sur une fenêtre depuis un autre fil.
#[derive(Clone, Debug)]
pub struct Gestes {
    connexion: Connection,
    gestion: Option<ZcosmicToplevelManagerV1>,
    siege: Option<WlSeat>,
}

impl Gestes {
    pub fn activer(&self, fenetre: &Fenetre) {
        if let (Some(gestion), Some(siege), Some(poignee)) = (&self.gestion, &self.siege, &fenetre.poignee) {
            gestion.activate(poignee, siege);
            self.partir();
        }
    }

    pub fn reduire(&self, fenetre: &Fenetre) {
        if let (Some(gestion), Some(poignee)) = (&self.gestion, &fenetre.poignee) {
            gestion.set_minimized(poignee);
            self.partir();
        }
    }

    /// L'application peut encore demander d'enregistrer : c'est une demande, pas un arrêt.
    pub fn fermer(&self, fenetre: &Fenetre) {
        if let (Some(gestion), Some(poignee)) = (&self.gestion, &fenetre.poignee) {
            gestion.close(poignee);
            self.partir();
        }
    }

    fn partir(&self) {
        if let Err(erreur) = self.connexion.flush() {
            eprintln!("ordre perdu : {erreur}");
        }
    }
}

struct Etat {
    ecrans: OutputState,
    sieges: SeatState,
    registre: RegistryState,
    infos: ToplevelInfoState,
    gestion: Option<ToplevelManagerState>,
    change: bool,
}

impl ProvidesRegistryState for Etat {
    fn registry(&mut self) -> &mut RegistryState {
        &mut self.registre
    }
    cctk::sctk::registry_handlers!(OutputState, SeatState);
}

impl OutputHandler for Etat {
    fn output_state(&mut self) -> &mut OutputState {
        &mut self.ecrans
    }
    fn new_output(&mut self, _: &Connection, _: &QueueHandle<Self>, _: WlOutput) {}
    fn update_output(&mut self, _: &Connection, _: &QueueHandle<Self>, _: WlOutput) {}
    fn output_destroyed(&mut self, _: &Connection, _: &QueueHandle<Self>, _: WlOutput) {}
}

impl SeatHandler for Etat {
    fn seat_state(&mut self) -> &mut SeatState {
        &mut self.sieges
    }
    fn new_seat(&mut self, _: &Connection, _: &QueueHandle<Self>, _: WlSeat) {}
    fn new_capability(&mut self, _: &Connection, _: &QueueHandle<Self>, _: WlSeat, _: Capability) {}
    fn remove_capability(&mut self, _: &Connection, _: &QueueHandle<Self>, _: WlSeat, _: Capability) {}
    fn remove_seat(&mut self, _: &Connection, _: &QueueHandle<Self>, _: WlSeat) {}
}

impl ToplevelInfoHandler for Etat {
    fn toplevel_info_state(&mut self) -> &mut ToplevelInfoState {
        &mut self.infos
    }
    fn new_toplevel(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &ExtForeignToplevelHandleV1) {
        self.change = true;
    }
    fn update_toplevel(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &ExtForeignToplevelHandleV1) {
        self.change = true;
    }
    fn toplevel_closed(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &ExtForeignToplevelHandleV1) {
        self.change = true;
    }
}

impl ToplevelManagerHandler for Etat {
    fn toplevel_manager_state(&mut self) -> &mut ToplevelManagerState {
        self.gestion.as_mut().expect("l'événement vient du gestionnaire")
    }
    fn capabilities(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        _: Vec<WEnum<ZcosmicToplelevelManagementCapabilitiesV1>>,
    ) {
    }
}

cctk::sctk::delegate_output!(Etat);
cctk::sctk::delegate_seat!(Etat);
cctk::sctk::delegate_registry!(Etat);
cctk::delegate_toplevel_info!(Etat);
cctk::delegate_toplevel_manager!(Etat);

impl Etat {
    fn liste(&self) -> Vec<Fenetre> {
        self.infos
            .toplevels()
            .map(|t| Fenetre {
                application: t.app_id.clone(),
                titre: t.title.clone(),
                active: t.state.contains(&State::Activated),
                reduite: t.state.contains(&State::Minimized),
                identifiant: t.identifier.clone(),
                ecrans: t.output.iter().filter_map(|e| self.ecrans.info(e)?.name).collect(),
                poignee: t.cosmic_toplevel.clone(),
            })
            .collect()
    }
}

/// Bloque son fil. S'arrête sans bruit si le compositeur ne donne pas la liste des fenêtres.
pub fn suivre(mut dire: impl FnMut(Vec<Fenetre>, Gestes)) -> Result<(), Box<dyn std::error::Error>> {
    let connexion = Connection::connect_to_env()?;
    let (globaux, mut file) = registry_queue_init(&connexion)?;
    let poignee = file.handle();
    let registre = RegistryState::new(&globaux);
    let infos = ToplevelInfoState::try_new(&registre, &poignee).ok_or("pas de liste de fenêtres")?;
    let mut etat = Etat {
        ecrans: OutputState::new(&globaux, &poignee),
        sieges: SeatState::new(&globaux, &poignee),
        gestion: ToplevelManagerState::try_new(&registre, &poignee),
        infos,
        registre,
        // Même vide, la première liste se dit : « aucune fenêtre » n'est pas « je ne sais pas ».
        change: true,
    };
    file.roundtrip(&mut etat)?;
    file.roundtrip(&mut etat)?;
    loop {
        if std::mem::take(&mut etat.change) {
            let gestes = Gestes {
                connexion: connexion.clone(),
                gestion: etat.gestion.as_ref().map(|g| g.manager.clone()),
                siege: etat.sieges.seats().next(),
            };
            dire(etat.liste(), gestes);
        }
        file.blocking_dispatch(&mut etat)?;
    }
}

#[cfg(test)]
mod essais {
    use super::titre_d_ici;

    #[test]
    fn un_titre_ne_montre_pas_la_marque_du_bureau() {
        for (titre, attendu) in [
            ("essai@abib:~ — Terminal COSMIC", "essai@abib:~"),
            ("COSMIC Terminal", "Terminal"),
            (" — Terminal COSMIC", "Terminal"),
            ("Budget — LibreOffice Calc", "Budget — LibreOffice Calc"),
            // Un document garde son nom, même s'il parle de COSMIC.
            ("COSMIC, essai.odt — LibreOffice Writer", "COSMIC, essai.odt — LibreOffice Writer"),
        ] {
            assert_eq!(titre_d_ici(titre, "Terminal"), attendu);
        }
    }
}
