// SPDX-License-Identifier: GPL-3.0-or-later
//! Ce que l'accueil et l'installateur demandent de la même façon.
use abib_textes::Textes;
use abib_widgets::{Controle, Ligne, Page};

use crate::catalogue::{Genre, definition};

/// Celles qu'un clavier mal réglé rate (ACC-004).
const LETTRES: [char; 3] = ['é', 'ç', 'œ'];

pub(crate) fn valeurs(id: &str) -> &'static [&'static str] {
    match definition(id).map(|d| d.genre) {
        Some(Genre::Choix(valeurs)) => valeurs,
        _ => &[],
    }
}

/// L'essai du clavier et le choix de sa disposition. `quoi` : le champ, puis le choix.
pub(crate) fn clavier<Q>(page: &mut Page<Q>, t: &Textes, essai: &str, ici: &str, quoi: (Q, Q)) {
    page.titre(&t.dire("clavier-titre", &[]));
    page.champ(&t.dire("clavier-champ", &[]), essai, "", false, quoi.0);
    let reste: Vec<String> = LETTRES.iter().filter(|c| !essai.contains(**c)).map(char::to_string).collect();
    if reste.is_empty() {
        page.texte(&t.dire("clavier-bon", &[]));
    } else if essai.is_empty() {
        page.note(&t.dire("clavier-aide", &[]));
    } else {
        page.note(&t.dire("clavier-reste", &[("lettres", reste.join(" ").into())]));
    }
    let valeurs = valeurs("clavier");
    let noms = valeurs.iter().map(|v| t.dire(&format!("clavier-{v}"), &[])).collect();
    let rang = valeurs.iter().position(|v| *v == ici);
    page.ligne(Ligne::nouvelle(t.dire("clavier-choix", &[]), Controle::Choix(noms, rang), quoi.1));
}
