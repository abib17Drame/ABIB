// SPDX-License-Identifier: GPL-3.0-or-later
//! Quand un avis se montre, se tait ou rejoint les autres. Ni D-Bus, ni écran.
use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

pub(crate) const MINUTE: i64 = 60;
/// Sept jours, puis l'avis s'efface (AVI-008).
const GARDE: i64 = 7 * 86_400;
const GARDES_MAX: usize = 500;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum Niveau {
    Discret,
    Normal,
    Important,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Avis {
    pub(crate) id: u32,
    pub(crate) application: String,
    pub(crate) titre: String,
    pub(crate) corps: String,
    /// Clé rendue à l'application, puis mot montré.
    pub(crate) actions: Vec<(String, String)>,
    pub(crate) niveau: Niveau,
    pub(crate) recu: i64,
    /// Combien d'avis celui-ci résume.
    pub(crate) nombre: u32,
    /// L'adresse de l'application sur le bus. Elle ne vaut plus rien après son départ (AVI-S2).
    #[serde(default)]
    pub(crate) auteur: String,
    /// Le bus confirme qu'il vient d'un service d'ABIB. Le nom écrit dans l'avis, lui, ne prouve rien.
    #[serde(default)]
    pub(crate) systeme: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Liste {
    pub(crate) schema: u32,
    pub(crate) dernier: u32,
    /// Le plus récent à la fin.
    pub(crate) avis: Vec<Avis>,
    /// Applications dont la personne a coupé les avis (AVI-006).
    #[serde(default)]
    pub(crate) coupees: BTreeSet<String>,
    /// Applications qui passent malgré le silence (AVI-004).
    #[serde(default)]
    pub(crate) exceptions: BTreeSet<String>,
    /// Le début de la rafale en cours de chaque application.
    #[serde(skip)]
    rafales: BTreeMap<(String, bool), (i64, u32)>,
    /// Les auteurs encore sur le bus : aucun autre ne parle à leur place.
    #[serde(skip)]
    pub(crate) presents: BTreeSet<String>,
    #[serde(flatten)]
    pub(crate) autres: Map<String, Value>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Effet {
    pub(crate) id: u32,
    pub(crate) montrer: bool,
    pub(crate) son: bool,
}

impl Liste {
    /// `remplace` : l'application corrige un avis qu'elle a déjà envoyé. Zéro sinon.
    pub(crate) fn recevoir(&mut self, mut neuf: Avis, remplace: u32, silence: bool) -> Effet {
        let maintenant = neuf.recu;
        self.oublier_les_vieux(maintenant);
        let presents = std::mem::take(&mut self.presents);
        let sien = |a: &Avis| {
            a.application == neuf.application
                && a.systeme == neuf.systeme
                && (a.auteur == neuf.auteur || !presents.contains(&a.auteur))
        };
        let meme = |a: &Avis| a.id == remplace && sien(a);
        let place = self.avis.iter().position(meme).filter(|_| remplace != 0);
        let rafale = self.rafales.entry((neuf.application.clone(), neuf.systeme)).or_insert((maintenant, 0));
        if maintenant - rafale.0 >= MINUTE {
            *rafale = (maintenant, 0);
        }
        if place.is_none() {
            rafale.1 += 1;
        }
        let (debut, compte) = *rafale;
        if let Some(i) = place {
            let ancien = self.avis.remove(i);
            (neuf.id, neuf.nombre) = (ancien.id, ancien.nombre);
        } else if compte >= 3 {
            // Le troisième de la minute ramasse les autres. Un avis qui attend une réponse reste seul (AVI-003).
            let simple = |a: &Avis| sien(a) && a.recu >= debut && a.actions.is_empty();
            if neuf.actions.is_empty() {
                let ramasses: Vec<_> = self.avis.extract_if(.., |a| simple(a)).collect();
                neuf.nombre += ramasses.iter().map(|a| a.nombre).sum::<u32>();
                // Un rappel ne se retrouve nulle part ailleurs : le groupe garde le texte de chacun.
                if neuf.systeme {
                    let textes = std::iter::once(neuf.corps.as_str())
                        .chain(ramasses.iter().rev().flat_map(|a| [a.titre.as_str(), a.corps.as_str()]))
                        .filter(|t| !t.is_empty());
                    neuf.corps = textes.collect::<Vec<_>>().join("\n");
                }
                neuf.id = ramasses.first().map_or(0, |a| a.id);
            }
        }
        if neuf.id == 0 {
            self.dernier = self.dernier.checked_add(1).unwrap_or(1);
            neuf.id = self.dernier;
        }
        let coupee = self.coupees.contains(&neuf.application);
        let tu = coupee
            || (silence && !self.exceptions.contains(&neuf.application) && neuf.niveau != Niveau::Important);
        let montrer = !tu && neuf.niveau != Niveau::Discret;
        // Un seul son par rafale, et aucun pour une correction (AVI-S1).
        let son = montrer && !silence && place.is_none() && compte == 1;
        let id = neuf.id;
        self.avis.push(neuf);
        let trop = self.avis.len().saturating_sub(GARDES_MAX);
        self.avis.drain(..trop);
        Effet { id, montrer, son }
    }

    /// Vrai s'il y en avait : l'oubli doit alors s'écrire aussi.
    pub(crate) fn oublier_les_vieux(&mut self, maintenant: i64) -> bool {
        let avant = self.avis.len();
        self.avis.retain(|a| maintenant - a.recu < GARDE);
        self.avis.len() != avant
    }

    pub(crate) fn trouver(&self, id: u32) -> Option<&Avis> {
        self.avis.iter().find(|a| a.id == id)
    }

    pub(crate) fn retirer(&mut self, id: u32) -> bool {
        let avant = self.avis.len();
        self.avis.retain(|a| a.id != id);
        self.avis.len() != avant
    }
}

/// « Important » est réservé au système (niveaux de la spec). `d_abib` : le bus confirme l'auteur.
pub(crate) const fn niveau(urgence: u8, d_abib: bool) -> Niveau {
    match urgence {
        0 => Niveau::Discret,
        2 if d_abib => Niveau::Important,
        _ => Niveau::Normal,
    }
}

/// Le texte seul : les balises permises par la norme ne servent pas ici, et une image distante se chargerait.
pub(crate) fn sans_balises(texte: &str) -> String {
    let (mut rendu, mut reste) = (String::new(), texte);
    while let Some((avant, suite)) = reste.split_once('<') {
        rendu.push_str(avant);
        // « 2 < 3 » n'est pas une balise.
        let nom = suite.trim_start_matches('/').chars().next();
        match suite.split_once('>').filter(|_| nom.is_some_and(|c| c.is_ascii_alphabetic())) {
            Some((_, apres)) => reste = apres,
            None => {
                rendu.push('<');
                reste = suite;
            }
        }
    }
    rendu.push_str(reste);
    let rendu = rendu.replace("&lt;", "<").replace("&gt;", ">").replace("&quot;", "\"").replace("&#39;", "'");
    let rendu = rendu.replace("&apos;", "'").replace("&amp;", "&");
    rendu.chars().filter(|c| *c == '\n' || !c.is_control()).take(2000).collect::<String>().trim().to_owned()
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::indexing_slicing, reason = "essai")]
mod essais {
    use super::*;

    fn avis(application: &str, recu: i64) -> Avis {
        Avis {
            id: 0,
            application: application.into(),
            titre: format!("message {recu}"),
            corps: String::new(),
            actions: Vec::new(),
            niveau: Niveau::Normal,
            recu,
            nombre: 1,
            auteur: String::new(),
            systeme: false,
        }
    }

    #[test]
    fn avi_007_un_nom_emprunte_ne_touche_pas_l_avis_d_un_autre() {
        let mut l = Liste::default();
        let de = |auteur: &str, systeme, recu| Avis { auteur: auteur.into(), systeme, ..avis("ABIB", recu) };
        let vrai = l.recevoir(de(":1.1", true, 0), 0, false).id;
        // Ni en se disant ABIB, ni en donnant son numéro, ni en parlant sans cesse.
        for i in 1..6 {
            l.recevoir(de(":1.9", false, i), vrai, false);
        }
        assert_eq!(l.trouver(vrai).map(|a| (a.recu, a.nombre)), Some((0, 1)));
        // Deux applications ouvertes sous le même nom ne se corrigent pas non plus.
        let sien = l.recevoir(de(":1.7", false, 70), 0, false).id;
        l.presents = [":1.7".into()].into();
        l.recevoir(de(":1.9", false, 71), sien, false);
        assert_eq!(l.trouver(sien).unwrap().auteur, ":1.7");
        // Partie, elle peut revenir corriger le sien : un script ouvre une connexion par avis.
        l.recevoir(de(":1.8", false, 72), sien, false);
        assert_eq!(l.trouver(sien).unwrap().auteur, ":1.8");
    }

    #[test]
    fn trois_rappels_a_la_meme_seconde_gardent_leur_texte() {
        let mut l = Liste::default();
        for texte in ["pain", "gaz", "clé", "bus"] {
            l.recevoir(Avis { titre: texte.into(), systeme: true, ..avis("ABIB", 5) }, 0, false);
        }
        let lus: Vec<_> = l.avis.iter().map(|a| (&*a.titre, &*a.corps, a.nombre)).collect();
        assert_eq!(lus, [("bus", "clé\ngaz\npain", 4)], "un seul avis, et tous les textes");
    }

    #[test]
    fn avi_s1_groupe_bavard() {
        let mut l = Liste::default();
        let effets: Vec<_> = (0..20).map(|i| l.recevoir(avis("discussion", i * 3), 0, false)).collect();
        assert_eq!(effets.iter().filter(|e| e.son).count(), 1);
        assert_eq!((l.avis.len(), l.avis[0].nombre), (1, 20));
        assert_eq!(l.avis[0].titre, "message 57");
        l.recevoir(avis("courrier", 58), 0, false);
        assert_eq!(l.avis.len(), 2, "une autre application garde son avis");
    }

    #[test]
    fn un_avis_qui_attend_une_reponse_reste_seul() {
        let mut l = Liste::default();
        let mut question = avis("discussion", 0);
        question.actions = vec![("oui".into(), "Accepter".into())];
        let id = l.recevoir(question, 0, false).id;
        for i in 1..6 {
            l.recevoir(avis("discussion", i), 0, false);
        }
        assert!(l.trouver(id).is_some_and(|a| a.nombre == 1));
        assert_eq!(l.avis.len(), 2);
    }

    #[test]
    fn le_silence_garde_dans_la_liste() {
        let mut l = Liste::default();
        assert_eq!(l.recevoir(avis("a", 0), 0, true), Effet { id: 1, montrer: false, son: false });
        l.exceptions.insert("b".into());
        assert!(l.recevoir(avis("b", 0), 0, true).montrer);
        l.coupees.insert("c".into());
        assert!(!l.recevoir(avis("c", 0), 0, false).montrer);
        assert_eq!(l.avis.len(), 3);
        l.recevoir(avis("a", GARDE + 1), 0, false);
        assert_eq!(l.avis.len(), 1, "sept jours, puis rien");
    }

    #[test]
    fn une_application_ne_corrige_que_ses_avis() {
        let mut l = Liste::default();
        let id = l.recevoir(avis("a", 0), 0, false).id;
        assert_eq!(l.recevoir(avis("a", 1), id, false), Effet { id, montrer: true, son: false });
        assert_ne!(l.recevoir(avis("b", 2), id, false).id, id);
        assert_eq!(niveau(2, false), Niveau::Normal);
        assert_eq!(niveau(2, true), Niveau::Important);
    }

    #[test]
    fn le_texte_seul() {
        assert_eq!(sans_balises("<b>Awa</b> &amp; <img src='http://x'/>2 < 3"), "Awa & 2 < 3");
    }
}
