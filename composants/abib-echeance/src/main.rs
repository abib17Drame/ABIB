// SPDX-License-Identifier: GPL-3.0-or-later
//! `sn.abib.Echeance1` : un réglage pour un moment, puis le retour.
//!
//!     abib-echeance                   le service
//!     abib-echeance ecran-noir        la personne ne voit plus rien : Super+Ctrl+Maj+B
//!     abib-echeance reveiller-ecrans  le même secours, quand aucune prise n'envoie d'image
#![cfg_attr(
    test,
    allow(clippy::let_underscore_must_use, reason = "un essai range ses restes sans s'y arrêter")
)]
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
        #[expect(clippy::let_underscore_must_use, reason = "un signal perdu ne défait rien")]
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
        #[expect(clippy::let_underscore_must_use, reason = "un signal perdu ne défait rien")]
        let _ = Self::change(&sortie, id, "gardee").await;
        Ok(())
    }

    async fn retablir(
        &self,
        #[zbus(signal_emitter)] sortie: SignalEmitter<'_>,
        id: u32,
    ) -> Result<(), Erreur> {
        let suites = prendre(&self.0).retablir(id)?;
        let mut echec = None;
        for suite in suites {
            if let Suite::Echec(_, reglage, _) = &suite {
                echec = echec.or_else(|| Some(reglage.clone()));
            }
            let (id, etat) = dire(suite);
            #[expect(clippy::let_underscore_must_use, reason = "un signal perdu ne défait rien")]
            let _ = Self::change(&sortie, id, &etat).await;
        }
        echec.map_or(Ok(()), |reglage| Err(Erreur::ReglageRefuse(reglage)))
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

/// Le signal du contrat.
fn dire(suite: Suite) -> (u32, String) {
    match suite {
        Suite::Bientot(id) => (id, "bientot".to_owned()),
        Suite::Retabli(id) => (id, "retabli".to_owned()),
        Suite::SonCoupe(id) => (id, "son-coupe".to_owned()),
        Suite::Echec(id, reglage, _) => (id, format!("echec:{reglage}")),
    }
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
/// Rend aussi « il était abîmé » : la personne doit le savoir (ECH-005). Un disque qui refuse n'est pas un registre
/// abîmé : l'erreur remonte, systemd relance, et le registre reste à sa place.
#[allow(clippy::print_stderr, reason = "journald recueille l'erreur standard")]
fn ouvrir<T>(chemin: &std::path::Path, lire: impl Fn() -> std::io::Result<T>) -> std::io::Result<(T, bool)> {
    lire().map(|lu| (lu, false)).or_else(|e| {
        // Les octets se lisent, donc c'est leur contenu qui est en cause.
        std::fs::read(chemin)?;
        let rang = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default();
        let cote = chemin.with_extension(format!("{}.illisible", rang.as_nanos()));
        eprintln!("{} ne se lit pas ({e}), gardé dans {}", chemin.display(), cote.display());
        std::fs::rename(chemin, cote)?;
        Ok((lire()?, true))
    })
}

/// Les avis arrivent parfois après nous : on attend qu'ils soient là.
fn prevenir_des_pertes(bus: &zbus::Connection, pertes: &[&str]) {
    for cle in pertes {
        let t = dit::textes();
        let (titre, texte) = (t.dire(cle, &[]), t.dire(&format!("{cle}-dit"), &[]));
        for _ in 0..60 {
            if avis(bus, 0, "dialog-warning", &titre, &texte, true).is_some() {
                break;
            }
            std::thread::sleep(Duration::from_secs(2));
        }
    }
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
    let (mut moteur, reglages_perdus) =
        ouvrir(&echeances, || Moteur::ouvrir(monde::Reel, echeances.clone()))?;
    // Avant de répondre à qui que ce soit : la Barre ne doit pas montrer une valeur périmée (ECH-004).
    let mut suites = moteur.reprendre();
    let partage = Arc::new(Mutex::new(moteur));
    let chemin = registre().with_file_name("rappels.json");
    let (liste, rappels_perdus) = ouvrir(&chemin, || Rappels::ouvrir(chemin.clone()))?;
    let rappels = Arc::new(Mutex::new(liste));
    let bus = zbus::block_on(
        zbus::connection::Builder::session()
            .method_timeout(std::time::Duration::from_secs(25))
            .name("sn.abib.Echeance1")
            .serve_at("/sn/abib/Echeance1", Service(Arc::clone(&partage), Arc::clone(&rappels)))
            .build(),
    )?;
    let sortie = SignalEmitter::new(&bus, "/sn/abib/Echeance1")?;
    let ligne = bus.clone();
    std::thread::spawn(move || batterie::garder(&ligne));
    let ligne = bus.clone();
    let pertes = [(reglages_perdus, "reglages-perdus"), (rappels_perdus, "rappels-perdus")];
    let pertes: Vec<&str> = pertes.into_iter().filter(|(oui, _)| *oui).map(|(_, cle)| cle).collect();
    std::thread::spawn(move || prevenir_des_pertes(&ligne, &pertes));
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
            let (id, etat) = dire(suite);
            zbus::block_on(Service::change(&sortie, id, &etat))?;
        }
        // Chaque battement lance plusieurs programmes : loin de toute fin, dix secondes suffisent (BUR-009).
        for _ in 0..10 {
            std::thread::sleep(Duration::from_secs(1));
            if prendre(&partage).presse() {
                break;
            }
        }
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
        assert!(
            !ouvrir(&chemin, || Rappels::ouvrir(chemin.clone())).unwrap().1,
            "rien à lire n'est pas une perte"
        );
        // Deux incidents : le second n'écrase pas ce que le premier a mis de côté.
        for contenu in ["{\"coupé", "autre"] {
            std::fs::write(&chemin, contenu).unwrap();
            let (rappels, perdus) = ouvrir(&chemin, || Rappels::ouvrir(chemin.clone())).unwrap();
            assert!(perdus && rappels.lister(&monde::Reel.moment()).is_empty());
        }
        let echeances = dossier.join("echeances.json");
        std::fs::write(&echeances, "{\"coupé").unwrap();
        assert!(ouvrir(&echeances, || Moteur::ouvrir(monde::Reel, echeances.clone())).unwrap().1);
        let mut gardes: Vec<String> = std::fs::read_dir(&dossier)
            .unwrap()
            .map(|e| std::fs::read_to_string(e.unwrap().path()).unwrap())
            .collect();
        gardes.sort();
        assert_eq!(gardes, ["autre", "{\"coupé", "{\"coupé"]);
        // Un disque qui refuse : rien n'est mis de côté, l'erreur remonte.
        std::fs::create_dir(dossier.join("refus.json")).unwrap();
        let refus = dossier.join("refus.json");
        assert!(ouvrir(&refus, || Rappels::ouvrir(refus.clone())).is_err());
        assert!(refus.exists());
        std::fs::remove_dir_all(dossier).unwrap();
    }
}
