// SPDX-License-Identifier: GPL-3.0-or-later
//! Quelle application ouvre un fichier.
//!
//! Sans rien de plus, une application installée ce matin prend la place de celle d'hier si son nom vient avant dans
//! l'alphabet. ABIB note qui ouvre quoi, derrière les choix de la personne : rien d'autre ne change (APP-005).
//! Un fichier que rien n'ouvre propose jusqu'à trois applications libres (APP-007).
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::Command;

/// Notre propre entrée : elle ne compte jamais comme une application.
const NOUS: &str = "io.github.abib17drame.Abib.Ouvrir";
const D_ORIGINE: &str = "/usr/share/abib/applications-par-defaut";

/// Des fichiers, et les applications libres qui les ouvrent, par identifiant Flathub.
#[derive(Debug)]
pub(crate) struct Genre {
    /// La clé de son nom : « une image ».
    pub(crate) cle: &'static str,
    types: &'static [&'static str],
    pub(crate) choix: &'static [(&'static str, &'static str)],
}

pub(crate) const GENRES: [Genre; 12] = [
    Genre {
        cle: "genre-image",
        types: &[
            "image/png",
            "image/jpeg",
            "image/gif",
            "image/webp",
            "image/avif",
            "image/heif",
            "image/bmp",
            "image/tiff",
        ],
        choix: &[("Loupe", "org.gnome.Loupe"), ("GIMP", "org.gimp.GIMP"), ("Krita", "org.kde.krita")],
    },
    Genre {
        cle: "genre-dessin",
        types: &["image/svg+xml", "image/x-xcf", "image/vnd.adobe.photoshop", "application/postscript"],
        choix: &[
            ("Inkscape", "org.inkscape.Inkscape"),
            ("GIMP", "org.gimp.GIMP"),
            ("Krita", "org.kde.krita"),
        ],
    },
    Genre {
        cle: "genre-video",
        types: &[
            "video/mp4",
            "video/webm",
            "video/x-matroska",
            "video/quicktime",
            "video/vnd.avi",
            "video/x-msvideo",
            "video/mpeg",
            "video/x-ms-wmv",
            "video/x-flv",
        ],
        choix: &[("VLC", "org.videolan.VLC"), ("Showtime", "org.gnome.Showtime"), ("mpv", "io.mpv.Mpv")],
    },
    Genre {
        cle: "genre-son",
        types: &[
            "audio/mpeg",
            "audio/flac",
            "audio/ogg",
            "audio/mp4",
            "audio/vnd.wave",
            "audio/x-wav",
            "audio/x-vorbis+ogg",
            "audio/x-opus+ogg",
            "audio/x-ms-wma",
        ],
        choix: &[
            ("Decibels", "org.gnome.Decibels"),
            ("VLC", "org.videolan.VLC"),
            ("Audacity", "org.audacityteam.Audacity"),
        ],
    },
    Genre {
        cle: "genre-pdf",
        types: &["application/pdf", "image/vnd.djvu"],
        choix: &[
            ("Papers", "org.gnome.Papers"),
            ("Okular", "org.kde.okular"),
            ("Xournal++", "com.github.xournalpp.xournalpp"),
        ],
    },
    Genre {
        cle: "genre-bureautique",
        types: &[
            "application/vnd.oasis.opendocument.text",
            "application/vnd.oasis.opendocument.spreadsheet",
            "application/vnd.oasis.opendocument.presentation",
            "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
            "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
            "application/vnd.openxmlformats-officedocument.presentationml.presentation",
            "application/msword",
            "application/vnd.ms-excel",
            "application/vnd.ms-powerpoint",
            "application/rtf",
        ],
        choix: &[
            ("LibreOffice", "org.libreoffice.LibreOffice"),
            ("ONLYOFFICE", "org.onlyoffice.desktopeditors"),
        ],
    },
    Genre {
        cle: "genre-livre",
        types: &[
            "application/epub+zip",
            "application/x-mobipocket-ebook",
            "application/vnd.comicbook+zip",
            "application/vnd.comicbook-rar",
        ],
        choix: &[
            ("Foliate", "com.github.johnfactotum.Foliate"),
            ("Calibre", "com.calibre_ebook.calibre"),
            ("Okular", "org.kde.okular"),
        ],
    },
    Genre {
        cle: "genre-texte",
        types: &["text/plain"],
        choix: &[
            ("GNOME Text Editor", "org.gnome.TextEditor"),
            ("Kate", "org.kde.kate"),
            ("LibreOffice", "org.libreoffice.LibreOffice"),
        ],
    },
    Genre {
        cle: "genre-archive",
        types: &["application/vnd.rar", "application/x-7z-compressed", "application/x-cd-image"],
        choix: &[
            ("File Roller", "org.gnome.FileRoller"),
            ("Ark", "org.kde.ark"),
            ("PeaZip", "io.github.peazip.PeaZip"),
        ],
    },
    Genre {
        cle: "genre-volume",
        types: &["model/stl", "model/obj", "model/3mf", "application/x-blender", "image/vnd.dxf"],
        choix: &[
            ("Blender", "org.blender.Blender"),
            ("FreeCAD", "org.freecad.FreeCAD"),
            ("PrusaSlicer", "com.prusa3d.PrusaSlicer"),
        ],
    },
    Genre {
        cle: "genre-torrent",
        types: &["application/x-bittorrent"],
        choix: &[
            ("Fragments", "de.haeckerfelix.Fragments"),
            ("Transmission", "com.transmissionbt.Transmission"),
            ("qBittorrent", "org.qbittorrent.qBittorrent"),
        ],
    },
    Genre {
        cle: "genre-courrier",
        types: &["message/rfc822", "text/calendar"],
        choix: &[
            ("Thunderbird", "org.mozilla.thunderbird"),
            ("Evolution", "org.gnome.Evolution"),
            ("Geary", "org.gnome.Geary"),
        ],
    },
];

/// Le genre d'un type. Une image d'un format rare reste une image.
pub(crate) fn genre(type_: &str) -> Option<&'static Genre> {
    let exact = GENRES.iter().find(|g| g.types.contains(&type_));
    exact.or_else(|| {
        let famille = match type_.split_once('/')? {
            ("image", _) => "genre-image",
            ("video", _) => "genre-video",
            ("audio", _) => "genre-son",
            ("text", _) => "genre-texte",
            ("model", _) => "genre-volume",
            _ => return None,
        };
        GENRES.iter().find(|g| g.cle == famille)
    })
}

/// Le type d'un fichier, lu par GLib comme le fait Fichiers.
pub(crate) fn type_de(fichier: &Path) -> Option<String> {
    let lu = Command::new("/usr/bin/gio")
        .args(["info", "-a", "standard::content-type", "--"])
        .arg(fichier)
        .env("LC_ALL", "C.UTF-8")
        .output()
        .ok()?;
    let texte = String::from_utf8_lossy(&lu.stdout).into_owned();
    texte.lines().find_map(|l| l.trim().strip_prefix("standard::content-type: ")).map(str::to_owned)
}

/// Les applications de chaque type, par ordre alphabétique : celui du système quand personne n'a choisi.
type Installees = BTreeMap<String, BTreeSet<String>>;
type Tenues = BTreeMap<String, String>;

fn simple(mot: &str) -> bool {
    !mot.is_empty() && mot.chars().all(|c| c.is_ascii_alphanumeric() || "-_.+/".contains(c))
}

fn dossiers() -> Vec<PathBuf> {
    let donnees = std::env::var("XDG_DATA_DIRS").unwrap_or_else(|_| "/usr/local/share:/usr/share".into());
    let maison = PathBuf::from(std::env::var_os("HOME").unwrap_or_default());
    let siennes =
        std::env::var_os("XDG_DATA_HOME").map_or_else(|| maison.join(".local/share"), PathBuf::from);
    let flatpak = [siennes.join("flatpak/exports/share"), PathBuf::from("/var/lib/flatpak/exports/share")];
    let systeme = donnees.split(':').map(PathBuf::from).collect::<Vec<_>>();
    [siennes].into_iter().chain(systeme).chain(flatpak).map(|d| d.join("applications")).collect()
}

/// Le premier dossier qui a une application l'emporte : c'est la règle de freedesktop.
fn installees(dossiers: &[PathBuf]) -> Installees {
    let (mut vues, mut toutes) = (BTreeSet::from([NOUS.to_owned()]), Installees::new());
    for entree in dossiers.iter().filter_map(|d| std::fs::read_dir(d).ok()).flatten().flatten() {
        let chemin = entree.path();
        let id = chemin.file_stem().unwrap_or_default().to_string_lossy().into_owned();
        if chemin.extension().is_none_or(|e| e != "desktop") || !simple(&id) || !vues.insert(id.clone()) {
            continue;
        }
        let texte = std::fs::read_to_string(&chemin).unwrap_or_default();
        let entree = texte.split("\n[Desktop Action").next().unwrap_or_default();
        if entree.lines().any(|l| l == "Hidden=true") {
            continue;
        }
        let types = entree.lines().find_map(|l| l.strip_prefix("MimeType=")).unwrap_or_default();
        for type_ in types.split(';').map(str::trim).filter(|t| simple(t)) {
            toutes.entry(type_.to_owned()).or_default().insert(id.clone());
        }
    }
    toutes
}

fn paires(texte: &str, entre: char) -> Tenues {
    let utiles = texte.lines().filter(|l| !l.starts_with(['#', '[']));
    let une = |l: &str| l.split_once(entre).map(|(t, id)| (t.to_owned(), id.trim().to_owned()));
    utiles.filter_map(une).collect()
}

/// Celle d'origine, sinon celle d'hier, sinon la première. Une nouvelle venue ne gagne que ce que rien n'ouvrait.
fn tenir(installees: &Installees, origine: &Tenues, hier: &Tenues) -> Tenues {
    let choisir = |(type_, ids): (&String, &BTreeSet<String>)| {
        let connue = |t: &Tenues| t.get(type_).filter(|id| ids.contains(*id)).cloned();
        let id = connue(origine).or_else(|| connue(hier)).or_else(|| ids.first().cloned())?;
        Some((type_.clone(), id))
    };
    installees.iter().filter_map(choisir).collect()
}

fn liste() -> PathBuf {
    // Le même dossier que `abib-session` met en tête de XDG_DATA_DIRS.
    let maison = PathBuf::from(std::env::var_os("HOME").unwrap_or_default());
    maison.join(".local/state/abib/partage/applications/mimeapps.list")
}

fn lire_liste(chemin: &Path) -> Tenues {
    let mut tenues = paires(&std::fs::read_to_string(chemin).unwrap_or_default(), '=');
    for id in tenues.values_mut() {
        *id = id.trim_end_matches(".desktop").to_owned();
    }
    tenues
}

/// Lancé à l'ouverture de la session, et dès que les applications installées changent.
pub(crate) fn garder() {
    let chemin = liste();
    let origine = paires(&std::fs::read_to_string(D_ORIGINE).unwrap_or_default(), ' ');
    let hier = lire_liste(&chemin);
    let tenues = tenir(&installees(&dossiers()), &origine, &hier);
    if tenues == hier {
        return;
    }
    let mut texte = String::from(
        "# Écrit par ABIB. Tes choix, dans ~/.config, passent devant.\n[Default Applications]\n",
    );
    for (type_, id) in &tenues {
        texte.push_str(&format!("{type_}={id}.desktop\n"));
    }
    if let Err(e) = abib_etat::ecrire(&chemin, texte.as_bytes()) {
        eprintln!("applications par défaut : {e}");
    }
}

/// Une application vient d'être installée, ou s'ouvre par un type voisin : le fichier lui est donné. Vrai si c'est fait.
pub(crate) fn donner(fichier: &Path) -> bool {
    let Some(type_) = type_de(fichier) else { return false };
    garder();
    let Some(id) = lire_liste(&liste()).remove(&type_) else { return false };
    let entree = dossiers().into_iter().map(|d| d.join(format!("{id}.desktop"))).find(|c| c.is_file());
    entree.is_some_and(|entree| {
        let etat = Command::new("/usr/bin/gio").arg("launch").arg(entree).arg(fichier).status();
        etat.is_ok_and(|e| e.success())
    })
}

#[cfg(test)]
mod essais {
    use super::*;

    fn t(paires: &[(&str, &str)]) -> Tenues {
        paires.iter().map(|(a, b)| ((*a).to_owned(), (*b).to_owned())).collect()
    }

    fn i(paires: &[(&str, &[&str])]) -> Installees {
        paires.iter().map(|(t, l)| ((*t).to_owned(), l.iter().map(|a| (*a).to_owned()).collect())).collect()
    }

    #[test]
    fn app_005_une_nouvelle_application_ne_prend_la_place_de_personne() {
        let hier = tenir(&i(&[("image/png", &["org.kde.krita"])]), &Tenues::new(), &Tenues::new());
        // « art.Aa » vient avant dans l'alphabet, et sait aussi ouvrir ce que rien n'ouvrait.
        let apres = i(&[("image/png", &["art.Aa", "org.kde.krita"]), ("image/x-aa", &["art.Aa"])]);
        let ce_jour = tenir(&apres, &Tenues::new(), &hier);
        assert_eq!(ce_jour, t(&[("image/png", "org.kde.krita"), ("image/x-aa", "art.Aa")]));
        // Retirée, elle laisse sa place à celle qui reste.
        let sans = i(&[("image/png", &["art.Aa"])]);
        assert_eq!(tenir(&sans, &Tenues::new(), &ce_jour), t(&[("image/png", "art.Aa")]));
    }

    #[test]
    fn app_005_l_ordre_d_installation_ne_donne_pas_les_pdf_a_libreoffice() {
        let origine = t(&[("application/pdf", "org.gnome.Papers")]);
        let hier = tenir(
            &i(&[("application/pdf", &["org.libreoffice.LibreOffice.draw"])]),
            &origine,
            &Tenues::new(),
        );
        let deux = i(&[("application/pdf", &["org.gnome.Papers", "org.libreoffice.LibreOffice.draw"])]);
        assert_eq!(tenir(&deux, &origine, &hier), t(&[("application/pdf", "org.gnome.Papers")]));
    }

    #[test]
    fn les_entrees_du_bureau_se_lisent() {
        let racine = std::env::temp_dir().join(format!("abib-entrees-{}", std::process::id()));
        std::fs::create_dir_all(&racine).unwrap();
        let ecrire = |nom: &str, corps: &str| std::fs::write(racine.join(nom), corps).unwrap();
        ecrire(
            "a.B.desktop",
            "[Desktop Entry]\nMimeType=image/png;mauvais type;\n[Desktop Action x]\nMimeType=a/b;\n",
        );
        ecrire("a.C.desktop", "[Desktop Entry]\nHidden=true\nMimeType=image/png;\n");
        ecrire(&format!("{NOUS}.desktop"), "[Desktop Entry]\nMimeType=image/png;\n");
        assert_eq!(installees(std::slice::from_ref(&racine)), i(&[("image/png", &["a.B"])]));
        std::fs::remove_dir_all(&racine).unwrap();
    }

    #[test]
    fn app_007_chaque_type_annonce_a_ses_choix() {
        let entree = include_str!(
            "../../../image/racine/usr/share/applications/io.github.abib17drame.Abib.Ouvrir.desktop"
        );
        let annonces = entree.lines().find_map(|l| l.strip_prefix("MimeType=")).unwrap();
        let annonces: BTreeSet<&str> = annonces.split(';').filter(|t| !t.is_empty()).collect();
        let connus: BTreeSet<&str> =
            GENRES.iter().flat_map(|g| g.types).copied().chain(["application/octet-stream"]).collect();
        assert_eq!(annonces, connus);
        assert!(GENRES.iter().all(|g| (2..=3).contains(&g.choix.len())));
        assert_eq!(genre("image/x-canon-cr2").map(|g| g.cle), Some("genre-image"));
        assert!(genre("application/octet-stream").is_none());
    }
}
