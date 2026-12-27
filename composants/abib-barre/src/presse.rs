// SPDX-License-Identifier: GPL-3.0-or-later
//! Le guet du presse-papiers. Les genres et le texte viennent de la même offre : un secret ne passe pas pour la copie
//! d'après (SAI-010).
use std::collections::HashMap;
use std::io::Read;
use std::os::fd::AsFd;
use std::os::unix::net::UnixStream;
use std::time::{Duration, Instant};

use cctk::wayland_client::backend::ObjectId;
use cctk::wayland_client::globals::{GlobalListContents, registry_queue_init};
use cctk::wayland_client::protocol::{wl_registry::WlRegistry, wl_seat::WlSeat};
use cctk::wayland_client::{Connection, Dispatch, Proxy, QueueHandle, event_created_child};
use cctk::wayland_protocols::ext::data_control::v1::client::ext_data_control_device_v1::{
    self as appareil, ExtDataControlDeviceV1,
};
use cctk::wayland_protocols::ext::data_control::v1::client::ext_data_control_manager_v1::ExtDataControlManagerV1;
use cctk::wayland_protocols::ext::data_control::v1::client::ext_data_control_offer_v1::{
    self as offre, ExtDataControlOfferV1,
};
use cosmic::cctk;

/// Au-delà, c'est coupé.
const TAILLE: u64 = 65_536;
/// Une application qui ne donne pas sa copie n'arrête pas le guet.
const PATIENCE: Duration = Duration::from_secs(1);
/// Du meilleur au moins bon.
const TEXTES: [&str; 5] = ["text/plain;charset=utf-8", "UTF8_STRING", "text/plain", "TEXT", "STRING"];
/// Ce que posent les gestionnaires de mots de passe.
const SECRETS: [&str; 3] = ["passwordmanagerhint", "x-secret", "concealed"];

/// Le genre à demander. Rien pour un secret, ni pour ce qui n'est pas du texte.
pub fn genre(genres: &[String]) -> Option<&'static str> {
    let secret = |g: &String| SECRETS.iter().any(|s| g.to_lowercase().contains(s));
    if genres.iter().any(secret) {
        return None;
    }
    TEXTES.into_iter().find(|t| genres.iter().any(|g| g.eq_ignore_ascii_case(t)))
}

struct Guet<F> {
    genres: HashMap<ObjectId, Vec<String>>,
    /// Rend faux quand le guet n'a plus lieu d'être.
    dire: F,
    veut: bool,
    fini: bool,
    connexion: Connection,
}

/// Lit une copie, sans dépasser la taille ni la patience.
fn lire(mut prise: impl Read, limite: Instant) -> Option<Vec<u8>> {
    let (mut lu, mut bout) = (Vec::new(), [0_u8; 4096]);
    loop {
        let n = prise.read(&mut bout).ok()?;
        lu.extend_from_slice(bout.get(..n)?);
        let plein = u64::try_from(lu.len()).unwrap_or(u64::MAX) >= TAILLE;
        if n == 0 || plein {
            lu.truncate(usize::try_from(TAILLE).unwrap_or(usize::MAX));
            return Some(lu);
        }
        if Instant::now() > limite {
            return None;
        }
    }
}

impl<F: FnMut(Option<String>) -> bool> Guet<F> {
    fn copie(&self, offre: &ExtDataControlOfferV1) -> Option<String> {
        let genre = genre(self.genres.get(&offre.id())?)?;
        let (ici, la) = UnixStream::pair().ok()?;
        ici.set_read_timeout(Some(PATIENCE)).ok()?;
        offre.receive(genre.to_owned(), la.as_fd());
        self.connexion.flush().ok()?;
        drop(la);
        let lu = lire(ici, Instant::now() + PATIENCE)?;
        Some(String::from_utf8_lossy(&lu).replace('\0', " "))
    }
}

impl<F: FnMut(Option<String>) -> bool + 'static> Dispatch<ExtDataControlDeviceV1, ()> for Guet<F> {
    fn event(
        etat: &mut Self,
        _: &ExtDataControlDeviceV1,
        quoi: appareil::Event,
        (): &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        match quoi {
            appareil::Event::DataOffer { id } => drop(etat.genres.insert(id.id(), Vec::new())),
            appareil::Event::Selection { id: Some(offre) } => {
                // Demander d'abord : derrière le verrou, on ne lit même pas.
                etat.veut = (etat.dire)(None);
                if let Some(texte) = etat.veut.then(|| etat.copie(&offre)).flatten() {
                    etat.veut = (etat.dire)(Some(texte));
                }
                etat.genres.remove(&offre.id());
                offre.destroy();
            }
            // Le texte choisi à la souris n'est pas une copie.
            appareil::Event::PrimarySelection { id: Some(offre) } => {
                etat.genres.remove(&offre.id());
                offre.destroy();
            }
            appareil::Event::Finished => etat.fini = true,
            _ => {}
        }
    }

    event_created_child!(Self, ExtDataControlDeviceV1, [
        appareil::EVT_DATA_OFFER_OPCODE => (ExtDataControlOfferV1, ()),
    ]);
}

impl<F: 'static> Dispatch<ExtDataControlOfferV1, ()> for Guet<F> {
    fn event(
        etat: &mut Self,
        offre: &ExtDataControlOfferV1,
        quoi: offre::Event,
        (): &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        if let offre::Event::Offer { mime_type } = quoi
            && let Some(genres) = etat.genres.get_mut(&offre.id())
        {
            genres.push(mime_type);
        }
    }
}

macro_rules! muets {
    ($($objet:ty, $donnee:ty);+) => {$(
        impl<F: 'static> Dispatch<$objet, $donnee> for Guet<F> {
            fn event(
                _: &mut Self,
                _: &$objet,
                _: <$objet as Proxy>::Event,
                _: &$donnee,
                _: &Connection,
                _: &QueueHandle<Self>,
            ) {
            }
        }
    )+};
}
muets!(WlRegistry, GlobalListContents; WlSeat, (); ExtDataControlManagerV1, ());

/// Bloque son fil. `dire(None)` demande s'il faut lire, `dire(Some(_))` donne la copie. Rend la main sur un refus de
/// lire et de rester, ou quand le bureau s'arrête.
pub fn guetter(
    dire: impl FnMut(Option<String>) -> bool + 'static,
    reste: impl Fn() -> bool,
) -> Result<(), Box<dyn std::error::Error>> {
    let connexion = Connection::connect_to_env()?;
    let (globaux, mut file) = registry_queue_init(&connexion)?;
    let poignee = file.handle();
    let gerant: ExtDataControlManagerV1 = globaux.bind(&poignee, 1..=1, ())?;
    let siege: WlSeat = globaux.bind(&poignee, 1..=1, ())?;
    let _appareil = gerant.get_data_device(&siege, &poignee, ());
    let mut guet = Guet { genres: HashMap::new(), dire, veut: true, fini: false, connexion };
    while !guet.fini && reste() {
        file.blocking_dispatch(&mut guet)?;
    }
    Ok(())
}

#[cfg(test)]
mod essais {
    use super::*;

    fn choisi(genres: &[&str]) -> Option<&'static str> {
        genre(&genres.iter().map(|g| (*g).to_owned()).collect::<Vec<_>>())
    }

    #[test]
    fn sai_s4_un_secret_ne_se_demande_meme_pas() {
        assert_eq!(choisi(&["text/html", "text/plain"]), Some("text/plain"));
        assert_eq!(choisi(&["text/plain", "text/plain;charset=UTF-8"]), Some("text/plain;charset=utf-8"));
        assert_eq!(choisi(&["text/plain", "x-kde-passwordManagerHint"]), None);
        assert_eq!(choisi(&["text/plain", "application/x-secret"]), None);
        assert_eq!(choisi(&["image/png"]), None);
        assert_eq!(choisi(&[]), None, "dans le doute, rien");
    }

    #[test]
    fn une_copie_sans_fin_ou_muette_ne_retient_pas_le_guet() {
        assert_eq!(lire(std::io::repeat(b'a'), Instant::now() + PATIENCE).unwrap().len(), 65_536);
        let (ici, _muette) = UnixStream::pair().unwrap();
        ici.set_read_timeout(Some(Duration::from_millis(20))).unwrap();
        assert_eq!(lire(ici, Instant::now() + PATIENCE), None);
    }
}
