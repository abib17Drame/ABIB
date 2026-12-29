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

/// Vrai si l'appelant est une application, et non l'interface d'ABIB. Vrai aussi dans le doute (ADR-091).
///
/// Cette garde arrête une application lancée comme les autres. Un programme sorti de tout bac à sable a déjà les
/// droits du compte : il peut se faire passer pour l'interface, et rien ici ne prétend l'empêcher (C12).
pub async fn d_une_application(bus: &zbus::Connection, entete: &Header<'_>) -> zbus::Result<bool> {
    let annuaire = zbus::fdo::DBusProxy::new(bus).await?;
    let nom = zbus::names::BusName::try_from(appelant(entete)?)?;
    let pid = annuaire.get_connection_unix_process_id(nom.clone()).await?;
    let lieu = std::fs::read_to_string(format!("/proc/{pid}/cgroup"));
    // Parti pendant la lecture, son numéro a pu servir à un autre.
    let present = annuaire.name_has_owner(nom).await?;
    Ok(!present || lieu.map_or(true, |l| application(&l)))
}

/// Le bureau donne à chaque application une unité « app-… », le bus une unité « dbus-… », et `systemd-run` une unité
/// « run-… » à ce qu'il ouvre sans la nommer. Les Réglages, eux, portent leur nom.
fn application(cgroup: &str) -> bool {
    let unite = |l: &str| Some(l.split_once("/app.slice/")?.1.split('/').next()?.to_owned());
    cgroup.lines().filter_map(unite).any(|u| {
        ["app-", "dbus-", "run-"].iter().any(|d| u.starts_with(d))
            && !u.contains("io.github.abib17drame.Abib")
    })
}

/// Le compte de l'appelant, donné par le bus et non par lui.
pub async fn compte(bus: &zbus::Connection, entete: &Header<'_>) -> zbus::Result<u32> {
    let bus = zbus::fdo::DBusProxy::new(bus).await?;
    let nom = zbus::names::BusName::try_from(appelant(entete)?)?;
    Ok(bus.get_connection_unix_user(nom).await?)
}

#[cfg(test)]
mod essais {
    use super::application;

    #[test]
    fn une_application_se_reconnait_a_son_unite() {
        let de =
            |fin: &str| application(&format!("0::/user.slice/user-1000.slice/user@1000.service/{fin}\n"));
        assert!(de("app.slice/app-flatpak-org.mozilla.firefox-12.scope"));
        assert!(de("app.slice/app-cosmic-com.system76.CosmicTerm-9.scope/enfant"));
        assert!(de("app.slice/dbus-:1.9-org.exemple.App@0.service"));
        assert!(!de("app.slice/app-cosmic-io.github.abib17drame.Abib.Reglages-9.scope"));
        assert!(de("app.slice/run-r12.service"), "un document ouvert par la Barre");
        assert!(
            !de("app.slice/app-io.github.abib17drame.Abib.Reglages@1f.service"),
            "les Réglages par la Barre"
        );
        assert!(!de("session.slice/abib-barre.service"));
        assert!(!application("1:cpu:/\n0::/system.slice/essai.service\n"));
    }
}
