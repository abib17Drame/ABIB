// SPDX-License-Identifier: GPL-3.0-or-later
//! Les quatre opérations dans la Recherche, sans rien exécuter ni demander à personne.

struct Lecteur<'a> {
    reste: &'a [u8],
    profondeur: u8,
}

impl Lecteur<'_> {
    fn prendre(&mut self, signes: &[u8]) -> Option<u8> {
        let premier = *self.reste.first()?;
        signes.contains(&premier).then(|| {
            self.reste = &self.reste[1..];
            premier
        })
    }

    fn somme(&mut self) -> Option<f64> {
        let mut total = self.produit()?;
        while let Some(signe) = self.prendre(b"+-") {
            let suivant = self.produit()?;
            total += if signe == b'+' { suivant } else { -suivant };
        }
        Some(total)
    }

    fn produit(&mut self) -> Option<f64> {
        let mut total = self.nombre()?;
        while let Some(signe) = self.prendre(b"*/") {
            let suivant = self.nombre()?;
            total = if signe == b'*' { total * suivant } else { total / suivant };
        }
        Some(total)
    }

    fn nombre(&mut self) -> Option<f64> {
        // Une suite de cent parenthèses ne doit pas vider la pile.
        self.profondeur = self.profondeur.checked_add(1).filter(|p| *p < 60)?;
        let valeur = if self.prendre(b"-").is_some() {
            -self.nombre()?
        } else if self.prendre(b"(").is_some() {
            let dedans = self.somme()?;
            self.prendre(b")")?;
            dedans
        } else {
            let fin = self
                .reste
                .iter()
                .position(|c| !(c.is_ascii_digit() || *c == b'.'))
                .unwrap_or(self.reste.len());
            let (chiffres, reste) = self.reste.split_at(fin);
            self.reste = reste;
            std::str::from_utf8(chiffres).ok()?.parse().ok()?
        };
        self.profondeur -= 1;
        Some(valeur)
    }
}

/// `None` si ce n'est pas un calcul, ou s'il n'a pas de résultat.
pub fn calculer(texte: &str, virgule: bool) -> Option<String> {
    let propre: String = texte
        .chars()
        .filter(|c| !c.is_whitespace())
        .map(|c| match c {
            ',' => '.',
            '×' | 'x' => '*',
            '÷' | ':' => '/',
            '−' => '-',
            c => c,
        })
        .collect();
    let operation = propre.char_indices().any(|(i, c)| i > 0 && "+-*/".contains(c));
    if !operation || !propre.is_ascii() {
        return None;
    }
    let mut lecteur = Lecteur { reste: propre.as_bytes(), profondeur: 0 };
    let valeur = lecteur.somme().filter(|v| v.is_finite() && lecteur.reste.is_empty())?;
    // Dix décimales, puis on retire les zéros : 0,1 + 0,2 donne 0,3.
    let ecrit = format!("{valeur:.10}");
    let ecrit = ecrit.trim_end_matches('0').trim_end_matches('.');
    let ecrit = if ecrit == "-0" { "0" } else { ecrit };
    Some(if virgule { ecrit.replace('.', ",") } else { ecrit.to_owned() })
}

#[cfg(test)]
mod essais {
    use super::*;

    #[test]
    fn les_calculs_justes_et_ceux_qui_n_en_sont_pas() {
        for (texte, attendu) in [
            ("12*7", Some("84")),
            ("0,1 + 0,2", Some("0,3")),
            ("2+3×4", Some("14")),
            ("(2+3)x4", Some("20")),
            ("-3-4", Some("-7")),
            ("7/2", Some("3,5")),
            ("1/0", None),
            ("2+", None),
            ("mars-avril", None),
            ("2026", None),
            ("-5", None),
            ("1..2+3", None),
        ] {
            assert_eq!(calculer(texte, true).as_deref(), attendu, "{texte}");
        }
        assert_eq!(calculer(&format!("1+{}1", "(".repeat(5000)), true), None);
    }
}
