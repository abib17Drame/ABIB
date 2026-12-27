// SPDX-License-Identifier: GPL-3.0-or-later
//! `sn.abib.Temoin1` : ce qui sort, par application, et la coupure. Dort tant que rien ne sort.
mod cameras;
mod domaine;
mod historique;
mod noms;
mod noyau;
mod recensement;

use std::collections::HashMap;
use std::net::IpAddr;
use std::os::fd::AsFd;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use domaine::{Application, Coupures, Recents, SYSTEME};
use historique::Historique;
use noms::Noms;
use noyau::{Appels, Noyau, Resultat};
use recensement::Recensement;
use rustix::event::{PollFd, PollFlags, Timespec};
use zbus::message::Header;
use zbus::object_server::SignalEmitter;

const ETAT: &str = "/var/lib/abib/temoin";
/// Entre deux lectures, tant que quelque chose sort.
const PAS: i64 = 450;

#[derive(Debug, zbus::DBusError)]
#[zbus(prefix = "sn.abib.Erreur.Temoin")]
enum Erreur {
    #[zbus(error)]
    Bus(zbus::Error),
    NonAutorisee(String),
    /// Couper un service partagé couperait tout le monde.
    ServicePartage(String),
    /// Coupé, sauf au moins une caméra qui n'est pas en USB.
    CameraRestante(String),
    NonEcrite(String),
}

struct Etat {
    noyau: Noyau,
    recensement: Recensement,
    coupures: Coupures,
    recents: Recents,
    historique: Historique,
    noms: Noms,
    vus: HashMap<u64, u64>,
    destinations: HashMap<(u64, IpAddr), u64>,
    dossier: PathBuf,
}

type Partage = Arc<Mutex<Etat>>;
/// Clé, nom, octets depuis cinq secondes, octets du jour, coupée.
type Ligne = (String, String, u64, u64, bool);

fn prendre(partage: &Partage) -> MutexGuard<'_, Etat> {
    partage.lock().unwrap_or_else(PoisonError::into_inner)
}

#[allow(clippy::print_stderr, reason = "journald recueille l'erreur standard")]
fn journal(texte: &str) {
    eprintln!("{texte}");
}

fn secondes() -> i64 {
    chrono::Utc::now().timestamp()
}

/// Une horloge qui ne recule pas, pour les cinq secondes.
fn millis() -> i64 {
    let t = rustix::time::clock_gettime(rustix::time::ClockId::Boottime);
    t.tv_sec.saturating_mul(1000).saturating_add(t.tv_nsec / 1_000_000)
}

fn minuit() -> i64 {
    let jour = chrono::Local::now().date_naive().and_time(chrono::NaiveTime::MIN);
    jour.and_local_timezone(chrono::Local).earliest().map_or(0, |t| t.timestamp())
}

/// Applique ce qui est coupé à une application qui vient d'être reconnue. La coupure d'abord.
fn admettre(noyau: &mut Noyau, coupures: &Coupures, id: u64, qui: &Application) -> Resultat<()> {
    let maintenant = secondes();
    match coupures.de(qui, maintenant) {
        Some(c) => noyau.couper(id, c.fin.map(|f| f - maintenant))?,
        None => noyau.rendre(id),
    }
    noyau.connaitre(id)
}

impl Etat {
    fn admettre(&mut self, neuves: Vec<(u64, Application)>) {
        for (id, qui) in neuves {
            if let Err(e) = admettre(&mut self.noyau, &self.coupures, id, &qui) {
                journal(&format!("application non suivie : {e}"));
            }
        }
    }

    /// Relit les compteurs. Vrai s'il reste quelque chose à montrer.
    fn relever(&mut self) -> bool {
        let (instant, maintenant) = (millis(), secondes());
        self.noms.lire();
        for (id, total) in self.noyau.envois() {
            let avant = self.vus.insert(id, total).unwrap_or(0);
            // La table du noyau oublie les plus anciennes : le compteur repart alors de zéro.
            let neuf = total.checked_sub(avant).unwrap_or(total);
            if neuf > 0 {
                let qui = self.recensement.connus.get(&id).cloned().unwrap_or_else(Application::systeme);
                self.recents.ajouter(&qui, instant, neuf);
            }
        }
        for (vers, total) in self.noyau.destinations() {
            let avant = self.destinations.insert(vers, total).unwrap_or(0);
            let neuf = total.checked_sub(avant).unwrap_or(total);
            if neuf > 0 {
                let qui = self.recensement.connus.get(&vers.0).cloned().unwrap_or_else(Application::systeme);
                self.historique.ajouter(&qui, self.noms.de(vers.1), maintenant, neuf);
            }
        }
        self.recents.vieillir(instant)
    }

    /// Le disque d'abord : une coupure annoncée survit à une panne de courant.
    fn regler(&mut self) -> Resultat<()> {
        abib_etat::garder(&self.dossier.join("coupures.json"), &self.coupures)?;
        self.accorder()
    }

    fn accorder(&mut self) -> Resultat<()> {
        let maintenant = secondes();
        let prudence = self.coupures.derniere().map(|f| f.map(|f| f - maintenant));
        self.noyau.regler(prudence, self.coupures.tout)?;
        let connus: Vec<_> = self.recensement.connus.iter().map(|(id, qui)| (*id, qui.clone())).collect();
        self.admettre(connus);
        Ok(())
    }

    fn lignes(&mut self, compte: u32) -> Vec<Ligne> {
        let maintenant = secondes();
        self.recents.vieillir(millis());
        let mut jour = self.historique.depuis(compte, minuit(), maintenant).unwrap_or_default();
        // Coupée hier et muette depuis : il faut pouvoir la rendre.
        for c in &self.coupures.applications {
            if c.qui.compte == compte && !jour.iter().any(|(qui, _)| *qui == c.qui) {
                jour.push((c.qui.clone(), 0));
            }
        }
        jour.into_iter()
            .map(|(qui, octets)| {
                let coupee = self.coupures.de(&qui, maintenant).is_some();
                (qui.cle.clone(), qui.cle.clone(), self.recents.de(&qui), octets, coupee)
            })
            .collect()
    }

    fn debrancher(&mut self) -> bool {
        let (neuves, reste) = cameras::couper(Path::new(cameras::RACINE));
        for camera in neuves {
            if !self.coupures.cameras.contains(&camera) {
                self.coupures.cameras.push(camera);
            }
        }
        reste
    }
}

struct Service(Partage);

impl Service {
    fn garder(&self, faire: impl FnOnce(&mut Coupures)) -> Result<(), Erreur> {
        let mut etat = prendre(&self.0);
        faire(&mut etat.coupures);
        etat.regler().map_err(|e| {
            journal(&format!("coupure non appliquée : {e}"));
            Erreur::NonEcrite(e.to_string())
        })
    }
}

fn application(compte: u32, cle: &str) -> Result<Application, Erreur> {
    if cle == SYSTEME {
        Err(Erreur::ServicePartage(cle.into()))
    } else {
        Ok(Application { compte, cle: cle.into() })
    }
}

#[zbus::interface(name = "sn.abib.Temoin1")]
impl Service {
    /// Ce que l'appelant a envoyé aujourd'hui, du plus gros au plus petit.
    async fn etat(
        &self,
        #[zbus(connection)] bus: &zbus::Connection,
        #[zbus(header)] entete: Header<'_>,
    ) -> Result<Vec<Ligne>, Erreur> {
        let compte = abib_droits::compte(bus, &entete).await?;
        Ok(prendre(&self.0).lignes(compte))
    }

    /// Domaine ou adresse, octets, dernière heure. `depuis` : heure universelle.
    async fn historique(
        &self,
        #[zbus(connection)] bus: &zbus::Connection,
        #[zbus(header)] entete: Header<'_>,
        cle: &str,
        depuis: i64,
    ) -> Result<Vec<(String, u64, i64)>, Erreur> {
        let compte = if cle == SYSTEME { 0 } else { abib_droits::compte(bus, &entete).await? };
        let qui = Application { compte, cle: cle.into() };
        let lu = prendre(&self.0).historique.detail(&qui, depuis, secondes());
        lu.map_err(|e| Erreur::NonEcrite(e.to_string()))
    }

    /// `duree` en secondes. Zéro : jusqu'à nouvel ordre.
    async fn couper(
        &self,
        #[zbus(connection)] bus: &zbus::Connection,
        #[zbus(header)] entete: Header<'_>,
        #[zbus(signal_emitter)] emetteur: SignalEmitter<'_>,
        cle: &str,
        duree: u32,
    ) -> Result<(), Erreur> {
        let qui = application(abib_droits::compte(bus, &entete).await?, cle)?;
        let fin = (duree > 0).then(|| secondes() + i64::from(duree));
        self.garder(|c| c.couper(qui, fin))?;
        Ok(Self::etat_change(&emetteur).await?)
    }

    async fn retablir(
        &self,
        #[zbus(connection)] bus: &zbus::Connection,
        #[zbus(header)] entete: Header<'_>,
        #[zbus(signal_emitter)] emetteur: SignalEmitter<'_>,
        cle: &str,
    ) -> Result<(), Erreur> {
        let qui = application(abib_droits::compte(bus, &entete).await?, cle)?;
        self.garder(|c| {
            c.rendre(&qui);
        })?;
        Ok(Self::etat_change(&emetteur).await?)
    }

    /// Le réseau et les caméras de toute la machine. Ne touche pas aux coupures plus anciennes.
    async fn tout_couper(
        &self,
        #[zbus(connection)] bus: &zbus::Connection,
        #[zbus(header)] entete: Header<'_>,
        #[zbus(signal_emitter)] emetteur: SignalEmitter<'_>,
        couper: bool,
    ) -> Result<(), Erreur> {
        const ACTION: &str = "sn.abib.temoin.tout-couper";
        if !abib_droits::permis(bus, &entete, ACTION).await? {
            return Err(Erreur::NonAutorisee(ACTION.into()));
        }
        let reste = {
            let mut etat = prendre(&self.0);
            etat.coupures.tout = couper;
            if couper {
                etat.debrancher()
            } else {
                cameras::rendre(&std::mem::take(&mut etat.coupures.cameras));
                false
            }
        };
        self.garder(|_| {})?;
        Self::etat_change(&emetteur).await?;
        if reste { Err(Erreur::CameraRestante(String::new())) } else { Ok(()) }
    }

    /// Efface l'historique de l'appelant et celui du système (VIE-005).
    async fn oublier(
        &self,
        #[zbus(connection)] bus: &zbus::Connection,
        #[zbus(header)] entete: Header<'_>,
    ) -> Result<(), Erreur> {
        let compte = abib_droits::compte(bus, &entete).await?;
        prendre(&self.0).historique.oublier(compte).map_err(|e| Erreur::NonEcrite(e.to_string()))
    }

    #[zbus(property)]
    fn tout_est_coupe(&self) -> bool {
        prendre(&self.0).coupures.tout
    }

    /// Sans contenu : chacun relit ce qui le concerne (CTR-006).
    #[zbus(signal)]
    async fn etat_change(emetteur: &SignalEmitter<'_>) -> zbus::Result<()>;
}

/// Dort jusqu'à un appel du noyau, une application neuve ou une réponse de nom.
fn dormir(partage: &Partage, appels: &Appels, attente: Option<i64>) -> Resultat<()> {
    // Les descripteurs se dupliquent : le verrou ne tient pas pendant le sommeil.
    let (arbre, noms) = {
        let etat = prendre(partage);
        let noms = etat.noms.flux.as_ref().map(|f| f.as_fd().try_clone_to_owned()).transpose()?;
        (etat.recensement.fd.try_clone()?, noms)
    };
    let anneau = appels.0.as_fd();
    let mut fds = vec![PollFd::new(&anneau, PollFlags::IN), PollFd::new(&arbre, PollFlags::IN)];
    fds.extend(noms.as_ref().map(|n| PollFd::new(n, PollFlags::IN)));
    let attente = attente.map(|m| Timespec { tv_sec: m / 1000, tv_nsec: (m % 1000) * 1_000_000 });
    match rustix::event::poll(&mut fds, attente.as_ref()) {
        Ok(_) | Err(rustix::io::Errno::INTR) => Ok(()),
        Err(e) => Err(e.into()),
    }
}

fn surveiller(partage: &Partage, mut appels: Appels, bus: &zbus::Connection) -> Resultat<()> {
    let emetteur = SignalEmitter::new(bus, "/sn/abib/Temoin1")?;
    let (mut prochaine, mut ecriture) = (None, millis());
    loop {
        // Une caméra branchée pendant que tout est coupé doit l'être aussi.
        let tout = prendre(partage).coupures.tout.then_some(2000);
        let attente = prochaine.map(|p: i64| (p - millis()).max(0));
        dormir(partage, &appels, attente.or(tout))?;
        let ids = appels.lire();
        let mut etat = prendre(partage);
        etat.noms.lire();
        let neuves = etat.recensement.lire();
        etat.admettre(neuves);
        if ids.iter().any(|id| *id != 0 && !etat.recensement.connus.contains_key(id)) {
            let neuves = etat.recensement.tout_lire();
            etat.admettre(neuves);
        }
        if tout.is_some() {
            etat.debrancher();
        }
        if !ids.is_empty() && prochaine.is_none() {
            prochaine = Some(millis() + PAS);
        }
        if prochaine.is_none_or(|p| millis() < p) {
            continue;
        }
        let actif = etat.relever();
        prochaine = actif.then(|| millis() + PAS);
        if etat.coupures.expirer(secondes()) {
            etat.regler()?;
        }
        if !actif || millis() - ecriture > 60_000 {
            ecriture = millis();
            etat.historique.ecrire(secondes())?;
        }
        drop(etat);
        zbus::block_on(Service::etat_change(&emetteur))?;
    }
}

fn main() -> Resultat<()> {
    // Le banc d'essai donne un arbre à lui. La machine n'en donne pas.
    let lieu =
        |cle: &str, usage: &str| std::env::var_os(cle).map_or_else(|| PathBuf::from(usage), PathBuf::from);
    let racine = lieu("ABIB_CGROUP", "/sys/fs/cgroup");
    let profondeur = std::env::var("ABIB_PROFONDEUR").ok().and_then(|p| p.parse().ok()).unwrap_or(5);
    let dossier = lieu("ABIB_TEMOIN", ETAT);
    std::fs::create_dir_all(&dossier)?;
    let mut coupures: Coupures = match abib_etat::lire(&dossier.join("coupures.json")) {
        Ok(lues) => lues.unwrap_or_default(),
        Err(e) => {
            // Rien ne dit plus qui était coupé : tout attend un geste plutôt que de sortir sans accord.
            journal(&format!("coupures illisibles, tout reste coupé : {e}"));
            Coupures { tout: true, ..Coupures::default() }
        }
    };
    coupures.expirer(secondes());
    let mut recensement = Recensement::nouveau(racine.clone())?;
    recensement.tout_lire();
    let epingles = lieu("ABIB_EPINGLES", "/sys/fs/bpf/abib-temoin");
    let (noyau, appels) = Noyau::poser(&racine, &epingles, profondeur, |noyau| {
        let maintenant = secondes();
        noyau.regler(coupures.derniere().map(|f| f.map(|f| f - maintenant)), coupures.tout)?;
        for (id, qui) in &recensement.connus {
            admettre(noyau, &coupures, *id, qui)?;
        }
        Ok(())
    })?;
    let mut noms = Noms::default();
    if let Err(e) = noms.brancher() {
        journal(&format!("noms de domaine indisponibles, les adresses les remplacent : {e}"));
    }
    let historique = Historique::ouvrir(&dossier.join("historique.sqlite"))?;
    // Après une relance, ce que le noyau a compté sans témoin appartient au passé.
    let vus = noyau.envois().into_iter().collect();
    let destinations = noyau.destinations().into_iter().collect();
    let etat = Etat {
        noyau,
        recensement,
        coupures,
        recents: Recents::default(),
        historique,
        noms,
        vus,
        destinations,
        dossier,
    };
    let partage = Arc::new(Mutex::new(etat));
    let bus = zbus::block_on(
        zbus::connection::Builder::system()
            .method_timeout(std::time::Duration::from_secs(120))
            .serve_at("/sn/abib/Temoin1", Service(Arc::clone(&partage)))
            .name("sn.abib.Temoin1")
            .build(),
    )?;
    surveiller(&partage, appels, &bus)
}
