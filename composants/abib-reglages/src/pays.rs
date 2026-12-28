// SPDX-License-Identifier: GPL-3.0-or-later
//! Le pays : dates, papier, mesures et monnaie, sans toucher à la langue ni au clavier (LNG-003, LNG-004).
use std::path::Path;

use abib_machine::{poser, preference};

/// Code, langue des formats en français, langue des formats en anglais, fuseau d'usage.
const PAYS: [(&str, &str, &str, &str); 14] = [
    ("sn", "fr_FR", "en_GB", "Africa/Dakar"),
    ("ci", "fr_FR", "en_GB", "Africa/Abidjan"),
    ("ml", "fr_FR", "en_GB", "Africa/Bamako"),
    ("bf", "fr_FR", "en_GB", "Africa/Ouagadougou"),
    ("bj", "fr_FR", "en_GB", "Africa/Porto-Novo"),
    ("tg", "fr_FR", "en_GB", "Africa/Lome"),
    ("ne", "fr_FR", "en_GB", "Africa/Niamey"),
    ("fr", "fr_FR", "en_GB", "Europe/Paris"),
    ("be", "fr_BE", "en_GB", "Europe/Brussels"),
    ("lu", "fr_LU", "en_GB", "Europe/Luxembourg"),
    ("ch", "fr_CH", "en_GB", "Europe/Zurich"),
    ("ca", "fr_CA", "en_CA", "America/Toronto"),
    ("gb", "fr_FR", "en_GB", "Europe/London"),
    ("us", "fr_CA", "en_US", "America/New_York"),
];

const ORIGINE: &str = "sn";
const BUREAU: &str =
    ".var/app/org.libreoffice.LibreOffice/config/libreoffice/4/user/registrymodifications.xcu";
const TETE: &str = "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<oor:items xmlns:oor=\"http://openoffice.org/2001/registry\" xmlns:xs=\"http://www.w3.org/2001/XMLSchema\" xmlns:xsi=\"http://www.w3.org/2001/XMLSchema-instance\">\n";
const PIED: &str = "</oor:items>";
const AVANT: &str = "<item oor:path=\"/org.openoffice.Setup/L10N\"><prop oor:name=\"ooSetupSystemLocale\" oor:op=\"fuse\"><value>";
const APRES: &str = "</value></prop></item>";

/// Le fuseau proposé avec ce pays. Il se change ensuite seul.
pub(crate) fn fuseau(pays: &str) -> &'static str {
    PAYS.iter().find(|p| p.0 == pays).map_or("Africa/Dakar", |p| p.3)
}

/// Les formats de la session. Seules des langues livrées avec le système et avec Flatpak : une seule inconnue
/// ferait retomber toute une application en anglais.
fn formats(pays: &str, francais: bool) -> [(&'static str, String); 4] {
    let (code, fr, en, _) = PAYS.iter().find(|p| p.0 == pays).copied().unwrap_or(PAYS[0]);
    let lettre = matches!(code, "us" | "ca");
    let monnaie = match code {
        "fr" | "be" | "lu" => "fr_FR",
        "ch" => "fr_CH",
        "ca" => "fr_CA",
        "gb" => "en_GB",
        "us" => "en_US",
        // glibc n'a pas de franc CFA en français. Aucun symbole vaut mieux qu'un euro faux.
        _ => "C",
    };
    [
        ("LC_TIME", if francais { fr } else { en }),
        ("LC_PAPER", if lettre { "en_US" } else { "fr_FR" }),
        ("LC_MEASUREMENT", if code == "us" { "en_US" } else { "fr_FR" }),
        ("LC_MONETARY", monnaie),
    ]
    .map(|(nom, valeur)| (nom, format!("{valeur}.UTF-8")))
}

/// `sn` devient `fr-SN` : les formats que LibreOffice connaît, franc CFA sans décimale compris.
fn bureautique(pays: &str) -> String {
    let langue = if matches!(pays, "gb" | "us") { "en" } else { "fr" };
    format!("{langue}-{}", pays.to_uppercase())
}

/// Le profil de LibreOffice avec ce pays. `None` : la personne y a choisi autre chose, on n'y touche pas.
fn accorder(profil: Option<&str>, notre: Option<&str>, voulu: &str) -> Option<String> {
    let ligne = format!("{AVANT}{voulu}{APRES}");
    let Some(profil) = profil else { return Some(format!("{TETE}{ligne}\n{PIED}\n")) };
    if !profil.contains("ooSetupSystemLocale") {
        return profil.contains(PIED).then(|| profil.replacen(PIED, &format!("{ligne}\n{PIED}"), 1));
    }
    let ancienne = format!("{AVANT}{}{APRES}", notre?);
    (notre? != voulu && profil.contains(&ancienne)).then(|| profil.replacen(&ancienne, &ligne, 1))
}

/// Avant que les applications s'ouvrent : LibreOffice réécrit son profil en se fermant.
fn regler_bureautique(maison: &Path, pays: &str) {
    const NOTRE: &str = "abib/pays-bureautique";
    let (chemin, voulu) = (maison.join(BUREAU), bureautique(pays));
    let profil = std::fs::read_to_string(&chemin).ok();
    if profil.is_none() && chemin.exists() {
        return;
    }
    let Some(neuf) = accorder(profil.as_deref(), preference(NOTRE).as_deref(), &voulu) else { return };
    let dossier = chemin.parent().map_or(Ok(()), std::fs::create_dir_all);
    if let Err(e) = dossier.and_then(|()| abib_etat::ecrire(&chemin, neuf.as_bytes())) {
        return eprintln!("pays, LibreOffice : {e}");
    }
    crate::noter("pays", poser(NOTRE, &voulu));
}

/// Écrit les formats pour `abib-session`, une ligne chacun.
pub(crate) fn preparer() {
    let pays = preference("abib/pays").filter(|p| PAYS.iter().any(|c| c.0 == p));
    let pays = pays.as_deref().unwrap_or(ORIGINE);
    let francais = !std::env::var("LANG").unwrap_or_default().starts_with("en");
    for (nom, valeur) in formats(pays, francais) {
        println!("{nom}={valeur}");
    }
    if let Some(maison) = std::env::var_os("HOME") {
        regler_bureautique(Path::new(&maison), pays);
    }
}

#[cfg(test)]
mod essais {
    use super::*;

    #[test]
    fn lng_s1_l_anglais_a_dakar_garde_lundi_a4_et_le_franc_cfa() {
        let vus = formats("sn", false).map(|(_, v)| v);
        assert_eq!(vus, ["en_GB.UTF-8", "fr_FR.UTF-8", "fr_FR.UTF-8", "C.UTF-8"]);
        assert_eq!((bureautique("sn").as_str(), fuseau("sn")), ("fr-SN", "Africa/Dakar"));
        assert_eq!(formats("us", false).map(|(_, v)| v), ["en_US.UTF-8"; 4]);
        assert_eq!(formats("inconnu", true), formats("sn", true));
    }

    #[test]
    fn lng_003_chaque_pays_se_choisit() {
        let crate::catalogue::Genre::Choix(offerts) =
            crate::catalogue::definition("pays").expect("présent").genre
        else {
            panic!("un choix")
        };
        assert_eq!(offerts, PAYS.map(|p| p.0));
        let fuseaux = crate::catalogue::FUSEAUX;
        for (code, _, _, fuseau) in PAYS {
            assert!(fuseaux.contains(&fuseau), "{code} : {fuseau}");
        }
    }

    #[test]
    fn un_choix_fait_dans_libreoffice_reste() {
        let neuf = accorder(None, None, "fr-SN").expect("créé");
        assert!(neuf.contains("<value>fr-SN</value>") && neuf.trim_end().ends_with(PIED));
        let change = accorder(Some(&neuf), Some("fr-SN"), "fr-FR").expect("suivi");
        assert!(change.contains("fr-FR") && !change.contains("fr-SN"));
        assert_eq!(accorder(Some(&neuf), Some("fr-SN"), "fr-SN"), None, "rien à changer");
        assert_eq!(accorder(Some(&change), Some("fr-SN"), "fr-CI"), None, "choisi par la personne");
        assert_eq!(accorder(Some("abîmé"), None, "fr-SN"), None);
        let autre = format!("{TETE}<item oor:path=\"/x\"/>\n{PIED}\n");
        let mis = accorder(Some(&autre), None, "fr-SN").expect("ajouté");
        assert!(mis.contains("/x") && mis.contains("fr-SN") && mis.matches(PIED).count() == 1);
    }
}
