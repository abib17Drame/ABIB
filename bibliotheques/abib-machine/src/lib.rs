// SPDX-License-Identifier: MPL-2.0
//! Les réglages de la session, lus et changés par les outils du système. Aucun privilège (ARC-006).
#![cfg_attr(
    test,
    allow(clippy::let_underscore_must_use, reason = "un essai range ses restes sans s'y arrêter")
)]
pub mod courant;
pub mod vues;

pub use courant::{batterie, batteries, secteur};

use std::fs::{File, create_dir_all, read_dir, read_to_string, rename};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;

/// Les seuls programmes appelés. Chemin absolu, environnement réduit au nécessaire (COD-005).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outil {
    Busctl,
    Coredumpctl,
    Cupsenable,
    FirewallCmd,
    Loginctl,
    Lpadmin,
    Lpinfo,
    Lpstat,
    Nmcli,
    Systemctl,
    Wpctl,
}

const GARDEES: [&str; 8] = [
    "HOME",
    "USER",
    "XDG_RUNTIME_DIR",
    "XDG_CONFIG_HOME",
    "XDG_SESSION_ID",
    "DBUS_SESSION_BUS_ADDRESS",
    "DBUS_SYSTEM_BUS_ADDRESS",
    "PIPEWIRE_REMOTE",
];

impl Outil {
    pub fn commande(self) -> Command {
        let mut commande = match self {
            Self::Busctl => Command::new("/usr/bin/busctl"),
            Self::Coredumpctl => Command::new("/usr/bin/coredumpctl"),
            Self::Cupsenable => Command::new("/usr/sbin/cupsenable"),
            Self::FirewallCmd => Command::new("/usr/bin/firewall-cmd"),
            Self::Loginctl => Command::new("/usr/bin/loginctl"),
            Self::Lpadmin => Command::new("/usr/sbin/lpadmin"),
            Self::Lpinfo => Command::new("/usr/sbin/lpinfo"),
            Self::Lpstat => Command::new("/usr/bin/lpstat"),
            Self::Nmcli => Command::new("/usr/bin/nmcli"),
            Self::Systemctl => Command::new("/usr/bin/systemctl"),
            Self::Wpctl => Command::new("/usr/bin/wpctl"),
        };
        commande.env_clear().env("LC_ALL", "C.UTF-8");
        for nom in GARDEES {
            if let Some(valeur) = std::env::var_os(nom) {
                commande.env(nom, valeur);
            }
        }
        commande
    }

    /// Un outil qui ne répond plus ne doit pas arrêter ce qui l'attend, comme la garde de la batterie.
    fn borner(self, secondes: &str, arguments: &[&str]) -> Command {
        let outil = self.commande();
        let mut borne = Command::new("/usr/bin/timeout");
        borne.env_clear().args(["--kill-after=2", secondes]).arg(outil.get_program()).args(arguments);
        borne.envs(outil.get_envs().filter_map(|(nom, valeur)| Some((nom, valeur?))));
        borne
    }

    /// La sortie, ou `None` si l'outil manque ou refuse.
    pub fn lire(self, arguments: &[&str]) -> Option<String> {
        let issue = self.borner("10", arguments).output().ok()?;
        issue.status.success().then(|| String::from_utf8_lossy(&issue.stdout).trim().to_owned())
    }

    pub fn faire(self, arguments: &[&str]) -> Result<(), String> {
        // Assez pour taper un mot de passe d'administrateur.
        let issue = self.borner("180", arguments).output().map_err(|e| format!("{self:?} : {e}"))?;
        if issue.status.success() {
            return Ok(());
        }
        Err(format!("{self:?} : {}", String::from_utf8_lossy(&issue.stderr).trim()))
    }
}

/// Un réglage qui a une échéance possible. Le nom est celui du contrat `sn.abib.Echeance1`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Reglage {
    Lumiere,
    Volume,
    Muet,
    Sortie,
    Silence,
    Nuit,
    Energie,
    Wifi,
    Bluetooth,
    Reseau,
    Calme,
}

pub const REGLAGES: [Reglage; 11] = [
    Reglage::Lumiere,
    Reglage::Volume,
    Reglage::Muet,
    Reglage::Sortie,
    Reglage::Silence,
    Reglage::Nuit,
    Reglage::Energie,
    Reglage::Wifi,
    Reglage::Bluetooth,
    Reglage::Reseau,
    Reglage::Calme,
];

const PROFILS: [&str; 3] = ["power-saver", "balanced", "performance"];
const ENERGIE: [&str; 3] =
    ["net.hadess.PowerProfiles", "/net/hadess/PowerProfiles", "net.hadess.PowerProfiles"];
const RADIO: [&str; 3] = ["org.bluez", "/org/bluez/hci0", "org.bluez.Adapter1"];
const SESSION: [&str; 3] =
    ["org.freedesktop.login1", "/org/freedesktop/login1/session/auto", "org.freedesktop.login1.Session"];
const ENCEINTE: &str = "@DEFAULT_AUDIO_SINK@";
const SILENCE: &str = "cosmic/com.system76.CosmicNotifications/v1/do_not_disturb";
const NUIT: &str = "cosmic/com.system76.CosmicTheme.Mode/v1/is_dark";
const CALME: &str = "abib/moins-de-mouvement";
/// Jamais tout à fait noir : on ne retrouverait plus le réglage (REG-004).
const LUMIERE_MIN: u8 = 5;

pub fn configuration() -> PathBuf {
    std::env::var_os("XDG_CONFIG_HOME").map_or_else(
        || PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(".config"),
        PathBuf::from,
    )
}

/// La partie principale d'un fichier `.desktop`, sans les actions qui la suivent. Un commentaire peut la précéder.
pub fn entree_principale(texte: &str) -> Option<&str> {
    let texte = texte.trim_start_matches('\u{feff}');
    let debut = if texte.starts_with("[Desktop Entry]") { 0 } else { texte.find("\n[Desktop Entry]")? + 1 };
    texte.get(debut..)?.split("\n[").next()
}

/// Le système tourne depuis la clé d'installation, pas depuis un disque.
pub fn sur_la_cle() -> bool {
    std::path::Path::new("/run/initramfs/live").exists()
}

/// Une préférence COSMIC ou ABIB : un fichier par valeur.
pub fn preference(chemin: &str) -> Option<String> {
    read_to_string(configuration().join(chemin)).ok().map(|t| t.trim().to_owned())
}

/// Écrit à côté puis renomme : une coupure ne laisse pas un réglage à moitié écrit (REG-008).
pub fn poser(chemin: &str, valeur: &str) -> std::io::Result<()> {
    let chemin = configuration().join(chemin);
    if let Some(dossier) = chemin.parent() {
        create_dir_all(dossier)?;
    }
    let neuf = chemin.with_extension("neuf");
    let mut fichier = File::create(&neuf)?;
    fichier.write_all(valeur.as_bytes())?;
    fichier.sync_all()?;
    rename(neuf, chemin)
}

fn propriete(chemin: [&str; 3], nom: &str) -> Option<String> {
    let [service, objet, type_] = chemin;
    let texte = Outil::Busctl.lire(&["--system", "get-property", service, objet, type_, nom])?;
    Some(texte.split_once(' ')?.1.trim_matches('"').to_owned())
}

fn poser_propriete(chemin: [&str; 3], nom: &str, type_: &str, valeur: &str) -> Result<(), String> {
    let [service, objet, interface] = chemin;
    Outil::Busctl.faire(&["--system", "set-property", service, objet, interface, nom, type_, valeur])
}

fn ecran(racine: &Path) -> Option<(String, u32, u32)> {
    let dossier = read_dir(racine).ok()?.flatten().next()?;
    let nombre = |nom: &str| read_to_string(dossier.path().join(nom)).ok()?.trim().parse().ok();
    Some((
        dossier.file_name().to_string_lossy().into_owned(),
        nombre("brightness")?,
        nombre("max_brightness").filter(|m| *m > 0)?,
    ))
}

fn pour_cent(valeur: u32, max: u32) -> u8 {
    let max = u64::from(max.max(1));
    u8::try_from((u64::from(valeur) * 100 + max / 2) / max).unwrap_or(100).min(100)
}

/// « Volume: 0.45 [MUTED] ». Au-delà de 100 %, on dit 100 : ABIB ne pousse pas le son plus haut.
fn volume(texte: &str) -> Option<(u8, bool)> {
    let part: f64 = texte.split_whitespace().nth(1)?.parse().ok()?;
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "borné entre 0 et 100")]
    Some(((part * 100.0).round().clamp(0.0, 100.0) as u8, texte.contains("MUTED")))
}

/// L'identifiant de la sortie par défaut : l'étoile dans `wpctl status`, partie « Sinks ».
fn sortie(texte: &str) -> Option<String> {
    let sorties = texte.split_once("Sinks:")?.1.split_once("Sources:").map_or("", |s| s.0);
    let ligne = sorties.lines().find(|l| l.contains('*'))?;
    let numero = ligne.split_once('*')?.1.trim_start().split('.').next()?;
    numero.parse::<u32>().ok().map(|n| n.to_string())
}

/// Le nom stable d'une sortie : son numéro change à chaque branchement.
fn nom_de_noeud(texte: &str) -> Option<String> {
    let ligne = texte.lines().find(|l| l.contains("node.name = "))?;
    Some(ligne.split_once("node.name = ")?.1.trim().trim_matches('"').to_owned())
}

fn sorties(texte: &str) -> Vec<String> {
    let bloc = texte.split_once("Sinks:").map_or("", |s| s.1);
    let bloc = bloc.split_once("Sources:").map_or("", |s| s.0);
    bloc.lines()
        .filter_map(|l| l.trim_start_matches(|c: char| !c.is_ascii_digit()).split_once('.'))
        .filter_map(|(n, _)| n.parse::<u32>().ok().map(|n| n.to_string()))
        .collect()
}

/// Chaque sortie de son : son identifiant stable, puis son nom d'usage.
pub fn sorties_nommees() -> Vec<(String, String)> {
    let etat = Outil::Wpctl.lire(&["status"]).unwrap_or_default();
    let nommer = |numero: &String| {
        let texte = Outil::Wpctl.lire(&["inspect", numero])?;
        let nom = nom_de_noeud(&texte)?;
        let usage = texte.lines().find_map(|l| l.split_once("node.description = ")).map(|(_, v)| v.trim());
        let usage = usage.map_or(nom.as_str(), |v| v.trim_matches('"')).to_owned();
        Some((nom, usage))
    };
    sorties(&etat).iter().filter_map(nommer).collect()
}

/// Coupe la sortie en cours et celle qui va la remplacer, puis relit : un ordre accepté n'est pas encore un silence.
/// La seconde se tait avant de servir, sinon elle parlerait le temps d'un ordre (ECH-007).
pub fn taire(prochaine: Option<&str>) -> Result<(), String> {
    let mut visees = vec![ENCEINTE.to_owned()];
    if let Some(nom) = prochaine {
        let etat = Outil::Wpctl.lire(&["status"]).ok_or("le son ne répond pas")?;
        visees.extend(sorties(&etat).into_iter().filter(|n| {
            Outil::Wpctl.lire(&["inspect", n]).as_deref().and_then(nom_de_noeud).as_deref() == Some(nom)
        }));
    }
    for sortie in &visees {
        Outil::Wpctl.faire(&["set-mute", sortie, "1"])?;
        let lu = Outil::Wpctl.lire(&["get-volume", sortie]);
        if !lu.as_deref().and_then(volume).is_some_and(|(_, muet)| muet) {
            return Err(format!("la sortie {sortie} ne se tait pas"));
        }
    }
    Ok(())
}

/// nmcli écrit « yes:Nom », et « \: » pour un deux-points dans le nom.
fn reseau(texte: &str) -> Option<String> {
    let nom = texte.lines().find_map(|l| l.strip_prefix("yes:"))?.replace("\\:", ":").replace("\\\\", "\\");
    (!nom.is_empty()).then_some(nom)
}

/// Le réseau sans fil en cours.
pub fn lieu() -> Option<String> {
    lieu_lu().flatten()
}

/// Le même, où « aucun réseau » et « personne ne répond » se distinguent : `None` est le second.
pub fn lieu_lu() -> Option<Option<String>> {
    let liste =
        Outil::Nmcli.lire(&["-t", "-f", "ACTIVE,SSID", "device", "wifi", "list", "--rescan", "no"])?;
    Some(reseau(&liste))
}

const fn bool_dbus(valeur: &str) -> Result<&str, &'static str> {
    match valeur.as_bytes() {
        b"true" | b"false" => Ok(valeur),
        _ => Err("valeur attendue : true ou false"),
    }
}

impl Reglage {
    pub const fn nom(self) -> &'static str {
        match self {
            Self::Lumiere => "lumiere",
            Self::Volume => "volume",
            Self::Muet => "muet",
            Self::Sortie => "sortie",
            Self::Silence => "silence",
            Self::Nuit => "nuit",
            Self::Energie => "energie",
            Self::Wifi => "wifi",
            Self::Bluetooth => "bluetooth",
            Self::Reseau => "reseau",
            Self::Calme => "calme",
        }
    }

    pub fn trouver(nom: &str) -> Option<Self> {
        REGLAGES.into_iter().find(|r| r.nom() == nom)
    }

    /// `None` : cette machine n'a pas ce réglage.
    pub fn lire(self) -> Option<String> {
        let son = || Outil::Wpctl.lire(&["get-volume", ENCEINTE]).as_deref().and_then(volume);
        let ou_faux = |chemin| Some(preference(chemin).unwrap_or_else(|| "false".into()));
        match self {
            Self::Lumiere => {
                ecran(Path::new("/sys/class/backlight")).map(|(_, v, max)| pour_cent(v, max).to_string())
            }
            Self::Volume => son().map(|(v, _)| v.to_string()),
            Self::Muet => son().map(|(_, muet)| muet.to_string()),
            Self::Sortie => {
                let numero = sortie(&Outil::Wpctl.lire(&["status"])?)?;
                nom_de_noeud(&Outil::Wpctl.lire(&["inspect", &numero])?)
            }
            Self::Silence => ou_faux(SILENCE),
            Self::Nuit => ou_faux(NUIT),
            Self::Calme => ou_faux(CALME),
            Self::Energie => propriete(ENERGIE, "ActiveProfile"),
            Self::Wifi => {
                let materiel = Outil::Nmcli.lire(&["-t", "-f", "TYPE", "device"])?;
                materiel.lines().any(|l| l == "wifi").then_some(())?;
                Some((Outil::Nmcli.lire(&["radio", "wifi"])? == "enabled").to_string())
            }
            Self::Bluetooth => propriete(RADIO, "Powered"),
            Self::Reseau => Some((Outil::Nmcli.lire(&["networking"])? == "enabled").to_string()),
        }
    }

    pub fn ecrire(self, valeur: &str) -> Result<(), String> {
        let allume = || bool_dbus(valeur).map(|v| if v == "true" { "on" } else { "off" });
        let garder = |chemin| poser(chemin, bool_dbus(valeur)?).map_err(|e| e.to_string());
        match self {
            Self::Lumiere => {
                let voulue: u8 = valeur.parse().map_err(|e| format!("un nombre de 0 à 100 : {e}"))?;
                let (nom, _, max) = ecran(Path::new("/sys/class/backlight")).ok_or("pas d'écran réglable")?;
                let brut = (max * u32::from(voulue.clamp(LUMIERE_MIN, 100)) / 100).max(1).to_string();
                let [service, objet, type_] = SESSION;
                let ordre = ["--system", "call", service, objet, type_, "SetBrightness", "ssu", "backlight"];
                Outil::Busctl.faire(&[&ordre[..], &[&nom, &brut]].concat())
            }
            Self::Volume => {
                let voulu: u8 = valeur.parse().map_err(|e| format!("un nombre de 0 à 100 : {e}"))?;
                Outil::Wpctl.faire(&["set-volume", ENCEINTE, &format!("{}%", voulu.min(100))])
            }
            Self::Muet => Outil::Wpctl.faire(&[
                "set-mute",
                ENCEINTE,
                if bool_dbus(valeur)? == "true" { "1" } else { "0" },
            ]),
            Self::Sortie => {
                let etat = Outil::Wpctl.lire(&["status"]).ok_or("pas de son")?;
                let numero = sorties(&etat).into_iter().find(|n| {
                    Outil::Wpctl.lire(&["inspect", n]).as_deref().and_then(nom_de_noeud).as_deref()
                        == Some(valeur)
                });
                Outil::Wpctl.faire(&["set-default", &numero.ok_or("cette sortie n'est plus branchée")?])
            }
            Self::Silence => garder(SILENCE),
            Self::Nuit => garder(NUIT),
            Self::Calme => garder(CALME),
            Self::Energie if PROFILS.contains(&valeur) => {
                poser_propriete(ENERGIE, "ActiveProfile", "s", valeur)
            }
            Self::Energie => Err("profil inconnu".into()),
            Self::Wifi => Outil::Nmcli.faire(&["radio", "wifi", allume()?]),
            Self::Bluetooth => poser_propriete(RADIO, "Powered", "b", bool_dbus(valeur)?),
            Self::Reseau => Outil::Nmcli.faire(&["networking", allume()?]),
        }
    }
}

/// `\x2d` vaut un tiret dans un nom d'unité.
fn deplier(nom: &str) -> String {
    let (mut sortie, mut reste) = (Vec::new(), nom.as_bytes());
    while let Some((premier, suite)) = reste.split_first() {
        let code = suite.strip_prefix(b"x").and_then(|s| s.first_chunk::<2>()).filter(|_| *premier == b'\\');
        let octet = code.and_then(|c| u8::from_str_radix(std::str::from_utf8(c).ok()?, 16).ok());
        sortie.push(octet.unwrap_or(*premier));
        reste = if octet.is_some() { suite.get(3..).unwrap_or_default() } else { suite };
    }
    String::from_utf8_lossy(&sortie).into_owned()
}

/// L'identifiant d'application dans un nom d'unité, selon la convention de systemd et de freedesktop :
/// `app[-lanceur]-ID-HASARD.scope`, `app[-lanceur]-ID@HASARD.service`, et la tranche de chaque modèle.
pub fn application_de(unite: &str) -> Option<String> {
    let (nom, genre) = unite.rsplit_once('.')?;
    let nom = match genre {
        "slice" => deplier(nom.strip_prefix("app-")?),
        "service" => deplier(nom.split_once('@').map_or(nom, |(avant, _)| avant)),
        "scope" => deplier(nom.rsplit_once('-')?.0),
        _ => return None,
    };
    let nom = if let Some(suite) = nom.strip_prefix("dbus-:") {
        // Lancée par le bus : `dbus-:1.2-org.exemple.App`.
        suite.split_once('-')?.1
    } else {
        nom.strip_prefix("app-")?
    };
    // Le lanceur précède l'identifiant : `flatpak-org.mozilla.firefox`, `cosmic-org.gnome.Loupe`.
    let nom = ["flatpak-", "cosmic-", "gnome-"].iter().find_map(|l| nom.strip_prefix(l)).unwrap_or(nom);
    (!nom.is_empty()).then(|| nom.to_owned())
}

#[cfg(test)]
mod essais {
    use super::*;

    #[test]
    fn les_reponses_du_systeme_se_lisent() {
        assert_eq!(volume("Volume: 0.45"), Some((45, false)));
        assert_eq!(volume("Volume: 1.30 [MUTED]"), Some((100, true)));
        assert_eq!(volume("Error"), None);
        assert_eq!(reseau("no:Voisin\nyes:UCAD\\: salle 2"), Some("UCAD: salle 2".into()));
        assert_eq!(reseau("no:Voisin"), None);
        assert_eq!((pour_cent(1, 3), pour_cent(96_000, 96_000)), (33, 100));
    }

    #[test]
    fn la_sortie_par_defaut_n_est_pas_un_micro() {
        let etat = "Audio\n ├─ Sinks:\n │      46. HDMI [vol: 0.40]\n │  *   52. Casque [vol: 0.40]\n ├─ Sources:\n │  *   60. Micro\n";
        assert_eq!(sortie(etat), Some("52".into()));
        assert_eq!(sorties(etat), ["46", "52"]);
        assert_eq!(
            nom_de_noeud("id 52\n  * node.name = \"alsa_output.usb\"\n"),
            Some("alsa_output.usb".into())
        );
    }

    #[test]
    fn chaque_nom_retrouve_son_reglage() {
        for reglage in REGLAGES {
            assert_eq!(Reglage::trouver(reglage.nom()), Some(reglage));
        }
        assert!(Reglage::Silence.ecrire("peut-être").is_err());
        assert!(Reglage::Energie.ecrire("turbo; reboot").is_err());
    }
}
