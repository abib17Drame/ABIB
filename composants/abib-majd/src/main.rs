// SPDX-License-Identifier: GPL-3.0-or-later
//! `sn.abib.Maj1` : vérifie, télécharge et prépare les versions. Ne redémarre jamais la machine (MAJ-005).
mod bootc;
mod domaine;

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use domaine::{Memoire, PLACE, Version};
use zbus::Variant;
use zbus::object_server::SignalEmitter;

const MEMOIRE: &str = "/var/lib/abib/maj.json";
/// Présent : les vérifications quotidiennes sont coupées (C3).
const MANUEL: &str = "/etc/abib/maj-manuelle";

#[derive(Debug, zbus::DBusError)]
#[zbus(prefix = "sn.abib.Erreur.Maj")]
enum Erreur {
    #[zbus(error)]
    Bus(zbus::Error),
    /// La clé de texte. La partie technique va au journal.
    Refusee(String),
    NonAutorisee(String),
    OperationInconnue(String),
    VersionInconnue(String),
    DejaEnCours(String),
}

#[derive(Debug, Default)]
struct Etat {
    memoire: Memoire,
    /// L'opération en cours et le processus qui la mène.
    operation: Option<(u32, u32)>,
    derniere: u32,
    /// La clé de la dernière erreur, montrée tant qu'un essai n'a pas réussi.
    erreur: String,
}

type Partage = Arc<Mutex<Etat>>;

fn prendre(partage: &Partage) -> MutexGuard<'_, Etat> {
    partage.lock().unwrap_or_else(PoisonError::into_inner)
}

fn garder(memoire: &Memoire) {
    if let Err(e) = abib_etat::garder(&PathBuf::from(MEMOIRE), memoire) {
        journal(&format!("mémoire non écrite : {e}"));
    }
}

#[allow(clippy::print_stderr, reason = "journald recueille l'erreur standard")]
fn journal(texte: &str) {
    eprintln!("{texte}");
}

fn refus(technique: &str) -> Erreur {
    journal(technique);
    Erreur::Refusee(domaine::traduire(technique).into())
}

fn maintenant() -> i64 {
    chrono::Utc::now().timestamp()
}

fn place_libre() -> u64 {
    rustix::fs::statvfs("/sysroot").map_or(u64::MAX, |v| v.f_bavail.saturating_mul(v.f_frsize))
}

#[zbus::proxy(
    interface = "org.freedesktop.PolicyKit1.Authority",
    default_service = "org.freedesktop.PolicyKit1",
    default_path = "/org/freedesktop/PolicyKit1/Authority"
)]
trait Polkit {
    fn check_authorization(
        &self,
        sujet: &(&str, HashMap<&str, Variant<'_>>),
        action: &str,
        details: HashMap<&str, &str>,
        drapeaux: u32,
        annulation: &str,
    ) -> zbus::Result<(bool, bool, HashMap<String, String>)>;
}

/// Une action polkit par opération (ARC-006).
async fn autoriser(
    bus: &zbus::Connection,
    entete: &zbus::message::Header<'_>,
    action: &str,
) -> Result<(), Erreur> {
    let appelant = entete.sender().ok_or_else(|| Erreur::NonAutorisee(action.into()))?;
    let sujet = ("system-bus-name", HashMap::from([("name", Variant::from(appelant.as_str()))]));
    let polkit = PolkitProxy::new(bus).await?;
    // 1 : polkit peut demander le mot de passe.
    let (oui, ..) = polkit.check_authorization(&sujet, action, HashMap::new(), 1, "").await?;
    if oui { Ok(()) } else { Err(Erreur::NonAutorisee(action.into())) }
}

type Resume = (String, String, String, String, String, i64, String);

struct Service(Partage);

#[zbus::interface(name = "sn.abib.Maj1")]
impl Service {
    /// Rend la version proposée, vide si la machine est à jour.
    async fn verifier(
        &self,
        #[zbus(connection)] bus: &zbus::Connection,
        #[zbus(header)] entete: zbus::message::Header<'_>,
    ) -> Result<String, Erreur> {
        autoriser(bus, &entete, "sn.abib.maj.verifier").await?;
        chercher(&self.0).map(|v| v.map(|v| v.nom).unwrap_or_default())
    }

    /// Rend l'identifiant de l'opération. La suite vient par `Progression`.
    async fn preparer(
        &self,
        #[zbus(connection)] bus: &zbus::Connection,
        #[zbus(header)] entete: zbus::message::Header<'_>,
    ) -> Result<u32, Erreur> {
        autoriser(bus, &entete, "sn.abib.maj.preparer").await?;
        preparer(&self.0, bus)
    }

    /// La version en cours est intacte (CTR-S1).
    async fn annuler(
        &self,
        op: u32,
        #[zbus(connection)] bus: &zbus::Connection,
        #[zbus(header)] entete: zbus::message::Header<'_>,
    ) -> Result<(), Erreur> {
        autoriser(bus, &entete, "sn.abib.maj.preparer").await?;
        let (_, pid) = prendre(&self.0)
            .operation
            .filter(|(n, _)| *n == op)
            .ok_or_else(|| Erreur::OperationInconnue(op.to_string()))?;
        let pid = i32::try_from(pid).ok().and_then(rustix::process::Pid::from_raw);
        let pid = pid.ok_or_else(|| Erreur::OperationInconnue(op.to_string()))?;
        rustix::process::kill_process(pid, rustix::process::Signal::TERM).map_err(|e| refus(&e.to_string()))
    }

    /// `precedente` ou `courante`. Le changement attend le prochain redémarrage, demandé par la personne.
    async fn choisir_demarrage(
        &self,
        version: &str,
        #[zbus(connection)] bus: &zbus::Connection,
        #[zbus(header)] entete: zbus::message::Header<'_>,
    ) -> Result<(), Erreur> {
        autoriser(bus, &entete, "sn.abib.maj.revenir").await?;
        let machine = bootc::statut().map_err(|e| refus(&e))?;
        let bascule = match version {
            "precedente" if machine.precedente.is_some() => !machine.retour_choisi,
            "courante" => machine.retour_choisi,
            _ => return Err(Erreur::VersionInconnue(version.into())),
        };
        // `bootc rollback` est une bascule : l'appeler deux fois annule.
        if bascule { bootc::revenir().map_err(|e| refus(&e)) } else { Ok(()) }
    }

    /// Étape (`a-jour`, `proposee`, `telechargement`, `prete`, `retour`), version courante, version visée, version
    /// précédente, version qui n'a pas démarré ici, semaines d'attente, clé de la dernière erreur.
    fn etat(&self) -> Result<Resume, Erreur> {
        let machine = bootc::statut().map_err(|e| refus(&e))?;
        let etat = prendre(&self.0);
        let nom = |v: Option<&Version>| v.map(|v| v.nom.clone()).unwrap_or_default();
        let proposee = etat.memoire.proposition(&machine);
        let (etape, visee) = if etat.operation.is_some() {
            ("telechargement", nom(proposee))
        } else if machine.retour_choisi {
            ("retour", nom(machine.precedente.as_ref()))
        } else if machine.prete.is_some() {
            ("prete", nom(machine.prete.as_ref()))
        } else if proposee.is_some() {
            ("proposee", nom(proposee))
        } else {
            ("a-jour", String::new())
        };
        Ok((
            etape.into(),
            machine.courante.nom.clone(),
            visee,
            nom(machine.precedente.as_ref()),
            nom(etat.memoire.a_dire.as_ref()),
            etat.memoire.semaines(maintenant()),
            etat.erreur.clone(),
        ))
    }

    #[zbus(signal)]
    async fn progression(sortie: &SignalEmitter<'_>, op: u32, etape: &str, valeur: u8) -> zbus::Result<()>;
}

fn chercher(partage: &Partage) -> Result<Option<Version>, Erreur> {
    let lu = bootc::verifier();
    let mut etat = prendre(partage);
    match lu {
        Ok(machine) => {
            etat.erreur.clear();
            Ok(etat.memoire.proposition(&machine).cloned())
        }
        Err(e) => {
            etat.erreur = domaine::traduire(&e).into();
            Err(refus(&e))
        }
    }
}

fn preparer(partage: &Partage, bus: &zbus::Connection) -> Result<u32, Erreur> {
    let machine = bootc::statut().map_err(|e| refus(&e))?;
    let mut etat = prendre(partage);
    if let Some((op, _)) = etat.operation {
        return Err(Erreur::DejaEnCours(op.to_string()));
    }
    let voulue =
        etat.memoire.proposition(&machine).cloned().ok_or_else(|| Erreur::VersionInconnue(String::new()))?;
    if place_libre() < PLACE {
        etat.erreur = "erreur-maj-place".into();
        return Err(Erreur::Refusee("erreur-maj-place".into()));
    }
    let mut enfant = bootc::preparer().map_err(|e| refus(&e))?;
    etat.derniere += 1;
    let op = etat.derniere;
    etat.operation = Some((op, enfant.id()));
    // Noté avant la fin : bootc peut poser la version puis perdre le courant avant que l'on écrive.
    etat.memoire.noter_prete(voulue, maintenant());
    garder(&etat.memoire);
    drop(etat);
    let (partage, bus) = (Arc::clone(partage), bus.clone());
    std::thread::spawn(move || {
        let dire = |etape: &str, valeur: u8| {
            if let Ok(sortie) = SignalEmitter::new(&bus, "/sn/abib/Maj1") {
                let _ = zbus::block_on(Service::progression(&sortie, op, etape, valeur));
            }
        };
        let erreurs = bootc::suivre(&mut enfant, dire);
        let bon = enfant.wait().is_ok_and(|s| s.success());
        let prete = bootc::statut().ok().and_then(|m| m.prete);
        {
            let mut etat = prendre(&partage);
            etat.operation = None;
            match prete.filter(|_| bon) {
                // L'empreinte posée fait foi, si le registre a changé pendant le téléchargement.
                Some(version) => {
                    etat.memoire.noter_prete(version, maintenant());
                    etat.erreur.clear();
                }
                None => {
                    etat.memoire.attendue = None;
                    // Annulée à la demande : bootc meurt sans rien dire, et ce n'est pas une erreur.
                    etat.erreur =
                        if erreurs.is_empty() { String::new() } else { domaine::traduire(&erreurs).into() };
                }
            }
            garder(&etat.memoire);
        }
        if !erreurs.is_empty() {
            journal(&erreurs);
        }
        dire(if bon { "prete" } else { "echec" }, 100);
    });
    Ok(op)
}

/// Une fois par jour, à une heure tirée au sort par machine : le registre ne reçoit pas tout le monde ensemble.
fn planifier(partage: &Partage, bus: &zbus::Connection) {
    let mut hasard = [0_u8; 2];
    let _ = rustix::rand::getrandom(&mut hasard, rustix::rand::GetRandomFlags::empty());
    std::thread::sleep(Duration::from_secs(600 + u64::from(u16::from_le_bytes(hasard)) % 7200));
    loop {
        if !PathBuf::from(MANUEL).exists()
            && matches!(chercher(partage), Ok(Some(_)))
            && let Err(e) = preparer(partage, bus)
        {
            journal(&format!("préparation refusée : {e:?}"));
        }
        std::thread::sleep(Duration::from_hours(24));
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut memoire: Memoire = abib_etat::lire(&PathBuf::from(MEMOIRE))?.unwrap_or_default();
    match bootc::statut() {
        Ok(machine) => {
            let bilan = memoire.constater(&machine);
            if bilan != domaine::Bilan::Rien {
                journal(&format!("version {} : {bilan:?}", machine.courante.nom));
            }
            garder(&memoire);
        }
        Err(e) => journal(&e),
    }
    let partage = Arc::new(Mutex::new(Etat { memoire, ..Etat::default() }));
    let bus = zbus::block_on(
        zbus::connection::Builder::system()
            .serve_at("/sn/abib/Maj1", Service(Arc::clone(&partage)))
            .name("sn.abib.Maj1")
            .build(),
    )?;
    planifier(&partage, &bus);
    Ok(())
}
