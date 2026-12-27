// SPDX-License-Identifier: GPL-3.0-or-later
//! Attend que la personne ne touche plus à rien, avant de prendre son clavier (INT-006, ADR-067).
use std::time::Duration;

use cosmic::cctk::wayland_client::globals::{GlobalListContents, registry_queue_init};
use cosmic::cctk::wayland_client::protocol::{wl_registry::WlRegistry, wl_seat::WlSeat};
use cosmic::cctk::wayland_client::{Connection, Dispatch, EventQueue, QueueHandle, delegate_noop};
use cosmic::cctk::wayland_protocols::ext::idle_notify::v1::client::ext_idle_notification_v1::{
    Event, ExtIdleNotificationV1,
};
use cosmic::cctk::wayland_protocols::ext::idle_notify::v1::client::ext_idle_notifier_v1::ExtIdleNotifierV1;

/// Plus long que la pause entre deux mots.
const SILENCE: Duration = Duration::from_millis(1200);

struct Calme(bool);

impl Dispatch<ExtIdleNotificationV1, ()> for Calme {
    fn event(
        calme: &mut Self,
        _: &ExtIdleNotificationV1,
        evenement: Event,
        (): &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        calme.0 |= matches!(evenement, Event::Idled);
    }
}

impl Dispatch<WlRegistry, GlobalListContents> for Calme {
    fn event(
        _: &mut Self,
        _: &WlRegistry,
        _: cosmic::cctk::wayland_client::protocol::wl_registry::Event,
        _: &GlobalListContents,
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}

delegate_noop!(Calme: ignore WlSeat);
delegate_noop!(Calme: ExtIdleNotifierV1);

/// Bloque son fil. Sans réponse du compositeur, attend le même temps et rend la main : la question doit rester
/// accessible au clavier (C8).
pub(crate) fn attendre() {
    if ecouter().is_none() {
        std::thread::sleep(SILENCE);
    }
}

fn ecouter() -> Option<()> {
    let liaison = Connection::connect_to_env().ok()?;
    let (globaux, mut file): (_, EventQueue<Calme>) = registry_queue_init(&liaison).ok()?;
    let main = file.handle();
    let siege: WlSeat = globaux.bind(&main, 1..=1, ()).ok()?;
    let guet: ExtIdleNotifierV1 = globaux.bind(&main, 1..=2, ()).ok()?;
    let temps = u32::try_from(SILENCE.as_millis()).ok()?;
    // Le second ne tient pas compte d'un film qui garde l'écran allumé : seuls les gestes comptent.
    let _avis = if cosmic::cctk::wayland_client::Proxy::version(&guet) >= 2 {
        guet.get_input_idle_notification(temps, &siege, &main, ())
    } else {
        guet.get_idle_notification(temps, &siege, &main, ())
    };
    let mut calme = Calme(false);
    while !calme.0 {
        file.blocking_dispatch(&mut calme).ok()?;
    }
    Some(())
}
