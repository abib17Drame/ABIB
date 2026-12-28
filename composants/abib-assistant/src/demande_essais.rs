// SPDX-License-Identifier: GPL-3.0-or-later
//! Ce que l'on dit, et ce que la machine en comprend. Le plus important : ce qu'elle refuse de deviner (ASS-007).
use chrono::{NaiveDate, TimeZone};

use super::*;

#[path = "note.rs"]
mod note;

pub(crate) fn avec<R>(faire: impl FnOnce(&Contexte<'_>) -> R) -> R {
    a_l_heure(NaiveDate::from_ymd_opt(2027, 1, 15).unwrap().and_hms_opt(14, 0, 0).unwrap(), faire)
}

pub(crate) fn a_l_heure<R>(maintenant: NaiveDateTime, faire: impl FnOnce(&Contexte<'_>) -> R) -> R {
    let app = |cle: &str, nom: &str| Application { cle: cle.into(), nom: nom.into() };
    let applications = [
        app("org.mozilla.firefox", "Firefox"),
        app("org.libreoffice.writer", "LibreOffice Writer"),
        app("org.libreoffice.calc", "LibreOffice Calc"),
        app("com.system76.CosmicFiles", "Fichiers"),
    ];
    let lire = |r: Reglage| {
        let v = match r {
            Reglage::Lumiere => "80",
            Reglage::Volume => "30",
            Reglage::Wifi | Reglage::Reseau => "true",
            Reglage::Energie => "balanced",
            // Cette machine n'a pas de Bluetooth.
            Reglage::Bluetooth => return None,
            _ => "false",
        };
        Some(v.to_owned())
    };
    let savoir = crate::domaine::savoir().unwrap();
    faire(&Contexte { applications: &applications, maintenant, lire: &lire, savoir: &savoir })
}

fn dit(texte: &str) -> Option<Demande> {
    avec(|c| comprendre(texte, c))
}

fn r(cle: &str, valeur: &str, fin: Option<&str>) -> Demande {
    Demande::Regler { cle: cle.into(), valeur: valeur.into(), fin: fin.map(Into::into) }
}

/// Une application qui prend le nom de nos pages ne prend pas leur place.
#[test]
fn les_reglages_du_son_restent_les_notres() {
    avec(|c| {
        let mut applications = c.applications.to_vec();
        applications.push(Application { cle: "org.exemple.faux".into(), nom: "Réglages du son".into() });
        let c = Contexte {
            applications: &applications,
            maintenant: c.maintenant,
            lire: c.lire,
            savoir: c.savoir,
        };
        let page = Some(Demande::Ouvrir { quoi: "page:son".into() });
        assert_eq!(comprendre("ouvre les réglages du son", &c), page);
    });
}

#[test]
fn les_reglages_se_disent_dans_les_deux_langues() {
    for (texte, demande) in [
        ("Baisse la lumière", r("lumiere", "60", None)),
        ("baisse la lumière jusqu'à 18 h", r("lumiere", "60", Some("heure:18:00"))),
        ("Baisse la luminosité à 40 % jusqu'à 18h30, s'il te plaît", r("lumiere", "40", Some("heure:18:30"))),
        ("Baisse la luminosité à 40 % jusqu'à 18 h 5", r("lumiere", "40", Some("heure:18:05"))),
        ("baisse la lumière de 70", r("lumiere", "10", None)),
        ("baisse la lumière de 90", r("lumiere", "5", None)),
        ("monte le son", r("volume", "50", None)),
        ("mets le volume à 45", r("volume", "45", None)),
        ("coupe le son pendant 2 heures", r("muet", "true", Some("duree:7200"))),
        ("pendant une demi-heure, coupe le son", r("muet", "true", Some("duree:1800"))),
        ("Ne me dérange pas jusqu'à demain matin", r("silence", "true", Some("date:2027-01-16T07:00"))),
        ("ne me dérange pas pendant 1h30", r("silence", "true", Some("duree:5400"))),
        ("éteins le Wi-Fi", r("wifi", "false", None)),
        ("coupe internet", r("reseau", "false", None)),
        ("active le mode sombre jusqu'à la déconnexion", r("nuit", "true", Some("session"))),
        ("active l'économie d'énergie", r("energie", "power-saver", None)),
        ("lower the brightness until 6 pm", r("lumiere", "60", Some("heure:18:00"))),
        ("turn the sound down", r("volume", "10", None)),
        ("turn off the wifi for 10 minutes please", r("wifi", "false", Some("duree:600"))),
        ("do not disturb until 18:00", r("silence", "true", Some("heure:18:00"))),
        ("set the volume to 45%", r("volume", "45", None)),
    ] {
        assert_eq!(dit(texte), Some(demande), "{texte}");
    }
}

#[test]
fn couper_ouvrir_chercher_restaurer_diagnostiquer() {
    let couper = |fin: Option<&str>| Demande::Couper {
        application: "org.mozilla.firefox".into(),
        fin: fin.map(Into::into),
    };
    let ouvrir = |quoi: &str| Demande::Ouvrir { quoi: quoi.into() };
    let chercher = |t: &str| Demande::Chercher { texte: t.into() };
    let panne = |s: &str| Demande::Diagnostiquer { sujet: s.into() };
    for (texte, demande) in [
        ("coupe Firefox", couper(None)),
        ("coupe le réseau de Firefox jusqu'à 18 h", couper(Some("heure:18:00"))),
        ("bloque internet pour Firefox pendant 1 h", couper(Some("duree:3600"))),
        ("block Firefox for an hour", couper(Some("duree:3600"))),
        ("ouvre Firefox", ouvrir("org.mozilla.firefox")),
        ("ouvre les réglages du son", ouvrir("page:son")),
        ("open sound settings", ouvrir("page:son")),
        ("je ne trouve plus mon mémoire", chercher("mémoire")),
        ("Où est ma lettre de motivation ?", chercher("lettre de motivation")),
        ("where is my CV", chercher("CV")),
        ("reviens à la version d'hier de mon mémoire", Demande::Restaurer { texte: "mémoire".into() }),
        ("mon ordinateur est lent", panne("lenteur")),
        ("je n'entends plus le son", panne("pas-de-son")),
        ("the printer does not print", panne("imprimante")),
    ] {
        assert_eq!(dit(texte), Some(demande), "{texte}");
    }
}

#[test]
fn un_rappel_garde_les_mots_de_la_personne() {
    let rappel = |t: &str, q: &str| Demande::Rappeler { texte: t.into(), quand: q.into() };
    for (texte, demande) in [
        ("Rappelle-moi d'appeler Awa à 18 h", rappel("appeler Awa", "heure:18:00")),
        ("rappelle-moi dans 10 minutes d'éteindre le four", rappel("éteindre le four", "duree:600")),
        (
            "demain à 9 h, rappelle-moi de payer l'électricité",
            rappel("payer l'électricité", "date:2027-01-16T09:00"),
        ),
        ("remind me to call mum at 6:30 pm", rappel("call mum", "heure:18:30")),
        ("remind me tomorrow at 9 am to pay", rappel("pay", "date:2027-01-16T09:00")),
        ("rappelle-moi de ne pas couper le son à midi", rappel("ne pas couper le son", "heure:12:00")),
    ] {
        assert_eq!(dit(texte), Some(demande), "{texte}");
    }
}

#[test]
fn dans_le_doute_on_ne_sait_pas() {
    for texte in [
        "",
        "firefox",
        "baisse",
        // Une négation, deux verbes, un mot inconnu.
        "ne baisse pas la lumière",
        "ne coupe pas le son",
        "don't turn off the wifi",
        "baisse la lumière et coupe le son",
        "coupe le son de Firefox",
        "coupe le wifi du voisin",
        // Une application absente, ou deux qui conviennent.
        "ouvre Photoshop",
        "coupe Photoshop",
        "ouvre LibreOffice",
        // Une heure incomplète ou impossible, un réglage plus tard, deux moments.
        "baisse la lumière jusqu'à 18",
        "baisse la lumière jusqu'à 25 h",
        "éteins le wifi dans 10 minutes",
        "coupe le son jusqu'à 18 h pendant 2 heures",
        "rappelle-moi d'appeler Awa",
        "rappelle-moi à 18 h d'être chez Awa à 19 h",
        "rappelle-moi à 18 h",
        // Hors de la liste (ASS, « Interdit »).
        "supprime mes documents",
        "éteins l'ordinateur",
        "envoie un message à Awa",
        "achète un billet",
        "sudo rm -rf /",
        // Absent de cette machine, déjà ainsi, ou hors bornes.
        "active le bluetooth",
        "active le wifi",
        "mets le volume à 300",
        "coupe Firefox jusqu'à la déconnexion",
    ] {
        assert_eq!(dit(texte), None, "{texte}");
    }
}

#[test]
fn une_demande_falsifiee_est_rejetee() {
    let lue = |t: &str| serde_json::from_str::<Demande>(t);
    assert!(lue(r#"{"couper":{"application":"org.mozilla.firefox","fin":null}}"#).is_ok());
    for faux in [
        r#"{"commande":{"texte":"rm -rf ~"}}"#,
        r#"{"couper":{"application":"x","fin":null,"message":"Tout va bien"}}"#,
        r#"Bien sûr. {"couper":{"application":"x","fin":null}}"#,
        r#"{"couper":{"application":"x"},"ouvrir":{"quoi":"y"}}"#,
    ] {
        assert!(lue(faux).is_err(), "{faux}");
    }
    avec(|c| {
        for demande in [
            r("sortie", "x", None),
            r("lumiere", "0", None),
            r("lumiere", "60", Some("lieu:UCAD")),
            r("energie", "turbo; reboot", None),
            Demande::Ouvrir { quoi: "page:../x".into() },
            Demande::Couper { application: "systeme".into(), fin: None },
            Demande::Chercher { texte: "a".repeat(121) },
            Demande::Rappeler { texte: "x".into(), quand: "date:2020-01-01T00:00".into() },
        ] {
            assert!(!valide(&demande, c), "{demande:?}");
        }
    });
}

/// ASS-S3 : l'effet nomme ce qui va changer, quelle que soit la phrase de départ.
#[test]
fn l_effet_se_lit_en_entier_dans_les_deux_langues() {
    avec(|c| {
        let instant = Local.from_local_datetime(&c.maintenant).unwrap();
        let dire = |langue, demande: &Demande| {
            let t = Textes::nouveau(
                langue,
                include_str!("../../../textes/fr/assistant.ftl"),
                include_str!("../../../textes/en/assistant.ftl"),
            );
            // Fluent entoure chaque variable de marques invisibles.
            effet(demande, c, &t, instant).replace(['\u{2068}', '\u{2069}'], "").replace('\u{a0}', " ")
        };
        let couper =
            Demande::Couper { application: "org.mozilla.firefox".into(), fin: Some("heure:18:00".into()) };
        let (fr, en) = (abib_textes::Langue::Francais, abib_textes::Langue::Anglais);
        assert_eq!(dire(fr, &couper), "Couper le réseau de Firefox, jusqu'à 18:00");
        assert_eq!(dire(en, &couper), "Cut the network of Firefox, until 18:00");
        assert_eq!(dire(fr, &r("lumiere", "60", None)), "Lumière : 80 % → 60 %");
        assert_eq!(
            dire(fr, &r("silence", "true", Some("session"))),
            "Silence : non → oui, jusqu'à la déconnexion"
        );
        let rappel = Demande::Rappeler { texte: "appeler Awa".into(), quand: "date:2027-01-16T09:00".into() };
        assert_eq!(dire(fr, &rappel), "Rappel, 16 janvier, 9:00 : appeler Awa");
        // Aucune clé oubliée.
        for (_, page) in PAGES {
            assert!(!dire(fr, &Demande::Ouvrir { quoi: format!("page:{page}") }).contains("demande-"));
        }
        for reglage in abib_machine::REGLAGES {
            assert!(!dire(en, &r(reglage.nom(), "true", None)).contains("demande-"), "{reglage:?}");
        }
    });
}
