// SPDX-License-Identifier: GPL-3.0-or-later
//! `sn.abib.Maj1` : vérifie, télécharge et prépare les versions. Ne redémarre jamais la machine (MAJ-005).
mod bootc;
mod confiance;
mod domaine;
mod gardien;
mod session;

use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use domaine::{Machine, Memoire, PLACE, Pose, Version};
use gardien::Gardien;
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
    /// Absent tant qu'aucune clé racine n'est dans l'image.
    gardien: Option<Gardien>,
}

impl Etat {
    /// Une bonne signature ne suffit pas : la version doit être celle que l'état annonce, et la liste doit valoir.
    fn juger(&self, machine: &Machine, horloge: i64) -> Result<(), (&'static str, String)> {
        let Some(gardien) = &self.gardien else { return Ok(()) };
        let recue =
            machine.proposee.as_ref().map(|v| format!("{} {}", v.nom, v.empreinte)).unwrap_or_default();
        gardien
            .valable(horloge)
            .and_then(|()| gardien.juger(machine))
            .map_err(|r| (r.cle(), format!("version reçue : {recue}, {r:?}")))
    }

    /// Ce que la personne lit. Se recalcule à chaque question : un redémarrage ne fait pas taire le silence du
    /// serveur, et une vérification réussie non plus, car un vieil état bien signé réussit toujours (PUB-S4).
    fn a_montrer(&self, horloge: i64, reseau: impl Fn() -> bool) -> String {
        let gardien = self.gardien.as_ref();
        if gardien.is_some_and(|g| g.retenue(horloge, true)) && reseau() {
            return confiance::Refus::Retenue.cle().into();
        }
        if self.erreur.is_empty()
            && let Some(Err(r)) = gardien.map(|g| g.valable(horloge))
        {
            return r.cle().into();
        }
        self.erreur.clone()
    }

    /// Range la réponse du registre, et rend la version à proposer.
    fn conclure(
        &mut self,
        lu: Result<Machine, (&'static str, String)>,
        horloge: i64,
        reseau: bool,
    ) -> Result<Option<Version>, Erreur> {
        match lu.and_then(|m| self.juger(&m, horloge).map(|()| m)) {
            Ok(machine) => {
                self.erreur.clear();
                Ok(self.memoire.proposition(&machine).cloned())
            }
            Err((cle, technique)) => {
                journal(&technique);
                self.erreur = cle.into();
                Err(Erreur::Refusee(self.a_montrer(horloge, || reseau)))
            }
        }
    }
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

/// Une action polkit par opération (ARC-006).
async fn autoriser(
    bus: &zbus::Connection,
    entete: &zbus::message::Header<'_>,
    action: &str,
) -> Result<(), Erreur> {
    let oui = abib_droits::permis(bus, entete, action).await?;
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

    /// Le retour que l'écran de connexion propose après deux sessions ratées. Refusé dans tout autre cas (MAJ-S6).
    async fn accepter_retour(
        &self,
        #[zbus(connection)] bus: &zbus::Connection,
        #[zbus(header)] entete: zbus::message::Header<'_>,
    ) -> Result<(), Erreur> {
        autoriser(bus, &entete, "sn.abib.maj.secourir").await?;
        let machine = bootc::statut().map_err(|e| refus(&e))?;
        let mut etat = prendre(&self.0);
        if !etat.memoire.retour_propose(&machine) {
            return Err(Erreur::VersionInconnue(String::new()));
        }
        bootc::revenir().map_err(|e| refus(&e))?;
        etat.memoire.quitter(machine.courante);
        garder(&etat.memoire);
        drop(etat);
        session::menu(false);
        Ok(())
    }

    /// Garde la version en cours sur le disque, ou la rend au cycle normal (MAJ-007). Chaque version gardée occupe `/boot`.
    async fn epingler(
        &self,
        oui: bool,
        #[zbus(connection)] bus: &zbus::Connection,
        #[zbus(header)] entete: zbus::message::Header<'_>,
    ) -> Result<(), Erreur> {
        autoriser(bus, &entete, "sn.abib.maj.revenir").await?;
        bootc::epingler(oui).map_err(|e| refus(&e))
    }

    /// Un retour est-il proposé, vers quelle version, et celle en cours est-elle épinglée ?
    fn gardes(&self) -> Result<(bool, String, bool), Erreur> {
        let machine = bootc::statut().map_err(|e| refus(&e))?;
        let propose = prendre(&self.0).memoire.retour_propose(&machine);
        Ok((propose, machine.precedente.map(|v| v.nom).unwrap_or_default(), machine.epinglee))
    }

    /// Étape (`a-jour`, `proposee`, `telechargement`, `prete`, `retour`), version courante, version visée, version
    /// précédente, version qui n'a pas démarré ici, semaines d'attente, clé de la dernière erreur.
    fn etat(&self) -> Result<Resume, Erreur> {
        let machine = bootc::statut().map_err(|e| refus(&e))?;
        let etat = prendre(&self.0);
        let nom = |v: Option<&Version>| v.map(|v| v.nom.clone()).unwrap_or_default();
        // Refusée par le gardien, elle ne se montre pas « disponible » : le bouton mentirait.
        let bonne = etat.juger(&machine, maintenant()).is_ok();
        let proposee = etat.memoire.proposition(&machine).filter(|_| bonne);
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
            etat.a_montrer(maintenant(), gardien::reseau_marche),
        ))
    }

    #[zbus(signal)]
    async fn progression(sortie: &SignalEmitter<'_>, op: u32, etape: &str, valeur: u8) -> zbus::Result<()>;
}

fn chercher(partage: &Partage) -> Result<Option<Version>, Erreur> {
    // La liste et l'état se lisent avant toute image (PUB-011). Un serveur muet ne fait attendre personne d'autre.
    let adresses = prendre(partage).gardien.as_ref().map(Gardien::adresses);
    let recus = adresses.map(|a| a.map(|a| gardien::telecharger(&a)));
    let (servi, valable) = {
        let mut etat = prendre(partage);
        match (&mut etat.gardien, recus) {
            (Some(g), Some(recus)) => (g.recevoir(maintenant(), recus), g.valable(maintenant())),
            _ => (false, Ok(())),
        }
    };
    let lu = valable
        .map_err(|r| (r.cle(), format!("{r:?}")))
        .and_then(|()| bootc::verifier().map_err(|e| (domaine::traduire(&e), e)));
    let reseau = servi || lu.is_ok() || gardien::reseau_marche();
    prendre(partage).conclure(lu, maintenant(), reseau)
}

fn preparer(partage: &Partage, bus: &zbus::Connection) -> Result<u32, Erreur> {
    let machine = bootc::statut().map_err(|e| refus(&e))?;
    let mut etat = prendre(partage);
    if let Some(gardien) = &mut etat.gardien {
        // Une liste a pu expirer depuis la dernière vérification : la politique le sait avant bootc.
        gardien.appliquer(maintenant());
    }
    etat.juger(&machine, maintenant()).map_err(|(cle, technique)| {
        journal(&technique);
        Erreur::Refusee(cle.into())
    })?;
    if etat.memoire.doit_attendre(&machine) {
        return Err(Erreur::Refusee("erreur-maj-essai".into()));
    }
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
    let depuis = etat.memoire.prete_depuis;
    // Noté avant la fin : bootc peut poser la version puis perdre le courant avant que l'on écrive.
    etat.memoire.noter_prete(voulue.clone(), maintenant());
    garder(&etat.memoire);
    let stricte = etat.gardien.is_some();
    drop(etat);
    let avant = machine.prete;
    let (partage, bus) = (Arc::clone(partage), bus.clone());
    std::thread::spawn(move || {
        let dire = |etape: &str, valeur: u8| {
            if let Ok(sortie) = SignalEmitter::new(&bus, "/sn/abib/Maj1") {
                let _ = zbus::block_on(Service::progression(&sortie, op, etape, valeur));
            }
        };
        let erreurs = bootc::suivre(&mut enfant, dire);
        let bon = enfant.wait().is_ok_and(|s| s.success());
        let mut prete = bootc::statut().ok().and_then(|m| m.prete);
        let pose = domaine::pose(avant.as_ref(), prete.as_ref(), &voulue);
        let echangee = stricte && pose == Pose::Echangee;
        if echangee {
            journal(&format!("version posée différente de l'annoncée : {prete:?}"));
            prete = None;
            if let Err(e) = bootc::retirer_prete() {
                journal(&e);
            }
        }
        let bon = bon && !echangee && prete.is_some() && pose != Pose::Inchangee;
        {
            let mut etat = prendre(&partage);
            etat.operation = None;
            match prete.clone().filter(|_| bon) {
                // L'empreinte posée fait foi, si le registre a changé pendant le téléchargement.
                Some(version) => {
                    etat.memoire.noter_prete(version, maintenant());
                    etat.erreur.clear();
                }
                None => {
                    // Celle qui était déjà prête l'est encore, et depuis la même date.
                    if pose == Pose::Inchangee {
                        etat.memoire.prete_depuis = depuis;
                    }
                    etat.memoire.attendue = prete;
                    // Annulée à la demande : bootc meurt sans rien dire, et ce n'est pas une erreur.
                    etat.erreur = if echangee {
                        confiance::Refus::Ecart.cle().into()
                    } else if erreurs.is_empty() {
                        String::new()
                    } else {
                        domaine::traduire(&erreurs).into()
                    };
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
    // Lancé par la clé d'installation, avant sa relecture : règle ce qu'elle a le droit d'installer, et s'arrête.
    if std::env::args().nth(1).as_deref() == Some("cle") {
        if !Gardien::regler_la_cle()? {
            journal("aucune clé racine dans cette image : la politique livrée décide seule");
        }
        return Ok(());
    }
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
    let gardien = Gardien::ouvrir(maintenant());
    if gardien.is_none() {
        journal("aucune clé racine dans cette image : la politique livrée décide seule");
    }
    let partage = Arc::new(Mutex::new(Etat { memoire, gardien, ..Etat::default() }));
    let bus = zbus::block_on(
        zbus::connection::Builder::system()
            .method_timeout(std::time::Duration::from_secs(120))
            .serve_at("/sn/abib/Maj1", Service(Arc::clone(&partage)))
            .name("sn.abib.Maj1")
            .build(),
    )?;
    let (guet, voie) = (Arc::clone(&partage), bus.clone());
    std::thread::spawn(move || session::guetter(&guet, &voie));
    planifier(&partage, &bus);
    Ok(())
}

#[cfg(test)]
#[allow(clippy::unwrap_used, reason = "essai")]
mod essais {
    use super::*;
    use domaine::JOUR;
    use gardien::essais::{Banc, JANVIER, RACINES, machine};

    /// Le service tel qu'il est après avoir lu ces deux textes.
    fn servi(banc: &Banc) -> Etat {
        let mut g = banc.gardien(JANVIER);
        let liste = banc.liste("1", "2027-01-01", "vieille", RACINES);
        let versions = banc.versions("1", "2027-01-01", "2027.01.2");
        g.recevoir(JANVIER, [Some(liste), Some(versions)]);
        Etat { gardien: Some(g), ..Etat::default() }
    }

    #[test]
    fn pub_s2_le_service_refuse_l_ancienne_version_et_garde_son_numero() {
        let banc = Banc::neuf("service-s2");
        let mut etat = servi(&banc);
        let (cle, technique) = etat.juger(&machine("2027.01.2", "2027.01.1"), JANVIER).unwrap_err();
        assert_eq!(cle, "erreur-maj-ecart");
        assert!(technique.contains("2027.01.1"), "le journal porte le numéro reçu : {technique}");
        assert!(etat.conclure(Ok(machine("2027.01.2", "2027.01.1")), JANVIER, true).is_err());
        assert_eq!(etat.a_montrer(JANVIER, || true), "erreur-maj-ecart");
        let bonne = etat.conclure(Ok(machine("2027.01.1", "2027.01.2")), JANVIER, true).unwrap();
        assert_eq!(bonne.unwrap().nom, "2027.01.2");
        assert_eq!(etat.a_montrer(JANVIER, || true), "");
        // Une liste expirée depuis la dernière vérification ne prépare plus rien (PUB-011).
        let tard = JANVIER + 200 * JOUR;
        assert_eq!(etat.juger(&machine("2027.01.1", "2027.01.2"), tard).unwrap_err().0, "erreur-maj-perimee");
    }

    #[test]
    fn pub_s4_l_avis_survit_a_une_verification_reussie_et_au_redemarrage() {
        let banc = Banc::neuf("service-s4");
        let mut etat = servi(&banc);
        let tard = JANVIER + 21 * JOUR;
        assert!(etat.conclure(Ok(machine("2027.01.2", "2027.01.2")), tard, true).is_ok());
        assert_eq!(etat.a_montrer(tard, || true), "erreur-maj-retenue");
        assert_eq!(etat.a_montrer(tard, || false), "", "sans réseau, le silence est normal");
        let relance = Etat { gardien: Some(banc.gardien(tard)), ..Etat::default() };
        assert_eq!(relance.a_montrer(tard, || true), "erreur-maj-retenue");
    }
}
