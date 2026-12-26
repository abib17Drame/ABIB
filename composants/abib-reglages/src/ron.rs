// SPDX-License-Identifier: GPL-3.0-or-later
//! Lire et changer un seul champ d'un fichier de COSMIC, sans toucher aux autres. Sans lecture ni écriture.

/// L'étendue de la valeur de `nom` : après les deux-points, jusqu'à la virgule du même niveau.
fn etendue(texte: &str, nom: &str) -> Option<(usize, usize)> {
    let mut depart = 0;
    loop {
        let trouve = depart + texte.get(depart..)?.find(nom)?;
        let apres = trouve + nom.len();
        depart = apres;
        let isole = |c: Option<char>| c.is_none_or(|c| !c.is_alphanumeric() && c != '_');
        let avant = texte.get(..trouve)?.chars().next_back();
        let reste = texte.get(apres..)?;
        let suite = reste.trim_start();
        if !isole(avant) || !suite.starts_with(':') {
            continue;
        }
        let debut = apres + (reste.len() - suite.len()) + 1;
        let valeur = texte.get(debut..)?;
        let debut = debut + (valeur.len() - valeur.trim_start().len());
        let (mut niveau, mut chaine) = (0_i32, false);
        for (i, c) in texte.get(debut..)?.char_indices() {
            match c {
                '"' => chaine = !chaine,
                _ if chaine => {}
                '(' | '[' | '{' => niveau += 1,
                ')' | ']' | '}' if niveau == 0 => return Some((debut, debut + i)),
                ')' | ']' | '}' => niveau -= 1,
                ',' if niveau == 0 => return Some((debut, debut + i)),
                _ => {}
            }
        }
        return Some((debut, texte.len()));
    }
}

pub(crate) fn lire(texte: &str, nom: &str) -> Option<String> {
    let (a, b) = etendue(texte, nom)?;
    let valeur = texte.get(a..b)?.trim();
    let nu = valeur.strip_prefix("Some(").and_then(|v| v.strip_suffix(')')).unwrap_or(valeur);
    Some(nu.trim_matches('"').to_owned())
}

/// `None` si le champ manque : l'appelant repart alors du texte d'origine.
pub(crate) fn changer(texte: &str, nom: &str, valeur: &str) -> Option<String> {
    let (a, b) = etendue(texte, nom)?;
    let ancienne = texte.get(a..b)?.trim();
    // Une option l'est aussi quand elle vaut `None`.
    let optionnelle = ancienne.starts_with("Some(") || ancienne == "None";
    let valeur = if ancienne.contains('"') { format!("\"{valeur}\"") } else { valeur.to_owned() };
    let valeur = if optionnelle { format!("Some({valeur})") } else { valeur };
    Some(format!("{}{valeur}{}", texte.get(..a)?, texte.get(b..)?))
}

#[cfg(test)]
mod essais {
    use super::*;

    const CLAVIER: &str = "(\n    rules: \"\",\n    layout: \"fr\",\n    variant: \"oss, latin9\",\n    options: None,\n    repeat_delay: 600,\n)";

    #[test]
    fn un_champ_change_et_les_autres_restent() {
        assert_eq!(lire(CLAVIER, "layout").as_deref(), Some("fr"));
        assert_eq!(lire(CLAVIER, "variant").as_deref(), Some("oss, latin9"));
        assert_eq!(lire(CLAVIER, "delay"), None);
        let neuf = changer(CLAVIER, "layout", "us").expect("présent");
        assert_eq!(neuf, CLAVIER.replace("\"fr\"", "\"us\""));
        let pave = "(state: Enabled, tap_config: Some((enabled: true, drag: true)), scroll_config: Some((method: None, natural_scroll: Some(true))))";
        assert_eq!(lire(pave, "enabled").as_deref(), Some("true"));
        let neuf = changer(pave, "natural_scroll", "false").expect("présent");
        assert_eq!(neuf, pave.replace("natural_scroll: Some(true)", "natural_scroll: Some(false)"));
        assert_eq!(changer(pave, "absent", "1"), None);
    }

    #[test]
    fn un_fichier_tronque_ne_fait_pas_tomber() {
        for n in 0..CLAVIER.len() {
            let coupe = CLAVIER.get(..n).unwrap_or_default();
            let _ = (lire(coupe, "layout"), changer(coupe, "variant", "x"));
        }
    }
}
