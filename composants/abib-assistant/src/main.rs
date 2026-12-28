// SPDX-License-Identifier: GPL-3.0-or-later
//! `sn.abib.Assistant1` : répond à « pourquoi ? » par une mesure, puis propose une action (ADR-026).
//! Des règles écrites en données, et un modèle local enfermé si la personne en installe un. Aucun réseau.
#![cfg_attr(
    test,
    allow(clippy::let_underscore_must_use, reason = "un essai range ses restes sans s'y arrêter")
)]
mod aide;
mod demande;
mod domaine;
#[cfg(test)]
mod essais;
mod local;
mod moteur;
mod proposition;
mod releve;

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use abib_machine::{Outil, Reglage};
use abib_textes::{Langue, Textes};
use domaine::{Cause, Mesures, Panne, Savoir, Valeur};
use local::Local;
use releve::Releve;
use zbus::message::Header;
use zbus::object_server::SignalEmitter;

abib_textes::textes!("assistant");

const CHEMIN: &str = "/sn/abib/Assistant1";
const OBSERVATION: Duration = Duration::from_mins(10);
const PAS: Duration = Duration::from_secs(20);
/// Ce qu'une application a pour se fermer. Au-delà, elle attend sans doute une réponse.
const FERMETURE: Duration = Duration::from_secs(8);
/// Les conclusions gardées, en mémoire seulement.
const GARDEES: usize = 8;

#[derive(Debug, zbus::DBusError)]
#[zbus(prefix = "sn.abib.Erreur.Assistant")]
enum Erreur {
    #[zbus(error)]
    Bus(zbus::Error),
    PanneInconnue(String),
    OperationInconnue(String),
    EnCours(String),
    /// Cette action ouvre une page : c'est à l'interface de le faire.
    ActionDeLInterface(String),
    ActionRefusee(String),
    PageInconnue(String),
    /// Le numéro n'existe plus, ou l'action a échoué.
    PropositionRefusee(String),
    /// L'appelant n'est pas l'interface d'ABIB (ADR-091).
    NonAutorisee(String),
    /// Trop de demandes à la fois.
    Sature(String),
}

/// Agir et proposer sont réservés à l'interface : elle seule montre l'effet avant l'accord (ASS-004).
/// Rend le nom de l'appelant sur le bus.
async fn interface(bus: &zbus::Connection, entete: &Header<'_>) -> Result<String, Erreur> {
    if abib_droits::d_une_application(bus, entete).await? {
        return Err(Erreur::NonAutorisee(String::new()));
    }
    Ok(entete.sender().map(ToString::to_string).unwrap_or_default())
}

/// Les travaux longs en cours. Chacun tient un fil du système : leur nombre est borné.
#[derive(Clone, Debug, Default)]
struct Places(Arc<()>);

impl Places {
    /// `faire` part sur son fil, ou l'appelant apprend tout de suite que c'est non.
    fn occuper(&self, faire: impl FnOnce() + Send + 'static) -> Result<(), Erreur> {
        let place = Arc::clone(&self.0);
        // La nôtre, celle que l'on vient de prendre, et les autres.
        if Arc::strong_count(&place) > GARDEES + 1 {
            return Err(Erreur::Sature("demandes".into()));
        }
        let tenir = move || {
            faire();
            drop(place);
        };
        let fil = std::thread::Builder::new().name("travail".into()).spawn(tenir);
        fil.map(drop).map_err(|e| Erreur::Sature(e.to_string()))
    }
}

#[derive(Debug, Default)]
struct Operation {
    panne: String,
    arretee: bool,
    finie: bool,
    lues: Mesures,
    causes: Vec<Cause>,
    /// De quoi défaire la dernière action.
    faite: Option<Faite>,
    /// Une action est en cours : une seconde attendrait son tour pour rien, et l'éviction la perdrait.
    occupee: bool,
}

/// Ce qu'une action a changé.
#[derive(Clone, Debug, PartialEq)]
struct Faite {
    cible: Cible,
    avant: String,
    /// Relue après l'écriture : la machine arrondit parfois.
    apres: String,
}

#[derive(Clone, Debug, PartialEq)]
enum Cible {
    Reglage(Reglage),
    /// Le numéro et le nom de ce micro-là : celui par défaut peut changer d'ici l'annulation.
    Micro(String, String),
}

impl Cible {
    /// Le micro par défaut, là, maintenant.
    fn micro() -> Option<Self> {
        Self::du_micro(&Outil::Wpctl.lire(&["inspect", "@DEFAULT_AUDIO_SOURCE@"])?)
    }

    fn du_micro(fiche: &str) -> Option<Self> {
        let numero: String =
            fiche.trim_start().strip_prefix("id ")?.chars().take_while(char::is_ascii_digit).collect();
        let nom = fiche.lines().find_map(|l| l.split_once("node.name = "))?.1.trim().trim_matches('"');
        (!numero.is_empty()).then(|| Self::Micro(numero, nom.to_owned()))
    }

    fn lire(&self) -> Option<String> {
        match self {
            Self::Reglage(r) => r.lire(),
            Self::Micro(numero, _) => {
                // Un numéro resservi désigne un autre appareil.
                let encore = Self::du_micro(&Outil::Wpctl.lire(&["inspect", numero])?);
                encore.filter(|e| e == self)?;
                let lu = Outil::Wpctl.lire(&["get-volume", numero])?;
                Some(if lu.contains("MUTED") { "1" } else { "0" }.to_owned())
            }
        }
    }

    fn ecrire(&self, valeur: &str) -> Result<(), String> {
        match self {
            Self::Reglage(r) => r.ecrire(valeur),
            Self::Micro(numero, _) => Outil::Wpctl.faire(&["set-mute", numero, valeur]),
        }
    }

    fn changer(self, valeur: &str) -> Result<Option<Faite>, String> {
        let avant = self.lire().ok_or("réglage absent")?;
        self.ecrire(valeur)?;
        let apres = self.lire().unwrap_or_else(|| valeur.to_owned());
        Ok(Some(Faite { cible: self, avant, apres }))
    }
}

#[derive(Debug, Default)]
struct Etat {
    derniere: u32,
    operations: BTreeMap<u32, Operation>,
}

type Partage = Arc<Mutex<Etat>>;

fn prendre(partage: &Partage) -> MutexGuard<'_, Etat> {
    partage.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Etat {
    fn numero(&mut self) -> u32 {
        self.derniere = self.derniere.wrapping_add(1);
        self.derniere
    }

    /// Une opération neuve. Les plus vieilles partent, sauf celle qui agit en ce moment.
    fn ouvrir(&mut self, panne: &str) -> u32 {
        let numero = self.numero();
        self.operations.insert(numero, Operation { panne: panne.to_owned(), ..Operation::default() });
        while self.operations.len() > GARDEES {
            let vieille = self.operations.iter().find(|(n, o)| !o.occupee && **n != numero).map(|(n, _)| *n);
            let Some(vieille) = vieille else { break };
            self.operations.remove(&vieille);
        }
        numero
    }
}

/// Une opération réservée le temps d'une action. La lâcher la rend, quoi qu'il arrive.
struct Reservee {
    partage: Partage,
    op: u32,
}

impl Reservee {
    fn prendre<T>(
        partage: &Partage,
        op: u32,
        lire: impl FnOnce(&Operation) -> T,
    ) -> Result<(Self, T), Erreur> {
        let mut etat = prendre(partage);
        let o = etat.operations.get_mut(&op).ok_or_else(|| Erreur::OperationInconnue(op.to_string()))?;
        if !o.finie || o.occupee {
            return Err(Erreur::EnCours(op.to_string()));
        }
        o.occupee = true;
        let lu = lire(o);
        Ok((Self { partage: Arc::clone(partage), op }, lu))
    }

    fn noter(&self, faite: Option<Faite>) {
        if let Some(o) = prendre(&self.partage).operations.get_mut(&self.op) {
            o.faite = faite;
        }
    }
}

impl Drop for Reservee {
    fn drop(&mut self) {
        if let Some(o) = prendre(&self.partage).operations.get_mut(&self.op) {
            o.occupee = false;
        }
    }
}

/// Une valeur telle qu'on la lit dans une phrase : « 8 % », « 2,9 Go », « 91 °C ».
fn montrer(textes: &Textes, savoir: &Savoir, nom: &str, valeur: &Valeur) -> String {
    let v = match valeur {
        Valeur::Mot(mot) => {
            let cle = format!("valeur-{}", domaine::plier(mot).trim().replace(' ', "-"));
            let dit = textes.dire(&cle, &[]);
            return if dit == cle { mot.clone() } else { dit };
        }
        Valeur::Nombre(v) => *v,
        Valeur::Inconnue => return textes.dire("assistant-non-mesuree", &[]),
    };
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "une mesure positive")]
    let entier = v.round().max(0.0) as u64;
    match savoir.unites.get(nom).map(String::as_str) {
        None => entier.to_string(),
        Some("octets") => textes.taille(entier),
        Some("W") => {
            let texte = format!("{v:.1}\u{a0}W");
            if textes.langue == Langue::Francais { texte.replace('.', ",") } else { texte }
        }
        Some("%") if textes.langue == Langue::Anglais => format!("{entier}%"),
        Some(unite) => format!("{entier}\u{a0}{unite}"),
    }
}

fn phrase(textes: &Textes, savoir: &Savoir, panne: &str, regle: &str, lues: &Mesures) -> String {
    let valeurs: Vec<(&str, _)> =
        lues.iter().map(|(n, v)| (n.as_str(), montrer(textes, savoir, n, v).into())).collect();
    textes.dire(&format!("cause-{panne}-{regle}"), &valeurs)
}

fn bouton(textes: &Textes, cause: &Cause) -> String {
    let cle = match cause.action.as_str() {
        "aide" | "fermer" => format!("action-{}", cause.action),
        action => format!("action-{action}-{}", cause.cible.split('=').next().unwrap_or_default()),
    };
    let nom = abib_machine::application_de(&cause.cible)
        .map(|a| releve::Monde::nom(&Local, &a))
        .unwrap_or_default();
    textes.dire(&cle, &[("cible", nom.into())])
}

/// Phrase, bouton, action, cible, annulable.
type Conclue = (String, String, String, String, bool);
/// La panne, ses causes, puis les contrôles faits : nom et valeur.
type Conclusion = (String, Vec<Conclue>, Vec<(String, String)>);

fn conclure(textes: &Textes, savoir: &Savoir, o: &Operation) -> Conclusion {
    let causes = o.causes.iter().map(|c| {
        let dite = phrase(textes, savoir, &o.panne, &c.regle, &o.lues);
        (dite, bouton(textes, c), c.action.clone(), c.cible.clone(), c.annulable)
    });
    let controles =
        savoir.panne(&o.panne).map(|p| p.controles.as_slice()).unwrap_or_default().iter().map(|n| {
            let valeur = o.lues.get(n).map(|v| montrer(textes, savoir, n, v));
            (
                textes.dire(&format!("mesure-{n}"), &[]),
                valeur.unwrap_or_else(|| textes.dire("assistant-non-mesuree", &[])),
            )
        });
    let mut causes: Vec<Conclue> = causes.collect();
    if causes.is_empty() {
        // DIA-002 : le dire, et proposer d'observer.
        let (rien, observer) = (textes.dire("assistant-rien", &[]), textes.dire("assistant-observer", &[]));
        causes.push((rien, observer, "observer".into(), o.panne.clone(), true));
    }
    (o.panne.clone(), causes, controles.collect())
}

/// Les mesures en mots que l'on peut montrer à n'importe qui : leurs valeurs viennent d'une courte liste connue.
/// Toutes les autres sont retirées, y compris celles que l'on ajoutera (VIE-003).
const PUBLIQUES: [&str; 29] = [
    "batterie-charge",
    "bluetooth-allume",
    "capot",
    "clavier-attendu",
    "clavier-disposition",
    "connectivite",
    "disque-alerte",
    "heure-accordee",
    "heure-auto",
    "horloge-annee",
    "imprimante-etat",
    "lumiere",
    "maj-etape",
    "maj-manuelle",
    "majuscules",
    "micro-muet",
    "noms",
    "passerelle",
    "profil",
    "reseau-etat",
    "secteur",
    "son-muet",
    "son-service",
    "touches-collantes",
    "tout-coupe",
    "wifi-allume",
    "wifi-bloque",
    "wifi-carte",
    "wifi-refus",
];

/// Le rapport à partager : tout ce qui partirait, en texte, sans nom de réseau, d'appareil ni d'application (VIE-003).
fn rapport(textes: &Textes, savoir: &Savoir, o: &Operation) -> String {
    let mut sures = o.lues.clone();
    for (nom, v) in &mut sures {
        if matches!(v, Valeur::Mot(_)) && !PUBLIQUES.contains(&nom.as_str()) {
            *v = Valeur::Mot(textes.dire("assistant-masque", &[]));
        }
    }
    let mut lignes = vec![
        textes.dire("assistant-rapport", &[]),
        String::new(),
        format!("ABIB {}", env!("CARGO_PKG_VERSION")),
    ];
    let titre = aide::pages(textes.langue).into_iter().find(|p| p.id == o.panne).map_or("", |p| p.titre);
    lignes.extend([titre.to_owned(), String::new()]);
    lignes.extend(o.causes.iter().map(|c| phrase(textes, savoir, &o.panne, &c.regle, &sures)));
    if o.causes.is_empty() {
        lignes.push(textes.dire("assistant-rien", &[]));
    }
    lignes.push(String::new());
    let interne = |n: &str| n.ends_with("-unite") || n == "reseau-connexion";
    lignes.extend(sures.iter().filter(|(n, _)| !interne(n)).map(|(n, v)| {
        format!("{} = {}", textes.dire(&format!("mesure-{n}"), &[]), montrer(textes, savoir, n, v))
    }));
    lignes.join("\n")
}

/// La même cause, remesurée à l'instant d'agir. Le monde a changé depuis la lecture : on ne fait rien (C4).
fn tient_encore(monde: &impl releve::Monde, panne: &Panne, cause: &Cause) -> bool {
    let mut releve = Releve::nouveau(monde);
    panne.besoins_de(cause).iter().for_each(|n| releve.demander(n));
    panne.juger(&releve.lues).contains(cause)
}

/// Demande à l'application de se fermer, comme sa croix : elle propose d'enregistrer. Elle n'est jamais tuée (C1).
fn fermer(unite: &str) -> Result<(), String> {
    use std::io::Write;
    let application = abib_machine::application_de(unite).ok_or("unité inconnue")?;
    let passage = std::env::var_os("XDG_RUNTIME_DIR").ok_or("aucune session")?;
    let barre = std::path::Path::new(&passage).join("abib-barre.sock");
    let mut barre = std::os::unix::net::UnixStream::connect(barre).map_err(|e| e.to_string())?;
    writeln!(barre, "fermer {application}").map_err(|e| e.to_string())?;
    let limite = Instant::now() + FERMETURE;
    while ouverte(unite) {
        if Instant::now() > limite {
            return Err("reste-ouverte".into());
        }
        std::thread::sleep(Duration::from_millis(250));
    }
    Ok(())
}

/// Vrai aussi quand systemd ne répond pas : on n'annonce pas une fermeture sans preuve.
fn ouverte(unite: &str) -> bool {
    let etat = Outil::Systemctl.lire(&["--user", "show", "-P", "ActiveState", "--", unite]);
    etat.is_none_or(|e| !matches!(e.trim(), "inactive" | "failed"))
}

/// Fait ce que la règle propose. La liste est fermée : aucune commande libre (C6).
fn agir(action: &str, cible: &str) -> Result<Option<Faite>, String> {
    match action {
        "regler" => {
            let (nom, valeur) = cible.split_once('=').ok_or("réglage mal écrit")?;
            Cible::Reglage(Reglage::trouver(nom).ok_or("réglage inconnu")?).changer(valeur)
        }
        "fermer" => fermer(cible).map(|()| None),
        "relancer" => match cible {
            "son" => {
                let unites = ["pipewire.service", "pipewire-pulse.service", "wireplumber.service"];
                Outil::Systemctl.faire(&[&["--user", "restart"][..], &unites].concat()).map(|()| None)
            }
            "micro" => Cible::micro().ok_or("aucun micro")?.changer("0"),
            // La connexion et la file diagnostiquées, et aucune autre : une autre couperait ce qui marche.
            _ => {
                if let Some(uuid) = cible.strip_prefix("reseau=") {
                    return Outil::Nmcli.faire(&["connection", "up", "uuid", uuid]).map(|()| None);
                }
                let file = cible.strip_prefix("imprimante=").ok_or("action inconnue")?;
                Outil::Cupsenable.faire(&["--", file]).map(|()| None)
            }
        },
        _ => Err("action inconnue".into()),
    }
}

fn defaisable(faite: &Faite, actuelle: Option<&str>) -> bool {
    actuelle == Some(faite.apres.as_str())
}

struct Service {
    partage: Partage,
    propositions: Arc<proposition::Propositions>,
    savoir: Arc<Savoir>,
    places: Places,
}

#[zbus::interface(name = "sn.abib.Assistant1")]
impl Service {
    /// Les pannes connues : identifiant et titre.
    fn pannes(&self) -> Vec<(String, String)> {
        let pages = aide::pages(textes().langue);
        pages
            .into_iter()
            .filter(|p| self.savoir.panne(p.id).is_some())
            .map(|p| (p.id.to_owned(), p.titre.to_owned()))
            .collect()
    }

    /// `sujet` : un identifiant de panne, ou une phrase. Rend l'opération, puis `Progression` annonce la fin.
    fn diagnostiquer(&self, sujet: &str, #[zbus(connection)] bus: &zbus::Connection) -> Result<u32, Erreur> {
        self.lancer(sujet, None, bus)
    }

    /// Mesure pendant 10 min, et s'arrête à la première cause (DIA-S2).
    fn observer(&self, panne: &str, #[zbus(connection)] bus: &zbus::Connection) -> Result<u32, Erreur> {
        self.lancer(panne, Some(OBSERVATION), bus)
    }

    fn arreter(&self, op: u32) -> Result<(), Erreur> {
        let mut etat = prendre(&self.partage);
        let operation =
            etat.operations.get_mut(&op).ok_or_else(|| Erreur::OperationInconnue(op.to_string()))?;
        operation.arretee = true;
        Ok(())
    }

    /// La panne, les causes (phrase, bouton, action, cible, annulable), et ce qui a été contrôlé (nom, valeur).
    /// Sans cause trouvée, la seule ligne le dit et propose d'observer.
    fn conclusion(&self, op: u32) -> Result<Conclusion, Erreur> {
        self.finie(op, |o| conclure(textes(), &self.savoir, o))
    }

    /// Fait l'action d'une cause. La personne vient de la demander. Rend vrai si `Defaire` peut l'annuler.
    async fn agir(
        &self,
        op: u32,
        rang: u32,
        #[zbus(connection)] bus: &zbus::Connection,
        #[zbus(header)] entete: Header<'_>,
    ) -> Result<bool, Erreur> {
        interface(bus, &entete).await?;
        let (reservee, (id, cause)) = Reservee::prendre(&self.partage, op, |o| {
            (o.panne.clone(), usize::try_from(rang).ok().and_then(|r| o.causes.get(r)).cloned())
        })?;
        let inconnue = || Erreur::OperationInconnue(format!("{op}/{rang}"));
        let (panne, cause) = self.savoir.panne(&id).zip(cause).ok_or_else(inconnue)?;
        if ["aide", "ouvrir"].contains(&cause.action.as_str()) {
            return Err(Erreur::ActionDeLInterface(cause.action));
        }
        if !tient_encore(&Local, panne, &cause) {
            return Err(Erreur::ActionRefusee("cause-partie".into()));
        }
        let faite = agir(&cause.action, &cause.cible).map_err(Erreur::ActionRefusee)?;
        let annulable = faite.is_some();
        reservee.noter(faite);
        Ok(annulable)
    }

    async fn defaire(
        &self,
        op: u32,
        #[zbus(connection)] bus: &zbus::Connection,
        #[zbus(header)] entete: Header<'_>,
    ) -> Result<(), Erreur> {
        interface(bus, &entete).await?;
        let (reservee, faite) = Reservee::prendre(&self.partage, op, |o| o.faite.clone())?;
        let faite = faite.ok_or_else(|| Erreur::ActionRefusee("rien à défaire".into()))?;
        // Changée depuis par la personne : son choix l'emporte.
        if !defaisable(&faite, faite.cible.lire().as_deref()) {
            return Err(Erreur::ActionRefusee("change-depuis".into()));
        }
        faite.cible.ecrire(&faite.avant).map_err(Erreur::ActionRefusee)?;
        reservee.noter(None);
        Ok(())
    }

    /// Le texte entier d'un rapport à relire et à modifier. Ce service ne l'envoie nulle part (DIA-008).
    fn rapport(&self, op: u32) -> Result<String, Erreur> {
        self.finie(op, |o| rapport(textes(), &self.savoir, o))
    }

    /// Les pages d'aide qui répondent, la meilleure d'abord : identifiant et titre.
    fn aide(&self, demande: &str) -> Vec<(String, String)> {
        let pages = aide::chercher(textes().langue, demande);
        pages.into_iter().map(|p| (p.id.to_owned(), p.titre.to_owned())).collect()
    }

    /// Une page d'aide, en Markdown.
    fn page(&self, id: &str) -> Result<String, Erreur> {
        let page = aide::pages(textes().langue).into_iter().find(|p| p.id == id);
        page.map(|p| format!("# {}\n\n{}\n", p.titre, p.corps)).ok_or_else(|| Erreur::PageInconnue(id.into()))
    }

    /// Une phrase, au niveau 0 : numéro, effet exact, ce que cela change. Le numéro 0 : on ne sait pas (ASS-007).
    async fn comprendre(
        &self,
        texte: &str,
        #[zbus(connection)] bus: &zbus::Connection,
        #[zbus(header)] entete: Header<'_>,
    ) -> Result<(u32, String, String), Erreur> {
        let pour = interface(bus, &entete).await?;
        if !local::propositions() {
            self.propositions.oublier();
            return Ok(Default::default());
        }
        Ok(self.propositions.proposer(texte, &self.savoir, textes(), &pour))
    }

    /// La même phrase, donnée au modèle local. Le signal `Approfondie` porte ce numéro et la proposition. Il ne va
    /// qu'à qui l'a demandée.
    async fn approfondir(
        &self,
        texte: String,
        #[zbus(connection)] bus: &zbus::Connection,
        #[zbus(header)] entete: Header<'_>,
    ) -> Result<u32, Erreur> {
        let pour = interface(bus, &entete).await?;
        let op = prendre(&self.partage).numero();
        let (propositions, savoir, bus) =
            (Arc::clone(&self.propositions), Arc::clone(&self.savoir), bus.clone());
        self.places.occuper(move || {
            let (numero, effet, change) = if local::propositions() {
                propositions.approfondir(&texte, &savoir, textes(), &pour)
            } else {
                Default::default()
            };
            let pour = zbus::names::BusName::try_from(pour);
            if let (Ok(sortie), Ok(pour)) = (SignalEmitter::new(&bus, CHEMIN), pour) {
                #[expect(clippy::let_underscore_must_use, reason = "un signal perdu ne défait rien")]
                let _ = zbus::block_on(Self::approfondie(
                    &sortie.set_destination(pour),
                    op,
                    numero,
                    &effet,
                    &change,
                ));
            }
        })?;
        Ok(op)
    }

    /// La personne a lu l'effet et l'accepte. Rend ce que l'interface ouvre, ou `dit` et ce qui a changé.
    async fn faire(
        &self,
        numero: u32,
        #[zbus(connection)] bus: &zbus::Connection,
        #[zbus(header)] entete: Header<'_>,
    ) -> Result<(String, String), Erreur> {
        let pour = interface(bus, &entete).await?;
        if !local::propositions() {
            self.propositions.oublier();
        }
        let prise = self.propositions.prendre(numero, &pour);
        let prise = prise.ok_or_else(|| Erreur::PropositionRefusee(numero.to_string()))?;
        proposition::faire(prise, bus, &self.savoir, textes()).await.map_err(Erreur::PropositionRefusee)
    }

    /// Étapes : `mesure`, `observation`, puis `prete` ou `arretee`.
    #[zbus(signal)]
    async fn progression(sortie: &SignalEmitter<'_>, op: u32, etape: &str, valeur: u8) -> zbus::Result<()>;

    /// Numéro 0 : le modèle ne sait pas, ou il n'y en a pas.
    #[zbus(signal)]
    async fn approfondie(
        sortie: &SignalEmitter<'_>,
        op: u32,
        numero: u32,
        effet: &str,
        change: &str,
    ) -> zbus::Result<()>;
}

impl Service {
    fn finie<T>(&self, op: u32, lire: impl FnOnce(&Operation) -> T) -> Result<T, Erreur> {
        let etat = prendre(&self.partage);
        let operation = etat.operations.get(&op).ok_or_else(|| Erreur::OperationInconnue(op.to_string()))?;
        if operation.finie { Ok(lire(operation)) } else { Err(Erreur::EnCours(op.to_string())) }
    }

    fn lancer(&self, sujet: &str, duree: Option<Duration>, bus: &zbus::Connection) -> Result<u32, Erreur> {
        let panne = self.savoir.panne(sujet).or_else(|| self.savoir.comprendre(sujet).into_iter().next());
        let panne = panne.ok_or_else(|| Erreur::PanneInconnue("assistant-inconnue".into()))?;
        let numero = prendre(&self.partage).ouvrir(&panne.id);
        let (partage, savoir, id, bus) =
            (Arc::clone(&self.partage), Arc::clone(&self.savoir), panne.id.clone(), bus.clone());
        let place = self.places.occuper(move || {
            if let Some(panne) = savoir.panne(&id) {
                travailler(&partage, panne, numero, duree, &bus);
            }
        });
        if place.is_err() {
            prendre(&self.partage).operations.remove(&numero);
        }
        place.map(|()| numero)
    }
}

fn travailler(
    partage: &Partage,
    panne: &Panne,
    numero: u32,
    duree: Option<Duration>,
    bus: &zbus::Connection,
) {
    let dire = |etape: &str, part: f64| {
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "borné entre 0 et 100")]
        let valeur = (part * 100.0).clamp(0.0, 100.0) as u8;
        if let Ok(sortie) = SignalEmitter::new(bus, CHEMIN) {
            #[expect(clippy::let_underscore_must_use, reason = "un signal perdu ne défait rien")]
            let _ = zbus::block_on(Service::progression(&sortie, numero, etape, valeur));
        }
    };
    let arretee = || prendre(partage).operations.get(&numero).is_none_or(|o| o.arretee);
    let depart = Instant::now();
    let besoins = panne.besoins();
    let mut fin = "prete";
    'mesures: loop {
        let mut releve = Releve::nouveau(&Local);
        for (rang, nom) in besoins.iter().enumerate() {
            if arretee() {
                fin = "arretee";
                break 'mesures;
            }
            releve.demander(nom);
            if duree.is_none() {
                #[allow(clippy::cast_precision_loss, reason = "quelques dizaines de mesures")]
                dire("mesure", rang as f64 / besoins.len() as f64);
            }
        }
        let causes = panne.juger(&releve.lues);
        let trouvee = !causes.is_empty();
        if let Some(o) = prendre(partage).operations.get_mut(&numero) {
            (o.lues, o.causes) = (releve.lues, causes);
        }
        let Some(duree) = duree.filter(|d| !trouvee && depart.elapsed() < *d) else { break };
        dire("observation", depart.elapsed().as_secs_f64() / duree.as_secs_f64());
        let reprise = Instant::now() + PAS;
        while Instant::now() < reprise && !arretee() {
            std::thread::sleep(Duration::from_millis(500));
        }
    }
    if let Some(o) = prendre(partage).operations.get_mut(&numero) {
        o.finie = true;
    }
    dire(fin, 1.0);
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let service = Service {
        partage: Partage::default(),
        propositions: Arc::default(),
        savoir: Arc::new(domaine::savoir()?),
        places: Places::default(),
    };
    let _bus = zbus::block_on(
        zbus::connection::Builder::session()
            .method_timeout(std::time::Duration::from_secs(120))
            .serve_at(CHEMIN, service)
            .name("sn.abib.Assistant1")
            .build(),
    )?;
    loop {
        std::thread::park();
    }
}
