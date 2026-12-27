// SPDX-License-Identifier: GPL-3.0-or-later
//! Un appareil qui ne marche pas ne se tait pas : son modèle, la raison, ce qui existe (PER-001, PER-002).
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

use abib_widgets::{Dire, Page};

use crate::reglages::{Message, Quoi};
use crate::services::aviser;

abib_textes::textes!("materiel");

/// Ce que l'appareil aurait fait, d'après sa classe chez son fabricant.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Genre {
    Reseau,
    Image,
    Son,
    Autre,
}

impl Genre {
    const fn cle(self) -> &'static str {
        match self {
            Self::Reseau => "genre-reseau",
            Self::Image => "genre-image",
            Self::Son => "genre-son",
            Self::Autre => "genre-autre",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Raison {
    /// Aucun pilote du noyau ne le prend.
    Pilote,
    /// Le pilote est là. Il réclame ces fichiers du fabricant.
    Micrologiciel(Vec<String>),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Muet {
    /// `0000:03:00.0` ou `1-2`.
    prise: String,
    modele: String,
    genre: Genre,
    raison: Raison,
    /// `14e4:4365`
    numero: String,
}

fn lire(chemin: &Path) -> String {
    std::fs::read_to_string(chemin).unwrap_or_default().trim().trim_start_matches("0x").to_owned()
}

/// Les fichiers que le noyau n'a pas trouvés, et l'appareil qui les demandait. Le pilote essaie plusieurs noms :
/// `b43 0000:03:00.0: Direct firmware load for b43/ucode29.fw failed with error -2`
fn micrologiciels(journal: &str) -> Vec<(String, String)> {
    let un = |ligne: &str| {
        let (avant, apres) = ligne.split_once("Direct firmware load for ")?;
        let (fichier, _) = apres.split_once(" failed")?;
        let prise = avant.trim_end().trim_end_matches(':').rsplit(' ').next()?;
        Some((prise.to_owned(), fichier.to_owned()))
    };
    journal.lines().filter_map(un).collect()
}

/// PCI : seules ces classes manquent à quelqu'un. Un pont ou un capteur sans pilote ne change rien.
fn genre_pci(classe: &str) -> Option<Genre> {
    match classe.get(..2)? {
        "02" | "0d" => Some(Genre::Reseau),
        "03" => Some(Genre::Image),
        "04" => Some(Genre::Son),
        _ => None,
    }
}

/// USB : `None` pour ce qu'un programme sert sans pilote : imprimante, appareil photo, lecteur de carte.
fn genre_usb(classe: &str) -> Option<Genre> {
    match classe {
        "06" | "07" | "0b" | "fe" | "11" => None,
        "01" => Some(Genre::Son),
        "02" | "0a" | "e0" => Some(Genre::Reseau),
        "0e" => Some(Genre::Image),
        _ => Some(Genre::Autre),
    }
}

fn dossiers(racine: &Path) -> Vec<PathBuf> {
    let mut tous: Vec<PathBuf> =
        std::fs::read_dir(racine).into_iter().flatten().flatten().map(|e| e.path()).collect();
    tous.sort();
    tous
}

fn nom_de(chemin: &Path) -> String {
    chemin.file_name().unwrap_or_default().to_string_lossy().into_owned()
}

/// Les appareils sans pilote, leur genre et leur numéro. `racine` : `/sys/bus`.
fn orphelins(racine: &Path) -> Vec<(PathBuf, Genre, String)> {
    let mut tous = Vec::new();
    for appareil in dossiers(&racine.join("pci/devices")) {
        if let Some(genre) = genre_pci(&lire(&appareil.join("class")))
            && !appareil.join("driver").exists()
        {
            let numero = format!("{}:{}", lire(&appareil.join("vendor")), lire(&appareil.join("device")));
            tous.push((appareil, genre, numero));
        }
    }
    let prises = dossiers(&racine.join("usb/devices"));
    for appareil in prises.iter().filter(|p| !nom_de(p).contains(':') && !nom_de(p).starts_with("usb")) {
        // Un appareil retenu par le verrou, ou coupé par la personne, n'a pas de pilote et c'est voulu.
        if lire(&appareil.join("authorized")) == "0" {
            continue;
        }
        let debut = format!("{}:", nom_de(appareil));
        let fonctions: Vec<&PathBuf> = prises.iter().filter(|p| nom_de(p).starts_with(&debut)).collect();
        let genres: Option<Vec<Genre>> =
            fonctions.iter().map(|f| genre_usb(&lire(&f.join("bInterfaceClass")))).collect();
        // Une seule fonction servie, et l'appareil n'est pas muet.
        if fonctions.iter().any(|f| f.join("driver").exists()) {
            continue;
        }
        if let Some(genre) = genres.and_then(|g| g.first().copied()) {
            let numero =
                format!("{}:{}", lire(&appareil.join("idVendor")), lire(&appareil.join("idProduct")));
            tous.push((appareil.clone(), genre, numero));
        }
    }
    tous
}

fn sortie(mut outil: Command, mots: &[&str]) -> String {
    let issue = outil.args(mots).env_clear().env("LC_ALL", "C.UTF-8").output();
    issue.map(|s| String::from_utf8_lossy(&s.stdout).into_owned()).unwrap_or_default()
}

/// Le nom du catalogue d'udev, sinon celui que l'appareil se donne.
fn modele(proprietes: &str) -> String {
    let champ = |noms: &[&str]| {
        noms.iter().find_map(|nom| {
            let valeur = proprietes.lines().find_map(|l| l.strip_prefix(nom)?.strip_prefix('='))?;
            (!valeur.is_empty()).then(|| valeur.replace("\\x20", " ").replace('_', " "))
        })
    };
    let mots =
        [champ(&["ID_VENDOR_FROM_DATABASE", "ID_VENDOR"]), champ(&["ID_MODEL_FROM_DATABASE", "ID_MODEL"])];
    mots.into_iter().flatten().collect::<Vec<_>>().join(" ").trim().to_owned()
}

fn nommer(appareil: &Path, numero: &str) -> String {
    let chemin = std::fs::canonicalize(appareil).unwrap_or_else(|_| appareil.to_owned());
    let mots = ["info", "--query=property", "--path", &chemin.to_string_lossy()];
    let lu = modele(&sortie(Command::new("/usr/bin/udevadm"), &mots));
    if lu.is_empty() { numero.to_owned() } else { lu }
}

/// Le journal du noyau. Vide si ce compte n'a pas le droit de le lire : les pilotes absents se voient quand même.
fn journal() -> String {
    let lu = sortie(Command::new("/usr/bin/journalctl"), &["-k", "-b", "-o", "cat", "--no-pager"]);
    if lu.contains("Direct firmware load") { lu } else { sortie(Command::new("/usr/bin/dmesg"), &[]) }
}

/// Un réseau qui marche avec un micrologiciel plus ancien ne manque de rien.
fn sert(appareil: &Path) -> bool {
    let ici = |lieu: &Path| {
        ["net", "drm", "sound", "bluetooth", "ieee80211"].iter().any(|d| {
            let dedans = dossiers(&lieu.join(d));
            dedans.iter().any(|p| !nom_de(p).starts_with("render"))
        })
    };
    // En USB, le réseau est rangé sous une fonction : `1-2/1-2:1.0/net/wlan0`.
    let debut = format!("{}:", nom_de(appareil));
    ici(appareil) || dossiers(appareil).iter().any(|f| nom_de(f).starts_with(&debut) && ici(f))
}

fn relever() -> Vec<Muet> {
    let bus = Path::new("/sys/bus");
    let mut muets: Vec<Muet> = Vec::new();
    for (prise, fichier) in micrologiciels(&journal()) {
        if let Some(Muet { raison: Raison::Micrologiciel(fichiers), .. }) =
            muets.iter_mut().find(|m| m.prise == prise)
        {
            if !fichiers.contains(&fichier) {
                fichiers.push(fichier);
            }
            continue;
        }
        let pci = bus.join("pci/devices").join(&prise);
        // Le noyau nomme une fonction USB, `1-2:1.0`. L'appareil est son parent.
        let usb = bus.join("usb/devices").join(prise.split(':').next().unwrap_or_default());
        let est_pci = pci.exists();
        let appareil = if est_pci { pci } else { usb };
        if prise.contains('/') || !appareil.exists() || sert(&appareil) {
            continue;
        }
        let genre = if est_pci {
            genre_pci(&lire(&appareil.join("class")))
        } else {
            genre_usb(&lire(&bus.join("usb/devices").join(&prise).join("bInterfaceClass")))
        };
        let (a, b) = if est_pci { ("vendor", "device") } else { ("idVendor", "idProduct") };
        let numero = format!("{}:{}", lire(&appareil.join(a)), lire(&appareil.join(b)));
        muets.push(Muet {
            modele: nommer(&appareil, &numero),
            genre: genre.unwrap_or(Genre::Autre),
            raison: Raison::Micrologiciel(vec![fichier]),
            prise,
            numero,
        });
    }
    for (appareil, genre, numero) in orphelins(bus) {
        let prise = nom_de(&appareil);
        if !muets.iter().any(|m| m.prise.split(':').next() == Some(&prise) || m.prise == prise) {
            muets.push(Muet {
                modele: nommer(&appareil, &numero),
                genre,
                raison: Raison::Pilote,
                prise,
                numero,
            });
        }
    }
    muets
}

impl Muet {
    fn pourquoi(&self) -> String {
        let t = textes();
        match &self.raison {
            Raison::Pilote => t.dire("sans-pilote", &[]),
            Raison::Micrologiciel(fichiers) => {
                let premier = fichiers.first().cloned().unwrap_or_default();
                t.dire("sans-micrologiciel", &[("fichier", premier.into())])
            }
        }
    }

    /// Ce qui existe. Jamais une promesse : rien n'est cherché sur internet.
    fn existe(&self) -> String {
        let cle = match (self.genre, &self.raison) {
            // Broadcom ne laisse personne redistribuer ses fichiers. C'est le cas le plus courant.
            (Genre::Reseau, _) if self.numero.starts_with("14e4:") || self.numero.starts_with("0a5c:") => {
                "existe-broadcom"
            }
            (Genre::Reseau, _) => "existe-reseau",
            (Genre::Image, _) => "existe-image",
            (_, Raison::Micrologiciel(_)) => "existe-micrologiciel",
            _ => "existe-autre",
        };
        textes().dire(cle, &[])
    }
}

/// Lancé quand un appareil apparaît. Un appareil qui marche ne dit rien.
pub(crate) fn examiner() {
    let Some(memoire) = std::env::var_os("XDG_RUNTIME_DIR").map(|d| PathBuf::from(d).join("abib-materiel"))
    else {
        return;
    };
    let usb = Path::new("/sys/bus/usb/devices");
    loop {
        // Le verrou retient un appareil neuf : il se juge une fois la session rouverte.
        while retenus(usb) && verrouillee() {
            std::thread::sleep(Duration::from_secs(5));
        }
        let avant = branches(usb);
        // Un pilote se charge, demande ses fichiers, puis renonce.
        std::thread::sleep(Duration::from_secs(4));
        let deja: BTreeSet<String> =
            std::fs::read_to_string(&memoire).unwrap_or_default().lines().map(str::to_owned).collect();
        let muets: Vec<(String, Muet)> = relever().into_iter().map(|m| (branchement(usb, &m), m)).collect();
        for (_, m) in muets.iter().filter(|(ici, _)| !deja.contains(ici)) {
            let titre = textes().dire("avis", &[("modele", m.modele.clone().into())]);
            if let Err(e) = aviser(&titre, &format!("{} {}", m.pourquoi(), m.existe())) {
                eprintln!("avis : {e}");
            }
        }
        let vus: String = muets.iter().map(|(ici, _)| format!("{ici}\n")).collect();
        if let Err(e) = std::fs::write(&memoire, vus) {
            eprintln!("appareils vus : {e}");
        }
        // Branché pendant l'examen : systemd ne relance pas un service qui tourne.
        if branches(usb) == avant {
            return;
        }
    }
}

/// Le noyau donne un numéro neuf à chaque branchement : rebranché, un appareil muet se dit de nouveau.
fn branchement(usb: &Path, m: &Muet) -> String {
    let prise = m.prise.split(':').next().unwrap_or_default();
    format!("{} {}", m.numero, lire(&usb.join(prise).join("devnum")))
}

/// Chaque branchement, et s'il est accepté.
fn branches(usb: &Path) -> Vec<(String, String, String)> {
    let un = |p: &PathBuf| (nom_de(p), lire(&p.join("devnum")), lire(&p.join("authorized")));
    dossiers(usb).iter().filter(|p| !nom_de(p).contains(':')).map(un).collect()
}

fn retenus(usb: &Path) -> bool {
    branches(usb).iter().any(|(_, _, autorise)| autorise == "0")
}

fn verrouillee() -> bool {
    let nom = "org.freedesktop.login1";
    let mots = [
        "--system",
        "get-property",
        nom,
        "/org/freedesktop/login1/session/auto",
        "org.freedesktop.login1.Session",
        "LockedHint",
    ];
    sortie(Command::new("/usr/bin/busctl"), &mots).trim() == "b true"
}

pub(crate) fn lancer(voix: &Dire<Message>) {
    let voix = voix.clone();
    std::thread::spawn(move || voix.dire(Message::Materiel(relever())));
}

pub(crate) fn page(page: &mut Page<Quoi>, muets: Option<&[Muet]>) {
    let t = textes();
    let Some(muets) = muets else { return };
    page.section(&t.dire("titre", &[]));
    if muets.is_empty() {
        return page.note(&t.dire("tout-marche", &[]));
    }
    for m in muets {
        page.rangee(&m.modele, &t.dire(m.genre.cle(), &[]), &m.numero, false, None);
        page.texte(&m.pourquoi());
        page.note(&m.existe());
    }
}

#[cfg(test)]
mod essais {
    use super::*;

    #[test]
    fn per_s1_le_fichier_manquant_est_nomme() {
        let journal = "usb 1-2: new high-speed USB device\n\
            b43 0000:03:00.0: Direct firmware load for b43/ucode29_mimo.fw failed with error -2\n\
            mt7921u 1-2:1.0: Direct firmware load for mediatek/x.bin failed with error -2\n";
        assert_eq!(
            micrologiciels(journal),
            [
                ("0000:03:00.0".to_owned(), "b43/ucode29_mimo.fw".to_owned()),
                ("1-2:1.0".to_owned(), "mediatek/x.bin".to_owned())
            ]
        );
    }

    #[test]
    fn per_s1_seul_un_appareil_sans_pilote_se_montre() {
        let bus = std::env::temp_dir().join(format!("abib-materiel-{}", std::process::id()));
        let poser = |chemin: &str, valeur: &str| {
            let chemin = bus.join(chemin);
            std::fs::create_dir_all(chemin.parent().unwrap()).unwrap();
            std::fs::write(chemin, valeur).unwrap();
        };
        // Une carte Wi-Fi sans pilote, un pont sans pilote, une carte son servie.
        for (prise, classe) in
            [("0000:03:00.0", "0x028000"), ("0000:00:01.0", "0x060400"), ("0000:00:1f.3", "0x040300")]
        {
            poser(&format!("pci/devices/{prise}/class"), classe);
            poser(&format!("pci/devices/{prise}/vendor"), "0x14e4");
            poser(&format!("pci/devices/{prise}/device"), "0x4365");
        }
        poser("pci/devices/0000:00:1f.3/driver/nom", "snd");
        // Un dongle sans pilote, un clavier servi, une imprimante, un appareil retenu par le verrou.
        for (prise, classe, autorise) in
            [("1-2", "ff", "1"), ("1-3", "03", "1"), ("1-4", "07", "1"), ("1-5", "ff", "0")]
        {
            poser(&format!("usb/devices/{prise}/authorized"), autorise);
            poser(&format!("usb/devices/{prise}/idVendor"), "0bda");
            poser(&format!("usb/devices/{prise}/idProduct"), "b812");
            poser(&format!("usb/devices/{prise}:1.0/bInterfaceClass"), classe);
        }
        poser("usb/devices/1-3:1.0/driver/nom", "usbhid");
        let vus: Vec<_> = orphelins(&bus).into_iter().map(|(p, g, n)| (nom_de(&p), g, n)).collect();
        std::fs::remove_dir_all(&bus).unwrap();
        assert_eq!(
            vus,
            [
                ("0000:03:00.0".to_owned(), Genre::Reseau, "14e4:4365".to_owned()),
                ("1-2".to_owned(), Genre::Autre, "0bda:b812".to_owned())
            ]
        );
    }

    /// PER-002 : le second micrologiciel a pris, l'adaptateur marche. Rebranché, un appareil est un autre branchement.
    #[test]
    fn un_adaptateur_usb_qui_marche_n_est_pas_en_panne() {
        let usb = std::env::temp_dir().join(format!("abib-usb-sert-{}", std::process::id()));
        std::fs::create_dir_all(usb.join("1-2/1-2:1.0/net/wlan0")).unwrap();
        std::fs::create_dir_all(usb.join("1-3/1-3:1.0")).unwrap();
        std::fs::write(usb.join("1-3/authorized"), "0").unwrap();
        std::fs::write(usb.join("1-3/devnum"), "7").unwrap();
        assert!(sert(&usb.join("1-2")) && !sert(&usb.join("1-3")));
        assert!(retenus(&usb));
        let muet = Muet {
            prise: "1-3:1.0".into(),
            modele: String::new(),
            genre: Genre::Reseau,
            raison: Raison::Pilote,
            numero: "0bda:b812".into(),
        };
        let avant = (branchement(&usb, &muet), branches(&usb));
        std::fs::write(usb.join("1-3/devnum"), "8").unwrap();
        std::fs::write(usb.join("1-3/authorized"), "1").unwrap();
        assert!(!retenus(&usb));
        assert!(branchement(&usb, &muet) != avant.0 && branches(&usb) != avant.1);
        std::fs::remove_dir_all(usb).unwrap();
    }

    #[test]
    fn le_modele_vient_du_catalogue_puis_de_l_appareil() {
        let lu = modele(
            "ID_VENDOR=Realtek\nID_MODEL=802.11ac_NIC\nID_VENDOR_FROM_DATABASE=Realtek Semiconductor Corp.\n",
        );
        assert_eq!(lu, "Realtek Semiconductor Corp. 802.11ac NIC");
        assert_eq!(modele(""), "");
    }
}
