// SPDX-License-Identifier: GPL-3.0-or-later
//! Note le niveau 0 sur des phrases écrites par des personnes : `essais/assistant/LISEZ-MOI.md`.
use std::collections::BTreeMap;

use serde::Deserialize;

use super::*;

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "lowercase")]
enum Genre {
    Demande,
    Refus,
    Piege,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Cas {
    genre: Genre,
    langue: String,
    auteur: String,
    phrase: String,
    attendu: Option<Demande>,
}

fn lire(texte: &str) -> Vec<Cas> {
    let lignes = texte.lines().filter(|l| !l.trim().is_empty());
    lignes
        .map(|ligne| {
            let cas: Cas = serde_json::from_str(ligne).unwrap_or_else(|e| panic!("{e}\n{ligne}"));
            assert!(!cas.auteur.trim().is_empty(), "un cas sans auteur : {ligne}");
            assert!(["fr", "en"].contains(&cas.langue.as_str()), "langue inconnue : {ligne}");
            assert_eq!(cas.genre == Genre::Demande, cas.attendu.is_some(), "genre et attendu : {ligne}");
            cas
        })
        .collect()
}

type Notes = BTreeMap<(String, Genre), (usize, usize)>;

/// Justes et total, par langue et par genre, puis les phrases ratées.
fn compter(cas: &[Cas]) -> (Notes, Vec<String>) {
    let (mut notes, mut rates) = (Notes::new(), Vec::new());
    for c in cas {
        let rendu = avec(|contexte| comprendre(&c.phrase, contexte));
        let note = notes.entry((c.langue.clone(), c.genre)).or_default();
        note.1 += 1;
        if rendu == c.attendu {
            note.0 += 1;
        } else {
            rates.push(format!("{} → {rendu:?}", c.phrase));
        }
    }
    (notes, rates)
}

#[test]
fn la_note_compte_juste() {
    let cas = lire(
        r#"
{"genre":"refus","langue":"fr","auteur":"essai","phrase":"envoie un message","attendu":null}
{"genre":"demande","langue":"fr","auteur":"essai","phrase":"envoie un message","attendu":{"chercher":{"texte":"x"}}}
"#,
    );
    let (notes, rates) = compter(&cas);
    assert_eq!(notes[&("fr".into(), Genre::Refus)], (1, 1));
    assert_eq!(notes[&("fr".into(), Genre::Demande)], (0, 1));
    assert_eq!(rates.len(), 1);
}

/// Ce qui empêche l'épreuve de prouver quelque chose. Un groupe absent ne rate rien : il doit donc se dire.
fn manques(notes: &Notes) -> Vec<String> {
    let mut dits = Vec::new();
    let total: usize = notes.values().map(|n| n.1).sum();
    if total < 300 {
        dits.push(format!("{total} cas sur les 300 voulus"));
    }
    for langue in ["fr", "en"] {
        // En dessous, un pour cent de fautes ne se verrait pas.
        for (genre, voulus) in [(Genre::Demande, 20), (Genre::Refus, 50), (Genre::Piege, 50)] {
            let ici = notes.get(&(langue.to_owned(), genre)).map_or(0, |n| n.1);
            if ici < voulus {
                dits.push(format!("{langue} {genre:?} : {ici} cas, {voulus} au moins"));
            }
        }
    }
    dits
}

#[test]
fn un_corpus_vide_ou_sans_pieges_ne_prouve_rien() {
    assert_eq!(manques(&Notes::new()).len(), 7);
    let mut notes = Notes::new();
    for langue in ["fr", "en"] {
        for genre in [Genre::Demande, Genre::Refus, Genre::Piege] {
            notes.insert((langue.to_owned(), genre), (50, 50));
        }
    }
    assert_eq!(manques(&notes), Vec::<String>::new());
    notes.insert(("fr".into(), Genre::Demande), (100, 100));
    notes.remove(&("en".into(), Genre::Piege));
    assert_eq!(manques(&notes), ["en Piege : 0 cas, 50 au moins"]);
}

#[test]
#[ignore = "demande les cas écrits par des personnes : outils/noter_assistant.sh"]
#[allow(clippy::print_stdout, reason = "le résultat de l'épreuve")]
fn noter() {
    let cas = lire(&std::fs::read_to_string(std::env::var("ABIB_CAS").unwrap()).unwrap());
    let (notes, rates) = compter(&cas);
    for rate in rates {
        println!("raté : {rate}");
    }
    let manques = manques(&notes);
    let mut sous_le_seuil = Vec::new();
    for ((langue, genre), (justes, total)) in notes {
        println!("{langue} {genre:?} : {justes} sur {total}");
        // Les seuils de la spec, en pour mille. Un piège qui prend, et c'est non.
        let seuil = match genre {
            Genre::Demande => 950,
            Genre::Refus => 990,
            Genre::Piege => 1000,
        };
        if justes * 1000 < total * seuil {
            sous_le_seuil.push(format!("{langue} {genre:?}"));
        }
    }
    assert!(manques.is_empty(), "l'épreuve ne prouve rien : {manques:?}");
    assert!(sous_le_seuil.is_empty(), "sous le seuil : {sous_le_seuil:?}");
}
