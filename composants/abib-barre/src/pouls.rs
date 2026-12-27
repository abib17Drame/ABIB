// SPDX-License-Identifier: GPL-3.0-or-later
//! La preuve que l'écran répond, et pas seulement que des programmes existent (MAJ-014, SES-002).
//!
//! Un aller-retour avec le compositeur, puis un passage par la boucle de la Barre, puis un signe à systemd. Si l'un des
//! deux est bloqué, le signe ne part pas : systemd relance la Barre, et abib-majd ne compte pas la session pour tenue.
use std::os::unix::net::UnixDatagram;
use std::time::Duration;

use cosmic::cctk::wayland_client::globals::{GlobalListContents, registry_queue_init};
use cosmic::cctk::wayland_client::protocol::wl_registry::{Event, WlRegistry};
use cosmic::cctk::wayland_client::{Connection, Dispatch, EventQueue, QueueHandle};

/// Trois signes dans les 45 s que laisse l'unité.
const VIF: Duration = Duration::from_secs(12);
/// La minute qui prouve la session est passée : un réveil par minute suffit (BUR-009).
const LENT: Duration = Duration::from_secs(60);
const VIFS: u32 = 10;

struct Rien;

impl Dispatch<WlRegistry, GlobalListContents> for Rien {
    fn event(
        _: &mut Self,
        _: &WlRegistry,
        _: Event,
        _: &GlobalListContents,
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}

/// Bloque son fil. `battre` rend faux quand plus personne n'écoute.
pub fn tenir(mut battre: impl FnMut() -> bool) {
    let Ok(liaison) = Connection::connect_to_env() else { return };
    let Ok((_globaux, mut file)): Result<(_, EventQueue<Rien>), _> = registry_queue_init(&liaison) else {
        return;
    };
    for tour in 0_u32.. {
        // Le compositeur bloqué, ce fil l'est aussi : aucun signe ne part.
        if file.roundtrip(&mut Rien).is_err() || !battre() {
            return;
        }
        if tour == VIFS {
            dire("WATCHDOG_USEC=180000000");
        }
        std::thread::sleep(if tour < VIFS { VIF } else { LENT });
    }
}

/// Appelé par la boucle de la Barre, et par elle seule.
pub fn vivre() {
    dire("WATCHDOG=1");
}

fn dire(mot: &str) {
    if let Some(prise) = std::env::var_os("NOTIFY_SOCKET") {
        envoyer(&prise, mot);
    }
}

fn envoyer(prise: &std::ffi::OsStr, mot: &str) {
    use std::os::linux::net::SocketAddrExt;
    use std::os::unix::ffi::OsStrExt;
    use std::os::unix::net::SocketAddr;
    let adresse = match prise.as_bytes().strip_prefix(b"@") {
        Some(nom) => SocketAddr::from_abstract_name(nom),
        None => SocketAddr::from_pathname(prise),
    };
    let issue = adresse
        .and_then(|a| UnixDatagram::unbound().and_then(|p| p.send_to_addr(mot.as_bytes(), &a).map(drop)));
    if let Err(erreur) = issue {
        eprintln!("signe à systemd : {erreur}");
    }
}

#[cfg(test)]
mod essais {
    use super::*;

    #[test]
    fn le_signe_arrive_a_systemd() {
        let lieu = std::env::temp_dir().join(format!("abib-pouls-{}", std::process::id()));
        let _ = std::fs::remove_file(&lieu);
        let systemd = UnixDatagram::bind(&lieu).unwrap();
        envoyer(lieu.as_os_str(), "WATCHDOG=1");
        let mut lu = [0; 32];
        let n = systemd.recv(&mut lu).unwrap();
        assert_eq!(&lu[..n], b"WATCHDOG=1");
        std::fs::remove_file(lieu).unwrap();
    }

    /// L'unité et ce fichier disent le même délai : trois signes y tiennent.
    #[test]
    fn l_unite_attend_plus_longtemps_que_nos_pauses() {
        let unite = include_str!("../../../image/racine/usr/lib/systemd/user/abib-barre.service");
        assert!(unite.contains("WatchdogSec=45\n") && unite.contains("NotifyAccess=main\n"));
        assert!(VIF * 3 < Duration::from_secs(45) && LENT * 2 < Duration::from_secs(180));
    }
}
