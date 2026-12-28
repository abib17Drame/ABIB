// SPDX-License-Identifier: GPL-3.0-or-later
//! Les services d'ABIB et `NetworkManager`, par D-Bus. Leur absence se dit, elle ne ferme pas la fenêtre (ARC-004).
use std::collections::HashMap;

use abib_machine::Outil;
use zbus::{Connection, OwnedObjectPath, OwnedVariant, Variant};

use crate::copies::Copie;

pub(crate) type Issue<R> = Result<R, String>;
type Acces = HashMap<String, String>;

#[derive(Debug)]
pub(crate) struct Services {
    moteur: Option<tokio::runtime::Runtime>,
    session: Option<Connection>,
    systeme: Option<Connection>,
}

/// Un réglage provisoire : son échéance, puis ce qui reviendra.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Provisoire {
    pub id: u32,
    pub reglage: String,
    pub condition: String,
    pub reste: i64,
    pub retour: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Version {
    pub etape: String,
    pub courante: String,
    pub visee: String,
    pub precedente: String,
    pub refusee: String,
    pub semaines: i64,
    pub erreur: String,
}

/// Ce que le système garde pour revenir en arrière.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Gardes {
    /// Deux sessions ont échoué : l'écran de connexion propose de revenir (MAJ-S6).
    pub propose: bool,
    pub precedente: String,
    pub epinglee: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Cle {
    Aucune,
    MotDePasse,
    /// 802.1X : une identité et un mot de passe, un serveur vérifié (RES-003).
    Entreprise,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Reseau {
    pub nom: String,
    pub force: u8,
    pub cle: Cle,
    pub ici: bool,
    pub connu: bool,
}

/// Ce qu'il faut pour entrer. Jamais écrit dans un journal.
#[derive(Clone, Default, PartialEq, Eq)]
pub(crate) struct Secret {
    pub passe: String,
    pub identite: String,
    /// Le nom du serveur attendu, donné par l'établissement.
    pub serveur: String,
}

impl std::fmt::Debug for Secret {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Secret")
    }
}

fn erreur(e: &zbus::Error) -> String {
    e.to_string()
}

/// Sépare une ligne de `nmcli -t`, où « \: » est un deux-points.
pub(crate) fn champs(ligne: &str) -> Vec<String> {
    let mut tous = vec![String::new()];
    let mut lettres = ligne.chars();
    while let Some(c) = lettres.next() {
        let garder = match c {
            '\\' => lettres.next(),
            ':' => {
                tous.push(String::new());
                None
            }
            _ => Some(c),
        };
        if let (Some(c), Some(dernier)) = (garder, tous.last_mut()) {
            dernier.push(c);
        }
    }
    tous
}

/// Un câble est branché et relié. `connected (externally)` compte aussi.
fn cable(appareils: &str) -> bool {
    appareils.lines().any(|l| l.strip_prefix("ethernet:").is_some_and(|etat| etat.starts_with("connected")))
}

/// Un nom par réseau, le signal le plus fort de ses bornes, le réseau en cours d'abord.
fn reseaux(liste: &str, connus: &[String]) -> Vec<Reseau> {
    let mut tous: Vec<Reseau> = Vec::new();
    for ligne in liste.lines() {
        let champs = champs(ligne);
        let [actif, nom, force, securite] = champs.as_slice() else { continue };
        if nom.is_empty() {
            continue;
        }
        let cle = if securite.contains("802.1X") {
            Cle::Entreprise
        } else if securite.is_empty() || securite == "--" {
            Cle::Aucune
        } else {
            Cle::MotDePasse
        };
        let (ici, force) = (actif == "yes", force.parse().unwrap_or(0));
        if let Some(deja) = tous.iter_mut().find(|r| r.nom == *nom) {
            deja.ici |= ici;
            deja.force = deja.force.max(force);
        } else {
            tous.push(Reseau { nom: nom.clone(), force, cle, ici, connu: connus.contains(nom) });
        }
    }
    tous.sort_by_key(|r| (!r.ici, !r.connu, u8::MAX - r.force));
    tous
}

type Bloc<'a> = HashMap<&'a str, Variant<'a>>;

/// La connexion à créer, dans les mots de `NetworkManager`.
fn connexion<'a>(nom: &'a str, cle: Cle, secret: &'a Secret) -> HashMap<&'a str, Bloc<'a>> {
    let mut tout = HashMap::from([
        ("connection", HashMap::from([("id", nom.into()), ("type", "802-11-wireless".into())])),
        (
            "802-11-wireless",
            // RES-006 : une adresse au hasard, la même à chaque retour sur ce réseau.
            HashMap::from([("ssid", nom.as_bytes().into()), ("assigned-mac-address", "stable".into())]),
        ),
    ]);
    match cle {
        Cle::Aucune => {}
        Cle::MotDePasse => {
            let bloc = HashMap::from([("key-mgmt", "wpa-psk".into()), ("psk", secret.passe.as_str().into())]);
            tout.insert("802-11-wireless-security", bloc);
        }
        Cle::Entreprise => {
            tout.insert("802-11-wireless-security", HashMap::from([("key-mgmt", "wpa-eap".into())]));
            let externe = secret.identite.split_once('@').map(|(_, domaine)| format!("anonymous@{domaine}"));
            let mut bloc: Bloc<'_> = HashMap::from([
                ("eap", vec!["peap", "ttls"].into()),
                ("phase2-auth", "mschapv2".into()),
                ("identity", secret.identite.as_str().into()),
                ("password", secret.passe.as_str().into()),
                // Le serveur se prouve par une autorité connue et par son nom. Aucun moyen de passer outre (RES-004).
                ("system-ca-certs", true.into()),
                ("domain-suffix-match", secret.serveur.as_str().into()),
            ]);
            if let Some(externe) = externe {
                bloc.insert("anonymous-identity", externe.into());
            }
            tout.insert("802-1x", bloc);
        }
    }
    tout
}

/// RES-005 : l'étape où la connexion s'est arrêtée. Les nombres sont ceux de `NMDeviceStateReason`.
const fn etape_ratee(raison: u32) -> &'static str {
    match raison {
        7..=11 => "wifi-rate-passe",
        5 | 15..=17 | 20..=22 => "wifi-rate-adresse",
        53 => "wifi-rate-signal",
        _ => "wifi-rate",
    }
}

const NM: &str = "org.freedesktop.NetworkManager";
const PROPRIETES: &str = "org.freedesktop.DBus.Properties";

/// Un avis d'ABIB, quand aucune fenêtre n'est ouverte.
pub(crate) fn aviser(titre: &str, texte: &str) -> Issue<()> {
    let services = Services::ouvrir();
    let options: HashMap<&str, Variant<'_>> = HashMap::new();
    // Une liste, pas un tableau : « [&str; 0] » part comme un octet, et l'avis est refusé.
    let actions: Vec<&str> = Vec::new();
    let icone = "io.github.abib17drame.Abib.Reglages";
    let corps = ("ABIB", 0_u32, icone, titre, texte, actions, options, -1_i32);
    let adresse =
        ("org.freedesktop.Notifications", "/org/freedesktop/Notifications", "org.freedesktop.Notifications");
    services.demander::<_, u32>(services.session.as_ref(), adresse, "Notify", &corps).map(drop)
}

/// La Barre est tombée trois fois (SES-S1). Le service des avis de secours arrive en même temps que nous. Vrai si dit.
pub(crate) fn dire_barre_arretee() -> bool {
    let t = crate::textes();
    (0..10).any(|_| {
        // Sur la clé, il n'y a pas de version d'avant.
        let corps = if abib_machine::sur_la_cle() { "barre-arretee-cle" } else { "barre-arretee" };
        let dit = aviser(&t.dire("barre-arretee-titre", &[]), &t.dire(corps, &[])).is_ok();
        if !dit {
            std::thread::sleep(std::time::Duration::from_secs(1));
        }
        dit
    })
}

/// Sans mot de passe, un verrou ne se rouvrirait pas : la clé et l'Invité n'en ont pas (CPT-003).
pub(crate) fn dire_rien_a_verrouiller() -> bool {
    let t = crate::textes();
    aviser(&t.dire("verrou-rien-titre", &[]), &t.dire("verrou-rien", &[])).is_ok()
}

/// Une fois par semaine : des versions retenues se disent même à qui n'ouvre jamais les Réglages (PUB-012).
pub(crate) fn dire_retenue() {
    if Services::ouvrir().version().is_ok_and(|v| v.erreur == "erreur-maj-retenue") {
        let t = crate::textes();
        let avis = aviser(&t.dire("maj-retenue-titre", &[]), &t.dire("erreur-maj-retenue", &[]));
        crate::noter("avis de mises à jour", avis);
    }
}

impl Services {
    pub(crate) fn ouvrir() -> Self {
        let moteur = tokio::runtime::Builder::new_multi_thread().worker_threads(1).enable_all().build().ok();
        let ouvrir = |c: zbus::connection::Builder<'static>| {
            let attente = std::time::Duration::from_secs(25);
            moteur.as_ref()?.block_on(c.method_timeout(attente).build()).ok()
        };
        let session = ouvrir(zbus::connection::Builder::session());
        let systeme = ouvrir(zbus::connection::Builder::system());
        Self { moteur, session, systeme }
    }

    /// Un appel, et sa réponse déjà lue.
    fn demander<C, R>(
        &self,
        bus: Option<&Connection>,
        (service, objet, interface): (&str, &str, &str),
        methode: &str,
        corps: &C,
    ) -> Issue<R>
    where
        C: serde::Serialize + zbus::Type + Sync,
        R: serde::de::DeserializeOwned + zbus::Type,
    {
        let (bus, moteur) = bus.zip(self.moteur.as_ref()).ok_or("bus absent")?;
        let reponse = moteur.block_on(bus.call_method(Some(service), objet, Some(interface), methode, corps));
        reponse.map_err(|e| erreur(&e))?.body().deserialize().map_err(|e| erreur(&e))
    }

    fn appeler<C, R>(&self, bus: Option<&Connection>, service: &str, methode: &str, corps: &C) -> Issue<R>
    where
        C: serde::Serialize + zbus::Type + Sync,
        R: serde::de::DeserializeOwned + zbus::Type,
    {
        let nom = format!("sn.abib.{service}");
        self.demander(bus, (&nom, &format!("/sn/abib/{service}"), &nom), methode, corps)
    }

    pub(crate) fn provisoires(&self) -> Vec<Provisoire> {
        type Brut = Vec<(u32, String, i64, Vec<(String, String, String)>)>;
        let lus: Brut = self.appeler(self.session.as_ref(), "Echeance1", "Lister", &()).unwrap_or_default();
        lus.into_iter()
            .flat_map(|(id, condition, reste, reglages)| {
                reglages.into_iter().map(move |(reglage, retour, _)| Provisoire {
                    id,
                    reglage,
                    condition: condition.clone(),
                    reste,
                    retour,
                })
            })
            .collect()
    }

    pub(crate) fn appliquer(&self, reglage: &str, valeur: &str, condition: &str) -> Issue<()> {
        self.appliquer_ensemble(&[(reglage, valeur)], condition)
    }

    /// Une seule échéance pour tous : ils reviennent ensemble.
    pub(crate) fn appliquer_ensemble(&self, reglages: &[(&str, &str)], condition: &str) -> Issue<()> {
        let corps = (reglages, condition);
        self.appeler::<_, u32>(self.session.as_ref(), "Echeance1", "Appliquer", &corps).map(drop)
    }

    pub(crate) fn finir(&self, id: u32) -> Issue<()> {
        self.appeler(self.session.as_ref(), "Echeance1", "Retablir", &id)
    }

    pub(crate) fn garder(&self, id: u32) -> Issue<()> {
        self.appeler(self.session.as_ref(), "Echeance1", "Garder", &id)
    }

    /// Les applications dont les avis ne sont pas ceux d'origine : `coupee` ou `exception`.
    pub(crate) fn regles_avis(&self) -> Issue<Vec<(String, String)>> {
        self.appeler(self.session.as_ref(), "Avis1", "Regles", &())
    }

    pub(crate) fn regler_avis(&self, application: &str, etat: &str) -> Issue<()> {
        self.appeler(self.session.as_ref(), "Avis1", "Regler", &(application, etat))
    }

    /// Clé, nom, octets du jour, coupée.
    pub(crate) fn applications(&self) -> Issue<Vec<(String, String, u64, bool)>> {
        let lues: Vec<(String, String, u64, u64, bool)> =
            self.appeler(self.systeme.as_ref(), "Temoin1", "Etat", &())?;
        Ok(lues.into_iter().map(|(cle, nom, _, jour, coupee)| (cle, nom, jour, coupee)).collect())
    }

    pub(crate) fn couper(&self, cle: &str, oui: bool) -> Issue<()> {
        if oui {
            return self.appeler(self.systeme.as_ref(), "Temoin1", "Couper", &(cle, 0_u32));
        }
        self.appeler(self.systeme.as_ref(), "Temoin1", "Retablir", &cle)
    }

    pub(crate) fn oublier_temoin(&self) -> Issue<()> {
        self.appeler(self.systeme.as_ref(), "Temoin1", "Oublier", &())
    }

    /// L'historique des fichiers : octets occupés, et part du disque qui lui est laissée, en pour cent.
    /// Une mesure ratée n'est pas un service arrêté : les octets manquent, le reste se règle quand même.
    pub(crate) fn fil(&self) -> Option<(Option<u64>, u32)> {
        let ou = ("sn.abib.Fil1", "/sn/abib/Fil1", PROPRIETES);
        let lire = |nom: &str| -> Option<OwnedVariant> {
            self.demander(self.session.as_ref(), ou, "Get", &("sn.abib.Fil1", nom)).ok()
        };
        let poids = u64::try_from(i64::try_from(lire("Poids")?).ok()?).ok();
        Some((poids, u32::try_from(lire("Part")?).ok()?))
    }

    pub(crate) fn laisser_au_fil(&self, part: u32) -> Issue<()> {
        let ou = ("sn.abib.Fil1", "/sn/abib/Fil1", PROPRIETES);
        self.demander(self.session.as_ref(), ou, "Set", &("sn.abib.Fil1", "Part", Variant::from(part)))
    }

    /// Dit chaque `Progression` d'un service, sur son propre fil : opération, étape, part.
    pub(crate) fn suivre(&self, service: &'static str, dire: impl Fn(u32, String, u8) + Send + 'static) {
        let bus = if service == "Maj1" { &self.systeme } else { &self.session };
        let Some((bus, moteur)) = bus.clone().zip(self.moteur.as_ref()) else { return };
        moteur.spawn(async move {
            let regle = zbus::MatchRule::builder().msg_type(zbus::message::Type::Signal);
            let Ok(regle) = regle.interface(format!("sn.abib.{service}")).member("Progression").build()
            else {
                return;
            };
            let place = std::num::NonZeroUsize::new(16);
            let Ok(mut flux) = zbus::MessageStream::for_match_rule(regle, &bus, place).await else { return };
            while let Some(Ok(message)) = futures_util::StreamExt::next(&mut flux).await {
                if let Ok((op, etape, part)) = message.body().deserialize::<(u32, String, u8)>() {
                    dire(op, etape, part);
                }
            }
        });
    }

    fn copie<C, R>(&self, methode: &str, corps: &C) -> Issue<R>
    where
        C: serde::Serialize + zbus::Type + Sync,
        R: serde::de::DeserializeOwned + zbus::Type,
    {
        self.appeler(self.session.as_ref(), "Sauvegarde1", methode, corps)
    }

    pub(crate) fn copies(&self) -> Option<Vec<Copie>> {
        type Brut = Vec<(String, String, String, String, String, i64, i64, i64, u32)>;
        let lues: Brut = self.copie("Etat", &()).ok()?;
        let copie = |(id, nom, _, presence, cause, terminee, echantillon, complete, echecs)| Copie {
            id,
            nom,
            presence,
            cause,
            terminee,
            echantillon,
            complete,
            echecs,
        };
        Some(lues.into_iter().map(copie).collect())
    }

    pub(crate) fn disques_de_copie(&self) -> Issue<Vec<(String, String, u64)>> {
        self.copie("Disques", &())
    }

    pub(crate) fn ajouter_copie(
        &self,
        genre: &str,
        nom: &str,
        lieu: &str,
        acces: &Acces,
    ) -> Issue<(String, String)> {
        self.copie("Ajouter", &(genre, nom, lieu, acces))
    }

    pub(crate) fn rouvrir_copie(
        &self,
        genre: &str,
        nom: &str,
        lieu: &str,
        acces: &Acces,
        cle: &str,
    ) -> Issue<String> {
        self.copie("Rouvrir", &(genre, nom, lieu, acces, cle))
    }

    pub(crate) fn confirmer_cle(&self, id: &str, cle: &str) -> Issue<()> {
        self.copie("ConfirmerCle", &(id, cle))
    }

    pub(crate) fn sauvegarder(&self, id: &str) -> Issue<u32> {
        self.copie("Sauvegarder", &id)
    }

    pub(crate) fn verifier_copie(&self, id: &str) -> Issue<u32> {
        self.copie("Verifier", &id)
    }

    pub(crate) fn annuler_copie(&self, op: u32) -> Issue<()> {
        self.copie("Annuler", &op)
    }

    pub(crate) fn versions_de_copie(&self, id: &str) -> Issue<Vec<(String, i64, u64, u64)>> {
        self.copie("Versions", &id)
    }

    pub(crate) fn contenu_de_copie(
        &self,
        id: &str,
        version: &str,
        dossier: &str,
    ) -> Issue<Vec<(String, String, u64, i64)>> {
        self.copie("Contenu", &(id, version, dossier))
    }

    pub(crate) fn restaurer(
        &self,
        id: &str,
        version: &str,
        chemins: &[String],
        facon: &str,
    ) -> Issue<(u32, String)> {
        self.copie("Restaurer", &(id, version, chemins, facon))
    }

    pub(crate) fn retirer_copie(&self, id: &str) -> Issue<()> {
        self.copie("Retirer", &id)
    }

    pub(crate) fn laisses(&self) -> Issue<Vec<(String, String)>> {
        self.copie("NonSauvegarde", &())
    }

    pub(crate) fn abimes_de_copie(&self, id: &str) -> Issue<Vec<String>> {
        self.copie("Abimes", &id)
    }

    pub(crate) fn procedure(&self, id: &str) -> Issue<String> {
        self.copie("Procedure", &id)
    }

    /// Une méthode du diagnostic.
    pub(crate) fn aide<C, R>(&self, methode: &str, corps: &C) -> Issue<R>
    where
        C: serde::Serialize + zbus::Type + Sync,
        R: serde::de::DeserializeOwned + zbus::Type,
    {
        self.appeler(self.session.as_ref(), "Assistant1", methode, corps)
    }

    pub(crate) fn adresse_du_portail(&self) -> Option<String> {
        self.lire_nm("/org/freedesktop/NetworkManager", NM, "ConnectivityCheckUri")
    }

    pub(crate) fn version(&self) -> Issue<Version> {
        let (etape, courante, visee, precedente, refusee, semaines, erreur) =
            self.appeler(self.systeme.as_ref(), "Maj1", "Etat", &())?;
        Ok(Version { etape, courante, visee, precedente, refusee, semaines, erreur })
    }

    /// La clé de texte de l'erreur, s'il y en a une.
    pub(crate) fn verifier(&self) -> Issue<()> {
        self.appeler::<_, String>(self.systeme.as_ref(), "Maj1", "Verifier", &()).map(drop)
    }

    pub(crate) fn preparer(&self) -> Issue<()> {
        self.appeler::<_, u32>(self.systeme.as_ref(), "Maj1", "Preparer", &()).map(drop)
    }

    pub(crate) fn gardes(&self) -> Issue<Gardes> {
        let (propose, precedente, epinglee) = self.appeler(self.systeme.as_ref(), "Maj1", "Gardes", &())?;
        Ok(Gardes { propose, precedente, epinglee })
    }

    pub(crate) fn accepter_retour(&self) -> Issue<()> {
        self.appeler(self.systeme.as_ref(), "Maj1", "AccepterRetour", &())
    }

    pub(crate) fn epingler(&self, oui: bool) -> Issue<()> {
        self.appeler(self.systeme.as_ref(), "Maj1", "Epingler", &oui)
    }

    /// `precedente` ou `courante` : les deux seuls mots que le service connaît.
    pub(crate) fn choisir_demarrage(&self, version: &str) -> Issue<()> {
        self.appeler(self.systeme.as_ref(), "Maj1", "ChoisirDemarrage", &version)
    }

    #[allow(clippy::unused_self, reason = "avec les autres services")]
    pub(crate) fn cable(&self) -> bool {
        Outil::Nmcli.lire(&["-t", "-f", "TYPE,STATE", "device"]).is_some_and(|t| cable(&t))
    }

    #[allow(clippy::unused_self, reason = "avec les autres services")]
    pub(crate) fn reseaux(&self) -> Vec<Reseau> {
        let connus = Outil::Nmcli.lire(&["-t", "-f", "NAME", "connection", "show"]).unwrap_or_default();
        let connus: Vec<String> = connus.lines().filter_map(|l| champs(l).into_iter().next()).collect();
        let ordre = ["-t", "-f", "ACTIVE,SSID,SIGNAL,SECURITY", "device", "wifi", "list"];
        Outil::Nmcli.lire(&ordre).map_or_else(Vec::new, |t| reseaux(&t, &connus))
    }

    fn lire_nm<R: TryFrom<OwnedVariant>>(&self, objet: &str, interface: &str, nom: &str) -> Option<R> {
        let lu: OwnedVariant =
            self.demander(self.systeme.as_ref(), (NM, objet, PROPRIETES), "Get", &(interface, nom)).ok()?;
        R::try_from(lu).ok()
    }

    /// Entre dans un réseau et attend la fin. L'erreur est la clé d'un texte (RES-005).
    pub(crate) fn rejoindre(&self, reseau: &Reseau, secret: Option<&Secret>) -> Issue<()> {
        let issue = self.entrer(reseau, secret);
        // Le diagnostic lit ici à quelle étape le dernier essai s'est arrêté. Ni nom de réseau, ni mot de passe.
        if let Some(marque) = std::env::var_os("XDG_RUNTIME_DIR") {
            let marque = std::path::PathBuf::from(marque).join("abib-wifi-rate");
            match &issue {
                Ok(()) => drop(std::fs::remove_file(marque)),
                Err(cle) => drop(std::fs::write(marque, cle)),
            }
        }
        issue
    }

    fn entrer(&self, reseau: &Reseau, secret: Option<&Secret>) -> Issue<()> {
        let bus = self.systeme.as_ref();
        let ou = (NM, "/org/freedesktop/NetworkManager", NM);
        let appareils: Vec<OwnedObjectPath> = self.demander(bus, ou, "GetDevices", &()).unwrap_or_default();
        let carte = format!("{NM}.Device");
        let sans_fil =
            |a: &&OwnedObjectPath| self.lire_nm::<u32>(a.as_str(), &carte, "DeviceType") == Some(2);
        let appareil = appareils.iter().find(sans_fil).ok_or("wifi-rate-carte")?;
        if reseau.connu && secret.is_none() {
            // Un nom de réseau peut commencer par un tiret : `id` le met hors des options.
            Outil::Nmcli
                .faire(&["--wait", "0", "connection", "up", "id", &reseau.nom])
                .map_err(crate::perdu("Wi-Fi", "wifi-rate"))?;
        } else {
            let defaut = Secret::default();
            let blocs = connexion(&reseau.nom, reseau.cle, secret.unwrap_or(&defaut));
            let borne = OwnedObjectPath::try_from("/").map_err(|e| e.to_string())?;
            let corps = (blocs, appareil, borne);
            self.demander::<_, (OwnedObjectPath, OwnedObjectPath)>(
                bus,
                ou,
                "AddAndActivateConnection",
                &corps,
            )
            .map_err(crate::perdu("Wi-Fi", "wifi-rate"))?;
        }
        for _ in 0..120 {
            std::thread::sleep(std::time::Duration::from_millis(250));
            match self.lire_nm::<u32>(appareil.as_str(), &carte, "State") {
                Some(100) => return Ok(()),
                Some(120) => {
                    let raison = self.lire_nm::<(u32, u32)>(appareil.as_str(), &carte, "StateReason");
                    if !reseau.connu {
                        // Un mot de passe faux ne reste pas dans la liste des réseaux connus.
                        crate::noter(
                            "Wi-Fi à oublier",
                            Outil::Nmcli.faire(&["connection", "delete", "id", &reseau.nom]),
                        );
                    }
                    return Err(etape_ratee(raison.map_or(0, |(_, r)| r)).into());
                }
                _ => {}
            }
        }
        Err("wifi-rate-attente".into())
    }

    #[allow(clippy::unused_self, reason = "avec les autres services")]
    /// Ouvre un point d'accès et rend son identifiant. Rien n'est gardé après sa fermeture.
    pub(crate) fn point_d_acces(&self, nom: &str, passe: &str) -> Issue<String> {
        type Blocs<'a> = HashMap<&'a str, Bloc<'a>>;
        let blocs: Blocs<'_> = HashMap::from([
            (
                "connection",
                HashMap::from([
                    ("id", nom.into()),
                    ("type", "802-11-wireless".into()),
                    ("autoconnect", false.into()),
                ]),
            ),
            ("802-11-wireless", HashMap::from([("ssid", nom.as_bytes().into()), ("mode", "ap".into())])),
            (
                "802-11-wireless-security",
                HashMap::from([
                    ("key-mgmt", "wpa-psk".into()),
                    // WPA2 et AES seuls : tous les téléphones les lisent, WEP et TKIP jamais.
                    ("proto", vec!["rsn"].into()),
                    ("pairwise", vec!["ccmp"].into()),
                    ("group", vec!["ccmp"].into()),
                    ("psk", passe.into()),
                ]),
            ),
            ("ipv4", HashMap::from([("method", "shared".into())])),
            ("ipv6", HashMap::from([("method", "ignore".into())])),
        ]);
        let bus = self.systeme.as_ref();
        let ou = (NM, "/org/freedesktop/NetworkManager", NM);
        let appareils: Vec<OwnedObjectPath> = self.demander(bus, ou, "GetDevices", &())?;
        let carte = format!("{NM}.Device");
        let sans_fil =
            |a: &&OwnedObjectPath| self.lire_nm::<u32>(a.as_str(), &carte, "DeviceType") == Some(2);
        let appareil = appareils.iter().find(sans_fil).ok_or("aucune carte sans fil")?;
        let borne = OwnedObjectPath::try_from("/").map_err(|e| e.to_string())?;
        let options: Bloc<'_> = HashMap::from([("persist", "volatile".into())]);
        let corps = (blocs, appareil, borne, options);
        let (chemin, _, _): (OwnedObjectPath, OwnedObjectPath, HashMap<String, OwnedVariant>) =
            self.demander(bus, ou, "AddAndActivateConnection2", &corps)?;
        for _ in 0..80 {
            std::thread::sleep(std::time::Duration::from_millis(250));
            match self.lire_nm::<u32>(appareil.as_str(), &carte, "State") {
                Some(100) => {
                    let reglages: HashMap<String, HashMap<String, OwnedVariant>> = self.demander(
                        bus,
                        (NM, chemin.as_str(), "org.freedesktop.NetworkManager.Settings.Connection"),
                        "GetSettings",
                        &(),
                    )?;
                    let uuid = reglages.get("connection").and_then(|c| c.get("uuid"));
                    let uuid = uuid.and_then(|u| <&str>::try_from(&**u).ok()).ok_or("sans identifiant")?;
                    return Ok(uuid.to_owned());
                }
                Some(120) => return Err("la carte a refusé".into()),
                _ => {}
            }
        }
        Err("la carte ne répond pas".into())
    }

    pub(crate) fn oublier_reseau(&self, nom: &str) -> Issue<()> {
        Outil::Nmcli.faire(&["connection", "delete", "id", nom])
    }
}

#[cfg(test)]
mod essais {
    use super::*;

    #[test]
    fn res_005_un_cable_compte_quand_il_est_relie() {
        assert!(cable("wifi:disconnected\nethernet:connected\nloopback:connected (externally)\n"));
        assert!(!cable("ethernet:unavailable\nloopback:connected (externally)\n"));
        assert!(!cable("ethernet:connecting (getting IP configuration)\nwifi:connected\n"));
    }

    #[test]
    fn les_bornes_d_un_reseau_n_en_font_qu_un() {
        let liste = "no:Voisin:40:WPA2\nyes:UCAD\\: salle 2:55:WPA2 802.1X\nno:UCAD\\: salle 2:80:WPA2 802.1X\nno::90:WPA2\nno:Café:70:\nno:Maison:20:WPA3";
        let lus = reseaux(liste, &["Maison".into()]);
        let vus: Vec<_> = lus.iter().map(|r| (r.nom.as_str(), r.force, r.cle)).collect();
        let attendus = [
            ("UCAD: salle 2", 80, Cle::Entreprise),
            ("Maison", 20, Cle::MotDePasse),
            ("Café", 70, Cle::Aucune),
            ("Voisin", 40, Cle::MotDePasse),
        ];
        assert_eq!(vus, attendus);
    }

    #[test]
    fn un_reseau_d_entreprise_exige_toujours_le_bon_serveur() {
        let secret =
            Secret { passe: "x".into(), identite: "awa@ucad.sn".into(), serveur: "radius.ucad.sn".into() };
        let blocs = connexion("UCAD", Cle::Entreprise, &secret);
        let bloc = blocs.get("802-1x").expect("présent");
        assert_eq!(bloc.get("domain-suffix-match"), Some(&Variant::from("radius.ucad.sn")));
        assert_eq!(bloc.get("system-ca-certs"), Some(&Variant::from(true)));
        assert_eq!(bloc.get("anonymous-identity"), Some(&Variant::from("anonymous@ucad.sn")));
        assert!(!format!("{secret:?}").contains("awa"));
    }
}
