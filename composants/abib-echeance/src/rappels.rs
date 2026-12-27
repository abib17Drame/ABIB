// SPDX-License-Identifier: GPL-3.0-or-later
//! Les rappels : une phrase et un moment. Gardés sur le disque, ils survivent à un redémarrage.
use std::collections::BTreeMap;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::domaine::{Condition, Moment};
use crate::moteur::Refus;

const LONGUEUR_MAX: usize = 120;
const NOMBRE_MAX: usize = 200;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct Rappel {
    texte: String,
    condition: Condition,
    #[serde(flatten)]
    autres: Map<String, Value>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
struct Liste {
    schema: u32,
    prochain: u32,
    rappels: BTreeMap<u32, Rappel>,
    #[serde(flatten)]
    autres: Map<String, Value>,
}

#[derive(Debug)]
pub(crate) struct Rappels {
    liste: Liste,
    chemin: PathBuf,
}

impl Rappels {
    pub(crate) fn ouvrir(chemin: PathBuf) -> std::io::Result<Self> {
        Ok(Self { liste: abib_etat::lire(&chemin)?.unwrap_or_default(), chemin })
    }

    /// Rien ne change en mémoire tant que le disque n'a pas dit oui.
    fn poser(&mut self, neuve: Liste) -> Result<(), Refus> {
        abib_etat::garder(&self.chemin, &neuve).map_err(|e| Refus::Disque(e.to_string()))?;
        self.liste = neuve;
        Ok(())
    }

    pub(crate) fn ajouter(&mut self, texte: &str, condition: &str, moment: &Moment) -> Result<u32, Refus> {
        let condition = Condition::lire(condition, moment)
            .filter(|c| matches!(c, Condition::Duree { .. } | Condition::Heure { .. }))
            .ok_or(Refus::Condition)?;
        let texte = texte.trim();
        let bon = !texte.is_empty()
            && texte.chars().count() <= LONGUEUR_MAX
            && !texte.contains(char::is_control)
            && self.liste.rappels.len() < NOMBRE_MAX;
        if !bon {
            return Err(Refus::Reglage("rappel".into()));
        }
        let mut neuve = self.liste.clone();
        neuve.schema = neuve.schema.max(1);
        neuve.prochain += 1;
        let id = neuve.prochain;
        neuve.rappels.insert(id, Rappel { texte: texte.into(), condition, autres: Map::new() });
        self.poser(neuve)?;
        Ok(id)
    }

    pub(crate) fn oublier(&mut self, id: u32) -> Result<(), Refus> {
        let mut neuve = self.liste.clone();
        neuve.rappels.remove(&id).ok_or(Refus::Inconnue)?;
        self.poser(neuve)
    }

    /// Le plus proche d'abord : identifiant, texte, secondes restantes.
    pub(crate) fn lister(&self, moment: &Moment) -> Vec<(u32, String, i64)> {
        let reste = |r: &Rappel| r.condition.reste(moment).unwrap_or(0);
        let mut liste: Vec<_> =
            self.liste.rappels.iter().map(|(id, r)| (*id, r.texte.clone(), reste(r))).collect();
        liste.sort_by_key(|(_, _, reste)| *reste);
        liste
    }

    /// Ceux dont l'heure est venue, y compris pendant que la machine était éteinte. Ils restent jusqu'à `oublier` :
    /// un avis que personne n'a pu recevoir se redonne.
    pub(crate) fn dus(&self, moment: &Moment) -> Vec<(u32, String)> {
        let liste = self.lister(moment).into_iter();
        liste.filter(|(.., reste)| *reste <= 0).map(|(id, texte, _)| (id, texte)).collect()
    }
}

#[cfg(test)]
mod essais {
    use chrono::{NaiveDate, TimeDelta};

    use super::*;

    fn moment() -> Moment {
        Moment {
            utc: 1_800_000_000,
            marche: 100,
            demarrage: "a".into(),
            locale: NaiveDate::from_ymd_opt(2027, 1, 15).unwrap().and_hms_opt(14, 0, 0).unwrap(),
        }
    }

    #[test]
    fn un_rappel_survit_a_un_redemarrage_et_se_redonne_jusqu_a_l_avis() {
        let chemin = std::env::temp_dir().join(format!("abib-rappels-{}/rappels.json", std::process::id()));
        let _ = std::fs::remove_file(&chemin);
        let mut m = moment();
        let mut r = Rappels::ouvrir(chemin.clone()).unwrap();
        let four = r.ajouter("éteindre le four", "duree:600", &m).unwrap();
        let payer = r.ajouter("payer", "date:2027-01-16T09:00", &m).unwrap();
        assert!(r.dus(&m).is_empty());
        // Machine éteinte une heure, puis rallumée.
        m.utc += 3600;
        m.locale += TimeDelta::hours(1);
        (m.marche, m.demarrage) = (5, "b".into());
        let mut r = Rappels::ouvrir(chemin.clone()).unwrap();
        assert_eq!(r.dus(&m), [(four, "éteindre le four".to_owned())]);
        assert_eq!(r.dus(&m).len(), 1, "personne ne l'a reçu : il reste");
        r.oublier(four).unwrap();
        assert!(r.dus(&m).is_empty());
        assert_eq!(r.lister(&m), [(payer, "payer".to_owned(), 18 * 3600)]);
        assert_eq!(r.oublier(four), Err(Refus::Inconnue));
        let _ = std::fs::remove_dir_all(chemin.parent().unwrap());
    }

    #[test]
    fn un_rappel_mal_ecrit_est_refuse() {
        let mut r = Rappels::ouvrir(std::env::temp_dir().join("abib-rappels-jamais/rappels.json")).unwrap();
        let m = moment();
        for condition in ["session", "lieu:UCAD", "duree:0", "date:2020-01-01T00:00", "heure:25:00", ""] {
            assert_eq!(r.ajouter("x", condition, &m), Err(Refus::Condition), "{condition}");
        }
        for texte in ["", "  ", "a\nb", &"a".repeat(121)] {
            assert!(r.ajouter(texte, "duree:60", &m).is_err());
        }
    }
}
