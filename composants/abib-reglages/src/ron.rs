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
        let (mut niveau, mut chaine, mut echappe) = (0_i32, false, false);
        for (i, c) in texte.get(debut..)?.char_indices() {
            match c {
                _ if echappe => echappe = false,
                '\\' if chaine => echappe = true,
                '"' => chaine = !chaine,
                _ if chaine => {}
                '(' | '[' | '{' => niveau += 1,
                ')' | ']' | '}' if niveau == 0 => return Some((debut, debut + i)),
                ')' | ']' | '}' => niveau -= 1,
                ',' if niveau == 0 => return Some((debut, debut + i)),
                _ => {}
            }
        }
        // Sans fin reconnue, tout ce qui suit passerait pour la valeur, et serait remplacé avec elle.
        return None;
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

    /// Un guillemet échappé ne ferme rien, et une fin introuvable ne se devine pas : les voisins restent.
    #[test]
    fn un_champ_mal_borne_ne_prend_pas_ses_voisins() {
        let echappe = r#"(nom: "a\"b", autre: true)"#;
        assert_eq!(changer(echappe, "nom", "c").as_deref(), Some(r#"(nom: "c", autre: true)"#));
        assert_eq!(changer(r#"(nom: "a, autre: true)"#, "nom", "c"), None);
    }

    #[test]
    fn un_fichier_tronque_ne_fait_pas_tomber() {
        for n in 0..CLAVIER.len() {
            let coupe = CLAVIER.get(..n).unwrap_or_default();
            let _ = (lire(coupe, "layout"), changer(coupe, "variant", "x"));
        }
    }
}
