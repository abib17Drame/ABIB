// SPDX-License-Identifier: MPL-2.0
//! Les disques tels que `lsblk` les décrit, et ce qu'ils contiennent déjà.
use serde::{Deserialize, Serialize};

/// Sous 40 Go, l'installation est refusée.
pub const PLACE_MIN: u64 = 40_000_000_000;
/// `lsblk` compte les débuts en secteurs de 512 octets, quel que soit le disque.
const SECTEUR: u64 = 512;
const MIO: u64 = 1 << 20;
/// Partition réservée de Microsoft : présente dès que Windows a préparé le disque.
const RESERVE_MICROSOFT: &str = "e3c9e316-0b5c-4db8-817d-f92df00215ae";
/// Le nom de la partition de démarrage tant que l'installation n'est pas finie. Le dernier ordre l'efface (INS-006).
pub const INACHEVE: &str = "abib-inacheve";
pub(crate) const ESP: &str = "c12a7328-f81f-11d2-ba4b-00a0c93ec93b";

/// Les colonnes à demander à `lsblk -J -b -o`.
pub(crate) const COLONNES: &str =
    "NAME,TYPE,SIZE,START,MODEL,SERIAL,TRAN,RM,RO,HOTPLUG,FSTYPE,LABEL,PARTTYPE,MOUNTPOINTS,PTTYPE";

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
    pub contenus: Vec<Contenu>,
    /// Place prise par des partitions.
    pub occupe: u64,
    /// Le plus grand espace sans partition, d'un seul tenant.
    pub libre: u64,
    /// La partition de démarrage existante, à compléter sans la formater (INS-009).
    pub esp: Option<String>,
    pub gpt: bool,
}

impl Disque {
    pub fn vide(&self) -> bool {
        self.contenus.is_empty() && self.occupe == 0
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
    let mut contenus: Vec<Contenu> = noeuds.iter().filter_map(|n| contenu(n)).collect();
    contenus.sort_unstable();
    contenus.dedup();
    let parts: Vec<(u64, u64)> = brut
        .children
        .iter()
        .filter(|p| p.genre == "part")
        .filter_map(|p| Some((p.start?.saturating_mul(SECTEUR), p.size)))
        .collect();
    // Un système de fichiers posé sans table occupe tout le disque.
    let occupe = if brut.fstype.is_some() { brut.size } else { parts.iter().map(|(_, l)| l).sum() };
    Disque {
        noyau: brut.name.clone(),
        modele: espaces(brut.model.as_deref()),
        serie: espaces(brut.serial.as_deref()),
        taille: brut.size,
        externe: est_externe(brut),
        support: est_support(brut),
        contenus,
        occupe,
        libre: if brut.fstype.is_some() { 0 } else { trou(brut.size, &parts) },
        esp: brut.children.iter().find(|p| p.parttype.as_deref() == Some(ESP)).map(|p| p.name.clone()),
        gpt: brut.pttype.as_deref() == Some("gpt"),
    }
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
    analyser(&lsblk()?).map_err(std::io::Error::other)
}

#[cfg(test)]
pub(crate) mod essais {
    use super::*;

    const GIO: u64 = 1 << 30;

    pub(crate) fn exemple() -> Vec<Disque> {
        let secteur = |gio: u64| gio * GIO / 512 + 2048;
        let json = format!(
            r#"{{"blockdevices":[
            {{"name":"sda","type":"disk","size":{cle},"start":null,"model":"Cruzer  Blade","serial":"42","tran":"usb","rm":true,"hotplug":true,"fstype":null,"mountpoints":[null],"pttype":"gpt",
              "children":[{{"name":"sda1","type":"part","size":{cle2},"start":2048,"fstype":"iso9660","mountpoints":["/run/initramfs/live"]}}]}},
            {{"name":"sdb","type":"disk","size":{ext},"start":null,"model":"My Passport","serial":"7","tran":"usb","rm":false,"hotplug":true,"fstype":null,"mountpoints":[null],"pttype":"dos",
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
    fn ins_s3_l_interne_vient_avant_l_externe_et_le_support_en_dernier() {
        let disques = exemple();
        assert_eq!(disques.iter().map(|d| d.noyau.as_str()).collect::<Vec<_>>(), ["nvme0n1", "sdb", "sda"]);
        assert_eq!(
            disques.iter().map(|d| (d.externe, d.support)).collect::<Vec<_>>(),
            [(false, false), (true, false), (true, true)]
        );
        assert_eq!(disques[2].modele, "Cruzer Blade");
        assert_eq!(disques[1].contenus, [Contenu::Fichiers]);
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

    #[test]
    fn un_trou_ne_compte_que_d_un_seul_tenant() {
        assert_eq!(trou(10 * GIO, &[]), 10 * GIO - 2 * MIO);
        assert_eq!(trou(10 * GIO, &[(4 * GIO, 2 * GIO)]), 4 * GIO - MIO);
        assert_eq!(trou(10 * GIO, &[(MIO, 10 * GIO)]), 0);
    }

    #[test]
    fn un_disque_formate_sans_table_n_est_pas_vide() {
        let json = r#"{"blockdevices":[{"name":"sda","type":"disk","size":1000,"start":null,"fstype":"ext4","mountpoints":[null]}]}"#;
        let disques = analyser(json).unwrap();
        assert!(!disques[0].vide());
        assert_eq!(disques[0].libre, 0);
    }
}
