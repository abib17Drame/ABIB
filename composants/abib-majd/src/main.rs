// SPDX-License-Identifier: GPL-3.0-or-later
//! `sn.abib.Maj1` : vérifie, télécharge et prépare les versions. Ne redémarre jamais la machine (MAJ-005).
#![cfg_attr(
    test,
    allow(clippy::let_underscore_must_use, reason = "un essai range ses restes sans s'y arrêter")
)]
mod bootc;
mod confiance;
mod domaine;
mod gardien;
mod pose;
mod session;

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use domaine::{Controle, Machine, Memoire, PLACE, Version};
use gardien::Gardien;
use pose::{Gestes, Suite};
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

/// Un téléchargement en cours, et de quoi l'arrêter.
#[derive(Debug)]
struct Operation {
    numero: u32,
    fil: Option<std::os::fd::OwnedFd>,
    /// La personne l'a demandé : sa fin n'est pas une erreur.
    annulee: bool,
}

#[derive(Debug, Default)]
struct Etat {
    memoire: Memoire,
    operation: Option<Operation>,
    derniere: u32,
    /// La clé de la dernière erreur, montrée tant qu'un essai n'a pas réussi.
    erreur: String,
    /// Absent tant qu'aucune clé racine n'est dans l'image.
    gardien: Option<Gardien>,
    lieu: PathBuf,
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

impl Etat {
    /// Ce qui n'est pas écrit sera oublié au redémarrage : le dire vaut mieux que l'annoncer fait.
    fn ecrire(&self) -> Result<(), Erreur> {
        abib_etat::garder(&self.lieu, &self.memoire).map_err(|e| {
            journal(&format!("mémoire non écrite : {e}"));
            let plein = e.kind() == std::io::ErrorKind::StorageFull;
            Erreur::Refusee(if plein { "erreur-maj-place" } else { "erreur-maj-inconnue" }.into())
        })
    }

    /// La version fautive s'écrit d'abord : sinon elle reviendrait se proposer après le redémarrage.
    fn quitter(&mut self, fautive: Version, revenir: &dyn Fn() -> Result<(), Erreur>) -> Result<(), Erreur> {
        let avant = self.memoire.clone();
        self.memoire.quitter(fautive);
        let issue = self.ecrire().and_then(|()| revenir());
        if issue.is_err() {
            self.memoire = avant;
            garder(&self.lieu, &self.memoire);
        }
        issue
    }

    /// Range la fin d'une préparation. Vrai si la version voulue est prête.
    fn ranger(&mut self, suite: Suite, fini: bool, erreurs: &str, depuis: i64) -> bool {
        // Sans opération, on relit après coup : la machine s'est éteinte pendant le téléchargement, et rien n'a raté.
        let annulee = self.operation.take().is_none_or(|o| o.annulee);
        let rate = || {
            if annulee {
                String::new()
            } else {
                // Arrêté par manque de mémoire, il ne dit rien : la personne doit le savoir quand même.
                domaine::traduire(erreurs).to_owned()
            }
        };
        if !matches!(suite, Suite::EnAttente(_)) {
            self.memoire.controle = None;
        }
        let bon = match suite {
            Suite::Posee(version) if fini => {
                // L'empreinte posée fait foi.
                self.memoire.noter_prete(version, maintenant());
                self.erreur.clear();
                true
            }
            Suite::Posee(version) => {
                self.memoire.attendue = Some(version);
                self.erreur = rate();
                false
            }
            // Celle qui était déjà prête l'est encore, et depuis la même date.
            Suite::Rien(prete) => {
                self.memoire.prete_depuis = depuis;
                self.memoire.attendue = prete;
                self.erreur = rate();
                false
            }
            Suite::Ecartee(prete) => {
                self.memoire.attendue = prete;
                self.erreur = confiance::Refus::Ecart.cle().into();
                false
            }
            Suite::EnAttente(etrangere) => {
                let cause = if etrangere { confiance::Refus::Ecart } else { confiance::Refus::Panne };
                self.erreur = cause.cle().into();
                false
            }
        };
        garder(&self.lieu, &self.memoire);
        bon
    }
}

type Partage = Arc<Mutex<Etat>>;

fn prendre(partage: &Partage) -> MutexGuard<'_, Etat> {
    partage.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Pour ce qui se refait seul au prochain passage. Le reste passe par [`Etat::ecrire`].
fn garder(lieu: &Path, memoire: &Memoire) {
    if let Err(e) = abib_etat::garder(lieu, memoire) {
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

fn place_libre() -> std::io::Result<u64> {
    let v = rustix::fs::statvfs("/sysroot")?;
    Ok(v.f_bavail.saturating_mul(v.f_frsize))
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

impl Service {
    /// Changer le démarrage pendant qu'une version se pose mêlerait les deux.
    fn libre(&self) -> Result<(), Erreur> {
        match &prendre(&self.0).operation {
            Some(operation) => Err(Erreur::DejaEnCours(operation.numero.to_string())),
            None => Ok(()),
        }
    }
}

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
        let mut etat = prendre(&self.0);
        let inconnue = || Erreur::OperationInconnue(op.to_string());
        let operation = etat.operation.as_mut().filter(|o| o.numero == op).ok_or_else(inconnue)?;
        let fil = operation.fil.as_ref().ok_or_else(inconnue)?;
        rustix::process::pidfd_send_signal(fil, rustix::process::Signal::TERM)
            .map_err(|e| refus(&e.to_string()))?;
        operation.annulee = true;
        Ok(())
    }

    /// `precedente` ou `courante`. Le changement attend le prochain redémarrage, demandé par la personne.
    async fn choisir_demarrage(
        &self,
        version: &str,
        #[zbus(connection)] bus: &zbus::Connection,
        #[zbus(header)] entete: zbus::message::Header<'_>,
    ) -> Result<(), Erreur> {
        autoriser(bus, &entete, "sn.abib.maj.revenir").await?;
        let retour = match version {
            "precedente" => true,
            "courante" => false,
            _ => return Err(Erreur::VersionInconnue(version.into())),
        };
        let _seul = un_geste();
        self.libre()?;
        basculer(retour, &bootc::statut, &bootc::revenir)
    }

    /// Le retour que l'écran de connexion propose après deux sessions ratées. Refusé dans tout autre cas (MAJ-S6).
    async fn accepter_retour(
        &self,
        #[zbus(connection)] bus: &zbus::Connection,
        #[zbus(header)] entete: zbus::message::Header<'_>,
    ) -> Result<(), Erreur> {
        autoriser(bus, &entete, "sn.abib.maj.secourir").await?;
        let _seul = un_geste();
        self.libre()?;
        let machine = bootc::statut().map_err(|e| refus(&e))?;
        let mut etat = prendre(&self.0);
        if !etat.memoire.retour_propose(&machine) {
            return Err(Erreur::VersionInconnue(String::new()));
        }
        etat.quitter(machine.courante, &|| basculer(true, &bootc::statut, &bootc::revenir))?;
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
        let _seul = un_geste();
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
    {
        // Une préparation lancée pendant cette relecture perdrait son opération.
        let _seul = un_geste();
        controler(partage);
    }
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

/// Lance la préparation. L'intention s'écrit avant bootc : il peut poser la version, puis perdre le courant.
fn preparer(partage: &Partage, bus: &zbus::Connection) -> Result<u32, Erreur> {
    let _seul = un_geste();
    if !controler(partage) {
        return Err(Erreur::Refusee(confiance::Refus::Panne.cle().into()));
    }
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
    if let Some(operation) = &etat.operation {
        return Err(Erreur::DejaEnCours(operation.numero.to_string()));
    }
    let voulue =
        etat.memoire.proposition(&machine).cloned().ok_or_else(|| Erreur::VersionInconnue(String::new()))?;
    let assez = place_suffit(place_libre());
    if let Err(cle) = assez {
        etat.erreur = cle.into();
        return Err(Erreur::Refusee(cle.into()));
    }
    let avant = etat.memoire.clone();
    etat.memoire.noter_prete(voulue.clone(), maintenant());
    let stricte = etat.gardien.is_some();
    etat.memoire.controle = Some(Controle { voulue, avant: machine.prete, stricte });
    if let Err(e) = etat.ecrire() {
        etat.memoire = avant;
        return Err(e);
    }
    // Jusqu'à la relecture, une extinction ne pose rien.
    let lancee = pose::retenir(true).and_then(|()| bootc::preparer());
    let mut enfant = match lancee {
        Ok(enfant) => enfant,
        Err(e) => {
            etat.memoire = avant;
            garder(&etat.lieu, &etat.memoire);
            if let Err(e) = pose::retenir(false) {
                journal(&e);
            }
            return Err(refus(&e));
        }
    };
    etat.derniere += 1;
    let op = etat.derniere;
    // Un numéro de processus se réutilise. Ce fil ne vise que celui-ci.
    let fil = rustix::process::pidfd_open(
        rustix::process::Pid::from_child(&enfant),
        rustix::process::PidfdFlags::empty(),
    );
    etat.operation = Some(Operation { numero: op, fil: fil.ok(), annulee: false });
    drop(etat);
    let depuis = avant.prete_depuis;
    let (partage, bus) = (Arc::clone(partage), bus.clone());
    std::thread::spawn(move || {
        let dire = |etape: &str, valeur: u8| {
            if let Ok(sortie) = SignalEmitter::new(&bus, "/sn/abib/Maj1") {
                #[expect(clippy::let_underscore_must_use, reason = "un signal perdu ne défait rien")]
                let _ = zbus::block_on(Service::progression(&sortie, op, etape, valeur));
            }
        };
        let erreurs = bootc::suivre(&mut enfant, dire);
        let fini = enfant.wait().is_ok_and(|s| s.success());
        if !erreurs.is_empty() {
            journal(&erreurs);
        }
        let suite = relire(&partage);
        let bon = prendre(&partage).ranger(suite, fini, &erreurs, depuis);
        dire(if bon { "prete" } else { "echec" }, 100);
    });
    Ok(op)
}

fn place_suffit(libre: std::io::Result<u64>) -> Result<(), &'static str> {
    match libre {
        Ok(octets) if octets >= PLACE => Ok(()),
        Ok(_) => Err("erreur-maj-place"),
        // Une place que l'on ne sait pas mesurer n'est pas une place libre.
        Err(e) => {
            journal(&format!("place non mesurée : {e}"));
            Err("erreur-maj-inconnue")
        }
    }
}

/// Ce que bootc a posé. Il range encore quand il rend la main : on insiste un peu.
fn relire(partage: &Partage) -> Suite {
    let Some(controle) = prendre(partage).memoire.controle.clone() else { return Suite::Rien(None) };
    let gestes = Gestes { statut: &bootc::statut, retirer: &bootc::retirer_prete, retenir: &pose::retenir };
    for _ in 0..4 {
        match pose::conclure(&controle, &gestes) {
            Suite::EnAttente(_) => std::thread::sleep(Duration::from_secs(5)),
            suite => return suite,
        }
    }
    pose::conclure(&controle, &gestes)
}

/// Une préparation dont le résultat n'a pas été relu : on y revient. Faux : rien n'est sûr encore.
fn controler(partage: &Partage) -> bool {
    let etat = prendre(partage);
    if etat.operation.is_some() || etat.memoire.controle.is_none() {
        return true;
    }
    let depuis = etat.memoire.prete_depuis;
    drop(etat);
    let suite = relire(partage);
    let sur = !matches!(suite, Suite::EnAttente(_));
    prendre(partage).ranger(suite, true, "", depuis);
    sur
}

/// `bootc rollback` est une bascule : appelé deux fois, il s'annule. Le statut se relit donc avant, et après.
fn basculer(
    retour: bool,
    statut: &dyn Fn() -> Result<Machine, String>,
    revenir: &dyn Fn() -> Result<(), String>,
) -> Result<(), Erreur> {
    let machine = statut().map_err(|e| refus(&e))?;
    if retour && machine.precedente.is_none() && !machine.retour_choisi {
        return Err(Erreur::VersionInconnue("precedente".into()));
    }
    if machine.retour_choisi == retour {
        return Ok(());
    }
    revenir().map_err(|e| refus(&e))?;
    if statut().map_err(|e| refus(&e))?.retour_choisi == retour {
        Ok(())
    } else {
        Err(refus("le choix du démarrage n'a pas tenu"))
    }
}

/// Un seul geste à la fois sur ce qui démarrera.
fn un_geste() -> MutexGuard<'static, ()> {
    static GESTES: Mutex<()> = Mutex::new(());
    GESTES.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Une fois par jour, à une heure tirée au sort par machine : le registre ne reçoit pas tout le monde ensemble.
fn planifier(partage: &Partage, bus: &zbus::Connection) {
    let mut hasard = [0_u8; 2];
    #[expect(
        clippy::let_underscore_must_use,
        reason = "sans hasard, seule l'heure de la recherche se répète"
    )]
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
            garder(Path::new(MEMOIRE), &memoire);
        }
        Err(e) => journal(&e),
    }
    let gardien = Gardien::ouvrir(maintenant());
    if gardien.is_none() {
        journal("aucune clé racine dans cette image : la politique livrée décide seule");
    }
    let partage = Arc::new(Mutex::new(Etat { memoire, gardien, lieu: MEMOIRE.into(), ..Etat::default() }));
    let bus = zbus::block_on(
        zbus::connection::Builder::system()
            .method_timeout(std::time::Duration::from_secs(120))
            .serve_at("/sn/abib/Maj1", Service(Arc::clone(&partage)))
            .name("sn.abib.Maj1")
            .build(),
    )?;
    let (guet, voie) = (Arc::clone(&partage), bus.clone());
    std::thread::spawn(move || session::guetter(&guet, &voie));
    // Ce service relancé au milieu d'une préparation la relit avant tout.
    controler(&partage);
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

    fn version(nom: &str) -> Version {
        Version { nom: nom.into(), empreinte: format!("sha256:{nom}") }
    }

    #[test]
    fn maj_s6_un_retour_qui_ne_s_ecrit_pas_n_est_pas_accepte() {
        let ici = std::env::temp_dir().join(format!("abib-majd-ecrire-{}", std::process::id()));
        std::fs::create_dir_all(ici.join("pleine/x")).unwrap();
        let fait = std::cell::Cell::new(0);
        let revenir = || {
            fait.set(fait.get() + 1);
            Ok(())
        };
        let mut etat = Etat { lieu: ici.join("pleine"), ..Etat::default() };
        assert!(etat.quitter(version("2"), &revenir).is_err());
        assert_eq!((fait.get(), etat.memoire.refusees.len()), (0, 0), "rien n'a bougé");
        etat.lieu = ici.join("maj.json");
        assert!(etat.quitter(version("2"), &|| Err(Erreur::Refusee("x".into()))).is_err());
        assert!(etat.memoire.refusees.is_empty(), "le retour a raté : la version n'est pas quittée");
        etat.quitter(version("2"), &revenir).unwrap();
        let relue: Memoire = abib_etat::lire(&etat.lieu).unwrap().unwrap();
        assert_eq!((fait.get(), relue.refusees), (1, vec![version("2")]));
        std::fs::remove_dir_all(ici).unwrap();
    }

    #[test]
    fn maj_s6_deux_demandes_de_retour_ne_s_annulent_pas() {
        let choisi = std::cell::Cell::new(false);
        let statut = || {
            let precedente = Some(version("1"));
            Ok(Machine {
                courante: version("2"),
                precedente,
                retour_choisi: choisi.get(),
                ..Machine::default()
            })
        };
        let revenir = || {
            choisi.set(!choisi.get());
            Ok(())
        };
        for retour in [true, true, false, false] {
            basculer(retour, &statut, &revenir).unwrap();
            assert_eq!(choisi.get(), retour);
        }
        assert!(basculer(true, &statut, &|| Ok(())).is_err(), "un succès qui ne change rien n'en est pas un");
    }

    #[test]
    fn maj_011_une_fin_muette_ou_une_place_inconnue_se_dit() {
        let fini = |annulee: bool, erreurs: &str| {
            let operation = Some(Operation { numero: 1, fil: None, annulee });
            let lieu = std::env::temp_dir().join(format!("abib-majd-fin-{}/m.json", std::process::id()));
            let mut etat = Etat { operation, lieu, ..Etat::default() };
            assert!(!etat.ranger(Suite::Rien(None), false, erreurs, 0));
            assert!(etat.operation.is_none());
            etat.erreur
        };
        assert_eq!(fini(true, ""), "");
        assert_eq!(fini(false, ""), "erreur-maj-inconnue");
        assert_eq!(fini(false, "no space left"), "erreur-maj-place");
        assert_eq!(place_suffit(Err(std::io::ErrorKind::Other.into())), Err("erreur-maj-inconnue"));
        assert_eq!((place_suffit(Ok(PLACE)), place_suffit(Ok(1))), (Ok(()), Err("erreur-maj-place")));
    }

    #[test]
    fn maj_002_une_version_non_relue_garde_son_controle() {
        let lieu = std::env::temp_dir().join(format!("abib-majd-controle-{}/m.json", std::process::id()));
        let mut etat = Etat { lieu: lieu.clone(), ..Etat::default() };
        etat.memoire.controle = Some(Controle { voulue: version("2"), avant: None, stricte: true });
        assert!(!etat.ranger(Suite::EnAttente(true), true, "", 0));
        assert_eq!(etat.erreur, "erreur-maj-ecart");
        let mut relue: Memoire = abib_etat::lire(&lieu).unwrap().unwrap();
        assert!(relue.controle.is_some(), "un redémarrage du service ne l'oublie pas");
        assert!(etat.ranger(Suite::Posee(version("2")), true, "", 0));
        relue = abib_etat::lire(&lieu).unwrap().unwrap();
        assert_eq!((relue.controle, relue.attendue), (None, Some(version("2"))));
        std::fs::remove_dir_all(lieu.parent().unwrap()).unwrap();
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
