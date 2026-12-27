// SPDX-License-Identifier: MPL-2.0
//! Ce que l'écran du Secours et le programme en root se disent. Une ligne JSON par message.
use serde::{Deserialize, Serialize};

use crate::Choix;
use crate::disque::{Brut, ESP, Liste, espaces, est_externe, est_support, tous};

/// Où l'écran trouve le programme.
pub const PRISE_SECOURS: &str = "/run/abib-secours.sock";

/// Un disque chiffré qui peut porter ABIB.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
pub struct Volume {
    /// La partition : `nvme0n1p3`.
    pub noyau: String,
    pub disque: String,
    pub nom: String,
    pub taille: u64,
    /// Le nom du volume clair, s'il est déjà ouvert : la phrase a été donnée au démarrage.
    pub clair: Option<String>,
}

/// Une place où écrire, sur un disque externe.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
pub struct Sortie {
    /// Ce disque-là, et pas un autre branché depuis sous le même nom de noyau. C'est lui que l'on demande.
    pub id: String,
    pub noyau: String,
    /// Le support entier : une copie sur le disque malade ne sauve rien, et l'use (SEC-002).
    pub disque: String,
    pub nom: String,
    pub format: String,
    pub taille: u64,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
pub struct Vue {
    pub volumes: Vec<Volume>,
    pub sorties: Vec<Sortie>,
    /// La clé d'installation porte de quoi réinstaller. Le Secours du disque, non.
    pub cle: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
pub struct Ouvert {
    pub comptes: Vec<String>,
    /// La version qui démarrait, si elle se lit.
    pub version: Option<String>,
    /// Celle d'avant, si elle est encore là.
    pub precedente: Option<String>,
    /// L'arborescence est abîmée : on ne sait pas tout ce qui manque.
    pub abime: bool,
}

/// Ce que la vérification a trouvé. Du plus grave au moins grave.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Deserialize, Serialize)]
pub enum Constat {
    DisqueMourant,
    Arborescence,
    Demarrage,
    Plein,
    Sain,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
pub struct Bilan {
    pub dossier: String,
    pub fichiers: u64,
    pub octets: u64,
    /// Copiés en partie : les morceaux illisibles sont remplacés par des zéros.
    pub incomplets: u64,
    pub illisibles: u64,
    /// Les premiers noms. La liste entière est dans le fichier posé à côté des documents.
    pub noms: Vec<String>,
    /// Le disque d'arrivée s'est rempli avant la fin.
    pub plein: bool,
    pub etendue_inconnue: bool,
}

/// Jamais écrite dans un journal : la phrase y passe.
#[derive(Clone, Deserialize, Serialize)]
pub enum Demande {
    Regarder,
    Ouvrir {
        volume: String,
        secret: String,
    },
    Verifier,
    Copier {
        comptes: Vec<String>,
        vers: String,
    },
    Precedente,
    Reparer,
    /// La phrase est redemandée : c'est irréversible.
    Reinstaller {
        secret: String,
        langue: String,
        clavier: String,
    },
    Effacer {
        secret: String,
        recopie: String,
    },
    /// Un rapport sans donnée personnelle, sur ce disque.
    Rapport {
        vers: String,
    },
    Terminal,
    Redemarrer,
}

impl Vue {
    /// Où copier ce qui vient de ce disque.
    pub fn sorties_hors(&self, malade: &str) -> Vec<&Sortie> {
        self.sorties.iter().filter(|s| s.disque != malade).collect()
    }
}

impl std::fmt::Debug for Demande {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Regarder => "Regarder",
            Self::Ouvrir { .. } => "Ouvrir",
            Self::Verifier => "Verifier",
            Self::Copier { .. } => "Copier",
            Self::Precedente => "Precedente",
            Self::Reparer => "Reparer",
            Self::Reinstaller { .. } => "Reinstaller",
            Self::Effacer { .. } => "Effacer",
            Self::Rapport { .. } => "Rapport",
            Self::Terminal => "Terminal",
            Self::Redemarrer => "Redemarrer",
        })
    }
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub enum Reponse {
    Vue(Vue),
    Ouvert(Ouvert),
    Constats(Vec<Constat>),
    /// La clé d'un texte, et la part faite quand elle est connue.
    Etape(String, Option<f32>),
    /// Fichiers et octets copiés jusqu'ici.
    Avance(u64, u64),
    Copie(Bilan),
    Fait,
    Erreur(String),
}

/// La partition `/boot` d'un système, la nôtre comprise.
const DEMARRAGE: &str = "bc13c2ff-59e6-4262-a352-b275fd6f7172";

/// Les formats qu'une clé ou un disque du commerce porte.
const FORMATS: [&str; 5] = ["vfat", "exfat", "ntfs", "ext4", "btrfs"];

fn nom(brut: &Brut) -> String {
    let modele = espaces(brut.model.as_deref());
    if modele.is_empty() { brut.name.clone() } else { modele }
}

fn clair(brut: &Brut) -> Option<String> {
    brut.children.iter().find(|e| e.genre == "crypt").map(|e| e.name.clone())
}

pub(crate) fn analyser(json: &str) -> Result<Vue, serde_json::Error> {
    let liste: Liste = serde_json::from_str(json)?;
    let mut vue = Vue::default();
    for disque in liste.blockdevices.iter().filter(|b| b.genre == "disk" && b.size > 0) {
        let mut noeuds = Vec::new();
        tous(disque, &mut noeuds);
        let format = |n: &Brut, f: &str| n.fstype.as_deref() == Some(f);
        // La clé d'installation n'est ni à réparer ni à remplir. Le disque du Secours installé, lui, est le malade.
        let cle = est_support(disque) && !noeuds.iter().any(|n| format(n, "crypto_LUKS"));
        if cle {
            continue;
        }
        for n in noeuds {
            if format(n, "crypto_LUKS") {
                vue.volumes.push(Volume {
                    noyau: n.name.clone(),
                    disque: disque.name.clone(),
                    nom: nom(disque),
                    taille: disque.size,
                    clair: clair(n),
                });
            } else if est_externe(disque) && matches!(n.genre.as_str(), "disk" | "part") {
                // Des partitions de démarrage, en clair : personne n'y cherchera ses documents.
                if n.parttype.as_deref().is_some_and(|t| [ESP, DEMARRAGE].contains(&t)) {
                    continue;
                }
                let Some(f) = n.fstype.as_deref().filter(|f| FORMATS.contains(f)) else { continue };
                let etiquette = espaces(n.label.as_deref());
                let nom = if etiquette.is_empty() { nom(disque) } else { etiquette };
                vue.sorties.push(Sortie {
                    id: [Some(n.name.as_str()), n.uuid.as_deref(), disque.serial.as_deref()]
                        .map(Option::unwrap_or_default)
                        .join("|"),
                    noyau: n.name.clone(),
                    disque: disque.name.clone(),
                    nom,
                    format: f.to_owned(),
                    taille: n.size,
                });
            }
        }
    }
    // Le disque interne d'abord : c'est presque toujours lui.
    let externe = |v: &Volume| liste.blockdevices.iter().any(|b| b.name == v.disque && est_externe(b));
    vue.volumes.sort_by_key(externe);
    Ok(vue)
}

pub fn regarder() -> std::io::Result<Vue> {
    analyser(&crate::disque::lsblk()?).map_err(std::io::Error::other)
}

/// La clé de secours telle qu'elle a été posée : minuscules, par groupes de quatre. `None` si ce n'en est pas une.
pub fn cle_tapee(texte: &str) -> Option<String> {
    let lettres: Vec<char> =
        texte.chars().filter(char::is_ascii_alphanumeric).map(|c| c.to_ascii_lowercase()).collect();
    // `systemd-cryptenroll` n'écrit une clé qu'avec ces seize lettres, faciles à taper sur tous les claviers.
    let alphabet = lettres.iter().all(|c| "cbdefghijklnrtuv".contains(*c));
    let groupes: Vec<String> = lettres.chunks(4).map(|g| g.iter().collect()).collect();
    (lettres.len() == 32 && alphabet).then(|| groupes.join("-"))
}

/// Le nom recopié est-il celui du disque ? La même règle que l'installateur (INS-004).
pub fn nom_pareil(a: &str, b: &str) -> bool {
    Choix::nom_pareil(a, b)
}

#[cfg(test)]
mod essais {
    use super::*;

    const LSBLK: &str = r#"{"blockdevices":[
      {"name":"sda","type":"disk","size":64000000000,"start":null,"model":"Clé  ABIB","serial":"1","tran":"usb","rm":true,"ro":false,"hotplug":true,"fstype":"iso9660","label":"ABIB","parttype":null,"mountpoints":["/run/initramfs/live"],"pttype":"gpt"},
      {"name":"sdb","type":"disk","size":1000000000000,"start":null,"model":"My Passport","serial":"2","tran":"usb","rm":false,"ro":true,"hotplug":true,"fstype":null,"label":null,"parttype":null,"mountpoints":[null],"pttype":"gpt","children":[
        {"name":"sdb1","type":"part","size":999000000000,"start":2048,"model":null,"serial":null,"tran":null,"rm":false,"ro":true,"hotplug":true,"fstype":"exfat","label":"Photos","parttype":null,"mountpoints":[null],"pttype":"gpt"}]},
      {"name":"nvme0n1","type":"disk","size":256000000000,"start":null,"model":"Samsung SSD 980","serial":"3","tran":"nvme","rm":false,"ro":true,"hotplug":false,"fstype":null,"label":null,"parttype":null,"mountpoints":[null],"pttype":"gpt","children":[
        {"name":"nvme0n1p3","type":"part","size":250000000000,"start":6293504,"model":null,"serial":null,"tran":null,"rm":false,"ro":true,"hotplug":false,"fstype":"crypto_LUKS","label":null,"parttype":null,"mountpoints":[null],"pttype":"gpt","children":[
          {"name":"luks-1","type":"crypt","size":249000000000,"start":null,"model":null,"serial":null,"tran":null,"rm":false,"ro":true,"hotplug":false,"fstype":"btrfs","label":"abib","parttype":null,"mountpoints":["/sysroot","/"],"pttype":null}]}]}]}"#;

    #[test]
    fn un_disque_verrouille_en_lecture_seule_reste_visible() {
        let vue = analyser(LSBLK).unwrap();
        assert_eq!(vue.volumes.len(), 1);
        assert_eq!(vue.volumes[0].noyau, "nvme0n1p3");
        assert_eq!(vue.volumes[0].clair.as_deref(), Some("luks-1"));
    }

    #[test]
    fn la_cle_d_installation_n_est_pas_une_sortie() {
        let vue = analyser(LSBLK).unwrap();
        assert_eq!(vue.sorties.iter().map(|s| s.nom.as_str()).collect::<Vec<_>>(), ["Photos"]);
    }

    #[test]
    fn sec_002_le_disque_malade_ne_recoit_pas_sa_propre_copie() {
        let usb = r#"{"blockdevices":[{"name":"sdb","type":"disk","size":1000000000000,"start":null,"model":"USB","serial":"9",
          "tran":"usb","rm":false,"hotplug":true,"fstype":null,"label":null,"parttype":null,"mountpoints":[null],"pttype":"gpt","children":[
          {"name":"sdb1","type":"part","size":2000000000,"start":1,"model":null,"serial":null,"tran":null,"fstype":"ext4","label":null,
           "parttype":"bc13c2ff-59e6-4262-a352-b275fd6f7172","mountpoints":[null],"pttype":"gpt","uuid":"B"},
          {"name":"sdb2","type":"part","size":500000000000,"start":2,"model":null,"serial":null,"tran":null,"fstype":"crypto_LUKS",
           "label":null,"parttype":null,"mountpoints":[null],"pttype":"gpt"},
          {"name":"sdb3","type":"part","size":400000000000,"start":3,"model":null,"serial":null,"tran":null,"fstype":"exfat",
           "label":"Photos","parttype":null,"mountpoints":[null],"pttype":"gpt","uuid":"U-1"}]}]}"#;
        let vue = analyser(usb).unwrap();
        assert_eq!(vue.sorties.iter().map(|s| s.id.as_str()).collect::<Vec<_>>(), ["sdb3|U-1|9"]);
        assert!(vue.sorties_hors(&vue.volumes[0].disque).is_empty());
        assert_eq!(vue.sorties_hors("nvme0n1").len(), 1);
    }

    #[test]
    fn la_cle_de_secours_se_tape_comme_on_veut() {
        let posee = "cbde-fghi-jkln-rtuv-cbde-fghi-jkln-rtuv";
        assert_eq!(cle_tapee("CBDE FGHI JKLN RTUV CBDE FGHI JKLN RTUV").as_deref(), Some(posee));
        assert_eq!(cle_tapee("canard violon pluie"), None);
        assert_eq!(
            cle_tapee("papyrus vortex cupide colibri tuteur"),
            None,
            "trente-deux lettres, mais pas les siennes"
        );
    }
}
