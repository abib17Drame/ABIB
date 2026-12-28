// SPDX-License-Identifier: GPL-3.0-or-later
//!     abib-fil               le Fil
//!     abib-fil sauvegarde    la copie ailleurs
//!
//! `sn.abib.Fil1` : garde les états passés des documents, et les rend.
#![cfg_attr(
    test,
    allow(clippy::let_underscore_must_use, reason = "un essai range ses restes sans s'y arrêter")
)]
mod apercu;
mod base;
mod depot;
mod domaine;
mod essais;
mod guet;
mod place;
mod sauvegarde;

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicI64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use base::Trou;
use depot::{Depot, Echec};
use domaine::{Horodatage, SECONDE};
use guet::{Guet, Nouvelle};
use zbus::object_server::SignalEmitter;

abib_textes::textes!("sauvegarde");

#[derive(Debug, zbus::DBusError)]
#[zbus(prefix = "sn.abib.Erreur.Fil")]
enum Erreur {
    #[zbus(error)]
    Bus(zbus::Error),
    PointInconnu(String),
    FichierOuvert(String),
    PlaceInsuffisante(String),
    PorteeInconnue(String),
    LectureImpossible(String),
}

impl From<Echec> for Erreur {
    fn from(echec: Echec) -> Self {
        match echec {
            Echec::PointInconnu => Self::PointInconnu(String::new()),
            Echec::Ouvert => Self::FichierOuvert(String::new()),
            Echec::Place => Self::PlaceInsuffisante(String::new()),
            // Sans le chemin : une erreur finit dans un journal (CTR-006).
            Echec::Disque(e) => Self::LectureImpossible(e.kind().to_string()),
            Echec::Base(e) => Self::LectureImpossible(e.to_string()),
        }
    }
}

struct Etat {
    depot: Depot,
    /// Le Fil ne prend rien avant cet instant.
    suspendu: Horodatage,
}

/// Le délai entre deux regards pendant une pause.
const PAUSE: Duration = Duration::from_secs(5);

/// Sans nouvelle, le délai entre deux regards aux dossiers suivis.
const REGARD: Duration = Duration::from_mins(1);

type Partage = Arc<Mutex<Etat>>;

fn prendre(partage: &Partage) -> MutexGuard<'_, Etat> {
    partage.lock().unwrap_or_else(PoisonError::into_inner)
}

fn horloge() -> Horodatage {
    chrono::Utc::now().timestamp_micros()
}

struct Service(Partage);

/// Nature (`point`, `depart`, `avant` ou `trou:<raison>`), identifiant, début, fin, taille.
type Ligne = (String, String, i64, i64, i64);

/// Genre, chemin, écarts.
type Vue = (String, String, Vec<(String, String)>);

fn fichier(portee: &str) -> Result<PathBuf, Erreur> {
    let chemin = portee.strip_prefix("fichier:").map(PathBuf::from).filter(|c| c.is_absolute());
    chemin.ok_or_else(|| Erreur::PorteeInconnue(String::new()))
}

#[zbus::interface(name = "sn.abib.Fil1")]
impl Service {
    /// `fichier:<chemin>` ou `recents`. Du plus récent au plus ancien. Les trous sont à leur place dans la liste.
    fn lister(&self, portee: &str, depuis: i64, limite: u32) -> Result<Vec<Ligne>, Erreur> {
        let etat = prendre(&self.0);
        let base = &etat.depot.base;
        if portee == "recents" {
            let tout = base.recents(limite.min(500)).map_err(Echec::from)?;
            let ligne = |(c, fin, debut, n): base::Recent| {
                ("fichier".into(), c.to_string_lossy().into_owned(), debut, fin, n)
            };
            return Ok(tout.into_iter().map(ligne).collect());
        }
        let chemin = fichier(portee)?;
        let Some(fichier) = base.connu(&chemin).map_err(Echec::from)? else { return Ok(Vec::new()) };
        let points = base.points(fichier, depuis, limite.min(5000)).map_err(Echec::from)?;
        let debut = points.last().map_or(depuis, |p| p.instant).max(depuis);
        let nature = |p: &domaine::Point| match (p.depart, p.protege > 0) {
            (true, _) => "depart",
            (_, true) => "avant",
            _ => "point",
        };
        let mut lignes: Vec<Ligne> =
            points.into_iter().map(|p| (nature(&p).into(), p.id, p.instant, p.instant, p.taille)).collect();
        let trous = base.trous(debut).map_err(Echec::from)?;
        lignes.extend(
            trous.into_iter().map(|t| (format!("trou:{}", t.raison), String::new(), t.debut, t.fin, 0)),
        );
        lignes.sort_by_key(|l| std::cmp::Reverse(l.3));
        Ok(lignes)
    }

    /// Genre (`texte`, `image`, `autre`), chemin lisible par le compte, puis ce que le fichier actuel a en plus
    /// (`+`) ou en moins (`-`) par rapport à ce point.
    fn apercu(&self, point: &str) -> Result<Vue, Erreur> {
        let (contenu, nom) = {
            let etat = prendre(&self.0);
            let p = etat.depot.base.point(point).map_err(Echec::from)?.ok_or(Echec::PointInconnu)?;
            let nom = etat.depot.base.chemin(p.fichier).map_err(Echec::from)?.ok_or(Echec::PointInconnu)?;
            (etat.depot.du_point(&p.id), nom)
        };
        let (genre, ancien) = apercu::lire(&contenu, &nom);
        let (_, actuel) = apercu::lire(&nom, &nom);
        let genre = match genre {
            apercu::Genre::Texte => "texte",
            apercu::Genre::Image => "image",
            apercu::Genre::Autre => "autre",
        };
        let ecarts =
            domaine::comparer(&ancien, &actuel).into_iter().take(500).map(|(s, t)| (s.to_string(), t));
        Ok((genre.into(), contenu.to_string_lossy().into_owned(), ecarts.collect()))
    }

    /// Mode `place` : remplace, et rend le point de l'état d'avant. Mode `copie` : rend le chemin de la copie.
    fn restaurer(&self, point: &str, mode: &str) -> Result<String, Erreur> {
        let mut etat = prendre(&self.0);
        match mode {
            "place" => Ok(etat.depot.restaurer(point)?.map(|p| p.id).unwrap_or_default()),
            "copie" => {
                let p = etat.depot.base.point(point).map_err(Echec::from)?.ok_or(Echec::PointInconnu)?;
                let date = chrono::DateTime::from_timestamp_micros(p.instant).unwrap_or_default();
                let date = date.with_timezone(&chrono::Local).format("%Y-%m-%d %Hh%M").to_string();
                Ok(etat.depot.copier(point, &date)?.to_string_lossy().into_owned())
            }
            _ => Err(Erreur::PorteeInconnue(String::new())),
        }
    }

    /// Zéro reprend tout de suite. L'arrêt apparaît comme un trou.
    fn suspendre(&self, duree: u32) -> Result<(), Erreur> {
        let mut etat = prendre(&self.0);
        let maintenant = horloge();
        // Reprendre plus tôt raccourcit le trou annoncé.
        etat.depot.base.abreger(maintenant).map_err(Echec::from)?;
        etat.suspendu = maintenant + i64::from(duree) * SECONDE;
        etat.depot.base.noter("suspendu", &etat.suspendu.to_string()).map_err(Echec::from)?;
        if duree > 0 {
            let trou = Trou { debut: maintenant, fin: etat.suspendu, raison: "suspendu".into() };
            etat.depot.base.trouer(&trou).map_err(Echec::from)?;
        }
        Ok(())
    }

    /// `point:<id>` oublie un état. `fichier:<chemin>` oublie ses points. `prive:<chemin>` les oublie et ne le suit plus jamais.
    fn oublier(&self, portee: &str) -> Result<(), Erreur> {
        if let Some(point) = portee.strip_prefix("point:") {
            return Ok(prendre(&self.0).depot.oublier_un(point)?);
        }
        let prive = portee.strip_prefix("prive:").map(|c| format!("fichier:{c}"));
        let chemin = fichier(prive.as_deref().unwrap_or(portee))?;
        Ok(prendre(&self.0).depot.oublier(&chemin, prive.is_some())?)
    }

    /// Octets occupés. Un bloc que deux états partagent ne compte qu'une fois. -1 : la mesure a échoué.
    #[zbus(property)]
    fn poids(&self) -> i64 {
        let points = prendre(&self.0).depot.tous();
        let octets = points.ok().and_then(|(p, d)| place::total(&p, &d).ok());
        octets.and_then(|o| i64::try_from(o).ok()).unwrap_or(-1)
    }

    /// Part du disque laissée au Fil, en pour cent. Au-delà, les plus anciens états partent.
    #[zbus(property)]
    fn part(&self) -> u32 {
        prendre(&self.0).depot.part().unwrap_or(domaine::PART)
    }

    #[zbus(property)]
    fn set_part(&self, part: u32) -> zbus::Result<()> {
        if !domaine::PARTS.contains(&part) {
            return Err(zbus::fdo::Error::InvalidArgs(String::new()).into());
        }
        let etat = prendre(&self.0);
        etat.depot.base.noter("part", &part.to_string()).map_err(|e| zbus::Error::Failure(e.to_string()))
    }

    /// Un nombre, jamais un nom (CTR-006).
    #[zbus(signal)]
    async fn point_ajoute(sortie: &SignalEmitter<'_>, compte: u32) -> zbus::Result<()>;
}

/// Les dossiers suivis : la liste de la personne, sinon Documents, Bureau, Images et Téléchargements.
fn dossiers() -> Vec<PathBuf> {
    let maison = PathBuf::from(std::env::var_os("HOME").unwrap_or_default());
    let configuration =
        std::env::var_os("XDG_CONFIG_HOME").map_or_else(|| maison.join(".config"), PathBuf::from);
    if let Ok(liste) = std::fs::read_to_string(configuration.join("abib/fil-dossiers")) {
        return liste.lines().filter(|l| l.starts_with('/')).map(PathBuf::from).collect();
    }
    let noms = std::fs::read_to_string(configuration.join("user-dirs.dirs")).unwrap_or_default();
    ["DOCUMENTS", "DESKTOP", "PICTURES", "DOWNLOAD"]
        .iter()
        .filter_map(|cle| {
            let ligne = noms.lines().find_map(|l| l.strip_prefix(&format!("XDG_{cle}_DIR=")))?;
            let chemin = ligne.trim_matches('"');
            Some(chemin.strip_prefix("$HOME/").map_or_else(|| PathBuf::from(chemin), |c| maison.join(c)))
        })
        // Un dossier non défini vaut le dossier personnel entier : le Fil ne le suit pas en silence.
        .filter(|d| *d != maison && d.is_absolute())
        .collect()
}

/// La dernière ligne que la session a écrite au journal pendant ce démarrage : la machine vivait encore.
fn derniere_vie(demarrage: &str) -> Option<Horodatage> {
    let quoi = demarrage.trim().replace('-', "");
    let sortie = std::process::Command::new("/usr/bin/journalctl")
        .args([
            "--boot",
            &quoi,
            "--lines=1",
            "--output=json",
            "--output-fields=__REALTIME_TIMESTAMP",
            "--quiet",
        ])
        .output()
        .ok()?;
    let ligne: serde_json::Value = serde_json::from_slice(&sortie.stdout).ok()?;
    ligne.get("__REALTIME_TIMESTAMP")?.as_str()?.parse().ok()
}

/// Le temps passé sans nous depuis le dernier battement (FIL-007). Une machine éteinte n'est pas un trou : on compte
/// jusqu'à sa dernière trace de vie. Sans trace, le doute se dit : le trou va jusqu'à maintenant.
fn absence(depot: &Depot, demarrage: &str, vie: fn(&str) -> Option<Horodatage>) -> Result<(), Echec> {
    let avant = depot.base.note("demarrage")?;
    let vu = depot.base.note("battement")?.and_then(|v| v.parse::<i64>().ok());
    if let (Some(avant), Some(debut)) = (avant, vu) {
        let fin = if avant == demarrage { None } else { vie(&avant) };
        let fin = fin.unwrap_or_else(|| depot.maintenant());
        if fin - debut > 90 * SECONDE {
            depot.base.trouer(&Trou { debut, fin, raison: "arret".into() })?;
        }
    }
    depot.base.noter("demarrage", demarrage)?;
    depot.base.noter("battement", &depot.maintenant().to_string())?;
    Ok(())
}

/// La base refuse d'écrire : l'historique a un trou que rien d'autre ne dira. Le journal ne nomme aucun document.
fn noter<T>(quoi: &str, issue: Result<T, impl std::fmt::Debug>) {
    if let Err(e) = issue {
        sauvegarde::journal(&format!("Le Fil, {quoi} : {e:?}"));
    }
}

/// Prend chaque fichier, et le retire de la liste. Pendant une pause, le reste attend : à la reprise, on le lit.
fn capturer(partage: &Partage, chemins: &mut BTreeSet<PathBuf>) -> u32 {
    let mut compte = 0;
    while let Some(chemin) = chemins.first() {
        // Le verrou se rend entre deux fichiers : ouvrir le Tiroir n'attend pas un premier inventaire.
        let mut etat = prendre(partage);
        if etat.suspendu > horloge() {
            break;
        }
        match etat.depot.capturer(chemin) {
            Ok(Some(_)) => compte += 1,
            Ok(None) => {}
            Err(echec) => {
                let maintenant = horloge();
                let raison = if matches!(echec, Echec::Place) { "place" } else { "echec" };
                noter(
                    "trou",
                    etat.depot.base.trouer(&Trou {
                        debut: maintenant,
                        fin: maintenant,
                        raison: raison.into(),
                    }),
                );
            }
        }
        chemins.pop_first();
    }
    compte
}

fn racine(commun: &Path) -> PathBuf {
    commun.join(rustix::process::getuid().as_raw().to_string())
}

/// La part choisie, puis la place dont la machine a besoin (STO-002). Une mesure ratée ne juge pas la part.
fn plafonner(partage: &Arc<Mutex<Etat>>) {
    let a_lire = prendre(partage).depot.tous();
    let mesure = a_lire.ok().and_then(|(points, documents)| place::relever(&points, &documents).ok());
    let depot = &mut prendre(partage).depot;
    let issue = match mesure {
        Some(mesure) => depot
            .disque()
            .and_then(|disque| depot.plafonner(disque, &mesure))
            .and_then(|_| depot.manque())
            .and_then(|manque| depot.degager(manque, &mesure)),
        None if depot.manque().is_ok_and(|m| m > 0) => depot.degager_a_tatons(),
        None => Ok(0),
    };
    if let Err(e) = issue {
        sauvegarde::journal(&format!("place du Fil non rendue : {e:?}"));
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Deux services, deux processus, un composant : garder les états passés, ici ou ailleurs (ADR-025).
    if std::env::args().nth(1).is_some_and(|a| a == "sauvegarde") {
        return sauvegarde::servir();
    }
    let commun =
        std::env::var_os("ABIB_FIL").map_or_else(|| PathBuf::from("/var/lib/abib/fil"), PathBuf::from);
    // Tenu jusqu'à la fin du service.
    let _verrou = depot::verrouiller(&racine(&commun)).map_err(|e| format!("un autre Fil tourne : {e}"))?;
    let depot = Depot::ouvrir(racine(&commun), depot::cloner, horloge)
        .map_err(|e| format!("le Fil ne s'ouvre pas : {e:?}"))?;
    let demarrage = std::fs::read_to_string("/proc/sys/kernel/random/boot_id").unwrap_or_default();
    absence(&depot, &demarrage, derniere_vie).map_err(|e| format!("{e:?}"))?;
    let suspendu = depot.base.note("suspendu")?.and_then(|v| v.parse().ok()).unwrap_or(0);
    let partage = Arc::new(Mutex::new(Etat { depot, suspendu }));
    let bus = zbus::block_on(
        zbus::connection::Builder::session()
            .method_timeout(std::time::Duration::from_secs(25))
            .serve_at("/sn/abib/Fil1", Service(Arc::clone(&partage)))
            .name("sn.abib.Fil1")
            .build(),
    )?;
    let sortie = SignalEmitter::new(&bus, "/sn/abib/Fil1")?.into_owned();

    // Des dossiers sans surveillance : un trou qui dure tant que le service tourne (FIL-007).
    let sourd = Arc::new(AtomicI64::new(0));
    let (entretien, sourd_depuis) = (Arc::clone(&partage), Arc::clone(&sourd));
    std::thread::spawn(move || {
        let mut minute = 0_u32;
        loop {
            {
                let mut etat = prendre(&entretien);
                noter("battement", etat.depot.base.noter("battement", &horloge().to_string()));
                noter("documents partis", etat.depot.relever());
                let depuis = sourd_depuis.load(Ordering::Relaxed);
                if depuis > 0 {
                    noter("dossiers non suivis", etat.depot.base.prolonger("limite", depuis, horloge()));
                }
                if minute.is_multiple_of(60) {
                    noter("anciens états", etat.depot.purger());
                }
            }
            if minute.is_multiple_of(60) {
                plafonner(&entretien);
            }
            minute = minute.wrapping_add(1);
            std::thread::sleep(Duration::from_mins(1));
        }
    });

    let mut guet = Guet::nouveau()?;
    let mut a_lire: BTreeSet<PathBuf> = dossiers().iter().flat_map(|d| guet.suivre(d)).collect();
    loop {
        if guet.sourd && sourd.load(Ordering::Relaxed) == 0 {
            let depuis = horloge();
            sourd.store(depuis, Ordering::Relaxed);
            noter("dossiers non suivis", prendre(&partage).depot.base.prolonger("limite", depuis, depuis));
        }
        let compte = capturer(&partage, &mut a_lire);
        if compte > 0 {
            zbus::block_on(Service::point_ajoute(&sortie, compte))?;
        }
        // En pause, on regarde de temps en temps si elle est finie.
        if !a_lire.is_empty() && !guet.pret(PAUSE)? {
            continue;
        }
        // Un dossier suivi peut naître après nous, ou revenir après avoir été déplacé (FIL-007).
        if !guet.pret(REGARD)? {
            a_lire.extend(guet.reprendre(&dossiers()));
            continue;
        }
        for nouvelle in guet.attendre()? {
            match nouvelle {
                Nouvelle::Ecrit(chemin) => {
                    a_lire.insert(chemin);
                }
                Nouvelle::Renomme(avant, apres) => {
                    noter("document renommé", prendre(&partage).depot.base.renommer(&avant, &apres));
                }
                Nouvelle::DossierRenomme(avant, apres) => {
                    noter("dossier renommé", prendre(&partage).depot.base.renommer_dossier(&avant, &apres));
                }
                Nouvelle::Sature => {
                    let maintenant = horloge();
                    let trou = Trou { debut: maintenant - SECONDE, fin: maintenant, raison: "sature".into() };
                    noter("trou", prendre(&partage).depot.base.trouer(&trou));
                    a_lire.extend(dossiers().iter().flat_map(|d| guet.suivre(d)));
                }
            }
        }
    }
}
