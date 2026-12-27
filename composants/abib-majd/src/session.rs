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

use crate::domaine::Version;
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

const GRUB: &str = "/boot/grub2/grubenv";

/// Le menu de démarrage attend plus longtemps quand un retour est proposé, le temps de choisir.
pub(crate) fn menu(attendre: bool) {
    let lu = Command::new("/usr/bin/grub2-editenv").env_clear().args([GRUB, "list"]).output();
    let pose = lu.is_ok_and(|s| String::from_utf8_lossy(&s.stdout).lines().any(|l| l == "abib_retour=1"));
    if pose == attendre {
        return;
    }
    let mot = if attendre { ["set", "abib_retour=1"] } else { ["unset", "abib_retour"] };
    let bien = |commande: &mut Command, mots: &[&str]| {
        commande.env_clear().args(mots).status().is_ok_and(|s| s.success())
    };
    let bien = bien(&mut Command::new("/usr/bin/mount"), &["-o", "remount,rw", "/boot"])
        && bien(&mut Command::new("/usr/bin/grub2-editenv"), &[GRUB, mot[0], mot[1]]);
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

/// Ce démarrage-ci : logind reprend ses numéros de session à chaque fois.
fn demarrage() -> String {
    read_to_string("/proc/sys/kernel/random/boot_id").unwrap_or_default().trim().to_owned()
}

/// Suit les sessions qui s'ouvrent et se ferment, celles déjà ouvertes comprises. Finit si le bus se ferme.
async fn suivre(
    bus: &Connection,
    sessions: &Sessions,
    partage: &Partage,
    version: &Version,
) -> zbus::Result<()> {
    let regle = MatchRule::builder()
        .msg_type(Type::Signal)
        .interface(GESTION)
        .sender("org.freedesktop.login1")
        .build()?;
    let tenir = || sessions.lock().unwrap_or_else(PoisonError::into_inner);
    let ouvrir = async |chemin: String| {
        let Some(compte) = graphique(bus, &chemin).await else { return };
        let essai = format!("{}{chemin}", demarrage());
        tenir().insert(chemin, compte);
        let mut etat = prendre(partage);
        let Some(essais) = etat.memoire.session_essayee(version, &essai) else { return };
        garder(&etat.lieu, &etat.memoire);
        drop(etat);
        journal(&format!("session ouverte, essai {essais} de la version {}", version.nom));
        if essais == crate::domaine::ECHECS {
            menu(true);
        }
    };
    // D'abord l'écoute, puis la liste : une session ouverte entre les deux est dans les deux, et ne compte qu'une fois.
    let mut flux = MessageStream::for_match_rule(regle, bus, std::num::NonZeroUsize::new(64)).await?;
    let reponse = bus
        .call_method(
            Some("org.freedesktop.login1"),
            "/org/freedesktop/login1",
            Some(GESTION),
            "ListSessions",
            &(),
        )
        .await?;
    type Ligne = (String, u32, String, String, zbus::OwnedObjectPath);
    let ouvertes: Vec<Ligne> = reponse.body().deserialize()?;
    tenir().clear();
    for (.., chemin) in ouvertes {
        ouvrir(chemin.as_str().to_owned()).await;
    }
    while let Some(message) = std::future::poll_fn(|cx| Pin::new(&mut flux).poll_next(cx)).await {
        let message = message?;
        let entete = message.header();
        let Some(membre) = entete.member().map(|m| m.as_str().to_owned()) else { continue };
        let Ok((_, chemin)) = message.body().deserialize::<(String, zbus::OwnedObjectPath)>() else {
            continue;
        };
        let chemin = chemin.as_str().to_owned();
        match membre.as_str() {
            "SessionNew" => ouvrir(chemin).await,
            "SessionRemoved" => {
                tenir().remove(&chemin);
            }
            _ => {}
        }
        if prendre(partage).memoire.a_ouvert(version) {
            return Ok(());
        }
    }
    Ok(())
}

/// La version en cours, si aucune session n'y a encore tenu. Une réponse manquée se redemande.
fn a_juger(partage: &Partage) -> Option<Version> {
    let machine = loop {
        match crate::bootc::statut() {
            Ok(machine) => break machine,
            Err(e) => journal(&e),
        }
        std::thread::sleep(TENUE);
    };
    let mut etat = prendre(partage);
    if !etat.memoire.a_ouvert(&machine.courante) {
        return Some(machine.courante);
    }
    if let Some(fautive) = etat.memoire.quittee_au_menu(&machine) {
        // Elle démarre encore par défaut : sans ce retour, la personne la retrouverait demain.
        let rendre = || crate::basculer(false, &crate::bootc::statut, &crate::bootc::revenir);
        if let Err(e) = etat.quitter(fautive, &rendre) {
            journal(&format!("version fautive non quittée : {e:?}"));
        }
    }
    drop(etat);
    menu(false);
    None
}

/// S'arrête pour de bon dès qu'une session a tenu : une version sûre ne coûte plus un réveil.
pub(crate) fn guetter(partage: &Partage, bus: &Connection) {
    let Some(version) = a_juger(partage) else { return };
    let sessions = Sessions::default();
    {
        let (partage, bus) = (Arc::clone(partage), bus.clone());
        let (sessions, version) = (Arc::clone(&sessions), version.clone());
        std::thread::spawn(move || {
            while !prendre(&partage).memoire.a_ouvert(&version) {
                if let Err(e) = zbus::block_on(suivre(&bus, &sessions, &partage, &version)) {
                    journal(&format!("sessions : {e}"));
                }
                std::thread::sleep(PAS);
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
    etat.memoire.session_tenue(&version);
    garder(&etat.lieu, &etat.memoire);
    drop(etat);
    journal(&format!("version {} : une session s'est ouverte", version.nom));
    menu(false);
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
