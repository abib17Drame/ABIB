// SPDX-License-Identifier: GPL-3.0-or-later
//! Deux services du bureau, par leur contrat public : le trousseau (Secret Service) et le choix d'un fichier (portail).
//! Le trousseau s'ouvre avec la session. S'il est fermé, on le dit : aucune fenêtre de mot de passe n'est imitée ici.
use std::collections::HashMap;
use std::path::PathBuf;

use futures_util::StreamExt;
use zbus::{Connection, OwnedObjectPath, OwnedVariant, Variant};

const COFFRE: &str = "/org/freedesktop/secrets/aliases/default";
const ETIQUETTES: [(&str, &str); 2] = [("application", "sn.abib.Reglages"), ("usage", "assistant-en-ligne")];

/// Session, paramètres, valeur, genre.
type Secret = (OwnedObjectPath, Vec<u8>, Vec<u8>, String);

pub(crate) fn donnees() -> PathBuf {
    std::env::var_os("XDG_DATA_HOME").map_or_else(
        || PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(".local/share"),
        PathBuf::from,
    )
}

fn attendre<T>(faire: impl Future<Output = zbus::Result<T>>) -> Result<T, ()> {
    let moteur = tokio::runtime::Builder::new_current_thread().enable_all().build().map_err(drop)?;
    moteur.block_on(faire).map_err(drop)
}

async fn appeler<C, R>(bus: &Connection, objet: &str, methode: &str, corps: &C) -> zbus::Result<R>
where
    C: serde::Serialize + zbus::Type + Sync,
    R: serde::de::DeserializeOwned + zbus::Type,
{
    let (interface, methode) = methode.split_once('.').unwrap_or(("Service", methode));
    let interface = format!("org.freedesktop.Secret.{interface}");
    let nom = Some("org.freedesktop.secrets");
    bus.call_method(nom, objet, Some(interface.as_str()), methode, corps).await?.body().deserialize()
}

/// Une session « plain » : le secret ne quitte pas le bus de la personne.
async fn session(bus: &Connection) -> zbus::Result<OwnedObjectPath> {
    let (_, session): (OwnedVariant, OwnedObjectPath) =
        appeler(bus, "/org/freedesktop/secrets", "OpenSession", &("plain", Variant::from(""))).await?;
    Ok(session)
}

/// Les secrets d'ABIB, ouverts puis fermés à clé.
async fn trouver(bus: &Connection) -> zbus::Result<(Vec<OwnedObjectPath>, Vec<OwnedObjectPath>)> {
    appeler(bus, "/org/freedesktop/secrets", "SearchItems", &HashMap::from(ETIQUETTES)).await
}

/// Un trousseau fermé demande une fenêtre. On préfère échouer clairement.
fn sans_fenetre(fenetre: &OwnedObjectPath) -> zbus::Result<()> {
    if fenetre.as_str() == "/" { Ok(()) } else { Err(zbus::Error::Failure("trousseau fermé".into())) }
}

pub(crate) fn ranger(nom: &str, cle: &str) -> Result<(), ()> {
    attendre(async {
        let bus = zbus::connection::Builder::session()
            .method_timeout(std::time::Duration::from_secs(25))
            .build()
            .await?;
        let session = session(&bus).await?;
        let proprietes = HashMap::from([
            ("org.freedesktop.Secret.Item.Label", Variant::from(nom)),
            ("org.freedesktop.Secret.Item.Attributes", Variant::from(HashMap::from(ETIQUETTES))),
        ]);
        let secret: Secret = (session, Vec::new(), cle.as_bytes().to_vec(), "text/plain".into());
        let (_, fenetre): (OwnedObjectPath, OwnedObjectPath) =
            appeler(&bus, COFFRE, "Collection.CreateItem", &(proprietes, secret, true)).await?;
        sans_fenetre(&fenetre)
    })
}

/// `None` : aucune clé n'est rangée.
pub(crate) fn lire() -> Result<Option<String>, ()> {
    attendre(async {
        let bus = zbus::connection::Builder::session()
            .method_timeout(std::time::Duration::from_secs(25))
            .build()
            .await?;
        let (ouverts, fermes) = trouver(&bus).await?;
        let Some(objet) = ouverts.first() else {
            return if fermes.is_empty() {
                Ok(None)
            } else {
                Err(zbus::Error::Failure("trousseau fermé".into()))
            };
        };
        let session = session(&bus).await?;
        let (_, _, cle, _): Secret = appeler(&bus, objet.as_str(), "Item.GetSecret", &session).await?;
        Ok(String::from_utf8(cle).ok())
    })
}

pub(crate) fn oublier() -> Result<(), ()> {
    attendre(async {
        let bus = zbus::connection::Builder::session()
            .method_timeout(std::time::Duration::from_secs(25))
            .build()
            .await?;
        let (ouverts, fermes) = trouver(&bus).await?;
        for objet in ouverts.iter().chain(&fermes) {
            let fenetre: OwnedObjectPath = appeler(&bus, objet.as_str(), "Item.Delete", &()).await?;
            sans_fenetre(&fenetre)?;
        }
        Ok(())
    })
}

/// La personne choisit un fichier, ou un dossier, dans la fenêtre du système. `None` : elle a renoncé.
pub(crate) fn choisir(titre: &str, dossier: bool) -> Result<Option<PathBuf>, ()> {
    let adresse = attendre(async {
        let bus = zbus::connection::Builder::session()
            .method_timeout(std::time::Duration::from_secs(25))
            .build()
            .await?;
        // Le chemin de la réponse se calcule d'avance : elle peut arriver avant qu'on l'écoute.
        let jeton = format!("abib{}", std::process::id());
        let moi = bus.unique_name().map(|n| n.trim_start_matches(':').replace('.', "_")).unwrap_or_default();
        let demande = format!("/org/freedesktop/portal/desktop/request/{moi}/{jeton}");
        let regle = zbus::MatchRule::builder()
            .msg_type(zbus::message::Type::Signal)
            .interface("org.freedesktop.portal.Request")
            .member("Response")
            .path(demande)
            .build()?;
        let mut flux =
            zbus::MessageStream::for_match_rule(regle, &bus, std::num::NonZeroUsize::new(2)).await?;
        let options =
            HashMap::from([("handle_token", Variant::from(jeton)), ("directory", Variant::from(dossier))]);
        let _: OwnedObjectPath = bus
            .call_method(
                Some("org.freedesktop.portal.Desktop"),
                "/org/freedesktop/portal/desktop",
                Some("org.freedesktop.portal.FileChooser"),
                "OpenFile",
                &("", titre, options),
            )
            .await?
            .body()
            .deserialize()?;
        let Some(reponse) = flux.next().await else { return Ok(None) };
        let (issue, mut lu): (u32, HashMap<String, OwnedVariant>) = reponse?.body().deserialize()?;
        let adresses = lu.remove("uris").and_then(|v| Vec::<String>::try_from(v).ok()).unwrap_or_default();
        Ok(adresses.into_iter().next().filter(|_| issue == 0))
    })?;
    adresse.map(|a| chemin(&a).ok_or(())).transpose()
}

/// `file:///home/awa/M%C3%A9moire.txt` devient un chemin.
fn chemin(adresse: &str) -> Option<PathBuf> {
    use std::os::unix::ffi::OsStringExt;
    let mut octets = Vec::new();
    let mut reste = adresse.strip_prefix("file://")?.bytes();
    while let Some(c) = reste.next() {
        if c != b'%' {
            octets.push(c);
            continue;
        }
        let code = [reste.next()?, reste.next()?];
        octets.push(u8::from_str_radix(std::str::from_utf8(&code).ok()?, 16).ok()?);
    }
    let chemin = PathBuf::from(std::ffi::OsString::from_vec(octets));
    chemin.is_absolute().then_some(chemin)
}

#[cfg(test)]
mod essais {
    use super::*;

    #[test]
    fn une_adresse_de_fichier_se_lit() {
        assert_eq!(chemin("file:///home/awa/M%C3%A9moire%201.txt"), Some("/home/awa/Mémoire 1.txt".into()));
        for faux in ["https://a.org/x", "file://ailleurs/x", "file:///a%2", "file:///a%zz"] {
            assert_eq!(chemin(faux), None, "{faux}");
        }
    }

    /// Avec le vrai trousseau : `dbus-run-session -- bash outils/epreuve_enligne.sh`.
    #[test]
    #[ignore = "demande un trousseau ouvert : outils/epreuve_enligne.sh"]
    fn le_trousseau_garde_puis_oublie() {
        oublier().unwrap();
        assert_eq!(lire(), Ok(None));
        ranger("essai", "première").unwrap();
        ranger("essai", "clé \"2\"").unwrap();
        assert_eq!(lire(), Ok(Some("clé \"2\"".into())), "une seule clé, la dernière");
        oublier().unwrap();
        assert_eq!(lire(), Ok(None));
    }
}
