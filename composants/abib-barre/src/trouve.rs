// SPDX-License-Identifier: GPL-3.0-or-later
//! Ce que la Recherche sait trouver en plus des applications : réglages, volets et calcul.
use crate::barre::{Mode, plier};
use crate::systeme::{Bascule, Curseur};
use crate::textes::TEXTES;
use crate::tiroir::Tiroir;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Trouve {
    Application(usize),
    /// Avec la valeur tapée : « lumière 40 ».
    Curseur(Curseur, Option<u8>),
    Bascule(Bascule),
    Volet(Mode),
    Verrou,
    /// Une page des Réglages : son rang dans `PAGES`.
    Page(usize),
    Calcul,
    Fenetre(usize),
    Fichier(usize),
    /// Ce que l'Assistant a compris de la phrase, à confirmer (ASS-004).
    Proposition,
    Web,
}

/// Le réglage et les mots par lesquels on le cherche, sans accent, dans les deux langues (REC-007).
const REGLAGES: &[(Trouve, &str)] = &[
    (
        Trouve::Curseur(Curseur::Lumiere, None),
        "lumiere luminosite ecran sombre clair brightness light display",
    ),
    (Trouve::Curseur(Curseur::Son, None), "son volume audio bruit fort haut-parleur sound speaker mute"),
    (Trouve::Bascule(Bascule::Wifi), "wi-fi wifi reseau internet connexion wireless network"),
    (Trouve::Bascule(Bascule::Bluetooth), "bluetooth casque ecouteurs sans-fil headset wireless"),
    (Trouve::Bascule(Bascule::Silence), "silence deranger avis notifications tranquille quiet disturb mute"),
    (Trouve::Bascule(Bascule::Nuit), "nuit sombre theme noir jour clair night dark mode"),
    (
        Trouve::Bascule(Bascule::Energie),
        "energie batterie economie puissance performance power battery saver",
    ),
    (Trouve::Bascule(Bascule::Calme), "mouvement animations bouger vertige motion reduce animation"),
    (Trouve::Volet(Mode::Reglages), "reglages rapides tiroir quick settings"),
    (Trouve::Volet(Mode::Agenda), "agenda calendrier date jour mois calendar today"),
    (
        Trouve::Volet(Mode::Arret),
        "eteindre redemarrer arreter veille quitter shut down restart sleep power off",
    ),
    (Trouve::Verrou, "verrouiller verrou bloquer partir lock leave"),
];

/// Le nom que la même chose porte sur un autre système (MIG-004). Sans accent, dans les deux langues.
const AILLEURS: &[(&str, &str)] = &[
    (
        "com.system76.cosmicstore",
        "boutique magasin installer logiciels programmes telecharger store shop install software download",
    ),
    (
        "com.system76.cosmicfiles",
        "finder explorateur de fichiers windows file explorer ce pc mon ordinateur this pc my computer",
    ),
    ("com.system76.cosmicedit", "bloc-notes bloc notes notepad textedit"),
    ("org.gnome.texteditor", "editeur bloc-notes bloc notes notepad textedit"),
    ("com.system76.cosmicterm", "invite de commandes command prompt cmd powershell"),
    ("org.mozilla.firefox", "edge chrome safari internet explorer navigateur browser"),
    ("org.libreoffice.libreoffice", "microsoft office"),
    ("org.libreoffice.libreoffice.writer", "microsoft word pages"),
    ("org.libreoffice.libreoffice.calc", "microsoft excel numbers tableur spreadsheet"),
    ("org.libreoffice.libreoffice.impress", "microsoft powerpoint keynote diaporama slides"),
    ("org.mozilla.thunderbird", "outlook mail courrier apple mail"),
    ("org.gnome.papers", "acrobat reader pdf apercu preview"),
    ("org.gnome.loupe", "photos visionneuse apercu preview"),
    ("org.gnome.showtime", "windows media player quicktime film video"),
    ("org.gnome.decibels", "windows media player itunes musique music"),
    ("org.gnome.snapshot", "photo booth webcam camera"),
    ("org.gnome.simplescan", "scanner numeriser telecopie image capture"),
];

pub fn noms_d_ailleurs(id: &str) -> &'static str {
    let id = id.to_lowercase();
    AILLEURS.iter().find(|(nom, _)| *nom == id).map_or("", |(_, mots)| *mots)
}

/// Une page des Réglages : ses mots d'ouverture, son nom, puis ce que l'on tape pour elle, noms d'ailleurs compris (MIG-004).
/// Sans accent, dans les deux langues. La phrase entière se cherche aussi : « desinstaller un programme ».
pub const PAGES: &[(&[&str], &str, &str)] = &[
    (
        &["applications"],
        "page-applications",
        "gestionnaire des taches applications actives processus task manager activity monitor moniteur activite \
         desinstaller retirer supprimer un programme programmes et fonctionnalites ajouter uninstall remove \
         autorisations permissions acces fermer figee bloquee force quit",
    ),
    (&["reseau"], "page-reseau", "internet wifi connexion centre reseau et partage ethernet network proxy"),
    (
        &["ecran"],
        "page-ecran",
        "resolution moniteur projecteur affichage parametres d'affichage display monitor",
    ),
    (&["son"], "page-son", "micro casque haut-parleurs melangeur sortie audio sound microphone output"),
    (
        &["imprimantes"],
        "page-imprimantes",
        "imprimer scanner peripheriques et imprimantes printer print scan",
    ),
    (
        &["clavier"],
        "page-clavier",
        "touches langue azerty qwerty souris pave keyboard language mouse touchpad",
    ),
    (&["energie"], "page-energie", "veille batterie alimentation options d'alimentation sleep power battery"),
    (
        &["apparence"],
        "page-apparence",
        "theme fond d'ecran couleurs personnaliser personnalisation wallpaper",
    ),
    (
        &["acces"],
        "page-acces",
        "handicap contraste loupe lecteur d'ecran texte grand narrateur accessibility zoom",
    ),
    (
        &["comptes"],
        "page-comptes",
        "utilisateur mot de passe invite session comptes d'utilisateurs user password",
    ),
    (
        &["stockage"],
        "page-stockage",
        "disque place espace sauvegarde historique restaurer time machine explorateur de stockage nettoyage de \
         disque backup storage restore ancien ordinateur reprendre migration",
    ),
    (&["avis"], "page-avis", "avis notifications alertes ne pas deranger silence alerts do not disturb"),
    (&["versions"], "page-versions", "mise a jour windows update version logicielle software upgrade"),
    (
        &["aide"],
        "page-aide",
        "probleme panne diagnostic depannage utilitaire de resolution support help troubleshoot",
    ),
    (
        &["machine"],
        "page-machine",
        "a propos infos systeme processeur memoire modele about this mac properties",
    ),
    (
        &["comptes"],
        "page-preter",
        "preter l'ordinateur la machine session invite a quelqu'un ami lend my computer guest borrow someone",
    ),
    (
        &["stockage"],
        "page-ejecter",
        "ejecter retirer enlever debrancher demonter en toute securite une cle usb disque externe carte sd \
         eject safely remove unplug drive stick",
    ),
    (
        &["reseau"],
        "page-vpn",
        "vpn tunnel wireguard openvpn reseau prive virtuel virtual private network tunnelblick",
    ),
    (&["aide", "lenteur"], "panne-lenteur", "mon ordinateur est lent rame lenteur slow computer laggy"),
    (&["aide", "pas-de-son"], "panne-son", "pas de son muet n'entends plus rien no sound silent"),
    (
        &["aide", "sans-internet"],
        "panne-internet",
        "pas d'internet sans connexion coupee no internet offline",
    ),
    (&["aide", "imprimante"], "panne-imprimante", "imprimante n'imprime pas bloquee printer not printing"),
    (
        &["aide", "ecran-externe"],
        "panne-ecran",
        "ecran externe noir projecteur ne marche pas external screen black",
    ),
];

impl Trouve {
    /// Stable tant que la liste vit : sert au lecteur d'écran.
    pub fn numero(self) -> usize {
        match self {
            Self::Application(i) => 100 + i,
            Self::Fenetre(i) => 100_000 + i,
            Self::Fichier(i) => 200_000 + i,
            Self::Page(i) => 1000 + i,
            Self::Proposition => 96,
            Self::Web => 97,
            Self::Calcul => 99,
            Self::Curseur(quoi, _) => usize::from(quoi == Curseur::Son),
            autre => REGLAGES.iter().position(|(t, _)| *t == autre).unwrap_or(98),
        }
    }
}

/// À une faute près : une lettre en trop, en moins, fausse, ou deux lettres inversées. Pas sur les mots courts.
pub fn presque(tape: &str, mot: &str) -> bool {
    let (a, b): (Vec<char>, Vec<char>) = (tape.chars().collect(), mot.chars().collect());
    if a.len() < 4 || a.len().abs_diff(b.len()) > 1 {
        return false;
    }
    let debut = a.iter().zip(&b).take_while(|(x, y)| x == y).count();
    let fin = |i: usize, j: usize| a.get(debut + i..) == b.get(debut + j..);
    let inversion = a.len() == b.len()
        && debut + 1 < a.len()
        && a[debut] == b[debut + 1]
        && a[debut + 1] == b[debut]
        && fin(2, 2);
    a == b
        || inversion
        || fin(1, 0) && debut < a.len()
        || fin(0, 1) && debut < b.len()
        || debut < a.len() && fin(1, 1)
}

/// Le nombre à la fin de la demande, puis ce qui précède : « son 30 % » donne « son » et 30.
fn valeur(demande: &str) -> (&str, Option<u8>) {
    let sans = demande.trim_end().trim_end_matches('%').trim_end();
    let mots = sans.trim_end_matches(|c: char| c.is_ascii_digit());
    match sans[mots.len()..].parse::<u16>() {
        Ok(n) if mots.ends_with(char::is_whitespace) => {
            (mots.trim_end(), Some(u8::try_from(n.min(100)).unwrap_or(100)))
        }
        _ => (demande, None),
    }
}

/// Note et réglage. La demande est déjà pliée.
pub fn reglages(demande: &str, tiroir: &Tiroir) -> Vec<(u8, Trouve)> {
    let (mots, nombre) = valeur(demande);
    let mots: Vec<&str> = mots.split_whitespace().collect();
    if mots.is_empty() {
        return Vec::new();
    }
    let present = |quoi: Trouve| match quoi {
        Trouve::Curseur(c, _) => tiroir.valeur(c).is_some(),
        Trouve::Bascule(b) => tiroir.bascules().contains(&b),
        _ => true,
    };
    REGLAGES
        .iter()
        .filter(|(quoi, _)| present(*quoi) && (nombre.is_none() || matches!(quoi, Trouve::Curseur(..))))
        .filter_map(|(quoi, synonymes)| {
            let trouve =
                |liste: &str| mots.iter().all(|m| liste.split_whitespace().any(|s| s.starts_with(m)));
            let note = if trouve(&plier(&nom(*quoi, tiroir))) { 3 } else { 2 * u8::from(trouve(synonymes)) };
            let quoi = if let Trouve::Curseur(c, _) = quoi { Trouve::Curseur(*c, nombre) } else { *quoi };
            (note > 0).then_some((note, quoi))
        })
        .collect()
}

/// Les pages dont le nom ou les mots contiennent chaque mot tapé.
pub fn pages(demande: &str) -> Vec<(u8, Trouve)> {
    let mots: Vec<&str> = demande.split_whitespace().filter(|m| !VIDES.contains(m)).collect();
    // Une lettre seule ramènerait tous les Réglages.
    if mots.iter().all(|m| m.chars().count() < 3) {
        return Vec::new();
    }
    let tous = |liste: &str| {
        let decoupe = |c: char| c.is_whitespace() || c == '\'';
        mots.iter().all(|m| liste.split(decoupe).any(|s| s.starts_with(m)))
    };
    let une = |(i, (_, cle, ailleurs)): (usize, &(&[&str], &str, &str))| {
        let nom = plier(&crate::services::textes().dire(cle, &[]));
        let note = if tous(&nom) { 3 } else { 2 * u8::from(tous(ailleurs)) };
        (note > 0).then_some((note, Trouve::Page(i)))
    };
    PAGES.iter().enumerate().filter_map(une).collect()
}

/// Les petits mots d'une phrase ne décident de rien.
const VIDES: &[&str] =
    &["un", "une", "le", "la", "les", "de", "des", "du", "mon", "ma", "mes", "a", "the", "my", "is"];

/// Vide pour une application ou un calcul : la Barre connaît leur nom.
pub fn nom(quoi: Trouve, tiroir: &Tiroir) -> String {
    let t = &*TEXTES;
    match quoi {
        Trouve::Curseur(Curseur::Lumiere, _) => t.lumiere.to_owned(),
        Trouve::Curseur(Curseur::Son, _) => t.son.to_owned(),
        Trouve::Bascule(Bascule::Wifi) => t.wifi.to_owned(),
        Trouve::Bascule(quoi) => tiroir.mots(quoi).0,
        Trouve::Volet(Mode::Agenda) => t.agenda.to_owned(),
        Trouve::Volet(Mode::Arret) => t.arret.to_owned(),
        Trouve::Volet(_) => t.rapides.to_owned(),
        Trouve::Verrou => t.verrouiller.to_owned(),
        Trouve::Web => t.web.to_owned(),
        Trouve::Page(i) => {
            PAGES.get(i).map(|(_, cle, _)| crate::services::textes().dire(cle, &[])).unwrap_or_default()
        }
        Trouve::Application(_)
        | Trouve::Calcul
        | Trouve::Fenetre(_)
        | Trouve::Fichier(_)
        | Trouve::Proposition => String::new(),
    }
}

/// La nature en toutes lettres, et la valeur quand il y en a une.
pub fn nature(quoi: Trouve, tiroir: &Tiroir) -> String {
    let t = &*TEXTES;
    match quoi {
        Trouve::Application(_) => t.application.to_owned(),
        Trouve::Fenetre(_) => t.fenetre.to_owned(),
        Trouve::Fichier(_) | Trouve::Proposition => String::new(),
        Trouve::Web => format!("{} →", t.sort),
        Trouve::Calcul => t.calcul.to_owned(),
        Trouve::Page(_) => t.reglage.to_owned(),
        Trouve::Volet(_) | Trouve::Verrou => t.action.to_owned(),
        Trouve::Bascule(quoi) => format!("{}, {}", t.reglage, tiroir.mots(quoi).1),
        Trouve::Curseur(quoi, voulue) => {
            let avant = tiroir.valeur(quoi).unwrap_or(0);
            voulue.map_or_else(
                || format!("{}, {avant}\u{a0}%", t.reglage),
                |voulue| format!("{avant}\u{a0}% → {voulue}\u{a0}%"),
            )
        }
    }
}

#[cfg(test)]
mod essais {
    use super::*;

    /// Les raccourcis d'ailleurs, lus dans le fichier livré (MIG-005).
    #[test]
    fn mig_s2_les_vieux_raccourcis_sont_livres() {
        let livres = include_str!("../../../image/etapes/raccourcis.ron");
        for attendu in [
            r#"(modifiers: [Ctrl, Shift], key: "Escape"): Spawn("/usr/libexec/abib-reglages applications")"#,
            r#"(modifiers: [Ctrl, Alt], key: "Delete"): System(LogOut)"#,
            r#"(modifiers: [Alt], key: "F4"): Close"#,
            r#"(modifiers: [Alt], key: "Tab"): System(WindowSwitcher)"#,
        ] {
            assert!(livres.contains(attendu), "{attendu}");
        }
    }
    use crate::systeme::Systeme;

    fn tiroir() -> Tiroir {
        let mut t = Tiroir::nouveau(chrono::NaiveDate::default(), |_| 100.0);
        t.systeme = Systeme { lumiere: Some(80), son: Some((30, false)), ..Systeme::default() };
        t
    }

    #[test]
    fn une_faute_passe_deux_non() {
        for tape in ["terminal", "terminl", "termminal", "terminak", "termianl", "erminal"] {
            assert!(presque(tape, "terminal"), "{tape}");
        }
        for tape in ["tirmunal", "ter", "termi", "fichiers"] {
            assert!(!presque(tape, "terminal"), "{tape}");
        }
    }

    #[test]
    fn un_reglage_se_change_depuis_la_liste() {
        let t = tiroir();
        assert_eq!(reglages("luminosite 40", &t)[0].1, Trouve::Curseur(Curseur::Lumiere, Some(40)));
        assert_eq!(reglages("volume 300 %", &t)[0].1, Trouve::Curseur(Curseur::Son, Some(100)));
        assert_eq!(nature(Trouve::Curseur(Curseur::Son, Some(50)), &t), "30\u{a0}% → 50\u{a0}%");
        assert!(reglages("wifi", &t).is_empty(), "cette machine n'a pas de Wi-Fi");
        assert!(reglages("40", &t).is_empty());
    }

    #[test]
    fn les_noms_d_ailleurs_menent_a_la_bonne_page() {
        for (tape, page) in [
            ("gestionnaire des taches", "page-applications"),
            ("desinstaller un programme", "page-applications"),
            ("uninstall", "page-applications"),
            ("windows update", "page-versions"),
            ("mon ordinateur est lent", "panne-lenteur"),
            ("time machine", "page-stockage"),
            ("preter", "page-preter"),
            ("lend my computer", "page-preter"),
            ("ejecter la cle", "page-ejecter"),
            ("retirer en toute securite", "page-ejecter"),
            ("vpn", "page-vpn"),
        ] {
            let trouvees = pages(tape);
            let Some((_, Trouve::Page(i))) = trouvees.first() else { panic!("{tape} : rien") };
            assert_eq!(PAGES[*i].1, page, "{tape}");
        }
        assert!(pages("a").is_empty() && pages("le").is_empty());
        for (_, cle, mots) in PAGES {
            assert_eq!(plier(mots), *mots, "{cle} : sans accent ni capitale");
        }
    }

    #[test]
    fn chaque_reglage_a_trois_synonymes_et_un_numero_a_lui() {
        let mut numeros: Vec<_> = REGLAGES.iter().map(|(t, _)| t.numero()).collect();
        numeros.sort_unstable();
        numeros.dedup();
        assert_eq!(numeros.len(), REGLAGES.len());
        for (quoi, mots) in REGLAGES {
            assert!(mots.split_whitespace().count() >= 3, "{quoi:?}");
            assert_eq!(plier(mots), *mots, "{quoi:?} : sans accent ni capitale");
        }
    }
}
