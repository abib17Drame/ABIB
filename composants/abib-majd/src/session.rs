// SPDX-License-Identifier: GPL-3.0-or-later
//! Une version qui démarre n'ouvre pas forcément une session. Ce guet le vérifie, une fois par version (MAJ-014).
use std::collections::BTreeMap;
use std::fs::{read_dir, read_to_string};
use std::pin::Pin;
use std::process::Command;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use zbus::export::futures_core::Stream;
use zbus::{Connection, MatchRule, MessageStream, message::Type};

use crate::{Partage, garder, journal, prendre};

/// Ce que la Barre, ou son remplaçant, doit tenir pour que la session compte comme ouverte.
const TENUE: Duration = Duration::from_secs(60);
const PAS: Duration = Duration::from_secs(5);
/// La Barre, puis ce qui la remplace quand elle tombe trop souvent.
const BARRES: [&str; 2] = ["abib-barre", "cosmic-panel"];
const GESTION: &str = "org.freedesktop.login1.Manager";
const SESSION: &str = "org.freedesktop.login1.Session";

/// Les sessions graphiques en cours : leur chemin, et leur compte.
type Sessions = Arc<Mutex<BTreeMap<String, u32>>>;

/// Le menu de démarrage attend plus longtemps quand un retour est proposé, le temps de choisir.
fn menu(attendre: bool) {
    let mot = if attendre { ["set", "abib_retour=1"] } else { ["unset", "abib_retour"] };
    let bien = |commande: &mut Command, mots: &[&str]| {
        commande.env_clear().args(mots).status().is_ok_and(|s| s.success())
    };
    let bien = bien(&mut Command::new("/usr/bin/mount"), &["-o", "remount,rw", "/boot"])
        && bien(&mut Command::new("/usr/bin/grub2-editenv"), &["/boot/grub2/grubenv", mot[0], mot[1]]);
    if !bien {
        journal("menu de démarrage inchangé");
    }
}

/// Le compte d'une session graphique qu'une personne a ouverte sur place. Ni l'écran de connexion, ni SSH, ni une console.
async fn graphique(bus: &Connection, chemin: &str) -> Option<u32> {
    let lire = async |nom: &str| {
        let reponse = bus
            .call_method(
                Some("org.freedesktop.login1"),
                chemin,
                Some("org.freedesktop.DBus.Properties"),
                "Get",
                &(SESSION, nom),
            )
            .await
            .ok()?;
        reponse.body().deserialize::<zbus::OwnedVariant>().ok()
    };
    let texte = async |nom: &str| lire(nom).await.and_then(|v| String::try_from(v).ok());
    let graphique = matches!(texte("Type").await?.as_str(), "wayland" | "x11");
    let personne = texte("Class").await?.starts_with("user");
    if !graphique || !personne {
        return None;
    }
    let (compte, _) = <(u32, zbus::OwnedObjectPath)>::try_from(lire("User").await?).ok()?;
    Some(compte)
}

/// Le processus de la Barre de ce compte, s'il tourne.
fn barre(compte: u32) -> Option<u32> {
    use std::os::unix::fs::MetadataExt;
    read_dir("/proc").ok()?.flatten().find_map(|e| {
        let pid = e.file_name().to_str()?.parse().ok()?;
        let nom = read_to_string(e.path().join("comm")).ok()?;
        (BARRES.contains(&nom.trim()) && e.metadata().ok()?.uid() == compte).then_some(pid)
    })
}

/// La même Barre, vue sans interruption pendant une minute.
#[derive(Debug, Default)]
struct Chrono(Option<(u32, Instant)>);

impl Chrono {
    fn voir(&mut self, barre: Option<u32>, ici: Instant) -> bool {
        match (barre, self.0) {
            (Some(pid), Some((avant, depuis))) if pid == avant => ici.duration_since(depuis) >= TENUE,
            _ => {
                self.0 = barre.map(|pid| (pid, ici));
                false
            }
        }
    }
}

fn courante(partage: &Partage) -> Option<crate::domaine::Version> {
    let machine = crate::bootc::statut().map_err(|e| journal(&e)).ok()?;
    let sure = prendre(partage).memoire.a_ouvert(&machine.courante);
    (!sure).then_some(machine.courante)
}

/// Compte chaque session fermée avant que la Barre ait tenu.
async fn compter(
    bus: &Connection,
    sessions: &Sessions,
    partage: &Partage,
    version: &crate::domaine::Version,
) -> zbus::Result<()> {
    let regle = MatchRule::builder()
        .msg_type(Type::Signal)
        .interface(GESTION)
        .sender("org.freedesktop.login1")
        .build()?;
    let mut flux = MessageStream::for_match_rule(regle, bus, std::num::NonZeroUsize::new(64)).await?;
    while let Some(message) = std::future::poll_fn(|cx| Pin::new(&mut flux).poll_next(cx)).await {
        let message = message?;
        let entete = message.header();
        let Some(membre) = entete.member().map(|m| m.as_str().to_owned()) else { continue };
        let Ok((_, chemin)) = message.body().deserialize::<(String, zbus::OwnedObjectPath)>() else {
            continue;
        };
        let chemin = chemin.as_str().to_owned();
        let tenir = || sessions.lock().unwrap_or_else(PoisonError::into_inner);
        if membre == "SessionNew" {
            if let Some(compte) = graphique(bus, &chemin).await {
                tenir().insert(chemin, compte);
            }
        } else if membre == "SessionRemoved" && tenir().remove(&chemin).is_some() {
            let mut etat = prendre(partage);
            if etat.memoire.a_ouvert(version) {
                return Ok(());
            }
            let echecs = etat.memoire.session_ratee(version);
            garder(&etat.memoire);
            drop(etat);
            journal(&format!("session fermée avant que la Barre ait tenu : {echecs}"));
            if echecs == crate::domaine::ECHECS {
                menu(true);
            }
        }
    }
    Ok(())
}

/// S'arrête pour de bon dès qu'une session a tenu : une version sûre ne coûte plus un réveil.
pub(crate) fn guetter(partage: &Partage, bus: &Connection) {
    let Some(version) = courante(partage) else { return };
    let sessions = Sessions::default();
    {
        let (partage, bus) = (Arc::clone(partage), bus.clone());
        let (sessions, version) = (Arc::clone(&sessions), version.clone());
        std::thread::spawn(move || {
            if let Err(e) = zbus::block_on(compter(&bus, &sessions, &partage, &version)) {
                journal(&format!("sessions : {e}"));
            }
        });
    }
    let mut chrono = Chrono::default();
    loop {
        std::thread::sleep(PAS);
        let comptes: Vec<u32> =
            sessions.lock().unwrap_or_else(PoisonError::into_inner).values().copied().collect();
        if chrono.voir(comptes.into_iter().find_map(barre), Instant::now()) {
            break;
        }
    }
    let mut etat = prendre(partage);
    let proposait = etat.memoire.session_tenue(&version);
    garder(&etat.memoire);
    drop(etat);
    journal(&format!("version {} : une session s'est ouverte", version.nom));
    if proposait {
        menu(false);
    }
}

#[cfg(test)]
mod essais {
    use super::*;

    #[test]
    fn maj_s6_la_barre_doit_tenir_une_minute_sans_tomber() {
        let (mut c, zero) = (Chrono::default(), Instant::now());
        let a = |s| zero + Duration::from_secs(s);
        assert!(!c.voir(None, a(0)) && !c.voir(Some(10), a(5)) && !c.voir(Some(10), a(64)));
        assert!(!c.voir(Some(11), a(65)), "relancée : le compte repart");
        assert!(!c.voir(Some(11), a(124)));
        assert!(c.voir(Some(11), a(125)));
        assert!(!c.voir(None, a(126)) && !c.voir(Some(11), a(300)), "disparue puis revenue");
    }
}
