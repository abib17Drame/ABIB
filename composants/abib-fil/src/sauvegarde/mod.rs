// SPDX-License-Identifier: GPL-3.0-or-later
//! `sn.abib.Sauvegarde1` : copie les documents ailleurs, chiffrés, et prouve qu'ils se relisent (ADR-025).
mod domaine;
mod lieux;
mod restic;
mod travail;

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use crate::textes;
use domaine::{Destination, Genre, Registre};
use travail::{Bilan, Facon, Suivi};
use zbus::Variant;
use zbus::object_server::SignalEmitter;

const CHEMIN: &str = "/sn/abib/Sauvegarde1";

#[derive(Debug, zbus::DBusError)]
#[zbus(prefix = "sn.abib.Erreur.Sauvegarde")]
enum Erreur {
    #[zbus(error)]
    Bus(zbus::Error),
    /// La clé de texte.
    Refusee(String),
    DestinationInconnue(String),
    OperationInconnue(String),
    DejaEnCours(String),
    CleDifferente(String),
    CleNonConfirmee(String),
    CheminRefuse(String),
}

#[derive(Debug)]
struct Operation {
    numero: u32,
    destination: String,
    pid: u32,
    annulee: bool,
}

impl Operation {
    fn interrompre(&self) {
        let pid = i32::try_from(self.pid).ok().and_then(rustix::process::Pid::from_raw);
        if let Some(pid) = pid {
            // INT et non KILL : restic rend son verrou.
            #[expect(clippy::let_underscore_must_use, reason = "déjà fini : il n'y a plus rien à arrêter")]
            let _ = rustix::process::kill_process(pid, rustix::process::Signal::INT);
        }
    }
}

#[derive(Debug, Default)]
struct Etat {
    registre: Registre,
    operation: Option<Operation>,
    derniere: u32,
}

impl Etat {
    /// Écrit avant la copie : après une coupure de courant, on sait qu'elle a été interrompue.
    fn marquer(&mut self, id: &str) -> Bilan {
        self.changer(lieux::garder, |r| r.trouver(id).into_iter().for_each(|d| d.inachevee = true))
    }

    /// Un changement n'existe qu'une fois écrit. Sinon, rien n'a changé, et la personne le sait (C12).
    fn changer(
        &mut self,
        ecrire: impl Fn(&Registre) -> std::io::Result<()>,
        geste: impl FnOnce(&mut Registre),
    ) -> Bilan {
        let mut neuf = self.registre.clone();
        geste(&mut neuf);
        if let Err(e) = ecrire(&neuf) {
            journal(&format!("registre des sauvegardes non écrit : {e}"));
            return Err("erreur-sauvegarde-place-locale");
        }
        self.registre = neuf;
        Ok(())
    }
}

type Partage = Arc<Mutex<Etat>>;

fn prendre(partage: &Partage) -> MutexGuard<'_, Etat> {
    partage.lock().unwrap_or_else(PoisonError::into_inner)
}

#[allow(clippy::print_stderr, reason = "journald recueille l'erreur standard")]
pub(crate) fn journal(texte: &str) {
    eprintln!("{texte}");
}

/// La panne au journal, et la phrase que l'écran doit montrer.
fn perdu<E: std::fmt::Display>(etape: &'static str, cle: &'static str) -> impl Fn(E) -> &'static str {
    move |e| {
        journal(&format!("{etape} : {e}"));
        cle
    }
}

fn maintenant() -> i64 {
    chrono::Utc::now().timestamp()
}

fn refus(cle: &str) -> Erreur {
    Erreur::Refusee(cle.into())
}

fn hasard<const N: usize>() -> Result<[u8; N], Erreur> {
    let mut octets = [0; N];
    // Le noyau attend d'avoir assez d'aléa. Un échec refuse la clé plutôt que d'en faire une faible.
    let lus = rustix::rand::getrandom(&mut octets, rustix::rand::GetRandomFlags::empty());
    if lus.is_ok_and(|n| n == N) { Ok(octets) } else { Err(refus("erreur-sauvegarde-inconnue")) }
}

/// Identifiant, nom, genre, présence (`prete`, `absente`, `en-cours`, `cle-a-confirmer`), clé du dernier échec, puis
/// trois dates : terminée, échantillon relu, tout relu. Enfin le nombre d'échecs depuis le dernier succès.
type Ligne = (String, String, String, String, String, i64, i64, i64, u32);

struct Service(Partage);

#[zbus::interface(name = "sn.abib.Sauvegarde1")]
impl Service {
    fn etat(&self) -> Vec<Ligne> {
        let etat = prendre(&self.0);
        let ligne = |d: &Destination| {
            let occupee = etat.operation.as_ref().is_some_and(|o| o.destination == d.id);
            let presence = if occupee {
                "en-cours"
            } else if !d.confirmee {
                "cle-a-confirmer"
            } else if d.genre == Genre::S3 || lieux::dossier(d).is_some_and(|p| p.is_dir()) {
                "prete"
            } else {
                "absente"
            };
            let genre = d.genre.nom().to_owned();
            let cause = d.cause.clone();
            (
                d.id.clone(),
                d.nom.clone(),
                genre,
                presence.into(),
                cause,
                d.terminee,
                d.echantillon,
                d.complete,
                d.echecs,
            )
        };
        etat.registre.destinations.iter().map(ligne).collect()
    }

    /// Les disques branchés qui peuvent recevoir une copie : identifiant, nom, espace libre.
    fn disques(&self) -> Vec<(String, String, u64)> {
        let libre = |p: &Path| rustix::fs::statvfs(p).map_or(0, |v| v.f_bavail.saturating_mul(v.f_frsize));
        lieux::disques().into_iter().map(|(uuid, nom, point)| (uuid, nom, libre(&point))).collect()
    }

    /// Crée un dépôt neuf et rend son identifiant et sa clé, montrée cette fois seulement. `genre` : `disque` (lieu :
    /// identifiant du volume), `partage` (lieu : dossier) ou `s3` (lieu : adresse https, `acces` : clés du service).
    /// Une sauvegarde déjà là est refusée, sauf avec `a-cote` dans `acces` : la neuve va dans un dossier voisin.
    fn ajouter(
        &self,
        genre: &str,
        nom: &str,
        lieu: &str,
        acces: HashMap<String, String>,
    ) -> Result<(String, String), Erreur> {
        let cle = domaine::nouvelle_cle(&hasard()?);
        let id = self.poser(genre, nom, lieu, &acces, &cle, true)?;
        Ok((id, cle))
    }

    /// Rouvre une sauvegarde faite ailleurs, avec sa clé : machine neuve ou réinstallée.
    fn rouvrir(
        &self,
        genre: &str,
        nom: &str,
        lieu: &str,
        acces: HashMap<String, String>,
        cle: &str,
    ) -> Result<String, Erreur> {
        self.poser(genre, nom, lieu, &acces, &domaine::ranger_cle(cle), false)
    }

    /// La personne retape la clé depuis son papier. Aucune sauvegarde ne part avant (SAU-003).
    fn confirmer_cle(&self, id: &str, cle: &str) -> Result<(), Erreur> {
        let mut etat = prendre(&self.0);
        etat.registre.trouver(id).ok_or_else(|| Erreur::DestinationInconnue(id.into()))?;
        let gardee = std::fs::read_to_string(lieux::cle(id))
            .map_err(|e| refus(perdu("clé", "erreur-sauvegarde-cle")(e)))?;
        if domaine::ranger_cle(cle) != gardee.trim_end() {
            return Err(Erreur::CleDifferente("erreur-sauvegarde-cle".into()));
        }
        let confirmer = |r: &mut Registre| r.trouver(id).into_iter().for_each(|d| d.confirmee = true);
        etat.changer(lieux::garder, confirmer).map_err(refus)
    }

    /// Oublie la destination ici. Les sauvegardes déjà faites restent où elles sont.
    fn retirer(&self, id: &str) -> Result<(), Erreur> {
        let mut etat = prendre(&self.0);
        if etat.operation.as_ref().is_some_and(|o| o.destination == id) {
            return Err(Erreur::DejaEnCours(id.into()));
        }
        etat.registre.trouver(id).ok_or_else(|| Erreur::DestinationInconnue(id.into()))?;
        // Les clés partent après : un registre qui la connaît encore en aurait besoin.
        etat.changer(lieux::garder, |r| r.destinations.retain(|d| d.id != id)).map_err(refus)?;
        for fichier in [lieux::cle(id), lieux::acces(id)] {
            abib_etat::oter(fichier);
        }
        Ok(())
    }

    /// Rend l'opération. La suite vient par `Progression`.
    fn sauvegarder(&self, id: &str, #[zbus(connection)] bus: &zbus::Connection) -> Result<u32, Erreur> {
        lancer_sauvegarde(&self.0, bus, id)
    }

    /// Relit toute la sauvegarde. Long, et arrêtable.
    fn verifier(&self, id: &str, #[zbus(connection)] bus: &zbus::Connection) -> Result<u32, Erreur> {
        lancer(&self.0, bus, id, false, |suivi, d| {
            let abimes = travail::verifier(suivi, d)?;
            let mut etat = prendre(&suivi.partage);
            let sain = abimes.is_empty();
            etat.changer(lieux::garder, |r| {
                r.trouver(&d.id).into_iter().for_each(|d| d.relue(maintenant(), abimes.clone()));
            })?;
            if sain { Ok(()) } else { Err("erreur-sauvegarde-abimee") }
        })
    }

    /// Les fichiers trouvés abîmés par la dernière vérification complète. « . » : le dommage ne touche aucun fichier nommé.
    fn abimes(&self, id: &str) -> Result<Vec<String>, Erreur> {
        Ok(self.destination(id)?.abimes)
    }

    fn annuler(&self, op: u32) -> Result<(), Erreur> {
        let mut etat = prendre(&self.0);
        let operation = etat.operation.as_mut().filter(|o| o.numero == op);
        let operation = operation.ok_or_else(|| Erreur::OperationInconnue(op.to_string()))?;
        operation.annulee = true;
        operation.interrompre();
        Ok(())
    }

    /// Du plus récent au plus ancien : identifiant, date, nombre de fichiers, octets.
    fn versions(&self, id: &str) -> Result<Vec<(String, i64, u64, u64)>, Erreur> {
        let d = self.destination(id)?;
        let depot = lieux::depot(&d).ok_or_else(|| refus("erreur-sauvegarde-absente"))?;
        let lues = depot.dire(&["snapshots", "--no-lock"]).map_err(refus)?;
        let mut versions: Vec<_> = lues
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|v| {
                let date = chrono::DateTime::parse_from_rfc3339(v.get("time")?.as_str()?).ok()?;
                let nombre =
                    |c: &str| v.get("summary").and_then(|s| s.get(c)).and_then(serde_json::Value::as_u64);
                let fichiers = nombre("total_files_processed").unwrap_or(0);
                Some((
                    v.get("id")?.as_str()?.to_owned(),
                    date.timestamp(),
                    fichiers,
                    nombre("total_bytes_processed").unwrap_or(0),
                ))
            })
            .collect();
        versions.sort_by_key(|v| std::cmp::Reverse(v.1));
        Ok(versions)
    }

    /// Un dossier d'une version : nom, genre (`file`, `dir`…), taille, date.
    fn contenu(
        &self,
        id: &str,
        version: &str,
        dossier: &str,
    ) -> Result<Vec<(String, String, u64, i64)>, Erreur> {
        version_sure(version)?;
        if !dossier.is_empty() && !domaine::relatif_sur(dossier) {
            return Err(Erreur::CheminRefuse("erreur-sauvegarde-chemin".into()));
        }
        travail::contenu(&self.destination(id)?, version, dossier).map_err(refus)
    }

    /// `chemins` vide : tout. `facon` : `a-cote` (dossier neuf, dont le chemin est rendu), `manquants` (n'écrase rien)
    /// ou `remplacer` (l'état d'avant part d'abord dans la sauvegarde).
    fn restaurer(
        &self,
        id: &str,
        version: &str,
        chemins: Vec<String>,
        facon: &str,
        #[zbus(connection)] bus: &zbus::Connection,
    ) -> Result<(u32, String), Erreur> {
        version_sure(version)?;
        if !chemins.iter().all(|c| domaine::relatif_sur(c)) {
            return Err(Erreur::CheminRefuse("erreur-sauvegarde-chemin".into()));
        }
        let (facon, dossier) = match facon {
            "a-cote" => {
                let date = chrono::Local::now().format("%Y-%m-%d %Hh%M").to_string();
                let dossier = libre(
                    &lieux::maison()
                        .join(textes().dire("sauvegarde-dossier-restaure", &[("date", date.into())])),
                );
                (Facon::ACote(dossier.clone()), dossier)
            }
            "manquants" => (Facon::Manquants, lieux::maison()),
            "remplacer" => (Facon::Remplacer, lieux::maison()),
            _ => return Err(refus("erreur-sauvegarde-inconnue")),
        };
        if facon == Facon::Remplacer {
            // Dit tout de suite, avant d'attendre une copie entière.
            travail::epargner(&chemins, &lieux::laisses(), &[]).map_err(refus)?;
        }
        let version = version.to_owned();
        let travail =
            move |suivi: &Suivi, d: &Destination| travail::restaurer(suivi, d, &version, &chemins, &facon);
        Ok((lancer(&self.0, bus, id, false, travail)?, dossier.to_string_lossy().into_owned()))
    }

    /// Ce qui ne part pas : raison (`caches`, `corbeille`, `applications`, `cle`, `machine-allumee`, `autre-disque`,
    /// `illisible`) et chemin.
    fn non_sauvegarde(&self) -> Vec<(String, String)> {
        let mut laisses = lieux::laisses();
        for d in &prendre(&self.0).registre.destinations {
            laisses.extend(d.illisibles.iter().map(|c| ("illisible".to_owned(), c.clone())));
        }
        laisses.sort();
        laisses.dedup();
        laisses
    }

    /// Comment relire cette sauvegarde sans ABIB, à imprimer avec la clé (SAU-002).
    fn procedure(&self, id: &str) -> Result<String, Erreur> {
        let d = self.destination(id)?;
        let lieu = lieux::depot(&d).map_or_else(|| format!("{}/depot", d.lieu), |p| p.lieu);
        Ok(procedure(&lieu))
    }

    /// Un nombre et une étape, jamais un nom (CTR-006). Étapes : `copie`, `relecture`, `allegement`, `verification`,
    /// `restauration`, puis `prete`, `echec` ou `annulee`.
    #[zbus(signal)]
    async fn progression(sortie: &SignalEmitter<'_>, op: u32, etape: &str, valeur: u8) -> zbus::Result<()>;

    #[zbus(signal)]
    async fn etat_change(sortie: &SignalEmitter<'_>) -> zbus::Result<()>;
}

impl Service {
    fn destination(&self, id: &str) -> Result<Destination, Erreur> {
        prendre(&self.0).registre.trouver(id).cloned().ok_or_else(|| Erreur::DestinationInconnue(id.into()))
    }

    fn poser(
        &self,
        genre: &str,
        nom: &str,
        lieu: &str,
        acces: &HashMap<String, String>,
        cle: &str,
        neuf: bool,
    ) -> Result<String, Erreur> {
        let genre = Genre::lire(genre).ok_or_else(|| refus("erreur-sauvegarde-inconnue"))?;
        let id = hasard::<8>()?.iter().map(|o| format!("{o:02x}")).collect::<String>();
        let (lieu, uuid) = match genre {
            Genre::Disque => (lieux::DOSSIER.to_owned(), lieu.to_owned()),
            Genre::Partage if Path::new(lieu).is_absolute() => {
                (Path::new(lieu).join(lieux::DOSSIER).to_string_lossy().into_owned(), String::new())
            }
            // En clair, les clés d'accès du service passeraient sur le réseau.
            Genre::S3 if lieu.starts_with("https://") => (lieu.to_owned(), String::new()),
            _ => return Err(Erreur::CheminRefuse("erreur-sauvegarde-chemin".into())),
        };
        let mut d = Destination::nouvelle(id.clone(), nom.to_owned(), genre, lieu, uuid, maintenant());
        if genre != Genre::S3 {
            choisir_dossier(&mut d, neuf, acces.contains_key("a-cote"), &id, cle)?;
        }
        // Le dossier du partage n'existe pas encore : on le crée, mais pas le partage lui-même.
        if neuf && genre != Genre::S3 {
            let dossier = match genre {
                Genre::Partage => Some(PathBuf::from(&d.lieu)),
                _ => lieux::dossier(&d),
            };
            let dossier = dossier.ok_or_else(|| refus("erreur-sauvegarde-absente"))?;
            match std::fs::create_dir(&dossier) {
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                    return Err(refus("erreur-sauvegarde-absente"));
                }
                Err(e) => return Err(refus(domaine::traduire(&e.to_string(), 1))),
                Ok(()) => {}
            }
        }
        let rendre = |cause: &str| {
            abib_etat::oter(lieux::cle(&id));
            abib_etat::oter(lieux::acces(&id));
            refus(cause)
        };
        abib_etat::ecrire(&lieux::cle(&id), format!("{cle}\n").as_bytes())
            .map_err(|e| rendre(perdu("clé", "erreur-sauvegarde-place-locale")(e)))?;
        let connus: HashMap<&String, &String> = acces.iter().filter(|(n, _)| n.starts_with("AWS_")).collect();
        if !connus.is_empty() {
            abib_etat::garder(&lieux::acces(&id), &connus)
                .map_err(|e| rendre(perdu("accès", "erreur-sauvegarde-place-locale")(e)))?;
        }
        // La procédure d'abord : sans elle, personne ne rouvrirait cette sauvegarde sans ABIB (SAU-002).
        let feuille = lieux::dossier(&d).filter(|_| neuf).map(|dossier| dossier.join("LISEZ-MOI.txt"));
        let deja = feuille.as_deref().is_some_and(Path::exists);
        if let Some(feuille) = &feuille {
            let fr = include_str!("../../../../textes/fr/sauvegarde.ftl");
            let en = include_str!("../../../../textes/en/sauvegarde.ftl");
            let texte = [abib_textes::Langue::Francais, abib_textes::Langue::Anglais].map(|l| {
                abib_textes::Textes::nouveau(l, fr, en)
                    .dire("sauvegarde-procedure", &[("lieu", "depot".into())])
            });
            let texte = format!("{}\n\n---\n\n{}\n", texte[0], texte[1]);
            abib_etat::ecrire(feuille, texte.as_bytes())
                .map_err(|e| rendre(perdu("procédure", domaine::traduire(&e.to_string(), 1))(e)))?;
        }
        // Aucune sauvegarde ne naît : la feuille que l'on vient de poser en décrirait une qui n'existe pas.
        let rendre = |cause: &str| {
            feuille.iter().filter(|_| !deja).for_each(abib_etat::oter);
            rendre(cause)
        };
        let depot = lieux::depot(&d).ok_or_else(|| rendre("erreur-sauvegarde-absente"))?;
        // `init` refuse un dépôt qui existe déjà : rien n'est écrasé.
        depot.dire(if neuf { &["init"] } else { &["cat", "config", "--no-lock"] }).map_err(rendre)?;
        let mut etat = prendre(&self.0);
        // Une clé que l'on vient de taper est déjà prouvée.
        etat.changer(lieux::garder, |r| r.destinations.push(Destination { confirmee: !neuf, ..d }))
            .map_err(rendre)?;
        Ok(id)
    }
}

/// Où ranger la sauvegarde neuve, ou laquelle ouvrir. Une clé perdue ne condamne pas le disque : la neuve va à côté,
/// et l'ancienne reste intacte.
fn choisir_dossier(d: &mut Destination, neuf: bool, a_cote: bool, id: &str, cle: &str) -> Result<(), Erreur> {
    const VOISINS: u8 = 20;
    let base = d.lieu.clone();
    let mut pris = Vec::new();
    for n in 1..=VOISINS {
        d.lieu = if n == 1 { base.clone() } else { format!("{base} {n}") };
        let depot = lieux::endroit(d).map(|p| p.join("depot/config"));
        if depot.ok_or_else(|| refus("erreur-sauvegarde-absente"))?.is_file() {
            pris.push(d.lieu.clone());
        } else if neuf {
            return if pris.is_empty() || a_cote { Ok(()) } else { Err(refus("erreur-sauvegarde-deja-la")) };
        }
    }
    if pris.len() > 1 {
        // Plusieurs sauvegardes : c'est la clé qui dit laquelle.
        abib_etat::ecrire(&lieux::cle(id), format!("{cle}\n").as_bytes())
            .map_err(|e| refus(perdu("clé", "erreur-sauvegarde-place-locale")(e)))?;
        for lieu in &pris {
            d.lieu.clone_from(lieu);
            if lieux::depot(d).is_some_and(|p| p.dire(&["cat", "config", "--no-lock"]).is_ok()) {
                return Ok(());
            }
        }
        abib_etat::oter(lieux::cle(id));
        return Err(refus("erreur-sauvegarde-cle"));
    }
    d.lieu = pris.pop().unwrap_or(base);
    Ok(())
}

fn procedure(lieu: &str) -> String {
    textes().dire("sauvegarde-procedure", &[("lieu", lieu.to_owned().into())])
}

/// Une version est une empreinte ou `latest` : jamais une option glissée à restic.
fn version_sure(version: &str) -> Result<(), Erreur> {
    let bon = version == "latest" || (version.len() >= 8 && version.bytes().all(|o| o.is_ascii_hexdigit()));
    if bon { Ok(()) } else { Err(Erreur::CheminRefuse("erreur-sauvegarde-chemin".into())) }
}

fn libre(voulu: &Path) -> PathBuf {
    let base = voulu.to_string_lossy().into_owned();
    let suites = (2..).map(|n| PathBuf::from(format!("{base} ({n})")));
    std::iter::once(voulu.to_path_buf()).chain(suites).find(|p| !p.exists()).unwrap_or_default()
}

fn lancer(
    partage: &Partage,
    bus: &zbus::Connection,
    id: &str,
    copie: bool,
    travail: impl FnOnce(&Suivi, &Destination) -> Bilan + Send + 'static,
) -> Result<u32, Erreur> {
    let mut etat = prendre(partage);
    if let Some(o) = &etat.operation {
        return Err(Erreur::DejaEnCours(o.numero.to_string()));
    }
    let d = etat.registre.trouver(id).cloned().ok_or_else(|| Erreur::DestinationInconnue(id.into()))?;
    if !d.confirmee {
        return Err(Erreur::CleNonConfirmee("erreur-sauvegarde-non-confirmee".into()));
    }
    etat.derniere = etat.derniere.wrapping_add(1);
    let numero = etat.derniere;
    etat.operation = Some(Operation { numero, destination: id.into(), pid: 0, annulee: false });
    drop(etat);
    let (bus, partage) = (bus.clone(), Arc::clone(partage));
    let voix = bus.clone();
    let dire = move |etape: &str, valeur: u8| {
        if let Ok(sortie) = SignalEmitter::new(&voix, CHEMIN) {
            #[expect(clippy::let_underscore_must_use, reason = "un signal perdu ne défait rien")]
            let _ = zbus::block_on(Service::progression(&sortie, numero, etape, valeur));
        }
    };
    std::thread::spawn(move || {
        let suivi = Suivi { partage: Arc::clone(&partage), dire: Arc::new(dire) };
        let bilan = travail(&suivi, &d);
        let noter = |d: &mut Destination| match bilan {
            Err(cause) if cause != "annulee" => {
                if copie || cause == domaine::ABIMEE {
                    d.echouer(maintenant(), cause);
                } else if d.cause.is_empty() {
                    // Relire ou restaurer a raté : la cause se dit, mais aucune sauvegarde n'a manqué.
                    cause.clone_into(&mut d.cause);
                }
            }
            _ => {}
        };
        {
            let mut etat = prendre(&partage);
            etat.operation = None;
            let ecrit = etat.changer(lieux::garder, |r| r.trouver(&d.id).into_iter().for_each(noter));
            if ecrit.is_err() {
                // Le disque d'ici est plein : l'échec se montre au moins jusqu'au prochain démarrage.
                etat.registre.trouver(&d.id).into_iter().for_each(noter);
            }
        }
        if bilan == Err("erreur-sauvegarde-abimee") {
            avis(&bus, "sauvegarde-avis-abimee", &d.nom, 2);
        }
        let fin = match bilan {
            Ok(()) => "prete",
            Err("annulee") => "annulee",
            Err(_) => "echec",
        };
        (suivi.dire)(fin, 100);
        if let Ok(sortie) = SignalEmitter::new(&bus, CHEMIN) {
            #[expect(clippy::let_underscore_must_use, reason = "un signal perdu ne défait rien")]
            let _ = zbus::block_on(Service::etat_change(&sortie));
        }
    });
    Ok(numero)
}

fn lancer_sauvegarde(partage: &Partage, bus: &zbus::Connection, id: &str) -> Result<u32, Erreur> {
    lancer(partage, bus, id, true, |suivi, d| {
        let copie = travail::sauvegarder(suivi, d, "abib")?;
        let noter = |geste: &dyn Fn(&mut Destination)| {
            prendre(&suivi.partage).changer(lieux::garder, |r| r.trouver(&d.id).into_iter().for_each(geste))
        };
        // Une liste qui a un trou le dit : « . », comme pour un dommage sans nom.
        let illisibles = copie.illisibles.unwrap_or_else(|| vec![".".into()]);
        noter(&|d| d.reussir(maintenant(), illisibles.clone()))?;
        // Terminée, mais pas encore relue : les deux dates restent distinctes (SAU-005).
        travail::relire(suivi, d, &copie.version)?;
        noter(&|d| d.echantillon = maintenant())?;
        if !prendre(&suivi.partage).registre.trouver(&d.id).is_some_and(|d| d.allegeable()) {
            return Ok(());
        }
        let place = d.a_alleger(maintenant());
        travail::alleger(suivi, d, place)?;
        if place {
            noter(&|d| d.allegee = maintenant())?;
        }
        Ok(())
    })
}

/// Un avis d'ABIB. `urgence` : 0 discret, 1 normal, 2 important.
fn avis(bus: &zbus::Connection, cle: &str, nom: &str, urgence: u8) {
    let titre = textes().dire(cle, &[("nom", nom.to_owned().into())]);
    let corps = textes().dire(&format!("{cle}-suite"), &[("nom", nom.to_owned().into())]);
    let details = HashMap::from([
        ("urgency", Variant::from(urgence)),
        ("desktop-entry", Variant::from("io.github.abib17drame.Abib.Reglages")),
    ]);
    let actions: Vec<&str> = Vec::new();
    let demande = ("ABIB", 0_u32, "", titre, corps, actions, details, -1_i32);
    let norme = "org.freedesktop.Notifications";
    let issue = zbus::block_on(bus.call_method(
        Some(norme),
        "/org/freedesktop/Notifications",
        Some(norme),
        "Notify",
        &demande,
    ));
    if let Err(e) = issue {
        journal(&format!("avis non montré : {e}"));
    }
}

/// Une sauvegarde automatique attend le secteur : elle ne vide pas la batterie d'un cours.
fn sur_secteur() -> bool {
    let alimentations = std::fs::read_dir("/sys/class/power_supply").into_iter().flatten().flatten();
    let secteurs: Vec<bool> = alimentations
        .filter(|a| std::fs::read_to_string(a.path().join("type")).is_ok_and(|t| t.trim() == "Mains"))
        .map(|a| std::fs::read_to_string(a.path().join("online")).is_ok_and(|t| t.trim() == "1"))
        .collect();
    secteurs.is_empty() || secteurs.contains(&true)
}

/// Un disque vient ou part, ou dix minutes ont passé.
fn regarder(partage: &Partage, bus: &zbus::Connection) {
    let presents = lieux::disques();
    let heure = maintenant();
    let mut dus = Vec::new();
    let mut a_dire = Vec::new();
    {
        let mut etat = prendre(partage);
        let mut registre = etat.registre.clone();
        for (uuid, nom, _) in &presents {
            // Une seule fois par disque, et seulement à qui n'a encore aucune sauvegarde (SAU-001).
            if registre.destinations.is_empty() && !registre.disques_vus.contains(uuid) {
                registre.disques_vus.push(uuid.clone());
                a_dire.push(("sauvegarde-avis-disque", nom.clone()));
            }
        }
        if registre.rappel_du(heure) {
            registre.rappel = heure;
            a_dire.push(("sauvegarde-avis-ancienne", String::new()));
        }
        if registre.verification_due(heure) {
            registre.rappel_verification = heure;
            a_dire.push(("sauvegarde-avis-verifier", String::new()));
        }
        if !a_dire.is_empty() && etat.changer(lieux::garder, |r| r.clone_from(&registre)).is_err() {
            // Pas écrit : retenu jusqu'à la fin de la session, pour ne pas redire l'avis toutes les dix minutes.
            etat.registre = registre.clone();
        }
        dus.extend(registre.destinations.iter().filter(|d| d.due(heure)).cloned());
    }
    for (cle, nom) in a_dire {
        avis(bus, cle, &nom, 0);
    }
    let prete = dus.iter().find(|d| d.genre == Genre::S3 || lieux::dossier(d).is_some_and(|p| p.is_dir()));
    if let Some(d) = prete.filter(|_| sur_secteur())
        && let Err(e) = lancer_sauvegarde(partage, bus, &d.id)
    {
        journal(&format!("sauvegarde prévue, non lancée : {e}"));
    }
}

pub(crate) fn servir() -> Result<(), Box<dyn std::error::Error>> {
    // Clés et registre : pour ce compte seul.
    rustix::process::umask(rustix::fs::Mode::from_raw_mode(0o077));
    let (registre, perdu) = lieux::ouvrir()?;
    let partage = Arc::new(Mutex::new(Etat { registre, ..Etat::default() }));
    let bus = zbus::block_on(
        zbus::connection::Builder::session()
            .method_timeout(std::time::Duration::from_secs(25))
            .serve_at(CHEMIN, Service(Arc::clone(&partage)))
            .name("sn.abib.Sauvegarde1")
            .build(),
    )?;
    let montages = std::fs::File::open("/proc/self/mountinfo")?;
    // La session finit de s'ouvrir avant qu'un disque ne se mette à tourner.
    std::thread::sleep(Duration::from_mins(2));
    if perdu {
        avis(&bus, "sauvegarde-avis-registre", "", 1);
    }
    loop {
        regarder(&partage, &bus);
        let mut attente = [rustix::event::PollFd::new(&montages, rustix::event::PollFlags::PRI)];
        let delai = rustix::event::Timespec { tv_sec: 600, tv_nsec: 0 };
        rustix::event::poll(&mut attente, Some(&delai))?;
        // Le montage est annoncé avant que son lien /dev/disk/by-uuid ne soit posé.
        std::thread::sleep(Duration::from_secs(2));
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, reason = "essai")]
mod essais {
    use super::*;

    #[test]
    fn sau_003_un_changement_non_ecrit_n_est_pas_annonce() {
        let mut etat = Etat::default();
        let ajouter = |r: &mut Registre| r.disques_vus.push("U".into());
        let plein = |_: &Registre| Err(std::io::ErrorKind::StorageFull.into());
        assert_eq!(etat.changer(plein, ajouter), Err("erreur-sauvegarde-place-locale"));
        assert!(etat.registre.disques_vus.is_empty());
        etat.changer(|_| Ok(()), ajouter).unwrap();
        assert_eq!(etat.registre.disques_vus, ["U"]);
    }
}
