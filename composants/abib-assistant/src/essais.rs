// SPDX-License-Identifier: GPL-3.0-or-later
//! Vingt pannes provoquées sur une machine imitée : mêmes fichiers du noyau, mêmes sorties d'outils (DIA-003).
//! Le banc, lui, les provoque pour de vrai (DIA-S1).
use std::cell::Cell;
use std::collections::BTreeMap;

use abib_machine::Outil;
use abib_textes::{Langue, Textes};

use crate::domaine::savoir;
use crate::releve::{Monde, Releve, Session};
use crate::{Operation, conclure, rapport};

const FIREFOX: &str = "/sys/fs/cgroup/app.slice/app-org.mozilla.firefox-9.scope";
const COMP: &str = "~/.config/cosmic/com.system76.CosmicComp/v1";

struct Machine {
    fichiers: BTreeMap<String, String>,
    /// Lu à la seconde lecture : un compteur qui avance.
    ensuite: BTreeMap<String, String>,
    outils: Vec<(Outil, &'static str, String)>,
    place: (f64, f64),
    poids: BTreeMap<&'static str, f64>,
    marques: Vec<&'static str>,
    temps: Cell<bool>,
}

impl Monde for Machine {
    fn fichier(&self, chemin: &str) -> Option<String> {
        let suite = self.temps.get().then(|| self.ensuite.get(chemin)).flatten();
        suite.or_else(|| self.fichiers.get(chemin)).cloned()
    }
    fn dossier(&self, chemin: &str) -> Vec<String> {
        let debut = format!("{chemin}/");
        let mut noms: Vec<String> = self
            .fichiers
            .keys()
            .filter_map(|c| c.strip_prefix(&debut)?.split('/').next().map(str::to_owned))
            .collect();
        noms.dedup();
        noms
    }
    fn outil(&self, nom: Outil, arguments: &[&str]) -> Option<String> {
        let ligne = arguments.join(" ");
        self.outils
            .iter()
            .rev()
            .find(|(o, bout, _)| *o == nom && ligne.contains(bout))
            .map(|(.., s)| s.clone())
    }
    fn place(&self) -> Option<(f64, f64)> {
        Some(self.place)
    }
    fn poids(&self, relatif: &str) -> Option<f64> {
        self.poids.get(relatif).copied()
    }
    fn existe(&self, chemin: &str) -> bool {
        self.marques.contains(&chemin)
    }
    fn patienter(&self) {
        self.temps.set(true);
    }
    fn nom(&self, application: &str) -> String {
        if application == "org.mozilla.firefox" { "Firefox".into() } else { application.into() }
    }
    fn session(&self) -> Session {
        Session { applications: "/app.slice".into(), passage: "/run/user/1000".into(), langue: "fr".into() }
    }
}

impl Machine {
    fn saine() -> Self {
        let fichiers = [
            ("/proc/meminfo", "MemTotal: 8000000 kB\nMemAvailable: 5000000 kB"),
            ("/proc/pressure/io", "some avg10=0.00 avg60=1.20 avg300=0.80 total=9"),
            ("/proc/stat", "cpu 1000 0 0 9000 0 0 0 0"),
            ("/sys/class/thermal/thermal_zone0/temp", "48000"),
            ("/sys/class/hwmon/hwmon0/fan1_input", "2100"),
            ("/sys/class/power_supply/AC/type", "Mains"),
            ("/sys/class/power_supply/AC/online", "0"),
            ("/sys/class/power_supply/BAT0/type", "Battery"),
            ("/sys/class/power_supply/BAT0/status", "Discharging"),
            ("/sys/class/power_supply/BAT0/capacity", "71"),
            ("/sys/class/power_supply/BAT0/energy_full", "46000000"),
            ("/sys/class/power_supply/BAT0/energy_full_design", "50000000"),
            ("/sys/class/power_supply/BAT0/power_now", "6200000"),
            ("/sys/class/backlight/intel/brightness", "60"),
            ("/sys/class/backlight/intel/max_brightness", "100"),
            ("/sys/class/rfkill/rfkill0/type", "wlan"),
            ("/sys/class/rfkill/rfkill0/hard", "0"),
            ("/proc/net/arp", "IP address HW type Flags\n192.168.1.1 0x1 0x2 aa:bb:cc:dd:ee:ff * wlan0"),
            ("/sys/fs/btrfs/abcd/devinfo/1/error_stats", "write_errs 0\nread_errs 0\nflush_errs 0"),
            ("/sys/class/drm/card0-eDP-1/status", "connected"),
            ("/sys/class/drm/card0-HDMI-A-1/status", "connected"),
            ("/sys/class/drm/card0-HDMI-A-1/enabled", "enabled"),
            ("/sys/class/video4linux/video0/name", "HD Webcam"),
            ("/sys/bus/usb/devices/1-5/authorized", "1"),
            ("/sys/fs/cgroup/app.slice/memory.events", "low 0\noom_kill 0"),
            ("/sys/power/suspend_stats/fail", "0"),
            ("/sys/class/rtc/rtc0/date", "2026-12-26"),
            ("/sys/class/leds/input3::capslock/brightness", "0"),
        ];
        let mut m = Self {
            fichiers: fichiers.into_iter().map(|(c, t)| (c.to_owned(), t.to_owned())).collect(),
            ensuite: BTreeMap::from([("/proc/stat".into(), "cpu 1050 0 0 9350 0 0 0 0".into())]),
            outils: Vec::new(),
            place: (120e9, 256e9),
            poids: BTreeMap::from([(".local/share/Trash", 2e6), ("Téléchargements", 3e8), (".cache", 4e8)]),
            marques: Vec::new(),
            temps: Cell::new(false),
        };
        m.fichiers.insert(format!("{COMP}/xkb_config"), "(\n    layout: \"fr\",\n)".into());
        m.fichiers.insert(format!("{COMP}/accessibility_sticky_keys"), "false".into());
        m.application(400_000_000, 20_000);
        for (outil, bout, sortie) in [
            (Outil::Busctl, "ActiveProfile", "s \"balanced\""),
            (Outil::Busctl, "LidClosed", "b false"),
            (Outil::Busctl, "sn.abib.Fil1 Poids", "x 1200000"),
            (Outil::Busctl, "tree org.freedesktop.UDisks2", "/org/freedesktop/UDisks2/drives/WD_1"),
            (Outil::Busctl, "SmartCriticalWarning", "as 0"),
            (Outil::Busctl, "SmartGetAttributes", "a{sv} 2 \"avail_spare\" y 100 \"percent_used\" y 4"),
            (Outil::Nmcli, "TYPE,STATE", "wifi:connected\nloopback:connected (externally)"),
            (Outil::Nmcli, "--active", "802-11-wireless:Maison"),
            (Outil::Nmcli, "UUID,TYPE,DEVICE", "bbbb:802-11-wireless:wlan0\ndddd:loopback:lo"),
            (Outil::Nmcli, "radio wifi", "enabled"),
            (Outil::Nmcli, "ACTIVE,SIGNAL,FREQ", "yes:74:5180 MHz\nno:40:2437 MHz"),
            (Outil::Nmcli, "networking connectivity", "full"),
            (Outil::Nmcli, "IP4.ADDRESS", "192.168.1.20/24\n127.0.0.1/8"),
            (Outil::Nmcli, "IP4.GATEWAY", "192.168.1.1"),
            (Outil::Busctl, "ConnectivityCheckUri", "s \"http://fedoraproject.org/static/hotspot.txt\""),
            (Outil::Busctl, "ResolveHostname", "a(iiay)st 1"),
            (Outil::Systemctl, "wireplumber.service", "active"),
            (Outil::Wpctl, "get-volume @DEFAULT_AUDIO_SINK@", "Volume: 0.55"),
            (Outil::Wpctl, "get-volume @DEFAULT_AUDIO_SOURCE@", "Volume: 0.80"),
            (Outil::Wpctl, "inspect @DEFAULT_AUDIO_SINK@", "  * node.description = \"Haut-parleurs\""),
            (Outil::Wpctl, "inspect @DEFAULT_AUDIO_SOURCE@", "  * node.description = \"Micro interne\""),
            (Outil::Wpctl, "status", "Audio\n\nVideo\n ├─ Streams:\n\nSettings"),
            (Outil::Busctl, "sn.abib.Temoin1 Etat", r#"{"type":"a(ssttb)","data":[[["a","A",1,2,false]]]}"#),
            (Outil::Busctl, "Powered", "b true"),
            (Outil::Busctl, "tree org.bluez", "/org/bluez\n/org/bluez/hci0\n/org/bluez/hci0/dev_AA"),
            (Outil::Busctl, "dev_AA org.bluez.Device1 Icon", "s \"audio-headset\""),
            (Outil::Busctl, "dev_AA org.bluez.Device1 Connected", "b true"),
            (Outil::Busctl, "dev_AA org.bluez.Device1 Alias", "s \"Casque de Awa\""),
            (Outil::Busctl, "Percentage", "y 80"),
            (
                Outil::Lpstat,
                "-p",
                "printer Salon is idle.  enabled since Mon\n\tAlerts: none\nsystem default destination: Salon",
            ),
            (Outil::Lpstat, "-o", ""),
            (Outil::Coredumpctl, "list", "[]"),
            (
                Outil::Busctl,
                "sn.abib.Maj1 Etat",
                r#"{"type":"(sssssxs)","data":[["a-jour","2027.06.1","","","",0,""]]}"#,
            ),
            (Outil::Busctl, "ListInhibitors", r#"{"data":[[["sleep","UPower","Pause","delay",0,1]]]}"#),
            (Outil::Busctl, "timedate1 NTP", "b true"),
            (Outil::Busctl, "NTPSynchronized", "b true"),
            (Outil::Busctl, "Timezone", "s \"Africa/Dakar\""),
            (Outil::Busctl, "X11Layout", "s \"fr\""),
        ] {
            m.repond(outil, bout, sortie);
        }
        m
    }

    fn repond(&mut self, nom: Outil, bout: &'static str, sortie: &str) {
        self.outils.push((nom, bout, sortie.to_owned()));
    }

    fn muet(&mut self, bout: &'static str) {
        self.outils.retain(|(_, b, _)| *b != bout);
    }

    fn ecrit(&mut self, chemin: &str, texte: &str) {
        self.fichiers.insert(chemin.into(), texte.into());
    }

    /// Firefox : mémoire, et microsecondes de travail entre deux lectures.
    fn application(&mut self, memoire: u64, travail: u64) {
        self.fichiers.insert(format!("{FIREFOX}/memory.current"), memoire.to_string());
        self.fichiers.insert(format!("{FIREFOX}/cpu.stat"), "usage_usec 0".into());
        self.ensuite.insert(format!("{FIREFOX}/cpu.stat"), format!("usage_usec {travail}"));
    }

    /// Quatre cœurs pendant une seconde, presque tous pris par Firefox.
    fn occupee(&mut self) {
        self.application(900_000_000, 3_600_000);
        self.ensuite.insert("/proc/stat".into(), "cpu 1380 0 0 9020 0 0 0 0".into());
    }
}

type Geste = fn(&mut Machine);

/// La panne, la phrase tapée, le geste qui la provoque, la règle attendue en premier, un morceau de la mesure citée.
const PANNES: [(&str, &str, Geste, &str, &str); 25] = [
    (
        "lenteur",
        "mon ordinateur est lent",
        |m| {
            m.ecrit("/proc/meminfo", "MemTotal: 4000000 kB\nMemAvailable: 200000 kB");
            m.application(2_900_000_000, 10_000);
        },
        "memoire",
        "2,9",
    ),
    (
        "chaleur",
        "il est brûlant",
        |m| {
            m.ecrit("/sys/class/thermal/thermal_zone0/temp", "94000");
            m.ecrit("/sys/class/hwmon/hwmon0/fan1_input", "0");
        },
        "ventilateur",
        "94",
    ),
    (
        "disque-plein",
        "plus de place",
        |m| {
            m.place = (6e9, 256e9);
            m.poids.insert(".local/share/Trash", 12e9);
        },
        "corbeille",
        "12",
    ),
    (
        "disque-use",
        "disque use",
        |m| m.repond(Outil::Busctl, "SmartCriticalWarning", "as 1 \"spare\""),
        "alerte",
        "oui",
    ),
    (
        "batterie-faible",
        "la batterie ne tient plus",
        |m| {
            m.ecrit("/sys/class/power_supply/BAT0/energy_full", "24000000");
        },
        "usee",
        "48",
    ),
    ("pas-de-wifi", "pas de wifi", |m| m.ecrit("/sys/class/rfkill/rfkill0/hard", "1"), "interrupteur", "oui"),
    (
        "sans-internet",
        "pas de connexion",
        |m| {
            m.muet("ResolveHostname");
            m.repond(Outil::Nmcli, "networking connectivity", "limited");
        },
        "noms",
        "muets",
    ),
    (
        "sans-internet",
        "internet ne marche pas",
        |m| {
            m.ecrit("/proc/net/arp", "192.168.1.1 0x1 0x0 00:00:00:00:00:00 * wlan0");
            m.muet("ResolveHostname");
            m.repond(Outil::Nmcli, "networking connectivity", "limited");
        },
        "passerelle",
        "muette",
    ),
    (
        "sans-internet",
        "pas de connexion",
        |m| {
            m.repond(Outil::Nmcli, "TYPE,STATE", "wifi:disconnected");
            m.ecrit("/run/user/1000/abib-wifi-rate", "wifi-rate-passe");
        },
        "passe",
        "refus",
    ),
    (
        "sans-internet",
        "pas de connexion",
        |m| {
            m.repond(Outil::Nmcli, "ACTIVE,SIGNAL,FREQ", "yes:12:5180 MHz");
            m.repond(Outil::Nmcli, "networking connectivity", "limited");
        },
        "signal",
        "12",
    ),
    (
        "portail",
        "la page de connexion de l'hotel",
        |m| m.repond(Outil::Nmcli, "networking connectivity", "portal"),
        "portail",
        "accord",
    ),
    (
        "pas-de-son",
        "je n'entends rien",
        |m| m.repond(Outil::Wpctl, "get-volume @DEFAULT_AUDIO_SINK@", "Volume: 0.55 [MUTED]"),
        "muet",
        "Haut-parleurs",
    ),
    (
        "micro-muet",
        "on ne m'entend pas au micro",
        |m| m.marques.push("/run/user/1000/abib-tout-coupe"),
        "coupe",
        "oui",
    ),
    (
        "casque-instable",
        "mon casque bluetooth coupe",
        |m| m.repond(Outil::Busctl, "Percentage", "y 6"),
        "batterie",
        "6",
    ),
    (
        "casque-instable",
        "mon casque grésille",
        |m| m.repond(Outil::Nmcli, "ACTIVE,SIGNAL,FREQ", "yes:70:2437 MHz"),
        "bande",
        "2437",
    ),
    (
        "imprimante",
        "l'imprimante n'imprime pas",
        |m| {
            m.repond(Outil::Lpstat, "-p", "printer Salon now printing Salon-4.  enabled since Mon\n\tAlerts: media-empty-error\nsystem default destination: Salon");
        },
        "papier",
        "media-empty",
    ),
    (
        "ecran-externe",
        "le projecteur reste noir",
        |m| m.ecrit("/sys/class/drm/card0-HDMI-A-1/enabled", "disabled"),
        "eteint",
        "1",
    ),
    (
        "camera",
        "la webcam est noire",
        |m| {
            m.repond(
                Outil::Wpctl,
                "status",
                "Audio\n\nVideo\n ├─ Streams:\n │   71. Zoom Workplace\n\nSettings",
            )
        },
        "occupee",
        "Zoom",
    ),
    (
        "application-ferme",
        "firefox se ferme tout seul",
        |m| m.ecrit("/sys/fs/cgroup/app.slice/memory.events", "low 0\noom_kill 3"),
        "memoire",
        "3",
    ),
    ("application-lente", "application lente", Machine::occupee, "processeur", "Firefox"),
    ("maj-bloquee", "la mise à jour n'avance pas", |m| m.place = (5e9, 256e9), "place", "5"),
    (
        "veille-impossible",
        "il ne veut pas dormir",
        |m| {
            m.repond(
                Outil::Busctl,
                "ListInhibitors",
                r#"{"data":[[["sleep:idle","Lecteur","Film","block",0,1]]]}"#,
            );
        },
        "empechee",
        "Lecteur",
    ),
    (
        "heure-fausse",
        "l'heure est fausse",
        |m| {
            m.ecrit("/sys/class/rtc/rtc0/date", "2001-01-01");
            m.repond(Outil::Busctl, "NTPSynchronized", "b false");
        },
        "pile",
        "2001",
    ),
    (
        "clavier-inattendu",
        "le clavier écrit de mauvaises lettres",
        |m| {
            m.ecrit(&format!("{COMP}/xkb_config"), "(\n    layout: \"us\",\n)");
        },
        "disposition",
        "us",
    ),
    ("lenteur", "ça rame", Machine::occupee, "processeur", "90"),
];

fn mesurer(m: &Machine, panne: &str) -> Operation {
    let s = savoir().unwrap();
    let p = s.panne(panne).unwrap();
    let mut releve = Releve::nouveau(m);
    p.besoins().iter().for_each(|n| releve.demander(n));
    let causes = p.juger(&releve.lues);
    Operation { panne: panne.into(), causes, lues: releve.lues, finie: true, ..Operation::default() }
}

fn langues() -> [Textes; 2] {
    let (fr, en) =
        (include_str!("../../../textes/fr/assistant.ftl"), include_str!("../../../textes/en/assistant.ftl"));
    [Textes::nouveau(Langue::Francais, fr, en), Textes::nouveau(Langue::Anglais, fr, en)]
}

/// DIA-S1 et DIA-001 : la bonne cause est citée en premier, avec sa mesure.
#[test]
fn dia_s1_vingt_pannes_provoquees() {
    let s = savoir().unwrap();
    let [fr, _] = langues();
    let mut vues = Vec::new();
    for (panne, phrase, geste, regle, cite) in PANNES {
        assert_eq!(s.comprendre(phrase).first().map(|p| p.id.as_str()), Some(panne), "{phrase}");
        let mut m = Machine::saine();
        geste(&mut m);
        let o = mesurer(&m, panne);
        assert_eq!(o.causes.first().map(|c| c.regle.as_str()), Some(regle), "{panne} : {:?}", o.lues);
        let (_, causes, _) = conclure(&fr, &s, &o);
        assert!(causes[0].0.contains(cite), "{panne} : {}", causes[0].0);
        vues.push(panne);
    }
    vues.sort_unstable();
    vues.dedup();
    assert_eq!(vues.len(), 20);
}

/// DIA-S2 : une machine saine n'a aucune cause, pour aucune des vingt pannes, et la réponse le dit.
#[test]
fn dia_s2_rien_d_anormal() {
    let s = savoir().unwrap();
    let [fr, _] = langues();
    for p in &s.pannes {
        let o = mesurer(&Machine::saine(), &p.id);
        assert!(o.causes.is_empty(), "{} : {:?}", p.id, o.causes);
        let (_, causes, controles) = conclure(&fr, &s, &o);
        assert_eq!((causes.len(), causes[0].2.as_str()), (1, "observer"));
        assert_eq!(controles.len(), p.controles.len());
    }
    let (_, _, controles) = conclure(&fr, &s, &mesurer(&Machine::saine(), "lenteur"));
    assert_eq!(controles.len(), 6);
    assert!(
        controles.iter().all(|(n, v)| !n.starts_with("mesure-") && !v.contains("mesurable")),
        "{controles:?}"
    );
}

/// Toute règle a sa phrase et son bouton dans les deux langues, et la phrase cite une mesure lue par la règle.
#[test]
fn chaque_regle_parle_les_deux_langues() {
    let s = savoir().unwrap();
    for textes in langues() {
        for p in &s.pannes {
            for r in &p.regles {
                let cle = format!("cause-{}-{}", p.id, r.id);
                let nue = textes.dire(&cle, &[]);
                assert_ne!(nue, cle);
                let cause = crate::Cause {
                    regle: r.id.clone(),
                    action: r.action.clone(),
                    cible: r.cible().into(),
                    annulable: r.annulable,
                };
                assert!(!crate::bouton(&textes, &cause).starts_with("action-"), "{cle}");
                for morceau in nue.split("{$").skip(1) {
                    let nom = morceau.split('}').next().unwrap().trim();
                    assert!(p.besoins().contains(&nom) || meme_groupe(nom, &p.besoins()), "{cle} : {nom}");
                }
            }
        }
    }
}

/// Une phrase peut citer une mesure voisine, relevée en même temps.
fn meme_groupe(nom: &str, besoins: &[&str]) -> bool {
    let m = Machine::saine();
    let mut releve = Releve::nouveau(&m);
    besoins.iter().for_each(|b| releve.demander(b));
    releve.lues.contains_key(nom)
}

/// DIA-008 : le rapport est du texte entier, sans nom de réseau, d'adresse ni d'appareil.
#[test]
fn le_rapport_ne_nomme_personne() {
    let s = savoir().unwrap();
    let [fr, _] = langues();
    for panne in ["sans-internet", "casque-instable", "imprimante", "pas-de-son"] {
        let texte = rapport(&fr, &s, &mesurer(&Machine::saine(), panne));
        for prive in ["Maison", "192.168", "Awa", "Salon", "Haut-parleurs"] {
            assert!(!texte.contains(prive), "{panne} : {texte}");
        }
        assert!(texte.lines().count() > 6);
    }
}

/// Ce qu'une machine dit en mots peut nommer quelqu'un : rien ne passe sans être sur la liste (VIE-003).
#[test]
fn le_rapport_retire_tout_mot_inconnu() {
    let s = savoir().unwrap();
    for textes in langues() {
        for (panne, _, geste, ..) in PANNES {
            let mut m = Machine::saine();
            geste(&mut m);
            let mut o = mesurer(&m, panne);
            for (nom, v) in &mut o.lues {
                if matches!(v, crate::Valeur::Mot(_)) && !crate::PUBLIQUES.contains(&nom.as_str()) {
                    *v = crate::Valeur::Mot("/home/awa/journal-intime".into());
                }
            }
            let texte = rapport(&textes, &s, &o);
            assert!(!texte.contains("awa"), "{panne} : {texte}");
        }
    }
    for nom in ["veille-appareil", "camera-occupee", "arret-nom", "veille-empechee", "maj-erreur", "fuseau"] {
        assert!(!crate::PUBLIQUES.contains(&nom), "{nom}");
    }
}

/// « Je n'ai pas pu lire » n'est pas « il n'y en a pas » : aucune action ne part d'une question ratée.
#[test]
fn une_mesure_ratee_n_accuse_personne() {
    let rate = |panne: &str, bouts: &[&'static str]| {
        let mut m = Machine::saine();
        bouts.iter().for_each(|b| m.muet(b));
        mesurer(&m, panne)
    };
    for (panne, bouts, mesure) in [
        ("sans-internet", &["IP4.ADDRESS", "device show"][..], "adresse"),
        ("imprimante", &["-p"][..], "imprimante"),
        ("casque-instable", &["tree org.bluez"][..], "casque"),
        ("micro-muet", &["get-volume @DEFAULT_AUDIO_SOURCE@", "status"][..], "micro"),
        ("pas-de-son", &["inspect @DEFAULT_AUDIO_SINK@"][..], "son-sortie"),
    ] {
        let o = rate(panne, bouts);
        assert_eq!(o.lues.get(mesure), Some(&crate::Valeur::Inconnue), "{panne}");
        assert!(o.causes.is_empty(), "{panne} : {:?}", o.causes);
    }
}

/// Le câble marche, la passerelle du Wi-Fi se tait : seul le Wi-Fi est relancé.
#[test]
fn la_connexion_relancee_est_celle_du_diagnostic() {
    let mut m = Machine::saine();
    m.repond(
        Outil::Nmcli,
        "UUID,TYPE,DEVICE",
        "aaaa:802-3-ethernet:enp1s0\nbbbb:802-11-wireless:wlan0\ncccc:vpn:enp1s0",
    );
    m.repond(Outil::Nmcli, "IP4.ADDRESS,IP6.ADDRESS device show enp1s0", "10.0.0.2/24\nfd00::2/64");
    m.repond(Outil::Nmcli, "IP4.GATEWAY device show enp1s0", "10.0.0.1");
    m.ecrit(
        "/proc/net/arp",
        "IP address HW type Flags\n10.0.0.1 0x1 0x2 a * enp1s0\n192.168.1.1 0x1 0x0 b * wlan0",
    );
    let s = savoir().unwrap();
    let panne = s.panne("sans-internet").unwrap();
    let causes = mesurer(&m, "sans-internet").causes;
    let vues: Vec<_> =
        causes.iter().map(|c| (c.regle.as_str(), c.action.as_str(), c.cible.as_str())).collect();
    assert_eq!(vues, [("passerelle", "relancer", "reseau=bbbb")]);
    assert!(crate::tient_encore(&m, panne, &causes[0]));
}

/// Plus de papier n'est pas plus d'encre.
#[test]
fn une_alerte_de_papier_ne_parle_pas_d_encre() {
    let regles = |alerte: &str| {
        let mut m = Machine::saine();
        m.repond(Outil::Lpstat, "-p", &format!("printer Salon is idle.  enabled since Mon\n\tAlerts: {alerte}\nsystem default destination: Salon"));
        mesurer(&m, "imprimante").causes.into_iter().map(|c| c.regle).collect::<Vec<_>>()
    };
    assert_eq!(regles("media-empty-error"), ["papier"]);
    assert_eq!(regles("toner-empty-error"), ["encre"]);
    assert_eq!(regles("marker-supply-empty-error"), ["encre"]);
}

/// Deux accords pour une opération : une seule action, et huit diagnostics de plus n'effacent pas son annulation.
#[test]
fn une_action_a_la_fois_et_son_annulation_reste() {
    let partage = crate::Partage::default();
    let op = crate::prendre(&partage).ouvrir("lenteur");
    crate::prendre(&partage).operations.get_mut(&op).unwrap().finie = true;
    let (reservee, ()) = crate::Reservee::prendre(&partage, op, |_| ()).unwrap();
    assert!(matches!(crate::Reservee::prendre(&partage, op, |_| ()), Err(crate::Erreur::EnCours(_))));
    for _ in 0..12 {
        crate::prendre(&partage).ouvrir("chaleur");
    }
    let faite = crate::Faite {
        cible: crate::Cible::Reglage(abib_machine::Reglage::Volume),
        avant: "5".into(),
        apres: "40".into(),
    };
    assert!(crate::defaisable(&faite, Some("40")));
    assert!(!crate::defaisable(&faite, Some("70")), "la personne a choisi 70 depuis");
    assert!(!crate::defaisable(&faite, None));
    reservee.noter(Some(faite.clone()));
    drop(reservee);
    let (_, gardee) = crate::Reservee::prendre(&partage, op, |o| o.faite.clone()).unwrap();
    assert_eq!(gardee, Some(faite));
}

#[test]
fn le_micro_garde_son_numero_et_son_nom() {
    let fiche = "id 52, type PipeWire:Interface:Node\n  * node.name = \"alsa_input.usb\"\n";
    let voulu = crate::Cible::Micro("52".into(), "alsa_input.usb".into());
    assert_eq!(crate::Cible::du_micro(fiche), Some(voulu));
    assert_eq!(crate::Cible::du_micro("id 52, type\n"), None);
}

/// Cent demandes ne font pas cent fils.
#[test]
fn les_travaux_sont_comptes() {
    let places = crate::Places::default();
    let (ouvrir, attendre) = std::sync::mpsc::channel::<()>();
    let attendre = std::sync::Arc::new(std::sync::Mutex::new(attendre));
    let mut pris = 0;
    for _ in 0..100 {
        let attendre = std::sync::Arc::clone(&attendre);
        let parti = places.occuper(move || assert!(attendre.lock().unwrap().recv().is_err()));
        pris += u32::from(parti.is_ok());
    }
    assert_eq!(pris, 8);
    drop(ouvrir);
    let libre = (0..100).any(|_| {
        std::thread::sleep(std::time::Duration::from_millis(20));
        places.occuper(|| {}).is_ok()
    });
    assert!(libre, "une place rendue sert de nouveau");
}

/// Un document non enregistré ne se perd pas pour une charge qui vient d'ailleurs.
#[test]
fn une_application_presque_au_repos_n_est_jamais_accusee() {
    for (panne, fermee) in
        [("lenteur", "processeur"), ("chaleur", "application"), ("batterie-faible", "application")]
    {
        let mut m = Machine::saine();
        m.occupee();
        m.ecrit("/sys/class/thermal/thermal_zone0/temp", "80000");
        m.ecrit("/sys/class/power_supply/BAT0/power_now", "20000000");
        assert!(mesurer(&m, panne).causes.iter().any(|c| c.regle == fermee), "{panne} : le vrai coupable");
        m.application(900_000_000, 40_000);
        let causes = mesurer(&m, panne).causes;
        assert!(causes.iter().all(|c| c.action != "fermer"), "{panne} : {causes:?}");
    }
    let mut m = Machine::saine();
    m.ecrit("/proc/meminfo", "MemTotal: 4000000 kB\nMemAvailable: 200000 kB");
    assert_eq!(mesurer(&m, "lenteur").causes.first().map(|c| c.regle.as_str()), Some("memoire-diffuse"));
}

/// « Tout couper » l'emporte : le micro ne se rouvre pas d'ici, même si la coupure arrive après la conclusion.
#[test]
fn le_micro_reste_muet_sous_tout_couper() {
    let mut m = Machine::saine();
    m.repond(Outil::Wpctl, "get-volume @DEFAULT_AUDIO_SOURCE@", "Volume: 0.80 [MUTED]");
    let s = savoir().unwrap();
    let panne = s.panne("micro-muet").unwrap();
    let causes = mesurer(&m, "micro-muet").causes;
    let rouvrir = causes.iter().find(|c| c.action == "relancer").unwrap();
    assert!(crate::tient_encore(&m, panne, rouvrir));
    m.marques.push("/run/user/1000/abib-tout-coupe");
    assert!(!crate::tient_encore(&m, panne, rouvrir));
    assert!(mesurer(&m, "micro-muet").causes.iter().all(|c| c.action != "relancer"));
}

/// Deux imprimantes arrêtées : seule celle du diagnostic repart.
#[test]
fn l_imprimante_relancee_est_celle_du_diagnostic() {
    let mut m = Machine::saine();
    let liste = |salon: &str| {
        format!(
            "printer Bureau disabled since Mon -\n\tAlerts: none\nprinter Salon {salon} since Mon -\n\tAlerts: none\nsystem default destination: Salon"
        )
    };
    m.repond(Outil::Lpstat, "-p", &liste("disabled"));
    let s = savoir().unwrap();
    let panne = s.panne("imprimante").unwrap();
    let causes = mesurer(&m, "imprimante").causes;
    assert_eq!(causes.iter().map(|c| c.cible.as_str()).collect::<Vec<_>>(), ["imprimante=Salon"]);
    assert!(crate::tient_encore(&m, panne, &causes[0]));
    m.repond(Outil::Lpstat, "-p", &liste("is idle.  enabled"));
    assert!(!crate::tient_encore(&m, panne, &causes[0]));
}
