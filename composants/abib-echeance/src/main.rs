// SPDX-License-Identifier: GPL-3.0-or-later
//! `sn.abib.Echeance1` : un réglage pour un moment, puis le retour.
//!
//!     abib-echeance                   le service
//!     abib-echeance ecran-noir        la personne ne voit plus rien : Super+Ctrl+Maj+B
//!     abib-echeance reveiller-ecrans  le même secours, quand aucune prise n'envoie d'image
mod batterie;
mod domaine;
mod ecrans;
mod essais;
mod monde;
mod moteur;
mod rappels;

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use moteur::{Monde, Moteur, Refus, Suite};
use rappels::Rappels;
use zbus::object_server::SignalEmitter;

mod dit {
    abib_textes::textes!("rappels");
}

#[derive(Debug, zbus::DBusError)]
#[zbus(prefix = "sn.abib.Erreur.Echeance")]
enum Erreur {
    #[zbus(error)]
    Bus(zbus::Error),
    ReglageRefuse(String),
    ConditionInconnue(String),
    EcheanceInconnue(String),
    EcritureImpossible(String),
}

impl From<Refus> for Erreur {
    fn from(refus: Refus) -> Self {
        match refus {
            Refus::Reglage(nom) => Self::ReglageRefuse(nom),
            Refus::Condition => Self::ConditionInconnue(String::new()),
            Refus::Inconnue => Self::EcheanceInconnue(String::new()),
            Refus::Disque(raison) => Self::EcritureImpossible(raison),
        }
    }
}

type Partage = Arc<Mutex<Moteur<monde::Reel>>>;

type PartageRappels = Arc<Mutex<Rappels>>;

struct Service(Partage, PartageRappels);

fn prendre<T>(partage: &Mutex<T>) -> MutexGuard<'_, T> {
    // Le registre sur le disque fait foi : un essai interrompu n'empêche pas les autres.
    partage.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Identifiant, condition en JSON, secondes restantes ou -1, puis réglage, valeur qui reviendra, valeur du moment.
type Ligne = (u32, String, i64, Vec<(String, String, String)>);

#[zbus::interface(name = "sn.abib.Echeance1")]
impl Service {
    async fn appliquer(
        &self,
        #[zbus(signal_emitter)] sortie: SignalEmitter<'_>,
        reglages: Vec<(String, String)>,
        condition: &str,
    ) -> Result<u32, Erreur> {
        let id = prendre(&self.0).appliquer(reglages, condition)?;
        // Le signe de la Barre se montre, d'où que vienne le réglage. Un signal perdu ne défait rien.
        let _ = Self::change(&sortie, id, "posee").await;
        Ok(id)
    }

    fn lister(&self) -> Vec<Ligne> {
        let moteur = prendre(&self.0);
        let moment = moteur.monde.moment();
        let ligne = |(id, e): (&u32, &domaine::Echeance)| {
            let reglages =
                e.reglages.iter().cloned().map(|p| (p.reglage, p.permanente, p.provisoire)).collect();
            (*id, e.condition.dire(), e.condition.reste(&moment).unwrap_or(-1), reglages)
        };
        moteur.registre.echeances.iter().map(ligne).collect()
    }

    fn prolonger(&self, id: u32, condition: &str) -> Result<(), Erreur> {
        Ok(prendre(&self.0).prolonger(id, condition)?)
    }

    async fn garder(&self, #[zbus(signal_emitter)] sortie: SignalEmitter<'_>, id: u32) -> Result<(), Erreur> {
        prendre(&self.0).conserver(id)?;
        let _ = Self::change(&sortie, id, "gardee").await;
        Ok(())
    }

    async fn retablir(
        &self,
        #[zbus(signal_emitter)] sortie: SignalEmitter<'_>,
        id: u32,
    ) -> Result<(), Erreur> {
        prendre(&self.0).retablir(id)?;
        let _ = Self::change(&sortie, id, "retabli").await;
        Ok(())
    }

    /// Un avis à un moment : `duree:`, `heure:` ou `date:`. Il survit à un redémarrage.
    fn rappeler(&self, texte: &str, condition: &str) -> Result<u32, Erreur> {
        Ok(prendre(&self.1).ajouter(texte, condition, &monde::Reel.moment())?)
    }

    /// Le plus proche d'abord : identifiant, texte, secondes restantes.
    fn rappels(&self) -> Vec<(u32, String, i64)> {
        prendre(&self.1).lister(&monde::Reel.moment())
    }

    fn oublier_rappel(&self, id: u32) -> Result<(), Erreur> {
        Ok(prendre(&self.1).oublier(id)?)
    }

    /// États : `posee`, `gardee`, `bientot`, `retabli`, `son-coupe`, `echec:<reglage>`.
    #[zbus(signal)]
    async fn change(sortie: &SignalEmitter<'_>, id: u32, etat: &str) -> zbus::Result<()>;
}

fn registre() -> PathBuf {
    let maison = PathBuf::from(std::env::var_os("HOME").unwrap_or_default());
    std::env::var_os("XDG_STATE_HOME")
        .map_or_else(|| maison.join(".local/state"), PathBuf::from)
        .join("abib/echeances.json")
}

/// Un avis du bureau. `None` : personne ne l'a reçu.
fn avis(
    bus: &zbus::Connection,
    avant: u32,
    icone: &str,
    titre: &str,
    texte: &str,
    grave: bool,
) -> Option<u32> {
    let urgence = zbus::Variant::from(if grave { 2_u8 } else { 1_u8 });
    let options = HashMap::from([("urgency", urgence)]);
    let duree = if grave { 0 } else { -1_i32 };
    let corps = ("ABIB", avant, icone, titre, texte, Vec::<&str>::new(), options, duree);
    let envoi = bus.call_method(
        Some("org.freedesktop.Notifications"),
        "/org/freedesktop/Notifications",
        Some("org.freedesktop.Notifications"),
        "Notify",
        &corps,
    );
    zbus::block_on(envoi).ok()?.body().deserialize().ok()
}

/// Un rappel ne part de la liste qu'une fois l'avis reçu.
#[allow(clippy::print_stderr, reason = "journald recueille l'erreur standard")]
fn rappeler(bus: &zbus::Connection, partage: &Mutex<Rappels>) {
    let dus = prendre(partage).dus(&monde::Reel.moment());
    for (id, texte) in dus {
        let titre = dit::textes().dire("rappel", &[]);
        if avis(bus, 0, "appointment-soon", &titre, &texte, true).is_none() {
            break;
        }
        if let Err(e) = prendre(partage).oublier(id) {
            eprintln!("rappel donné mais pas effacé : {e:?}");
            // Le redire chaque seconde serait pire que de le perdre au redémarrage.
            std::thread::sleep(Duration::from_secs(60));
        }
    }
}

/// Un registre abîmé se met de côté, il n'arrête pas le service : sans lui, plus aucun rappel ni retour de réglage.
#[allow(clippy::print_stderr, reason = "journald recueille l'erreur standard")]
fn ouvrir<T>(chemin: &std::path::Path, lire: impl Fn() -> std::io::Result<T>) -> std::io::Result<T> {
    lire().or_else(|e| {
        let cote = chemin.with_extension("illisible");
        eprintln!("{} ne se lit pas ({e}), gardé dans {}", chemin.display(), cote.display());
        std::fs::rename(chemin, cote)?;
        lire()
    })
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    match std::env::args().nth(1).as_deref() {
        Some("ecran-noir") => {
            ecrans::reveiller(true);
            return Ok(());
        }
        Some("reveiller-ecrans") => {
            ecrans::reveiller(false);
            return Ok(());
        }
        _ => {}
    }
    let echeances = registre();
    let mut moteur = ouvrir(&echeances, || Moteur::ouvrir(monde::Reel, echeances.clone()))?;
    // Avant de répondre à qui que ce soit : la Barre ne doit pas montrer une valeur périmée (ECH-004).
    let mut suites = moteur.reprendre();
    let partage = Arc::new(Mutex::new(moteur));
    let chemin = registre().with_file_name("rappels.json");
    let rappels = Arc::new(Mutex::new(ouvrir(&chemin, || Rappels::ouvrir(chemin.clone()))?));
    let bus = zbus::block_on(
        zbus::connection::Builder::session()
            .name("sn.abib.Echeance1")
            .serve_at("/sn/abib/Echeance1", Service(Arc::clone(&partage), Arc::clone(&rappels)))
            .build(),
    )?;
    let sortie = SignalEmitter::new(&bus, "/sn/abib/Echeance1")?;
    let ligne = bus.clone();
    std::thread::spawn(move || batterie::garder(&ligne));
    let ligne = bus.clone();
    // À part : un bureau d'avis lent ne retarde aucun retour de réglage.
    std::thread::spawn(move || {
        loop {
            rappeler(&ligne, &rappels);
            std::thread::sleep(Duration::from_secs(1));
        }
    });
    std::thread::spawn(|| ecrans::guetter(&registre().with_file_name("ecrans-connus")));
    loop {
        for suite in suites {
            let (id, etat) = match suite {
                Suite::Bientot(id) => (id, "bientot".to_owned()),
                Suite::Retabli(id) => (id, "retabli".to_owned()),
                Suite::SonCoupe(id) => (id, "son-coupe".to_owned()),
                Suite::Echec(id, reglage, _) => (id, format!("echec:{reglage}")),
            };
            zbus::block_on(Service::change(&sortie, id, &etat))?;
        }
        std::thread::sleep(Duration::from_secs(1));
        suites = prendre(&partage).battre();
    }
}

#[cfg(test)]
mod essais_du_registre {
    use super::*;

    #[test]
    fn un_registre_abime_se_garde_et_le_service_demarre() {
        let dossier = std::env::temp_dir().join(format!("abib-abime-{}", std::process::id()));
        std::fs::create_dir_all(&dossier).unwrap();
        let chemin = dossier.join("rappels.json");
        std::fs::write(&chemin, "{\"coupé").unwrap();
        let rappels = ouvrir(&chemin, || Rappels::ouvrir(chemin.clone())).unwrap();
        assert!(rappels.lister(&monde::Reel.moment()).is_empty());
        assert_eq!(std::fs::read_to_string(dossier.join("rappels.illisible")).unwrap(), "{\"coupé");
        std::fs::remove_dir_all(dossier).unwrap();
    }
}
