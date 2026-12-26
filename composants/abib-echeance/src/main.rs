// SPDX-License-Identifier: GPL-3.0-or-later
//! `sn.abib.Echeance1` : un réglage pour un moment, puis le retour.
mod batterie;
mod domaine;
mod ecrans;
mod essais;
mod monde;
mod moteur;

use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use moteur::{Moteur, Refus, Suite};
use zbus::object_server::SignalEmitter;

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

struct Service(Partage);

fn prendre(partage: &Partage) -> MutexGuard<'_, Moteur<monde::Reel>> {
    // Le registre sur le disque fait foi : un essai interrompu n'empêche pas les autres.
    partage.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Identifiant, condition en JSON, secondes restantes ou -1, puis réglage, valeur qui reviendra, valeur du moment.
type Ligne = (u32, String, i64, Vec<(String, String, String)>);

#[zbus::interface(name = "sn.abib.Echeance1")]
impl Service {
    fn appliquer(&self, reglages: Vec<(String, String)>, condition: &str) -> Result<u32, Erreur> {
        Ok(prendre(&self.0).appliquer(reglages, condition)?)
    }

    fn lister(&self) -> Vec<Ligne> {
        use moteur::Monde;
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

    fn garder(&self, id: u32) -> Result<(), Erreur> {
        Ok(prendre(&self.0).conserver(id)?)
    }

    fn retablir(&self, id: u32) -> Result<(), Erreur> {
        prendre(&self.0).retablir(id)?;
        Ok(())
    }

    /// États : `bientot`, `retabli`, `son-coupe`, `echec:<reglage>`.
    #[zbus(signal)]
    async fn change(sortie: &SignalEmitter<'_>, id: u32, etat: &str) -> zbus::Result<()>;
}

fn registre() -> PathBuf {
    let maison = PathBuf::from(std::env::var_os("HOME").unwrap_or_default());
    std::env::var_os("XDG_STATE_HOME")
        .map_or_else(|| maison.join(".local/state"), PathBuf::from)
        .join("abib/echeances.json")
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut moteur = Moteur::ouvrir(monde::Reel, registre())?;
    // Avant de répondre à qui que ce soit : la Barre ne doit pas montrer une valeur périmée (ECH-004).
    let mut suites = moteur.reprendre();
    let partage = Arc::new(Mutex::new(moteur));
    let bus = zbus::block_on(
        zbus::connection::Builder::session()
            .name("sn.abib.Echeance1")
            .serve_at("/sn/abib/Echeance1", Service(Arc::clone(&partage)))
            .build(),
    )?;
    let sortie = SignalEmitter::new(&bus, "/sn/abib/Echeance1")?;
    let ligne = bus.clone();
    std::thread::spawn(move || batterie::garder(&ligne));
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
