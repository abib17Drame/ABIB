// SPDX-License-Identifier: MPL-2.0
//! Qui appelle un service privilégié, et polkit le lui permet-il (ARC-006).
#![cfg_attr(
    test,
    allow(clippy::let_underscore_must_use, reason = "un essai range ses restes sans s'y arrêter")
)]
use std::collections::HashMap;

use zbus::Variant;
use zbus::message::Header;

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

fn appelant<'a>(entete: &'a Header<'_>) -> zbus::Result<&'a str> {
    entete.sender().map(|s| s.as_str()).ok_or(zbus::Error::MissingField)
}

/// Peut demander le mot de passe.
pub async fn permis(bus: &zbus::Connection, entete: &Header<'_>, action: &str) -> zbus::Result<bool> {
    let sujet = ("system-bus-name", HashMap::from([("name", Variant::from(appelant(entete)?))]));
    let polkit = PolkitProxy::new(bus).await?;
    Ok(polkit.check_authorization(&sujet, action, HashMap::new(), 1, "").await?.0)
}

/// Le compte de l'appelant, donné par le bus et non par lui.
pub async fn compte(bus: &zbus::Connection, entete: &Header<'_>) -> zbus::Result<u32> {
    let bus = zbus::fdo::DBusProxy::new(bus).await?;
    let nom = zbus::names::BusName::try_from(appelant(entete)?)?;
    Ok(bus.get_connection_unix_user(nom).await?)
}
