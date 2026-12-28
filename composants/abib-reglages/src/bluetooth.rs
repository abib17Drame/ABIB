// SPDX-License-Identifier: GPL-3.0-or-later
//! Les appareils Bluetooth : les associer en comparant un code, être visible trois minutes, pas plus (PER-006).
//!
//! `BlueZ` tient la radio et les clés. Cette page est son interlocuteur le temps de l'association.
use std::collections::HashMap;
use std::sync::mpsc::{RecvTimeoutError, Sender, channel};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use abib_widgets::page::Bouton;
use abib_widgets::{Dire, Geste, Page, Suite};
use tokio::sync::oneshot;
use zbus::{Connection, ObjectPath, OwnedObjectPath, OwnedVariant, Variant};

use crate::jeton::Jeton;
use crate::reglages::Message;

abib_textes::textes!("bluetooth");

const BLUEZ: &str = "org.bluez";
const RADIO: &str = "org.bluez.Adapter1";
const APPAREIL: &str = "org.bluez.Device1";
const AGENTS: &str = "org.bluez.AgentManager1";
const PROPRIETES: &str = "org.freedesktop.DBus.Properties";
const ICI: &str = "/sn/abib/Reglages/Association";
/// PER-006 : la radio l'éteint elle-même, même si cette fenêtre disparaît.
const VISIBLE: u32 = 180;
const RELECTURE: Duration = Duration::from_secs(1);
/// Une association attend une personne à chaque bout. `BlueZ` renonce après une minute.
const PATIENCE: Duration = Duration::from_secs(75);

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Quoi {
    Ajouter,
    Fiche(String),
    Associer(String),
    Relier(bool),
    Oublier,
    Accepter(Jeton),
    Refuser,
    Code,
    Retour,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Appareil {
    objet: String,
    nom: String,
    associe: bool,
    relie: bool,
    charge: Option<u8>,
    /// La force du signal. Absente : l'appareil n'est pas à portée.
    force: Option<i16>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Etat {
    /// Faux : pas de radio, ou radio éteinte.
    allumee: bool,
    nom: String,
    visible: bool,
    appareils: Vec<Appareil>,
}

/// Ce que `BlueZ` demande à la personne.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Genre {
    /// Le même code des deux côtés.
    Comparer,
    /// Le code se tape sur l'appareil : un clavier.
    Taper,
    /// Le code se lit sur l'appareil, et se tape ici.
    Lire,
    /// Rien à comparer : l'appareil n'a ni écran ni touches.
    SansCode,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Demande {
    genre: Genre,
    objet: String,
    code: String,
}

#[derive(Clone, Debug)]
pub(crate) enum Reponse {
    Lu(Etat),
    Demande(Demande),
    /// La même, avec son numéro.
    Question(Jeton, Demande),
    /// `BlueZ` n'attend plus.
    Retiree,
    /// La clé du mot, puis réussite.
    Fait(&'static str, bool),
}

#[derive(Debug)]
enum Ordre {
    Chercher(bool),
    Associer(String),
    Relier(String, bool),
    Oublier(String),
    /// `None` : la personne refuse.
    Repondre(Jeton, Option<String>),
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
enum Vue {
    #[default]
    Liste,
    Ajouter,
    Fiche(String),
}

#[derive(Debug, Default)]
pub(crate) struct Bluetooth {
    voie: Option<Sender<Ordre>>,
    etat: Etat,
    vue: Vue,
    demande: Option<Demande>,
    /// La question à l'écran.
    numero: Jeton,
    saisi: String,
    /// L'appareil en cours d'association.
    associe: Option<String>,
    mot: String,
    rate: bool,
}

fn dire(cle: &str) -> String {
    textes().dire(cle, &[])
}

/// Six chiffres, zéros compris, en deux groupes : ils se comparent d'un coup d'œil.
fn en_deux(code: u32) -> String {
    let texte = format!("{code:06}");
    let (debut, fin) = texte.split_at(3);
    format!("{debut}\u{a0}{fin}")
}

type Objets = HashMap<OwnedObjectPath, HashMap<String, HashMap<String, OwnedVariant>>>;

/// L'état, et le chemin de la première radio.
fn ranger(objets: &Objets) -> (Etat, Option<String>) {
    let mut radios: Vec<_> = objets.iter().filter_map(|(o, i)| Some((o.as_str(), i.get(RADIO)?))).collect();
    radios.sort_by_key(|(o, _)| *o);
    let Some((radio, sienne)) = radios.first() else { return (Etat::default(), None) };
    let vrai = |p: &HashMap<String, OwnedVariant>, nom: &str| {
        p.get(nom).and_then(|v| bool::try_from(v).ok()).unwrap_or(false)
    };
    let mot = |p: &HashMap<String, OwnedVariant>, nom: &str| {
        p.get(nom).and_then(|v| <&str>::try_from(v).ok()).map(str::to_owned)
    };
    let un = |(objet, interfaces): (&OwnedObjectPath, &HashMap<String, HashMap<String, OwnedVariant>>)| {
        let p = interfaces.get(APPAREIL)?;
        let charge = interfaces.get("org.bluez.Battery1").and_then(|b| b.get("Percentage"));
        // Sans nom donné par l'appareil, une adresse ne dit rien à personne.
        let nom = mot(p, "Name").and(mot(p, "Alias"))?;
        Some(Appareil {
            objet: objet.as_str().to_owned(),
            nom,
            associe: vrai(p, "Paired"),
            relie: vrai(p, "Connected"),
            charge: charge.and_then(|v| u8::try_from(v).ok()),
            force: p.get("RSSI").and_then(|v| i16::try_from(v).ok()),
        })
    };
    let mut appareils: Vec<Appareil> = objets.iter().filter_map(un).collect();
    appareils.sort_by(|a, b| (!a.relie, &a.nom, &a.objet).cmp(&(!b.relie, &b.nom, &b.objet)));
    let etat = Etat {
        allumee: vrai(sienne, "Powered"),
        nom: mot(sienne, "Alias").unwrap_or_default(),
        visible: vrai(sienne, "Discoverable"),
        appareils,
    };
    (etat, Some((*radio).to_owned()))
}

#[derive(Debug, zbus::DBusError)]
#[zbus(prefix = "org.bluez.Error")]
enum Refus {
    #[zbus(error)]
    Bus(zbus::Error),
    Rejected(String),
}

type Attente = Arc<Mutex<Option<(Jeton, oneshot::Sender<Option<String>>)>>>;

/// L'interlocuteur de `BlueZ` : il montre la question, et attend la personne.
struct Agent {
    voix: Dire<Message>,
    attente: Attente,
}

impl Agent {
    async fn demander(&self, genre: Genre, objet: &ObjectPath<'_>, code: String) -> Result<String, Refus> {
        let ((dire, ecouter), numero) = (oneshot::channel(), Jeton::default());
        *self.attente.lock().unwrap_or_else(PoisonError::into_inner) = Some((numero, dire));
        self.montrer(numero, genre, objet, code);
        // Un canal fermé, c'est une page quittée : on refuse.
        ecouter.await.ok().flatten().ok_or_else(|| Refus::Rejected(String::new()))
    }

    fn montrer(&self, numero: Jeton, genre: Genre, objet: &ObjectPath<'_>, code: String) {
        let demande = Demande { genre, objet: objet.as_str().to_owned(), code };
        self.voix.dire(Message::Bluetooth(Reponse::Question(numero, demande)));
    }
}

#[zbus::interface(name = "org.bluez.Agent1")]
impl Agent {
    async fn request_confirmation(&self, device: ObjectPath<'_>, passkey: u32) -> Result<(), Refus> {
        self.demander(Genre::Comparer, &device, en_deux(passkey)).await.map(drop)
    }

    fn display_passkey(&self, device: ObjectPath<'_>, passkey: u32, entered: u16) {
        // Rappelé à chaque touche : la question est déjà à l'écran.
        if entered == 0 {
            self.montrer(Jeton::default(), Genre::Taper, &device, format!("{passkey:06}"));
        }
    }

    fn display_pin_code(&self, device: ObjectPath<'_>, pincode: String) {
        self.montrer(Jeton::default(), Genre::Taper, &device, pincode);
    }

    async fn request_pin_code(&self, device: ObjectPath<'_>) -> Result<String, Refus> {
        self.demander(Genre::Lire, &device, String::new()).await
    }

    async fn request_passkey(&self, device: ObjectPath<'_>) -> Result<u32, Refus> {
        let code = self.demander(Genre::Lire, &device, String::new()).await?;
        #[expect(clippy::map_err_ignore, reason = "un code mal recopié se refuse sans détail")]
        code.parse().map_err(|_| Refus::Rejected(String::new()))
    }

    async fn request_authorization(&self, device: ObjectPath<'_>) -> Result<(), Refus> {
        self.demander(Genre::SansCode, &device, String::new()).await.map(drop)
    }

    /// Un appareil associé ici est de confiance : `BlueZ` ne demande que pour les autres.
    fn authorize_service(&self, _device: ObjectPath<'_>, _uuid: String) -> Result<(), Refus> {
        Err(Refus::Rejected(String::new()))
    }

    fn cancel(&self) {
        *self.attente.lock().unwrap_or_else(PoisonError::into_inner) = None;
        self.voix.dire(Message::Bluetooth(Reponse::Retiree));
    }

    fn release(&self) {
        self.cancel();
    }
}

async fn appeler<C>(
    bus: &Connection,
    objet: &str,
    interface: &str,
    methode: &str,
    corps: &C,
) -> zbus::Result<zbus::Message>
where
    C: serde::Serialize + zbus::Type + Sync,
{
    bus.call_method(Some(BLUEZ), objet, Some(interface), methode, corps).await
}

async fn poser(
    bus: &Connection,
    objet: &str,
    interface: &str,
    nom: &str,
    valeur: Variant<'_>,
) -> zbus::Result<()> {
    appeler(bus, objet, PROPRIETES, "Set", &(interface, nom, valeur)).await.map(drop)
}

async fn lire(bus: &Connection) -> (Etat, Option<String>) {
    let lu = appeler(bus, "/", "org.freedesktop.DBus.ObjectManager", "GetManagedObjects", &()).await;
    lu.ok().and_then(|m| m.body().deserialize::<Objets>().ok()).map_or_else(Default::default, |o| ranger(&o))
}

/// Visible et à l'écoute pendant trois minutes, ou plus du tout.
async fn chercher(bus: &Connection, radio: &str, oui: bool) -> zbus::Result<()> {
    if oui {
        // La durée d'abord : jamais visible sans fin prévue.
        poser(bus, radio, RADIO, "DiscoverableTimeout", VISIBLE.into()).await?;
        poser(bus, radio, RADIO, "PairableTimeout", VISIBLE.into()).await?;
        poser(bus, radio, RADIO, "Pairable", true.into()).await?;
        poser(bus, radio, RADIO, "Discoverable", true.into()).await?;
        #[expect(clippy::let_underscore_must_use, reason = "déjà en recherche : ce n'est pas un échec")]
        let _ = appeler(bus, radio, RADIO, "StartDiscovery", &()).await;
        return Ok(());
    }
    #[expect(clippy::let_underscore_must_use, reason = "aucune recherche : c'est l'état voulu")]
    let _ = appeler(bus, radio, RADIO, "StopDiscovery", &()).await;
    poser(bus, radio, RADIO, "Discoverable", false.into()).await?;
    poser(bus, radio, RADIO, "Pairable", false.into()).await
}

/// La clé du mot qui dit pourquoi.
fn raison(e: &zbus::Error) -> &'static str {
    let zbus::Error::MethodError(nom, ..) = e else { return "rate" };
    match nom.as_str().rsplit('.').next().unwrap_or_default() {
        "AuthenticationFailed" | "AuthenticationRejected" => "rate-code",
        "AuthenticationCanceled" => "rate-renonce",
        "AuthenticationTimeout" | "ConnectionAttemptFailed" | "NoReply" => "rate-portee",
        _ => "rate",
    }
}

/// Sans interlocuteur inscrit, aucun code ne se montrerait. À chaque fois : `bluetoothd` peut avoir redémarré.
async fn s_inscrire(bus: &Connection) -> zbus::Result<()> {
    let ici = ObjectPath::from_static_str_unchecked(ICI);
    match appeler(bus, "/org/bluez", AGENTS, "RegisterAgent", &(ici.clone(), "KeyboardDisplay")).await {
        Err(e) if !e.to_string().contains("AlreadyExists") => return Err(e),
        _ => {}
    }
    appeler(bus, "/org/bluez", AGENTS, "RequestDefaultAgent", &(ici,)).await.map(drop)
}

async fn associer(bus: &Connection, objet: &str) -> Result<(), &'static str> {
    if let Err(e) = s_inscrire(bus).await {
        eprintln!("bluetooth, interlocuteur : {e}");
        return Err("rate");
    }
    match appeler(bus, objet, APPAREIL, "Pair", &()).await {
        Ok(_) => {}
        Err(e) if e.to_string().contains("AlreadyExists") => {}
        Err(e) => {
            eprintln!("bluetooth : {e}");
            return Err(raison(&e));
        }
    }
    // De confiance : il se reconnecte seul après la veille (PER-007).
    crate::noter("bluetooth, confiance", poser(bus, objet, APPAREIL, "Trusted", true.into()).await);
    if let Err(e) = appeler(bus, objet, APPAREIL, "Connect", &()).await {
        eprintln!("bluetooth, liaison : {e}");
        return Err("associe-sans-lien");
    }
    Ok(())
}

/// Le fil de la page. Il vit tant qu'elle est ouverte, et rend la radio invisible en partant.
fn mener(voix: &Dire<Message>, ordres: &std::sync::mpsc::Receiver<Ordre>) {
    let Ok(moteur) = tokio::runtime::Builder::new_multi_thread().worker_threads(2).enable_all().build()
    else {
        return;
    };
    let attente = Attente::default();
    let agent = Agent { voix: voix.clone(), attente: Arc::clone(&attente) };
    let ouvrir = async {
        let bus = zbus::connection::Builder::system().method_timeout(PATIENCE).build().await?;
        bus.object_server().at(ICI, agent).await?;
        Ok::<_, zbus::Error>(bus)
    };
    let bus = match moteur.block_on(ouvrir) {
        Ok(bus) => bus,
        Err(e) => return eprintln!("bluetooth : {e}"),
    };
    let mut dernier = None;
    let mut cherche = false;
    loop {
        let (etat, radio) = moteur.block_on(lire(&bus));
        // Trois minutes passées : la radio s'est cachée, la recherche s'arrête avec elle.
        if cherche && !etat.visible {
            cherche = false;
            if let Some(radio) = &radio {
                #[expect(
                    clippy::let_underscore_must_use,
                    reason = "BlueZ cache la radio de lui-même au bout du délai"
                )]
                let _ = moteur.block_on(chercher(&bus, radio, false));
            }
        }
        if dernier.as_ref() != Some(&etat) {
            voix.dire(Message::Bluetooth(Reponse::Lu(etat.clone())));
            dernier = Some(etat);
        }
        let ordre = match ordres.recv_timeout(RELECTURE) {
            Ok(ordre) => ordre,
            Err(RecvTimeoutError::Timeout) => continue,
            Err(RecvTimeoutError::Disconnected) => {
                if let Some(radio) = radio.filter(|_| cherche) {
                    #[expect(
                        clippy::let_underscore_must_use,
                        reason = "BlueZ cache la radio de lui-même au bout du délai"
                    )]
                    let _ = moteur.block_on(chercher(&bus, &radio, false));
                }
                return;
            }
        };
        let travail = bus.clone();
        let dire = voix.clone();
        let finir = move |issue: Result<&'static str, &'static str>| {
            let (cle, bien) = issue.map_or_else(|c| (c, false), |c| (c, true));
            dire.dire(Message::Bluetooth(Reponse::Fait(cle, bien)));
        };
        match ordre {
            Ordre::Chercher(oui) => {
                let pret = !oui || moteur.block_on(s_inscrire(&bus)).is_ok();
                let bien =
                    pret && radio.as_ref().is_some_and(|r| moteur.block_on(chercher(&bus, r, oui)).is_ok());
                cherche = oui && bien;
                if !bien {
                    finir(Err("rate"));
                }
            }
            Ordre::Repondre(numero, reponse) => {
                let mut attente = attente.lock().unwrap_or_else(PoisonError::into_inner);
                // Un oui donné à la question d'avant n'accepte pas l'appareil d'après.
                if let Some((_, dire)) = attente.take_if(|(n, _)| *n == numero) {
                    #[expect(
                        clippy::let_underscore_must_use,
                        reason = "la voie est fermée : personne n'attend plus"
                    )]
                    let _ = dire.send(reponse);
                }
            }
            Ordre::Associer(objet) => drop(moteur.spawn(async move {
                finir(associer(&travail, &objet).await.map(|()| "associe"));
            })),
            Ordre::Relier(objet, oui) => drop(moteur.spawn(async move {
                let methode = if oui { "Connect" } else { "Disconnect" };
                let issue = appeler(&travail, &objet, APPAREIL, methode, &()).await;
                finir(issue.map(|_| if oui { "relie-fait" } else { "coupe-fait" }).map_err(|e| {
                    eprintln!("bluetooth : {e}");
                    "rate-portee"
                }));
            })),
            Ordre::Oublier(objet) => {
                let chemin = ObjectPath::try_from(objet.as_str());
                let issue = radio.as_deref().zip(chemin.ok()).is_some_and(|(radio, objet)| {
                    moteur.block_on(appeler(&bus, radio, RADIO, "RemoveDevice", &(objet,))).is_ok()
                });
                finir(if issue { Ok("oublie") } else { Err("rate") });
            }
        }
    }
}

impl Bluetooth {
    pub(crate) fn suivre(voix: &Dire<Message>) -> Self {
        let (voie, ordres) = channel();
        let voix = voix.clone();
        std::thread::spawn(move || mener(&voix, &ordres));
        Self { voie: Some(voie), ..Self::default() }
    }

    fn ordonner(&self, ordre: Ordre) {
        if let Some(voie) = &self.voie {
            #[expect(clippy::let_underscore_must_use, reason = "la voie est fermée : personne n'attend plus")]
            let _ = voie.send(ordre);
        }
    }

    pub(crate) fn occupe(&self) -> bool {
        self.vue != Vue::Liste || self.demande.is_some()
    }

    pub(crate) fn lieu(&self) -> usize {
        match (&self.demande, &self.vue) {
            (Some(_), _) => 9,
            (_, Vue::Liste) => 0,
            (_, Vue::Ajouter) => 7,
            (_, Vue::Fiche(_)) => 8,
        }
    }

    pub(crate) fn annonce(&self) -> String {
        match &self.demande {
            Some(d) => format!("{}. {}", self.question(d), d.code),
            None => self.mot.clone(),
        }
    }

    fn nom(&self, objet: &str) -> String {
        let sien = self.etat.appareils.iter().find(|a| a.objet == objet);
        sien.map_or_else(|| dire("appareil"), |a| a.nom.clone())
    }

    fn question(&self, d: &Demande) -> String {
        let cle = match d.genre {
            Genre::Comparer => "comparer",
            Genre::Taper => "taper",
            Genre::Lire => "lire",
            Genre::SansCode => "sans-code",
        };
        textes().dire(cle, &[("nom", self.nom(&d.objet).into())])
    }

    fn montrer_mot(&self, page: &mut Page<Quoi>) {
        if !self.mot.is_empty() {
            if self.rate { page.erreur(&self.mot) } else { page.note(&self.mot) }
        }
    }

    /// Sous les réseaux.
    pub(crate) fn liste(&self, page: &mut Page<Quoi>) {
        if !self.etat.allumee {
            return;
        }
        let t = textes();
        page.section(&dire("appareils"));
        self.montrer_mot(page);
        let mut aucun = true;
        for a in self.etat.appareils.iter().filter(|a| a.associe) {
            aucun = false;
            let detail = dire(if a.relie { "relie" } else { "associe-seul" });
            let charge =
                a.charge.map(|n| t.dire("charge", &[("n", u32::from(n).into())])).unwrap_or_default();
            page.rangee(&a.nom, &detail, &charge, false, Some(Quoi::Fiche(a.objet.clone())));
        }
        if aucun {
            page.note(&dire("aucun"));
        }
        page.boutons([(dire("ajouter"), Bouton::Simple, Quoi::Ajouter)]);
    }

    pub(crate) fn page(&self, page: &mut Page<Quoi>) {
        let t = textes();
        let retour = |cle: &str| (dire(cle), Bouton::Lien, Quoi::Retour);
        if let Some(d) = &self.demande {
            page.tete(&dire("associer"), &self.nom(&d.objet));
            page.texte(&self.question(d));
            if !d.code.is_empty() {
                page.titre(&d.code);
            }
            let refuser = (dire("refuser"), Bouton::Simple, Quoi::Refuser);
            return match d.genre {
                Genre::Comparer => {
                    page.note(&dire("comparer-dit"));
                    page.boutons([
                        (dire("identiques"), Bouton::Principal, Quoi::Accepter(self.numero)),
                        refuser,
                    ]);
                }
                Genre::Taper => page.boutons([(dire("renoncer"), Bouton::Lien, Quoi::Refuser)]),
                Genre::Lire => {
                    page.champ(&dire("code"), &self.saisi, "", false, Quoi::Code);
                    page.boutons([
                        (dire("envoyer"), Bouton::Principal, Quoi::Accepter(self.numero)),
                        refuser,
                    ]);
                }
                Genre::SansCode => {
                    page.note(&dire("sans-code-dit"));
                    page.boutons([(dire("accepter"), Bouton::Simple, Quoi::Accepter(self.numero)), refuser]);
                }
            };
        }
        match &self.vue {
            Vue::Liste => {}
            Vue::Ajouter => {
                page.tete(&dire("ajouter"), &dire(if self.etat.visible { "visible" } else { "cache" }));
                self.montrer_mot(page);
                page.texte(&dire("ajouter-dit"));
                page.note(&t.dire("ajouter-nom", &[("nom", self.etat.nom.clone().into())]));
                if let Some(objet) = &self.associe {
                    let mot = t.dire("associe-en-cours", &[("nom", self.nom(objet).into())]);
                    page.progres(None, &mot);
                    page.note(&mot);
                    return page.boutons([retour("retour")]);
                }
                if self.etat.visible {
                    page.progres(None, &dire("cherche"));
                }
                let mut proches: Vec<_> =
                    self.etat.appareils.iter().filter(|a| !a.associe && a.force.is_some()).collect();
                proches.sort_by_key(|a| std::cmp::Reverse(a.force));
                for a in proches {
                    page.rangee(&a.nom, &dire("toucher"), "", false, Some(Quoi::Associer(a.objet.clone())));
                }
                page.espace(8.0);
                if self.etat.visible {
                    page.boutons([retour("arreter")]);
                } else {
                    page.boutons([(dire("encore"), Bouton::Simple, Quoi::Ajouter), retour("retour")]);
                }
            }
            Vue::Fiche(objet) => {
                let Some(a) = self.etat.appareils.iter().find(|a| a.objet == *objet) else {
                    return page.boutons([retour("retour")]);
                };
                page.tete(&a.nom, &dire(if a.relie { "relie" } else { "associe-seul" }));
                self.montrer_mot(page);
                page.note(&dire("fiche-dit"));
                page.boutons([
                    (
                        dire(if a.relie { "couper" } else { "relier" }),
                        Bouton::Principal,
                        Quoi::Relier(!a.relie),
                    ),
                    (dire("oublier"), Bouton::Simple, Quoi::Oublier),
                    retour("retour"),
                ]);
            }
        }
    }

    fn repondre(&mut self, reponse: Option<String>) -> Suite<Quoi> {
        let taper = self.demande.take().filter(|d| d.genre == Genre::Taper);
        match taper {
            // Personne n'attend de réponse : renoncer, c'est oublier l'essai.
            Some(d) => self.ordonner(Ordre::Oublier(d.objet)),
            None => self.ordonner(Ordre::Repondre(self.numero, reponse)),
        }
        self.saisi.clear();
        Suite::Tenir(Quoi::Retour)
    }

    pub(crate) fn geste(&mut self, quoi: Quoi, geste: Geste) -> Suite<Quoi> {
        match (quoi, geste) {
            (Quoi::Code, Geste::Ecrire(texte)) => {
                self.saisi = texte.chars().filter(char::is_ascii_alphanumeric).take(16).collect();
            }
            (Quoi::Accepter(numero), _) if numero != self.numero => {}
            (Quoi::Code | Quoi::Accepter(_), Geste::Valider | Geste::Toucher) => {
                let code = self.saisi.clone();
                if self.demande.as_ref().is_some_and(|d| d.genre == Genre::Lire && code.is_empty()) {
                    return Suite::Tenir(Quoi::Code);
                }
                return self.repondre(Some(code));
            }
            (Quoi::Refuser, Geste::Toucher) => return self.repondre(None),
            (Quoi::Ajouter, Geste::Toucher) => {
                self.mot.clear();
                self.vue = Vue::Ajouter;
                self.ordonner(Ordre::Chercher(true));
                return Suite::Tenir(Quoi::Retour);
            }
            (Quoi::Associer(objet), Geste::Toucher) if self.associe.is_none() => {
                self.mot.clear();
                self.associe = Some(objet.clone());
                self.ordonner(Ordre::Associer(objet));
                return Suite::Tenir(Quoi::Retour);
            }
            (Quoi::Fiche(objet), Geste::Toucher) => {
                self.mot.clear();
                self.vue = Vue::Fiche(objet);
                return Suite::Tenir(Quoi::Retour);
            }
            (Quoi::Relier(oui), Geste::Toucher) => {
                if let Vue::Fiche(objet) = &self.vue {
                    self.ordonner(Ordre::Relier(objet.clone(), oui));
                    self.mot = dire("patiente");
                    self.rate = false;
                }
            }
            (Quoi::Oublier, Geste::Toucher) => {
                if let Vue::Fiche(objet) = std::mem::take(&mut self.vue) {
                    self.ordonner(Ordre::Oublier(objet));
                }
                return Suite::Tenir(Quoi::Ajouter);
            }
            (Quoi::Retour, Geste::Toucher) => {
                self.mot.clear();
                if self.vue == Vue::Ajouter {
                    self.ordonner(Ordre::Chercher(false));
                }
                self.vue = Vue::Liste;
                return Suite::Tenir(Quoi::Ajouter);
            }
            _ => {}
        }
        Suite::Rien
    }

    pub(crate) fn recevoir(&mut self, reponse: Reponse) -> Suite<Quoi> {
        match reponse {
            Reponse::Lu(etat) => self.etat = etat,
            Reponse::Question(numero, demande) => {
                self.numero = numero;
                return self.recevoir(Reponse::Demande(demande));
            }
            Reponse::Demande(demande) => {
                let quoi = if demande.genre == Genre::Lire { Quoi::Code } else { Quoi::Refuser };
                self.saisi.clear();
                self.demande = Some(demande);
                // Le clavier attend sur le refus : une touche déjà partie n'accepte rien.
                return Suite::Tenir(quoi);
            }
            Reponse::Retiree => self.demande = None,
            Reponse::Fait(cle, bien) => {
                self.mot = dire(cle);
                self.rate = !bien;
                self.demande = None;
                if self.associe.take().is_some() && (bien || cle == "associe-sans-lien") {
                    self.ordonner(Ordre::Chercher(false));
                    self.vue = Vue::Liste;
                    return Suite::Tenir(Quoi::Ajouter);
                }
            }
        }
        Suite::Rien
    }
}

#[cfg(test)]
mod essais {
    use super::*;

    fn v(valeur: Variant<'static>) -> OwnedVariant {
        OwnedVariant::try_from(valeur).unwrap()
    }

    #[derive(Default)]
    struct FauxAgents(Arc<Mutex<Vec<&'static str>>>, bool);

    #[zbus::interface(name = "org.bluez.AgentManager1")]
    impl FauxAgents {
        fn register_agent(&self, _agent: ObjectPath<'_>, _capacite: String) -> Result<(), zbus::fdo::Error> {
            self.0.lock().unwrap().push("inscrire");
            if self.1 { Err(zbus::fdo::Error::Failed("non".into())) } else { Ok(()) }
        }
        fn request_default_agent(&self, _agent: ObjectPath<'_>) {}
    }

    struct FauxAppareil(Arc<Mutex<Vec<&'static str>>>);

    #[zbus::interface(name = "org.bluez.Device1")]
    impl FauxAppareil {
        fn pair(&self) {
            self.0.lock().unwrap().push("associer");
        }
        fn connect(&self) {}
    }

    /// PER-006 : personne pour montrer le code, donc pas d'association.
    #[tokio::test]
    async fn per_006_sans_interlocuteur_rien_ne_s_associe() {
        for refuse in [true, false] {
            let vus = Arc::new(Mutex::new(Vec::new()));
            let (la, ici) = std::os::unix::net::UnixStream::pair().unwrap();
            let serveur = zbus::connection::Builder::unix_stream(la)
                .server(zbus::Guid::generate())
                .p2p()
                .serve_at("/org/bluez", FauxAgents(Arc::clone(&vus), refuse))
                .serve_at("/a", FauxAppareil(Arc::clone(&vus)));
            let client = zbus::connection::Builder::unix_stream(ici).p2p();
            let (serveur, client) = tokio::join!(serveur.build(), client.build());
            let (_serveur, client) = (serveur.unwrap(), client.unwrap());
            let issue = associer(&client, "/a").await;
            let attendu: &[&str] = if refuse { &["inscrire"] } else { &["inscrire", "associer"] };
            assert_eq!((issue.is_ok(), vus.lock().unwrap().as_slice()), (!refuse, attendu));
        }
    }

    #[test]
    fn per_006_le_code_garde_ses_zeros_et_se_lit_en_deux_groupes() {
        assert_eq!(en_deux(42), "000\u{a0}042");
        assert_eq!(en_deux(123_456), "123\u{a0}456");
    }

    #[test]
    fn un_appareil_sans_nom_ne_se_montre_pas() {
        let radio =
            HashMap::from([("Powered".to_owned(), v(true.into())), ("Alias".into(), v("table".into()))]);
        let casque = HashMap::from([
            ("Name".to_owned(), v("Casque".into())),
            ("Alias".to_owned(), v("Casque de Awa".into())),
            ("Paired".to_owned(), v(true.into())),
        ]);
        let sans_nom = HashMap::from([("Alias".to_owned(), v("AA-BB".into()))]);
        let objet = |c: &'static str| OwnedObjectPath::try_from(c).unwrap();
        let objets = HashMap::from([
            (objet("/org/bluez/hci0"), HashMap::from([(RADIO.to_owned(), radio)])),
            (objet("/org/bluez/hci0/a"), HashMap::from([(APPAREIL.to_owned(), casque)])),
            (objet("/org/bluez/hci0/b"), HashMap::from([(APPAREIL.to_owned(), sans_nom)])),
        ]);
        let (etat, ou) = ranger(&objets);
        assert_eq!(ou.as_deref(), Some("/org/bluez/hci0"));
        assert!(etat.allumee && !etat.visible);
        assert_eq!(etat.appareils.iter().map(|a| a.nom.as_str()).collect::<Vec<_>>(), ["Casque de Awa"]);
    }

    #[test]
    fn per_006_un_oui_ne_change_pas_de_question() {
        let (voie, ordres) = std::sync::mpsc::channel();
        let mut page = Bluetooth { voie: Some(voie), ..Bluetooth::default() };
        let demande = |objet: &str| Demande { genre: Genre::Comparer, objet: objet.into(), code: en_deux(1) };
        let (a, b) = (Jeton::default(), Jeton::default());
        page.recevoir(Reponse::Question(a, demande("/a")));
        page.recevoir(Reponse::Question(b, demande("/b")));
        page.geste(Quoi::Accepter(a), Geste::Toucher);
        assert!(ordres.try_recv().is_err() && page.demande.is_some());
        page.geste(Quoi::Accepter(b), Geste::Toucher);
        assert!(matches!(ordres.try_recv(), Ok(Ordre::Repondre(n, Some(_))) if n == b));
    }

    #[test]
    fn per_006_le_clavier_attend_sur_le_refus() {
        let mut page = Bluetooth::default();
        let demande = Demande { genre: Genre::Comparer, objet: "/a".into(), code: en_deux(1) };
        assert_eq!(page.recevoir(Reponse::Demande(demande)), Suite::Tenir(Quoi::Refuser));
        assert!(page.annonce().contains("000\u{a0}001"), "le lecteur d'écran dit le code");
        page.recevoir(Reponse::Retiree);
        assert!(!page.occupe());
    }
}
