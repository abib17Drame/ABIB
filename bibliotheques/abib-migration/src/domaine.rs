// SPDX-License-Identifier: MPL-2.0
//! Reconnaître un ancien compte et nommer ce que l'on copie. Aucun accès au disque.

/// Ce que l'on reprend. Le nom d'arrivée vient des dossiers du compte (`xdg-user-dirs`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Genre {
    Bureau,
    Documents,
    Images,
    Musique,
    Telechargements,
    Videos,
}

impl Genre {
    /// Sur le disque, le nom est anglais même dans un Windows ou un macOS français. Linux traduit.
    pub fn reconnaitre(dossier: &str) -> Option<Self> {
        Some(match dossier.to_lowercase().as_str() {
            "desktop" | "bureau" => Self::Bureau,
            "documents" | "my documents" | "mes documents" => Self::Documents,
            "pictures" | "images" | "my pictures" => Self::Images,
            "music" | "musique" | "my music" => Self::Musique,
            "downloads" | "téléchargements" => Self::Telechargements,
            "videos" | "vidéos" | "movies" | "my videos" => Self::Videos,
            _ => return None,
        })
    }

    /// La clé de `user-dirs.dirs`.
    pub const fn cle(self) -> &'static str {
        match self {
            Self::Bureau => "XDG_DESKTOP_DIR",
            Self::Documents => "XDG_DOCUMENTS_DIR",
            Self::Images => "XDG_PICTURES_DIR",
            Self::Musique => "XDG_MUSIC_DIR",
            Self::Telechargements => "XDG_DOWNLOAD_DIR",
            Self::Videos => "XDG_VIDEOS_DIR",
        }
    }
}

/// `Users/Public`, `Users/Default` et les comptes de service ne sont à personne.
pub(crate) fn est_un_compte(nom: &str) -> bool {
    const AUTRES: [&str; 8] = [
        "public",
        "default",
        "default user",
        "all users",
        "defaultapppool",
        "shared",
        "guest",
        "wdagutilityaccount",
    ];
    !nom.starts_with('.') && !AUTRES.contains(&nom.to_lowercase().as_str())
}

/// Fichiers d'affichage que Windows et macOS recréent seuls. Ils sont comptés à part, pas oubliés en silence.
pub(crate) fn est_technique(nom: &str) -> bool {
    ["desktop.ini", "thumbs.db", ".ds_store", ".localized"].contains(&nom.to_lowercase().as_str())
}

/// Un fichier resté dans le nuage : une taille, mais aucun octet sur le disque. Le lire donnerait des zéros.
/// NTFS range les fichiers de moins d'un Ko dans sa table, sans bloc non plus : eux se lisent.
pub(crate) const fn en_ligne(taille: u64, blocs: u64) -> bool {
    taille > 4096 && blocs == 0
}

/// Un nom tient sur 255 octets ici, contre 255 lettres sous Windows : « é » en prend deux.
const NOM_MAX: usize = 255;

/// Le nom d'arrivée de rang `numero`, à la bonne longueur. Le début et l'extension restent.
pub(crate) fn nom_de_rang(nom: &str, numero: u32) -> String {
    let entier = if numero == 1 { nom.to_owned() } else { numeroter(nom, numero) };
    let trop = entier.len().saturating_sub(NOM_MAX);
    if trop == 0 {
        return entier;
    }
    let (base, extension) =
        nom.rfind('.').filter(|i| *i > 0 && nom.len() - i <= 16).map_or((nom, ""), |i| nom.split_at(i));
    let mut garde = base.len().saturating_sub(trop);
    while !base.is_char_boundary(garde) {
        garde -= 1;
    }
    let court = format!("{}{extension}", base.get(..garde).unwrap_or_default());
    if numero == 1 { court } else { numeroter(&court, numero) }
}

/// Le périphérique `/dev/…` qui porte `chemin`, d'après `mountinfo`.
pub(crate) fn peripherique(mountinfo: &str, chemin: &str) -> Option<String> {
    let mut meilleur: Option<(usize, String)> = None;
    for ligne in mountinfo.lines() {
        let Some((gauche, droite)) = ligne.split_once(" - ") else { continue };
        let Some(point) = gauche.split(' ').nth(4).map(sans_echappement) else { continue };
        if porte(&point, chemin) && meilleur.as_ref().is_none_or(|(n, _)| point.len() >= *n) {
            meilleur = Some((point.len(), droite.split(' ').nth(1).unwrap_or_default().to_owned()));
        }
    }
    meilleur.map(|(_, source)| source).filter(|s| s.starts_with("/dev/"))
}

fn sans_echappement(point: &str) -> String {
    point.replace("\\040", " ").replace("\\011", "\t").replace("\\134", "\\")
}

fn porte(point: &str, chemin: &str) -> bool {
    let point = point.trim_end_matches('/');
    chemin == point || chemin.strip_prefix(point).is_some_and(|r| r.starts_with('/'))
}

/// « mémoire.docx » devient « mémoire (2).docx ». L'extension garde l'application qui l'ouvre.
pub(crate) fn numeroter(nom: &str, numero: u32) -> String {
    match nom.rfind('.').filter(|i| *i > 0).and_then(|i| nom.split_at_checked(i)) {
        Some((base, extension)) => format!("{base} ({numero}){extension}"),
        None => format!("{nom} ({numero})"),
    }
}

/// Les formats venus de Windows, tels que le noyau les nomme. `fuseblk` : NTFS par ntfs-3g.
fn de_windows(format: &str) -> bool {
    ["exfat", "vfat", "msdos", "ntfs", "ntfs3", "fuseblk"].contains(&format)
}

/// Le nom que ce format accepte. Le même s'il convient déjà (FIC-010).
pub(crate) fn nom_accepte(format: &str, nom: &str) -> String {
    if !de_windows(format) {
        return nom.to_owned();
    }
    let signe = |c: char| if c.is_control() || r#"<>:"/\|?*"#.contains(c) { '-' } else { c };
    let propre: String = nom.chars().map(signe).collect();
    // Un point ou une espace à la fin disparaît sans un mot.
    let bout = propre.trim_end_matches(['.', ' ']);
    if bout.is_empty() { "-".to_owned() } else { bout.to_owned() }
}

/// FAT32 s'arrête un octet avant 4 Gio.
pub(crate) fn trop_gros(format: &str, taille: u64) -> bool {
    ["vfat", "msdos"].contains(&format) && taille > u64::from(u32::MAX)
}

/// Le format du montage le plus proche.
pub(crate) fn format_de(mountinfo: &str, chemin: &str) -> Option<String> {
    let mut meilleur: Option<(usize, &str)> = None;
    for ligne in mountinfo.lines() {
        let Some((gauche, droite)) = ligne.split_once(" - ") else { continue };
        let Some(point) = gauche.split(' ').nth(4) else { continue };
        let point = point.replace("\\040", " ").replace("\\011", "\t").replace("\\134", "\\");
        let point = point.trim_end_matches('/');
        let porte =
            chemin == point || chemin.strip_prefix(point).is_some_and(|r| r.is_empty() || r.starts_with('/'));
        if porte && meilleur.is_none_or(|(n, _)| point.len() >= n) {
            meilleur = Some((point.len(), droite.split(' ').next().unwrap_or_default()));
        }
    }
    meilleur.map(|(_, f)| f.to_owned())
}

/// Le point de montage qui porte `chemin` refuse-t-il l'écriture ? `None` : point introuvable.
pub(crate) fn lecture_seule(mountinfo: &str, chemin: &str) -> Option<bool> {
    let mut meilleur: Option<(usize, bool)> = None;
    for ligne in mountinfo.lines() {
        // identifiant, parent, périphérique, racine, point, options… « - » type, source, options du volume
        let Some((gauche, droite)) = ligne.split_once(" - ") else { continue };
        let mut champs = gauche.split(' ').skip(4);
        let (Some(point), Some(options)) = (champs.next(), champs.next()) else { continue };
        let point = sans_echappement(point);
        let ferme = |o: &str| o.split(',').any(|m| m == "ro");
        // Le dernier montage au même endroit cache les précédents.
        if porte(&point, chemin) && meilleur.is_none_or(|(n, _)| point.len() >= n) {
            meilleur = Some((point.len(), ferme(options) || droite.rsplit(' ').next().is_some_and(ferme)));
        }
    }
    meilleur.map(|(_, ferme)| ferme)
}

#[cfg(test)]
mod essais {
    use super::*;

    #[test]
    fn les_comptes_et_les_dossiers_se_reconnaissent() {
        assert!(est_un_compte("Awa") && !est_un_compte("Public") && !est_un_compte("Default User"));
        assert_eq!(Genre::reconnaitre("DESKTOP"), Some(Genre::Bureau));
        assert_eq!(Genre::reconnaitre("Téléchargements"), Some(Genre::Telechargements));
        assert_eq!(Genre::reconnaitre("AppData"), None);
        assert!(en_ligne(2_000_000, 0) && !en_ligne(300, 0) && !en_ligne(2_000_000, 8));
    }

    #[test]
    fn un_nom_pris_garde_son_extension() {
        assert_eq!(numeroter("mémoire.docx", 2), "mémoire (2).docx");
        assert_eq!(numeroter("LISEZMOI", 3), "LISEZMOI (3)");
        assert_eq!(numeroter(".profil", 2), ".profil (2)");
    }

    #[test]
    fn un_nom_trop_long_se_raccourcit_sans_perdre_son_extension() {
        let long = format!("{}.docx", "é".repeat(200));
        for numero in [1, 2, 11] {
            let court = nom_de_rang(&long, numero);
            assert!(court.len() <= NOM_MAX && court.len() > 245, "{}", court.len());
            assert!(court.starts_with("ééé") && court.ends_with(".docx"));
        }
        assert_ne!(nom_de_rang(&long, 2), nom_de_rang(&long, 3));
        assert_eq!(nom_de_rang("a.txt", 1), "a.txt");
        assert_eq!(nom_de_rang(&"x".repeat(255), 2).len(), NOM_MAX);
        assert!(nom_de_rang(&format!("a.{}", "b".repeat(300)), 1).len() <= NOM_MAX);
    }

    #[test]
    fn le_peripherique_vient_du_montage() {
        let t = "1 0 8:1 / / rw - btrfs /dev/a rw\n2 1 8:2 / /media/Mon\\040disque ro - ntfs3 /dev/b rw\n3 1 0:9 / /tmp rw - tmpfs tmpfs rw";
        assert_eq!(peripherique(t, "/media/Mon disque/Users").as_deref(), Some("/dev/b"));
        assert_eq!(peripherique(t, "/tmp/x"), None);
    }

    #[test]
    fn fic_010_un_nom_refuse_par_la_cle_se_voit_avant() {
        assert_eq!(nom_accepte("exfat", "Réunion 12:30 ?.odt"), "Réunion 12-30 -.odt");
        assert_eq!(nom_accepte("vfat", "Etc..."), "Etc");
        assert_eq!(nom_accepte("ntfs3", "..."), "-");
        assert_eq!(nom_accepte("btrfs", "Réunion 12:30 ?.odt"), "Réunion 12:30 ?.odt");
        assert!(trop_gros("vfat", 5_000_000_000) && !trop_gros("exfat", 5_000_000_000));
        let t = "1 0 8:1 / / rw - btrfs /dev/a rw\n2 1 8:2 / /run/media/awa/MA\\040CLE rw - exfat /dev/b rw";
        assert_eq!(format_de(t, "/run/media/awa/MA CLE/Photos").as_deref(), Some("exfat"));
        assert_eq!(format_de(t, "/home/awa").as_deref(), Some("btrfs"));
    }

    #[test]
    fn le_montage_le_plus_proche_decide() {
        let t = "1 0 8:1 / / rw,relatime - btrfs /dev/a rw\n\
                 2 1 8:2 / /run/media/awa/Mon\\040disque ro,nosuid - ntfs3 /dev/b rw\n\
                 3 1 8:3 / /run/media/awa/Autre rw - ntfs3 /dev/c rw";
        assert_eq!(lecture_seule(t, "/run/media/awa/Mon disque/Users"), Some(true));
        assert_eq!(lecture_seule(t, "/run/media/awa/Mon disque 2"), Some(false));
        assert_eq!(lecture_seule(t, "/run/media/awa/Autre/Users"), Some(false));
        assert_eq!(lecture_seule("", "/x"), None);
        let dessus = format!("{t}\n4 3 8:3 / /run/media/awa/Autre ro - ntfs3 /dev/c rw");
        assert_eq!(lecture_seule(&dessus, "/run/media/awa/Autre"), Some(true));
    }
}
