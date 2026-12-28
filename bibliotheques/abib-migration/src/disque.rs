// SPDX-License-Identifier: MPL-2.0
//! Ouvrir un ancien disque par udisks2, en lecture seule. Le noyau garantit qu'on n'y écrit pas (MIG-002).
use std::collections::HashMap;
use std::path::PathBuf;

use zbus::{ObjectPath, OwnedObjectPath, OwnedVariant, Variant};

const SERVICE: &str = "org.freedesktop.UDisks2";
const VOLUME: &str = "org.freedesktop.UDisks2.Filesystem";
const COFFRE: &str = "org.freedesktop.UDisks2.Encrypted";
const BLOC: &str = "org.freedesktop.UDisks2.Block";

type Interfaces = HashMap<String, HashMap<String, OwnedVariant>>;

/// Un volume que l'on peut proposer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Volume {
    pub objet: String,
    pub nom: String,
    pub taille: u64,
    /// `ntfs`, `apfs`, `BitLocker`…
    pub format: String,
    /// Demande la clé de récupération.
    pub chiffre: bool,
}

/// Ouvre les disques. À garder le temps de l'import.
#[derive(Debug)]
pub struct Disques(zbus::Connection);

impl Disques {
    pub fn ouvrir() -> zbus::Result<Self> {
        zbus::block_on(
            zbus::connection::Builder::system().method_timeout(std::time::Duration::from_secs(120)).build(),
        )
        .map(Self)
    }

    /// Les volumes qui peuvent porter un ancien système. Celui d'ABIB est écarté : udisks le dit « système ».
    pub fn volumes(&self) -> zbus::Result<Vec<Volume>> {
        let demande = self.0.call_method(
            Some(SERVICE),
            "/org/freedesktop/UDisks2",
            Some("org.freedesktop.DBus.ObjectManager"),
            "GetManagedObjects",
            &(),
        );
        let objets: HashMap<OwnedObjectPath, Interfaces> = zbus::block_on(demande)?.body().deserialize()?;
        let mut volumes: Vec<Volume> = objets.iter().filter_map(|(o, i)| volume(o.as_str(), i)).collect();
        volumes.sort_by(|a, b| b.taille.cmp(&a.taille).then_with(|| a.objet.cmp(&b.objet)));
        Ok(volumes)
    }

    /// Ouvre un volume BitLocker avec sa clé de récupération, en lecture seule. Rend le volume clair.
    /// La clé passe par le bus privé de udisks, jamais par une ligne de commande.
    pub fn deverrouiller(&self, volume: &Volume, cle: &str) -> zbus::Result<String> {
        let arguments = (cle, HashMap::from([("read-only", Variant::from(true))]));
        let objet = ObjectPath::try_from(volume.objet.as_str())?;
        let demande = self.0.call_method(Some(SERVICE), &objet, Some(COFFRE), "Unlock", &arguments);
        let clair: OwnedObjectPath = zbus::block_on(demande)?.body().deserialize()?;
        Ok(clair.as_str().to_owned())
    }

    /// Monte en lecture seule. Un volume déjà ouvert en écriture est d'abord fermé.
    pub fn monter(&self, objet: &str) -> zbus::Result<PathBuf> {
        let chemin = ObjectPath::try_from(objet)?;
        let vide: HashMap<&str, Variant<'_>> = HashMap::new();
        #[expect(clippy::let_underscore_must_use, reason = "il n'était pas monté : c'est l'état voulu")]
        let _ = zbus::block_on(self.0.call_method(Some(SERVICE), &chemin, Some(VOLUME), "Unmount", &(vide,)));
        // « ro » ne suffit pas : après un arrêt brutal, ces formats rejouent leur journal, donc écrivent sur l'ancien
        // disque. Les deux derniers mots sont permis par image/racine/etc/udisks2/mount_options.conf.
        let options = match self.format(&chemin)?.as_str() {
            "ext4" => "ro,noload",
            "xfs" => "ro,norecovery",
            "btrfs" => "ro,rescue=nologreplay",
            _ => "ro",
        };
        let arguments = (HashMap::from([("options", Variant::from(options))]),);
        let demande = self.0.call_method(Some(SERVICE), &chemin, Some(VOLUME), "Mount", &arguments);
        let point: String = zbus::block_on(demande)?.body().deserialize()?;
        Ok(PathBuf::from(point))
    }

    fn format(&self, objet: &ObjectPath<'_>) -> zbus::Result<String> {
        let lire = self.0.call_method(
            Some(SERVICE),
            objet,
            Some("org.freedesktop.DBus.Properties"),
            "Get",
            &(BLOC, "IdType"),
        );
        let lu: OwnedVariant = zbus::block_on(lire)?.body().deserialize()?;
        Ok(<&str>::try_from(&*lu).unwrap_or_default().to_owned())
    }

    pub fn demonter(&self, objet: &str) -> zbus::Result<()> {
        let chemin = ObjectPath::try_from(objet)?;
        let vide: HashMap<&str, Variant<'_>> = HashMap::new();
        zbus::block_on(self.0.call_method(Some(SERVICE), &chemin, Some(VOLUME), "Unmount", &(vide,)))
            .map(drop)
    }
}

fn volume(objet: &str, interfaces: &Interfaces) -> Option<Volume> {
    let bloc = interfaces.get(BLOC)?;
    let mot =
        |cle: &str| bloc.get(cle).and_then(|v| <&str>::try_from(&**v).ok()).unwrap_or_default().to_owned();
    let vrai = |cle: &str| bloc.get(cle).and_then(|v| bool::try_from(&**v).ok()).unwrap_or(false);
    let (format, chiffre) = (mot("IdType"), interfaces.contains_key(COFFRE));
    let connu = ["ntfs", "exfat", "vfat", "apfs", "hfsplus", "ext4", "btrfs", "xfs", "BitLocker"]
        .contains(&format.as_str());
    let utile = (chiffre || interfaces.contains_key(VOLUME)) && !vrai("HintSystem") && !vrai("HintIgnore");
    (connu && utile).then(|| Volume {
        objet: objet.to_owned(),
        nom: mot("IdLabel"),
        taille: bloc.get("Size").and_then(|v| u64::try_from(&**v).ok()).unwrap_or(0),
        format,
        chiffre,
    })
}
