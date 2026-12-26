// SPDX-License-Identifier: GPL-3.0-or-later
//! Session verrouillée, un appareil USB ou Thunderbolt neuf attend (PER-003). Le noyau le tient ; ce programme décide.
//!
//! Un appareil Thunderbolt peut lire la mémoire : il attend aussi tant que personne n'a ouvert de session.
//!
//! Deux exceptions : l'appareil qui vient d'être débranché, et un clavier quand il n'en reste aucun. Ce qui était
//! branché avant le verrou continue.
use std::collections::BTreeSet;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::mpsc::{Sender, channel};
use std::time::Duration;

use crate::journal;
use crate::secours::outils::faire;

const APPAREILS: &str = "/sys/bus/usb/devices";
const FOUDRE: &str = "/sys/bus/thunderbolt/devices";

/// Marque, modèle, numéro de série, prise.
type Identite = (String, String, String, String);

fn lire(chemin: &Path) -> String {
    std::fs::read_to_string(chemin).unwrap_or_default().trim().to_owned()
}

fn autoriser(appareil: &Path, oui: bool) {
    if let Err(e) = std::fs::write(appareil.join("authorized"), if oui { "1" } else { "0" }) {
        journal(&format!("{} : {e}", appareil.display()));
    }
}

fn entrees(racine: &Path) -> Vec<PathBuf> {
    let toutes = std::fs::read_dir(racine).into_iter().flatten().flatten().map(|e| e.path());
    // `1-2:1.0` est une fonction d'un appareil, pas un appareil.
    toutes.filter(|p| !p.file_name().is_some_and(|n| n.to_string_lossy().contains(':'))).collect()
}

fn est_prise_mere(appareil: &Path) -> bool {
    appareil.file_name().is_some_and(|n| n.to_string_lossy().starts_with("usb"))
}

fn identite(appareil: &Path) -> Identite {
    let champ = |nom: &str| lire(&appareil.join(nom));
    let prise = appareil.file_name().unwrap_or_default().to_string_lossy().into_owned();
    (champ("idVendor"), champ("idProduct"), champ("serial"), prise)
}

/// Un clavier qui a les lettres, d'après `/proc/bus/input/devices`. Un bouton d'alimentation se dit clavier, sans lettres.
fn claviers(appareils: &str) -> Vec<String> {
    // Les touches A à Z du noyau : 16 à 25, 30 à 38, 44 à 50.
    let lettres = (16..=25).chain(30..=38).chain(44..=50).fold(0_u64, |m, n: u32| m | 1 << n);
    let un = |bloc: &str| {
        let touches = bloc.lines().find_map(|l| l.strip_prefix("B: KEY="))?;
        let bas = u64::from_str_radix(touches.split_whitespace().last()?, 16).ok()?;
        let lieu = bloc.lines().find_map(|l| l.strip_prefix("S: Sysfs="))?;
        (bas & lettres == lettres).then(|| lieu.to_owned())
    };
    appareils.split("\n\n").filter_map(un).collect()
}

fn claviers_ici() -> Vec<String> {
    claviers(&std::fs::read_to_string("/proc/bus/input/devices").unwrap_or_default())
}

/// Un clavier et rien d'autre : une carte réseau cachée dans un clavier reste dehors.
fn seulement_clavier(appareil: &Path) -> bool {
    let nom = appareil.file_name().unwrap_or_default().to_string_lossy().into_owned();
    let fonctions = std::fs::read_dir(appareil).into_iter().flatten().flatten().map(|e| e.path());
    let classes: Vec<String> = fonctions
        .filter(|p| p.file_name().is_some_and(|n| n.to_string_lossy().starts_with(&format!("{nom}:"))))
        .map(|p| lire(&p.join("bInterfaceClass")))
        .collect();
    let lettres = claviers_ici().iter().any(|c| c.contains(&format!("/{nom}/")));
    lettres && !classes.is_empty() && classes.iter().all(|c| c == "03")
}

#[derive(Default)]
struct Porte {
    ferme: bool,
    /// Ce qui était branché, tant que l'écran est fermé à clé.
    presents: BTreeSet<Identite>,
    partis: BTreeSet<Identite>,
    bloques: Vec<PathBuf>,
}

impl Porte {
    fn fermer(&mut self, oui: bool) {
        if oui == self.ferme {
            return;
        }
        self.ferme = oui;
        let tous = entrees(Path::new(APPAREILS));
        for prise in tous.iter().filter(|p| est_prise_mere(p)) {
            if let Err(e) = std::fs::write(prise.join("authorized_default"), if oui { "0" } else { "1" }) {
                journal(&format!("{} : {e}", prise.display()));
            }
        }
        self.partis.clear();
        self.presents = tous.iter().map(|p| identite(p)).collect();
        if !oui {
            // Seulement ceux arrêtés ici : une caméra coupée par la personne reste coupée.
            for appareil in self.bloques.drain(..) {
                autoriser(&appareil, true);
            }
        }
    }

    fn branche(&mut self) {
        if !self.ferme {
            return;
        }
        let tous = entrees(Path::new(APPAREILS));
        let ici: BTreeSet<Identite> = tous.iter().map(|p| identite(p)).collect();
        self.partis.extend(self.presents.difference(&ici).cloned());
        self.bloques.retain(|p| p.exists());
        for appareil in tous.iter().filter(|p| !est_prise_mere(p) && lire(&p.join("authorized")) == "0") {
            let qui = identite(appareil);
            if self.presents.contains(&qui) && !self.partis.contains(&qui) || self.bloques.contains(appareil)
            {
                continue;
            }
            if self.partis.remove(&qui) {
                autoriser(appareil, true);
                continue;
            }
            if claviers_ici().is_empty() {
                autoriser(appareil, true);
                std::thread::sleep(Duration::from_millis(1200));
                if seulement_clavier(appareil) {
                    journal("clavier de remplacement accepté");
                    continue;
                }
                autoriser(appareil, false);
            }
            journal(&format!("en attente du déverrouillage : {}:{}", qui.0, qui.1));
            self.bloques.push(appareil.clone());
        }
        self.presents = ici;
    }
}

/// Relie les appareils Thunderbolt que le noyau tient. « 1 » suffit : ABIB ne garde pas de clé par appareil.
/// Un routeur porte « authorized » et « `unique_id` ». Le contrôleur de la machine est déjà relié.
fn relier(racine: &Path) -> usize {
    let attend = |p: &PathBuf| lire(&p.join("authorized")) == "0" && !lire(&p.join("unique_id")).is_empty();
    let mut tous: Vec<PathBuf> = entrees(racine).into_iter().filter(attend).collect();
    // `0-1` avant `0-301` : un appareil au bout d'un autre attend que le premier soit relié.
    tous.sort_by_key(|p| p.as_os_str().len());
    for appareil in &tous {
        journal(&format!("Thunderbolt relié : {}", lire(&appareil.join("device_name"))));
        autoriser(appareil, true);
    }
    tous.len()
}

/// Ce qui est devant l'écran : la session est-elle fermée à clé, une personne y est-elle ?
fn session() -> (bool, bool) {
    let dire =
        |mots: &[&str]| faire(Command::new("/usr/bin/loginctl"), mots).unwrap_or_default().trim().to_owned();
    let ici = dire(&["show-seat", "seat0", "--property=ActiveSession", "--value"]);
    if ici.is_empty() {
        return (false, false);
    }
    etat(&dire(&["show-session", &ici, "--property=LockedHint", "--property=Class"]))
}

/// Une personne travaille devant l'écran.
pub(crate) fn quelqu_un() -> bool {
    session().1
}

fn etat(proprietes: &str) -> (bool, bool) {
    let a = |ligne: &str| proprietes.lines().any(|l| l == ligne);
    let verrouillee = a("LockedHint=yes");
    (verrouillee, !verrouillee && a("LockedHint=no") && a("Class=user"))
}

/// Chaque ligne d'un programme qui guette réveille la boucle. Il s'arrête : ce programme aussi, et systemd relance.
fn guetter(mut programme: Command, mots: &[&str], voix: Sender<bool>) -> std::io::Result<()> {
    let mut enfant = programme
        .args(mots)
        .env_clear()
        .env("LC_ALL", "C.UTF-8")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .spawn()?;
    let sortie = enfant.stdout.take();
    std::thread::spawn(move || {
        for ligne in sortie.into_iter().flat_map(|s| BufReader::new(s).lines()) {
            if ligne.is_err() || voix.send(true).is_err() {
                break;
            }
        }
        let _ = voix.send(false);
        let _ = enfant.wait();
    });
    Ok(())
}

pub(crate) fn garder() -> std::process::ExitCode {
    let (voix, oreille) = channel();
    let verrou = "type='signal',sender='org.freedesktop.login1',member='PropertiesChanged'";
    let bus = ["--system", "monitor", &*format!("--match={verrou}")];
    let prises = ["monitor", "--udev", "--subsystem-match=usb/usb_device", "--subsystem-match=thunderbolt"];
    let guets = guetter(Command::new("/usr/bin/busctl"), &bus, voix.clone())
        .and_then(|()| guetter(Command::new("/usr/bin/udevadm"), &prises, voix));
    if let Err(e) = guets {
        journal(&format!("guet : {e}"));
        return std::process::ExitCode::FAILURE;
    }
    let mut porte = Porte::default();
    loop {
        let (verrouillee, personne) = session();
        porte.fermer(verrouillee);
        porte.branche();
        if personne {
            relier(Path::new(FOUDRE));
        }
        if oreille.recv() != Ok(true) {
            return std::process::ExitCode::FAILURE;
        }
        // Un message fait plusieurs lignes : une seule lecture pour toutes.
        while oreille.recv_timeout(Duration::from_millis(80)) == Ok(true) {}
    }
}

/// systemd l'appelle à chaque arrêt : une panne ne laisse pas la machine sourde à ses prises.
pub(crate) fn rouvrir() {
    let mut porte = Porte { ferme: true, ..Porte::default() };
    porte.fermer(false);
}

#[cfg(test)]
mod essais {
    use super::*;

    #[test]
    fn un_bouton_n_est_pas_un_clavier() {
        let lus = "N: Name=\"Power Button\"\nS: Sysfs=/devices/LNXPWRBN:00/input/input0\nB: KEY=10000000000000 0\n\n\
            N: Name=\"AT keyboard\"\nS: Sysfs=/devices/usb1/1-2/1-2:1.0/input/input3\n\
            B: KEY=402000000 3803078f800d001 feffffdfffefffff fffffffffffffffe\n";
        assert_eq!(claviers(lus), ["/devices/usb1/1-2/1-2:1.0/input/input3"]);
    }

    #[test]
    fn per_003_thunderbolt_attend_une_session_ouverte() {
        assert_eq!(etat("LockedHint=yes\nClass=user"), (true, false));
        assert_eq!(etat("LockedHint=no\nClass=user"), (false, true));
        assert_eq!(etat("LockedHint=no\nClass=greeter"), (false, false));
        assert_eq!(etat(""), (false, false));

        let lieu = std::env::temp_dir().join(format!("abib-foudre-{}", std::process::id()));
        for (nom, autorise, numero) in [("0-0", "1", "a"), ("0-1", "0", "b"), ("domain0", "", "")] {
            std::fs::create_dir_all(lieu.join(nom)).unwrap();
            if !numero.is_empty() {
                std::fs::write(lieu.join(nom).join("authorized"), autorise).unwrap();
                std::fs::write(lieu.join(nom).join("unique_id"), numero).unwrap();
            }
        }
        assert_eq!(relier(&lieu), 1);
        assert_eq!(lire(&lieu.join("0-1/authorized")), "1");
        assert_eq!(relier(&lieu), 0);
        std::fs::remove_dir_all(lieu).unwrap();
    }
}
