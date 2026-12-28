// SPDX-License-Identifier: MPL-2.0
//! Les disques tels que `lsblk` les décrit, et ce qu'ils contiennent déjà.
use serde::{Deserialize, Serialize};

/// Un disque plus petit est refusé. Ceux vendus « 64 Go » passent (MAT-001).
pub const DISQUE_MIN: u64 = 58_000_000_000;
/// À côté d'un autre système, il faut au moins cette place libre.
pub const PLACE_MIN: u64 = 40_000_000_000;
/// `lsblk` compte les débuts en secteurs de 512 octets, quel que soit le disque.
const SECTEUR: u64 = 512;
const MIO: u64 = 1 << 20;
/// Les tailles demandées par `kickstart.rs` : `/boot`, et le moins que prend le reste, à l'alignement près.
const BOOT: u64 = 2048 * MIO;
const COFFRE_MIN: u64 = 29_990 * MIO;
/// Partition réservée de Microsoft : présente dès que Windows a préparé le disque.
const RESERVE_MICROSOFT: &str = "e3c9e316-0b5c-4db8-817d-f92df00215ae";
/// Le début du nom que porte notre coffre tant que l'installation n'est pas finie. La suite est le `PARTUUID` de notre
/// partition de démarrage : cette paire-là, et aucune autre, vient d'une même installation (INS-006, C1).
pub const COFFRE: &str = "abib-";
/// Le nom de la partition de démarrage tant que l'installation n'est pas finie. Le dernier ordre l'efface (INS-006).
pub const INACHEVE: &str = "abib-inacheve";
pub(crate) const ESP: &str = "c12a7328-f81f-11d2-ba4b-00a0c93ec93b";

/// Les colonnes à demander à `lsblk -J -b -o`.
pub(crate) const COLONNES: &str = "NAME,TYPE,SIZE,START,MODEL,SERIAL,TRAN,ROTA,RM,RO,HOTPLUG,FSTYPE,LABEL,PARTTYPE,MOUNTPOINTS,PTTYPE,PARTUUID,UUID";

#[derive(Deserialize)]
pub(crate) struct Liste {
    pub(crate) blockdevices: Vec<Brut>,
}

#[derive(Deserialize)]
pub(crate) struct Brut {
    pub(crate) name: String,
    #[serde(rename = "type")]
    pub(crate) genre: String,
    pub(crate) size: u64,
    pub(crate) start: Option<u64>,
    pub(crate) model: Option<String>,
    pub(crate) serial: Option<String>,
    pub(crate) tran: Option<String>,
    #[serde(default)]
    pub(crate) rota: bool,
    #[serde(default)]
    pub(crate) rm: bool,
    #[serde(default)]
    pub(crate) ro: bool,
    #[serde(default)]
    pub(crate) hotplug: bool,
    pub(crate) fstype: Option<String>,
    pub(crate) label: Option<String>,
    pub(crate) parttype: Option<String>,
    #[serde(default)]
    pub(crate) mountpoints: Vec<Option<String>>,
    pub(crate) pttype: Option<String>,
    pub(crate) partuuid: Option<String>,
    pub(crate) uuid: Option<String>,
    #[serde(default)]
    pub(crate) children: Vec<Self>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Deserialize, Serialize)]
pub enum Contenu {
    /// Une installation d'ABIB coupée en route (INS-006).
    Inacheve,
    Windows,
    /// Windows chiffré : sa clé de récupération peut être demandée après un changement de démarrage (INS-011).
    BitLocker,
    /// Un système Linux, ou un ABIB d'avant.
    Linux,
    Fichiers,
    /// Une grappe que ce système ne sait pas lire.
    Raid,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
pub struct Disque {
    /// Le nom du noyau : `nvme0n1`. Il ne vaut que jusqu'au prochain démarrage.
    pub noyau: String,
    pub modele: String,
    pub serie: String,
    pub taille: u64,
    /// USB, carte mémoire : jamais proposé d'office (INS-005).
    pub externe: bool,
    /// ABIB démarre dessus en ce moment.
    pub support: bool,
    /// Un disque qui tourne : ABIB y marche, sans ses budgets de rapidité (MAT-002).
    #[serde(default)]
    pub mecanique: bool,
    pub contenus: Vec<Contenu>,
    /// Place prise par des partitions.
    pub occupe: u64,
    /// Le plus grand espace sans partition, d'un seul tenant.
    pub libre: u64,
    /// La partition de démarrage existante, à compléter sans la formater (INS-009).
    pub esp: Option<String>,
    pub gpt: bool,
    /// Ce qu'une installation « à côté » coupée a laissé, quand on le reconnaît sans doute possible.
    #[serde(default)]
    pub reprise: Option<Reprise>,
    /// Une partition ne dit pas où elle commence. On ne sait donc pas ce qui est occupé : rien ne s'écrit (C1).
    #[serde(default)]
    pub illisible: bool,
}

/// Les deux partitions qu'ABIB avait créées. Elles seules se refont (INS-006).
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
pub struct Reprise {
    pub boot: String,
    pub coffre: String,
    pub taille: u64,
}

impl Disque {
    pub fn vide(&self) -> bool {
        self.contenus.is_empty() && self.occupe == 0 && !self.illisible
    }

    pub fn contient(&self, contenu: Contenu) -> bool {
        self.contenus.contains(&contenu)
    }

    /// Ce que la personne recopie avant de tout effacer (INS-004).
    pub fn nom_a_recopier(&self) -> &str {
        if self.modele.is_empty() { &self.noyau } else { &self.modele }
    }

    /// À côté d'un autre système : table GPT, partition de démarrage et place déjà libre.
    pub fn accueille_a_cote(&self) -> bool {
        self.gpt && self.esp.is_some() && self.libre >= PLACE_MIN && !self.vide()
    }
}

pub(crate) fn tous<'a>(brut: &'a Brut, sortie: &mut Vec<&'a Brut>) {
    sortie.push(brut);
    for enfant in &brut.children {
        tous(enfant, sortie);
    }
}

fn contenu(brut: &Brut) -> Option<Contenu> {
    if brut.parttype.as_deref() == Some(RESERVE_MICROSOFT) {
        return Some(Contenu::Windows);
    }
    if brut.label.as_deref() == Some(INACHEVE) {
        return Some(Contenu::Inacheve);
    }
    match brut.fstype.as_deref()? {
        "BitLocker" => Some(Contenu::BitLocker),
        "ntfs" if brut.label.as_deref().is_some_and(|l| l.eq_ignore_ascii_case("windows")) => {
            Some(Contenu::Windows)
        }
        "crypto_LUKS" | "LVM2_member" | "ext4" | "btrfs" | "xfs" => Some(Contenu::Linux),
        f if f.ends_with("raid_member") => Some(Contenu::Raid),
        "swap" => None,
        "vfat" if brut.parttype.as_deref() == Some(ESP) => None,
        _ => Some(Contenu::Fichiers),
    }
}

pub(crate) fn espaces(texte: Option<&str>) -> String {
    texte.unwrap_or_default().split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Une mémoire soudée (eMMC) porte le même bus qu'une carte SD. Seul le noyau sait laquelle des deux il a.
fn soudee(genre: &str) -> bool {
    genre.trim() == "MMC"
}

/// Ce que le système sait d'un disque, sans l'interroger de nouveau.
fn udev(noyau: &str) -> std::io::Result<String> {
    let numero = std::fs::read_to_string(format!("/sys/block/{noyau}/dev"))?;
    std::fs::read_to_string(format!("/run/udev/data/b{}", numero.trim()))
}

/// Le noyau dit « mécanique » de tout disque qui ne répond pas, un disque virtuel par exemple. Un vrai donne sa vitesse
/// en tours par minute. Un SSD répond 0.
fn tourne(udev: &str) -> bool {
    udev.lines()
        .filter_map(|l| l.strip_prefix("E:ID_ATA_ROTATION_RATE_RPM="))
        .any(|v| v.trim().parse::<u32>().is_ok_and(|tours| tours > 1))
}

pub(crate) fn est_externe(brut: &Brut) -> bool {
    if brut.name.starts_with("mmcblk") {
        let genre = std::fs::read_to_string(format!("/sys/block/{}/device/type", brut.name));
        return !genre.is_ok_and(|g| soudee(&g));
    }
    brut.rm || brut.hotplug || matches!(brut.tran.as_deref(), Some("usb" | "mmc" | "ieee1394"))
}

/// ABIB démarre dessus en ce moment.
pub(crate) fn est_support(brut: &Brut) -> bool {
    let mut noeuds = Vec::new();
    tous(brut, &mut noeuds);
    let ici = |m: &String| m.starts_with("/run/initramfs") || m == "/";
    noeuds.iter().any(|n| n.mountpoints.iter().flatten().any(ici))
}

/// Le plus grand trou, en laissant un mébioctet à chaque bout pour la table et l'alignement.
fn trou(taille: u64, parts: &[(u64, u64)]) -> u64 {
    let mut parts = parts.to_vec();
    parts.sort_unstable();
    let fin_utile = taille.saturating_sub(MIO);
    let (mut ici, mut plus_grand) = (MIO, 0);
    for (debut, longueur) in parts {
        plus_grand = plus_grand.max(debut.min(fin_utile).saturating_sub(ici));
        ici = ici.max(debut.saturating_add(longueur));
    }
    plus_grand.max(fin_utile.saturating_sub(ici))
}

fn disque(brut: &Brut) -> Disque {
    let mut noeuds = Vec::new();
    tous(brut, &mut noeuds);
    let siennes = || brut.children.iter().filter(|p| p.genre == "part");
    let parts: Vec<(u64, u64)> =
        siennes().filter_map(|p| Some((p.start?.saturating_mul(SECTEUR), p.size))).collect();
    let illisible = siennes().any(|p| p.start.is_none());
    // Un système de fichiers posé sans table occupe tout le disque.
    let occupe = if brut.fstype.is_some() { brut.size } else { siennes().map(|p| p.size).sum() };
    let libre = if brut.fstype.is_some() || illisible { 0 } else { trou(brut.size, &parts) };
    let esp = brut.children.iter().find(|p| p.parttype.as_deref() == Some(ESP)).map(|p| p.name.clone());
    let gpt = brut.pttype.as_deref() == Some("gpt");
    let reprise = reprise(brut, libre).filter(|_| gpt && esp.is_some() && !illisible);
    // Notre coffre inachevé n'est pas un système Linux de plus.
    let a_nous = |n: &Brut| reprise.as_ref().is_some_and(|r| r.coffre == n.name);
    let mut contenus: Vec<Contenu> =
        noeuds.iter().filter(|n| !a_nous(n)).filter_map(|n| contenu(n)).collect();
    contenus.sort_unstable();
    contenus.dedup();
    Disque {
        noyau: brut.name.clone(),
        modele: espaces(brut.model.as_deref()),
        serie: espaces(brut.serial.as_deref()),
        taille: brut.size,
        externe: est_externe(brut),
        support: est_support(brut),
        mecanique: brut.rota,
        contenus,
        occupe,
        libre,
        esp,
        gpt,
        reprise,
        illisible,
    }
}

/// Le nom que l'installation donne au coffre, avant de copier quoi que ce soit.
fn nomme_par(coffre: &Brut, boot: &Brut) -> bool {
    let nom = boot.partuuid.as_deref().filter(|u| !u.is_empty()).map(|u| format!("{COFFRE}{u}"));
    nom.is_some() && coffre.label == nom
}

/// Une partition assez grande pour être le coffre d'ABIB, chiffrée ou pas encore formatée.
fn coffre_possible(p: &Brut) -> bool {
    p.size >= COFFRE_MIN
        && p.parttype.as_deref() != Some(RESERVE_MICROSOFT)
        && matches!(p.fstype.as_deref(), None | Some("crypto_LUKS"))
}

/// Le coffre doit porter le nom de sa partition de démarrage. La place et la taille ne prouvent rien : elles servent de
/// second avis. Coupée avant ce nom, l'installation ne se reprend pas toute seule.
///
/// Anaconda pose le coffre juste après `/boot`, et lui donne toute la place. Au moindre doute, `None` : une autre
/// partition chiffrée, ou de la place encore libre, et le voisin pourrait être celui de quelqu'un d'autre.
fn reprise(brut: &Brut, libre: u64) -> Option<Reprise> {
    let parts = || brut.children.iter().filter(|p| p.genre == "part");
    let boot = parts().find(|p| p.label.as_deref() == Some(INACHEVE))?;
    let fin = boot.start?.saturating_mul(SECTEUR).saturating_add(boot.size);
    let mut possibles = parts().filter(|p| coffre_possible(p));
    let coffre = possibles.next()?;
    let ecart = coffre.start?.saturating_mul(SECTEUR).checked_sub(fin)?;
    let voisins =
        parts().any(|p| ![&boot.name, &coffre.name].contains(&&p.name) && p.parttype.as_deref() != Some(ESP));
    let sur = nomme_par(coffre, boot)
        && possibles.next().is_none()
        && ecart <= 2 * MIO
        && libre < PLACE_MIN
        && boot.size.abs_diff(BOOT) <= 2 * MIO
        && voisins;
    sur.then(|| Reprise {
        boot: boot.name.clone(),
        coffre: coffre.name.clone(),
        taille: boot.size.saturating_add(coffre.size),
    })
}

/// Lit la réponse de `lsblk`. Les disques internes d'abord, le plus grand en tête.
pub(crate) fn analyser(json: &str) -> Result<Vec<Disque>, serde_json::Error> {
    let liste: Liste = serde_json::from_str(json)?;
    let vrai = |b: &&Brut| b.genre == "disk" && b.size > 0 && !b.ro && !b.name.starts_with("zram");
    let mut disques: Vec<Disque> = liste.blockdevices.iter().filter(vrai).map(disque).collect();
    disques.sort_by_key(|d| (d.support, d.externe, std::cmp::Reverse(d.taille)));
    Ok(disques)
}

pub(crate) fn lsblk() -> std::io::Result<String> {
    let sortie = std::process::Command::new("/usr/bin/lsblk")
        .args(["-J", "-b", "-o", COLONNES])
        .env_clear()
        .env("LC_ALL", "C.UTF-8")
        .output()?;
    if !sortie.status.success() {
        return Err(std::io::Error::other(String::from_utf8_lossy(&sortie.stderr).into_owned()));
    }
    Ok(String::from_utf8_lossy(&sortie.stdout).into_owned())
}

pub fn lire() -> std::io::Result<Vec<Disque>> {
    let mut disques = analyser(&lsblk()?).map_err(std::io::Error::other)?;
    for d in &mut disques {
        d.mecanique &= tourne(&udev(&d.noyau).unwrap_or_default());
    }
    Ok(disques)
}

#[cfg(test)]
pub(crate) mod essais {
    use super::*;
    use crate::{Mode, Refus};

    const GIO: u64 = 1 << 30;

    pub(crate) fn exemple() -> Vec<Disque> {
        let secteur = |gio: u64| gio * GIO / 512 + 2048;
        let json = format!(
            r#"{{"blockdevices":[
            {{"name":"sda","type":"disk","size":{cle},"start":null,"model":"Cruzer  Blade","serial":"42","tran":"usb","rm":true,"hotplug":true,"fstype":null,"mountpoints":[null],"pttype":"gpt",
              "children":[{{"name":"sda1","type":"part","size":{cle2},"start":2048,"fstype":"iso9660","mountpoints":["/run/initramfs/live"]}}]}},
            {{"name":"sdb","type":"disk","size":{ext},"start":null,"model":"My Passport","serial":"7","tran":"usb","rota":true,"rm":false,"hotplug":true,"fstype":null,"mountpoints":[null],"pttype":"dos",
              "children":[{{"name":"sdb1","type":"part","size":{ext2},"start":2048,"fstype":"ntfs","label":"Photos","mountpoints":[null]}}]}},
            {{"name":"zram0","type":"disk","size":100,"start":null,"mountpoints":["[SWAP]"]}},
            {{"name":"nvme0n1","type":"disk","size":{interne},"start":null,"model":"Samsung SSD 980 ","serial":"S1","tran":"nvme","rm":false,"hotplug":false,"fstype":null,"mountpoints":[null],"pttype":"gpt",
              "children":[
                {{"name":"nvme0n1p1","type":"part","size":{gio},"start":2048,"fstype":"vfat","parttype":"{ESP}","mountpoints":[null]}},
                {{"name":"nvme0n1p2","type":"part","size":16777216,"start":{p2},"fstype":null,"parttype":"{RESERVE_MICROSOFT}","mountpoints":[null]}},
                {{"name":"nvme0n1p3","type":"part","size":{win},"start":{p3},"fstype":"BitLocker","mountpoints":[null]}}]}}
            ]}}"#,
            cle = 16 * GIO,
            cle2 = 8 * GIO,
            ext = 1000 * GIO,
            ext2 = 999 * GIO,
            interne = 256 * GIO,
            gio = GIO,
            p2 = secteur(1),
            p3 = secteur(2),
            win = 190 * GIO,
        );
        analyser(&json).unwrap()
    }

    #[test]
    fn mat_002_seul_un_disque_qui_donne_sa_vitesse_est_dit_mecanique() {
        assert!(tourne("S:disk/by-id/ata-ST1000\nE:ID_ATA_ROTATION_RATE_RPM=5400\n"));
        assert!(!tourne("E:ID_ATA_ROTATION_RATE_RPM=0\nE:ID_MODEL=SSD\n"));
        assert!(!tourne("E:ID_MODEL=QEMU_HARDDISK\n"), "un disque virtuel ne dit rien, nous non plus");
        assert!(!tourne(""));
    }

    #[test]
    fn ins_s3_l_interne_vient_avant_l_externe_et_le_support_en_dernier() {
        let disques = exemple();
        assert_eq!(disques.iter().map(|d| d.noyau.as_str()).collect::<Vec<_>>(), ["nvme0n1", "sdb", "sda"]);
        assert_eq!(
            disques.iter().map(|d| (d.externe, d.support)).collect::<Vec<_>>(),
            [(false, false), (true, false), (true, true)]
        );
        assert_eq!(disques[2].modele, "Cruzer Blade");
        assert_eq!(disques[1].contenus, [Contenu::Fichiers]);
        assert!(disques[1].mecanique && !disques[0].mecanique);
    }

    #[test]
    fn ins_s7_windows_chiffre_et_l_espace_libre_sont_reconnus() {
        let disque = &exemple()[0];
        assert_eq!(disque.contenus, [Contenu::Windows, Contenu::BitLocker]);
        assert_eq!(disque.esp.as_deref(), Some("nvme0n1p1"));
        assert!(disque.accueille_a_cote());
        assert!((63 * GIO..65 * GIO).contains(&disque.libre), "{}", disque.libre);
    }

    #[test]
    fn ins_s3_une_memoire_soudee_est_interne_une_carte_non() {
        assert!(soudee("MMC\n") && !soudee("SD\n") && !soudee("SDIO\n"));
        let json = r#"{"blockdevices":[{"name":"mmcblk987","type":"disk","size":64000000000,"tran":"mmc","mountpoints":[null]}]}"#;
        assert!(analyser(json).unwrap()[0].externe, "dans le doute, c'est une carte");
    }

    #[test]
    fn ins_s4_une_installation_coupee_se_reconnait() {
        let json = format!(
            r#"{{"blockdevices":[{{"name":"vda","type":"disk","size":{t},"start":null,"mountpoints":[null],"pttype":"gpt","children":[
            {{"name":"vda1","type":"part","size":1,"start":2048,"fstype":"ext4","label":"{INACHEVE}","mountpoints":[null]}},
            {{"name":"vda2","type":"part","size":1,"start":4096,"fstype":"crypto_LUKS","mountpoints":[null]}}]}}]}}"#,
            t = 60 * GIO
        );
        let disque = &analyser(&json).unwrap()[0];
        assert!(disque.contient(Contenu::Inacheve));
        // Finie, la partition s'appelle « boot » : un système comme un autre.
        let finie = &analyser(&json.replace(INACHEVE, "boot")).unwrap()[0];
        assert_eq!(finie.contenus, [Contenu::Linux]);
    }

    /// Windows, puis ce qu'une installation « à côté » a laissé. `apres` : d'autres partitions, en tailles de Gio.
    fn coupee(coffre: &str, debut_coffre: u64, apres: &str) -> Option<Reprise> {
        let s = |gio: u64| gio * GIO / 512 + 2048;
        let json = format!(
            r#"{{"blockdevices":[{{"name":"vda","type":"disk","size":{t},"start":null,"mountpoints":[null],"pttype":"gpt","children":[
            {{"name":"vda1","type":"part","size":{GIO},"start":2048,"fstype":"vfat","parttype":"{ESP}","mountpoints":[null]}},
            {{"name":"vda2","type":"part","size":{w},"start":{d2},"fstype":"ntfs","label":"Windows","mountpoints":[null]}},
            {{"name":"vda3","type":"part","size":{BOOT},"start":{d3},"fstype":"ext4","label":"{INACHEVE}","partuuid":"p-3","mountpoints":[null]}}{coffre}{apres}]}}]}}"#,
            t = 200 * GIO,
            w = 100 * GIO,
            d2 = s(1),
            d3 = s(101),
            coffre = coffre.replace("DEBUT", &s(debut_coffre).to_string()),
        );
        let disque = analyser(&json).unwrap().remove(0);
        if disque.reprise.is_some() {
            assert_eq!(disque.contenus, [Contenu::Inacheve, Contenu::Windows]);
        }
        disque.reprise
    }

    #[test]
    fn ins_s4_seules_les_partitions_d_abib_se_reprennent() {
        let nommee = |nom: &str, debut: &str, gio: u64, format: &str, etiquette: &str| {
            format!(
                r#",{{"name":"{nom}","type":"part","size":{},"start":{debut},"fstype":{format},"label":{etiquette},"mountpoints":[null]}}"#,
                gio * GIO
            )
        };
        let part = |nom: &str, debut: &str, gio: u64, format: &str| {
            nommee(nom, debut, gio, format, &format!("\"{COFFRE}p-3\""))
        };
        let luks = r#""crypto_LUKS""#;
        let bon = part("vda4", "DEBUT", 96, luks);
        let r = coupee(&bon, 103, "").unwrap();
        assert_eq!((r.boot.as_str(), r.coffre.as_str(), r.taille), ("vda3", "vda4", 98 * GIO));
        // La bonne place et la bonne taille, sans le nom que notre installation donne : il est peut-être à quelqu'un.
        for (format, etiquette) in
            [(luks, "null"), (luks, r#""abib-p-9""#), (luks, r#""abib-""#), ("null", "null")]
        {
            assert_eq!(coupee(&nommee("vda4", "DEBUT", 96, format, etiquette), 103, ""), None, "{etiquette}");
        }
        // Un autre système chiffré : on ne sait plus à qui est le voisin.
        let autre = part("vda5", &(GIO / 512 * 160 + 2048).to_string(), 35, luks);
        assert_eq!(coupee(&part("vda4", "DEBUT", 50, luks), 103, &autre), None);
        // Pas collé à notre partition de démarrage.
        assert_eq!(coupee(&part("vda4", "DEBUT", 90, luks), 105, ""), None);
        // Il reste la place d'ABIB : son coffre n'a jamais été créé, le voisin est à quelqu'un.
        assert_eq!(coupee(&part("vda4", "DEBUT", 40, luks), 103, ""), None);
        // Un volume lisible n'est jamais le nôtre.
        assert_eq!(coupee(&part("vda4", "DEBUT", 96, r#""ext4""#), 103, ""), None);
        assert_eq!(coupee("", 0, ""), None);
    }

    #[test]
    fn un_trou_ne_compte_que_d_un_seul_tenant() {
        assert_eq!(trou(10 * GIO, &[]), 10 * GIO - 2 * MIO);
        assert_eq!(trou(10 * GIO, &[(4 * GIO, 2 * GIO)]), 4 * GIO - MIO);
        assert_eq!(trou(10 * GIO, &[(MIO, 10 * GIO)]), 0);
    }

    /// C1 : une partition dont le début manque compte quand même, et rien ne s'installe sur ce disque.
    #[test]
    fn une_partition_sans_debut_n_est_jamais_de_la_place_libre() {
        let json = format!(
            r#"{{"blockdevices":[{{"name":"sda","type":"disk","size":{},"start":null,"mountpoints":[null],"pttype":"gpt","children":[
            {{"name":"sda1","type":"part","size":{GIO},"start":2048,"fstype":"vfat","parttype":"{ESP}","mountpoints":[null]}},
            {{"name":"sda2","type":"part","size":{},"start":null,"fstype":null,"mountpoints":[null]}}]}}]}}"#,
            100 * GIO,
            40 * GIO
        );
        let disque = &analyser(&json).unwrap()[0];
        assert!(!disque.vide());
        assert_eq!((disque.occupe, disque.libre), (41 * GIO, 0));
        for mode in [Mode::Entier, Mode::ACote, Mode::Reprise] {
            assert_eq!(disque.convient(mode), Err(Refus::Illisible));
        }
    }

    #[test]
    fn un_disque_formate_sans_table_n_est_pas_vide() {
        let json = r#"{"blockdevices":[{"name":"sda","type":"disk","size":1000,"start":null,"fstype":"ext4","mountpoints":[null]}]}"#;
        let disques = analyser(json).unwrap();
        assert!(!disques[0].vide());
        assert_eq!(disques[0].libre, 0);
    }
}
