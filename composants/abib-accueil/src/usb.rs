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

/// Un clavier et rien d'autre : une carte réseau cachée dans un clavier reste dehors.
fn seulement_clavier(appareil: &Path, claviers: &[String]) -> bool {
    let nom = appareil.file_name().unwrap_or_default().to_string_lossy().into_owned();
    let fonctions = std::fs::read_dir(appareil).into_iter().flatten().flatten().map(|e| e.path());
    let classes: Vec<String> = fonctions
        .filter(|p| p.file_name().is_some_and(|n| n.to_string_lossy().starts_with(&format!("{nom}:"))))
        .map(|p| lire(&p.join("bInterfaceClass")))
        .collect();
    let lettres = claviers.iter().any(|c| c.contains(&format!("/{nom}/")));
    lettres && !classes.is_empty() && classes.iter().all(|c| c == "03")
}

struct Porte {
    usb: PathBuf,
    foudre: PathBuf,
    entrees: PathBuf,
    ferme: bool,
    /// Ce qui était branché, tant que l'écran est fermé à clé.
    presents: BTreeSet<Identite>,
    partis: BTreeSet<Identite>,
    bloques: Vec<PathBuf>,
}

impl Default for Porte {
    fn default() -> Self {
        Self {
            usb: APPAREILS.into(),
            foudre: FOUDRE.into(),
            entrees: "/proc/bus/input/devices".into(),
            ferme: false,
            presents: BTreeSet::new(),
            partis: BTreeSet::new(),
            bloques: Vec::new(),
        }
    }
}

impl Porte {
    fn claviers(&self) -> Vec<String> {
        claviers(&std::fs::read_to_string(&self.entrees).unwrap_or_default())
    }

    /// Un tour : ce que l'écran dit commande ce qui entre.
    fn suivre(&mut self, (verrouillee, personne): (bool, bool)) {
        self.fermer(verrouillee);
        self.branche();
        if personne {
            relier(&self.foudre);
        }
    }

    fn fermer(&mut self, oui: bool) {
        if oui == self.ferme {
            return;
        }
        self.ferme = oui;
        let tous = entrees(&self.usb);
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
        let tous = entrees(&self.usb);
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
            if self.claviers().is_empty() {
                autoriser(appareil, true);
                std::thread::sleep(Duration::from_millis(1200));
                if seulement_clavier(appareil, &self.claviers()) {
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
        #[expect(clippy::let_underscore_must_use, reason = "la voie est fermée : personne n'attend plus")]
        let _ = voix.send(false);
        #[expect(clippy::let_underscore_must_use, reason = "déjà fini : il n'y a plus rien à arrêter")]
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
        porte.suivre(session());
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

    /// PER-S2 : clé piégée, carte réseau et clavier remplacé, sur un faux `/sys`.
    #[test]
    fn per_s2_session_verrouillee_rien_de_neuf_n_entre_sauf_un_clavier_de_remplacement() {
        let lieu = std::env::temp_dir().join(format!("abib-cle-piegee-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&lieu);
        let (usb, foudre) = (lieu.join("usb"), lieu.join("foudre"));
        let poser = |chemin: PathBuf, valeur: &str| {
            std::fs::create_dir_all(chemin.parent().unwrap()).unwrap();
            std::fs::write(chemin, valeur).unwrap();
        };
        let brancher = |prise: &str, classes: &[&str], autorise: &str| {
            poser(usb.join(prise).join("idVendor"), prise);
            for (n, classe) in classes.iter().enumerate() {
                poser(usb.join(prise).join(format!("{prise}:1.{n}/bInterfaceClass")), classe);
            }
            poser(usb.join(prise).join("authorized"), autorise);
        };
        let touches = |prise: &str| {
            format!("S: Sysfs=/devices/usb1/{prise}/{prise}:1.0/input\nB: KEY=402000000 fffffffffffffffe\n")
        };
        let permis = |prise: &str| lire(&usb.join(prise).join("authorized"));
        poser(usb.join("usb1/authorized_default"), "1");
        brancher("1-1", &["03"], "1");
        poser(lieu.join("entrees"), &touches("1-1"));
        poser(foudre.join("0-1/authorized"), "0");
        poser(foudre.join("0-1/unique_id"), "b");
        let mut porte = Porte {
            usb: usb.clone(),
            foudre: foudre.clone(),
            entrees: lieu.join("entrees"),
            ..Porte::default()
        };
        porte.suivre((true, false));
        assert_eq!(lire(&usb.join("usb1/authorized_default")), "0", "le noyau tient tout ce qui arrive");

        // Un faux clavier et une carte réseau, pendant que le vrai clavier est là.
        brancher("1-2", &["03"], "0");
        brancher("1-3", &["02"], "0");
        porte.suivre((true, false));
        assert_eq!((permis("1-1"), permis("1-2"), permis("1-3")), ("1".into(), "0".into(), "0".into()));
        assert_eq!(lire(&foudre.join("0-1/authorized")), "0", "Thunderbolt attend aussi");

        // Le seul clavier s'en va. Ce qui cache une carte réseau reste dehors, le vrai clavier entre.
        std::fs::remove_dir_all(usb.join("1-1")).unwrap();
        poser(lieu.join("entrees"), "");
        for (prise, classes, voulu) in [("1-4", &["03", "02"][..], "0"), ("1-5", &["03"], "1")] {
            brancher(prise, classes, "0");
            // Le noyau n'annonce des touches qu'une fois l'appareil accepté.
            let (sur, vers, dit) = (usb.join(prise).join("authorized"), lieu.join("entrees"), touches(prise));
            let noyau = std::thread::spawn(move || {
                while lire(&sur) != "1" {
                    std::thread::sleep(Duration::from_millis(10));
                }
                std::fs::write(vers, dit).unwrap();
            });
            porte.suivre((true, false));
            noyau.join().unwrap();
            assert_eq!(permis(prise), voulu, "{prise}");
            if voulu == "0" {
                poser(lieu.join("entrees"), "");
            }
        }

        // Personne n'a encore ouvert de session, puis si.
        porte.suivre((false, false));
        assert_eq!((permis("1-2"), permis("1-3"), permis("1-4")), ("1".into(), "1".into(), "1".into()));
        assert_eq!(lire(&foudre.join("0-1/authorized")), "0");
        porte.suivre((false, true));
        assert_eq!(lire(&foudre.join("0-1/authorized")), "1");
        std::fs::remove_dir_all(lieu).unwrap();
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
