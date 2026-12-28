// SPDX-License-Identifier: GPL-3.0-or-later
//! `org.freedesktop.Notifications`, sans fenêtre : la Barre montre, ce service garde (ADR-022).
#![cfg_attr(
    test,
    allow(clippy::let_underscore_must_use, reason = "un essai range ses restes sans s'y arrêter")
)]
mod domaine;

use std::collections::{BTreeSet, HashMap};
use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use abib_machine::Reglage;
use domaine::{Avis, Liste, niveau, sans_balises};
use zbus::OwnedVariant;
use zbus::object_server::SignalEmitter;

/// Une machine jamais éteinte et sans avis neuf oublie quand même les vieux.
const MENAGE: std::time::Duration = std::time::Duration::from_hours(12);
const NORME: &str = "/org/freedesktop/Notifications";
const NOTRE: &str = "/sn/abib/Avis1";

#[derive(Debug, zbus::DBusError)]
#[zbus(prefix = "sn.abib.Erreur.Avis")]
enum Erreur {
    #[zbus(error)]
    Bus(zbus::Error),
    AvisInconnu(String),
    ActionExpiree(String),
    /// Seule l'interface d'ABIB lit et règle les avis de tous (ADR-091).
    NonAutorisee(String),
    /// L'avis retiré reviendrait au prochain démarrage : il reste, et on le dit.
    NonEcrit(String),
}

type Partage = Arc<Mutex<Liste>>;

fn prendre(partage: &Partage) -> MutexGuard<'_, Liste> {
    partage.lock().unwrap_or_else(PoisonError::into_inner)
}

fn chemin() -> PathBuf {
    let etat = std::env::var_os("XDG_STATE_HOME").map(PathBuf::from);
    let maison = || PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(".local/state");
    etat.unwrap_or_else(maison).join("abib/avis.json")
}

#[allow(clippy::print_stderr, reason = "journald recueille l'erreur standard")]
fn garder(liste: &Liste) {
    if let Err(e) = abib_etat::garder(&chemin(), liste) {
        eprintln!("avis non écrits : {e}");
    }
}

/// Change la liste, ou la rend telle qu'elle était si le disque refuse.
fn changer<T>(partage: &Partage, faire: impl FnOnce(&mut Liste) -> T) -> Result<T, Erreur> {
    let mut liste = prendre(partage);
    let avant = liste.clone();
    let rendu = faire(&mut liste);
    if let Err(e) = abib_etat::garder(&chemin(), &*liste) {
        *liste = avant;
        return Err(Erreur::NonEcrit(e.to_string()));
    }
    Ok(rendu)
}

/// Sept jours passés, l'avis quitte aussi le disque (AVI-008).
fn oublier(liste: &mut Liste) {
    if liste.oublier_les_vieux(maintenant()) {
        garder(liste);
    }
}

async fn interface(bus: &zbus::Connection, entete: &zbus::message::Header<'_>) -> Result<(), Erreur> {
    if abib_droits::d_une_application(bus, entete).await? {
        return Err(Erreur::NonAutorisee(String::new()));
    }
    Ok(())
}

fn maintenant() -> i64 {
    chrono::Utc::now().timestamp()
}

struct Norme(Partage);

#[zbus::interface(name = "org.freedesktop.Notifications")]
impl Norme {
    #[allow(clippy::too_many_arguments, reason = "forme fixée par la norme")]
    async fn notify(
        &self,
        app_name: String,
        replaces_id: u32,
        _app_icon: String,
        summary: String,
        body: String,
        actions: Vec<String>,
        hints: HashMap<String, OwnedVariant>,
        _expire_timeout: i32,
        #[zbus(connection)] bus: &zbus::Connection,
        #[zbus(header)] entete: zbus::message::Header<'_>,
    ) -> Result<u32, Erreur> {
        let mot = |cle: &str| hints.get(cle).and_then(|v| <&str>::try_from(v).ok()).map(str::to_owned);
        let urgence = hints.get("urgency").and_then(|v| u8::try_from(v).ok()).unwrap_or(1);
        let auteur = entete.sender().map(ToString::to_string).unwrap_or_default();
        let application = mot("desktop-entry").filter(|m| !m.is_empty()).unwrap_or(app_name);
        let application = sans_balises(&application);
        let systeme = d_abib(bus, &auteur).await;
        let autres: BTreeSet<String> = {
            let liste = prendre(&self.0);
            let autres = liste.avis.iter().filter(|a| a.application == application && a.auteur != auteur);
            autres.map(|a| a.auteur.clone()).collect()
        };
        let mut presents = BTreeSet::new();
        for autre in autres {
            if vivant(bus, &autre).await {
                presents.insert(autre);
            }
        }
        let avis = Avis {
            id: 0,
            niveau: niveau(urgence, systeme),
            application,
            titre: sans_balises(&summary),
            corps: sans_balises(&body),
            actions: actions
                .as_chunks::<2>()
                .0
                .iter()
                .map(|[cle, mot]| (cle.clone(), sans_balises(mot)))
                .collect(),
            recu: maintenant(),
            nombre: 1,
            auteur,
            systeme,
        };
        let silence = Reglage::Silence.lire().is_some_and(|v| v == "true");
        let effet = {
            let mut liste = prendre(&self.0);
            liste.presents = presents;
            let effet = liste.recevoir(avis, replaces_id, silence);
            garder(&liste);
            effet
        };
        Notre::arrive(&SignalEmitter::new(bus, NOTRE)?, effet.id, effet.montrer, effet.son).await?;
        Ok(effet.id)
    }

    /// L'application retire son avis. Celui qui attend une réponse reste dans la liste (AVI-003).
    async fn close_notification(
        &self,
        id: u32,
        #[zbus(connection)] bus: &zbus::Connection,
        #[zbus(header)] entete: zbus::message::Header<'_>,
    ) -> Result<(), Erreur> {
        let auteur = entete.sender().map(ToString::to_string).unwrap_or_default();
        {
            let mut liste = prendre(&self.0);
            if !liste.trouver(id).is_some_and(|a| a.auteur == auteur) {
                return Err(Erreur::AvisInconnu(id.to_string()));
            }
            liste.retirer(id);
            garder(&liste);
        }
        fermer(bus, id, 3).await
    }

    fn get_capabilities(&self) -> Vec<&'static str> {
        vec!["actions", "body", "persistence"]
    }

    fn get_server_information(&self) -> (&'static str, &'static str, &'static str, &'static str) {
        ("abib-avis", "ABIB", env!("CARGO_PKG_VERSION"), "1.2")
    }

    #[zbus(signal)]
    async fn notification_closed(sortie: &SignalEmitter<'_>, id: u32, reason: u32) -> zbus::Result<()>;

    #[zbus(signal)]
    async fn action_invoked(sortie: &SignalEmitter<'_>, id: u32, action_key: &str) -> zbus::Result<()>;
}

/// Un nom du bus tenu par un composant à nous : une application ne peut pas se dire système.
async fn d_abib(bus: &zbus::Connection, auteur: &str) -> bool {
    let Ok(annuaire) = zbus::fdo::DBusProxy::new(bus).await else { return false };
    for nom in ["sn.abib.Echeance1", "sn.abib.Fil1", "sn.abib.Sauvegarde1", "sn.abib.Barre1"] {
        let Ok(nom) = zbus::names::BusName::try_from(nom) else { continue };
        if annuaire.get_name_owner(nom).await.is_ok_and(|p| p.as_str() == auteur) {
            return true;
        }
    }
    false
}

async fn vivant(bus: &zbus::Connection, auteur: &str) -> bool {
    let Ok(nom) = zbus::names::BusName::try_from(auteur) else { return false };
    let Ok(annuaire) = zbus::fdo::DBusProxy::new(bus).await else { return false };
    annuaire.name_has_owner(nom).await.unwrap_or(false)
}

async fn fermer(bus: &zbus::Connection, id: u32, raison: u32) -> Result<(), Erreur> {
    Norme::notification_closed(&SignalEmitter::new(bus, NORME)?, id, raison).await?;
    Notre::change(&SignalEmitter::new(bus, NOTRE)?).await?;
    Ok(())
}

struct Notre(Partage);

/// Identifiant, application, titre, corps, actions, niveau de 0 à 2, instant, nombre d'avis résumés.
type Ligne = (u32, String, String, String, Vec<(String, String)>, u8, i64, u32);

#[zbus::interface(name = "sn.abib.Avis1")]
impl Notre {
    /// Le plus récent d'abord.
    async fn lister(
        &self,
        #[zbus(connection)] bus: &zbus::Connection,
        #[zbus(header)] entete: zbus::message::Header<'_>,
    ) -> Result<Vec<Ligne>, Erreur> {
        interface(bus, &entete).await?;
        let mut liste = prendre(&self.0);
        oublier(&mut liste);
        let ligne = |a: &Avis| {
            let (titre, corps) = (a.titre.clone(), a.corps.clone());
            (a.id, a.application.clone(), titre, corps, a.actions.clone(), a.niveau as u8, a.recu, a.nombre)
        };
        Ok(liste.avis.iter().rev().map(ligne).collect())
    }

    /// Répond à l'avis. Dit si l'application n'est plus là pour l'entendre (AVI-S2).
    async fn agir(
        &self,
        id: u32,
        action: &str,
        #[zbus(connection)] bus: &zbus::Connection,
        #[zbus(header)] entete: zbus::message::Header<'_>,
    ) -> Result<(), Erreur> {
        interface(bus, &entete).await?;
        let auteur = {
            let liste = prendre(&self.0);
            let avis = liste.trouver(id).ok_or_else(|| Erreur::AvisInconnu(id.to_string()))?;
            if action != "default" && !avis.actions.iter().any(|(cle, _)| cle == action) {
                return Err(Erreur::AvisInconnu(id.to_string()));
            }
            avis.auteur.clone()
        };
        if !vivant(bus, &auteur).await {
            return Err(Erreur::ActionExpiree(id.to_string()));
        }
        // À elle seule : une autre application n'a pas à savoir ce que la personne a répondu.
        let a_elle = zbus::names::BusName::try_from(auteur)?;
        Norme::action_invoked(&SignalEmitter::new(bus, NORME)?.set_destination(a_elle), id, action).await?;
        {
            let mut liste = prendre(&self.0);
            liste.retirer(id);
            garder(&liste);
        }
        fermer(bus, id, 2).await
    }

    /// Zéro retire tout.
    async fn retirer(
        &self,
        id: u32,
        #[zbus(connection)] bus: &zbus::Connection,
        #[zbus(header)] entete: zbus::message::Header<'_>,
    ) -> Result<(), Erreur> {
        interface(bus, &entete).await?;
        let partis = changer(&self.0, |liste| {
            let partis: Vec<_> = liste.avis.iter().map(|a| a.id).filter(|i| id == 0 || *i == id).collect();
            for i in &partis {
                liste.retirer(*i);
            }
            partis
        })?;
        for i in partis {
            fermer(bus, i, 2).await?;
        }
        Ok(())
    }

    /// `avis`, `coupee` ou `exception`.
    async fn regler(
        &self,
        application: String,
        etat: &str,
        #[zbus(connection)] bus: &zbus::Connection,
        #[zbus(header)] entete: zbus::message::Header<'_>,
    ) -> Result<(), Erreur> {
        interface(bus, &entete).await?;
        changer(&self.0, |liste| {
            liste.coupees.remove(&application);
            liste.exceptions.remove(&application);
            match etat {
                "coupee" => drop(liste.coupees.insert(application)),
                "exception" => drop(liste.exceptions.insert(application)),
                _ => {}
            }
        })
    }

    /// Les applications dont le réglage n'est pas celui d'origine.
    fn regles(&self) -> Vec<(String, String)> {
        let liste = prendre(&self.0);
        let coupees = liste.coupees.iter().map(|a| (a.clone(), "coupee".to_owned()));
        coupees.chain(liste.exceptions.iter().map(|a| (a.clone(), "exception".to_owned()))).collect()
    }

    /// Un numéro, jamais le texte (CTR-006).
    #[zbus(signal)]
    async fn arrive(sortie: &SignalEmitter<'_>, id: u32, montrer: bool, son: bool) -> zbus::Result<()>;

    #[zbus(signal)]
    async fn change(sortie: &SignalEmitter<'_>) -> zbus::Result<()>;
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut liste: Liste = abib_etat::lire(&chemin())?.unwrap_or_default();
    oublier(&mut liste);
    let partage = Arc::new(Mutex::new(liste));
    let _bus = zbus::block_on(
        zbus::connection::Builder::session()
            .method_timeout(std::time::Duration::from_secs(25))
            .serve_at(NORME, Norme(Arc::clone(&partage)))
            .serve_at(NOTRE, Notre(Arc::clone(&partage)))
            .name("org.freedesktop.Notifications")
            .name("sn.abib.Avis1")
            .build(),
    )?;
    loop {
        std::thread::sleep(MENAGE);
        oublier(&mut prendre(&partage));
    }
}
