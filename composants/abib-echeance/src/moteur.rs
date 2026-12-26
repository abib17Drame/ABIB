// SPDX-License-Identifier: GPL-3.0-or-later
//! Relie les règles, le disque et les réglages réels. Tout passe par des traits : les essais n'ont besoin de rien.
use std::path::PathBuf;

use crate::domaine::{Alentour, Condition, Moment, Registre, doit_taire};

pub(crate) trait Monde: Send {
    fn moment(&self) -> Moment;
    fn alentour(&self) -> Alentour;
    fn lire(&self, reglage: &str) -> Option<String>;
    fn ecrire(&self, reglage: &str, valeur: &str) -> Result<(), String>;
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Suite {
    /// Une fin proche qui surprendrait.
    Bientot(u32),
    Retabli(u32),
    /// Le son attend un geste.
    SonCoupe(u32),
    /// Le réglage, et la raison.
    Echec(u32, String, String),
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Refus {
    Reglage(String),
    Condition,
    Inconnue,
    Disque(String),
}

#[derive(Debug)]
pub(crate) struct Moteur<M> {
    pub monde: M,
    pub registre: Registre,
    chemin: PathBuf,
}

impl<M: Monde> Moteur<M> {
    /// Un registre illisible est une erreur dite, pas un registre vide : les valeurs à rétablir y sont.
    pub(crate) fn ouvrir(monde: M, chemin: PathBuf) -> std::io::Result<Self> {
        let registre = abib_etat::lire(&chemin)?.unwrap_or_default();
        Ok(Self { monde, registre, chemin })
    }

    fn garder(&self) -> Result<(), Refus> {
        abib_etat::garder(&self.chemin, &self.registre).map_err(|e| Refus::Disque(e.to_string()))
    }

    pub(crate) fn appliquer(
        &mut self,
        demandes: Vec<(String, String)>,
        condition: &str,
    ) -> Result<u32, Refus> {
        if demandes.is_empty() {
            return Err(Refus::Reglage(String::new()));
        }
        let condition = Condition::lire(condition, &self.monde.moment()).ok_or(Refus::Condition)?;
        let avant = self.registre.clone();
        let monde = &self.monde;
        let id =
            self.registre.preparer(demandes.clone(), condition, |r| monde.lire(r)).map_err(Refus::Reglage)?;
        // L'état d'origine est sur le disque avant le premier changement.
        if let Err(refus) = self.garder() {
            self.registre = avant;
            return Err(refus);
        }
        for (reglage, valeur) in &demandes {
            if self.monde.ecrire(reglage, valeur).is_err() {
                // Tout ou rien : ce qui a déjà changé revient.
                let _ = self.retablir(id);
                return Err(Refus::Reglage(reglage.clone()));
            }
        }
        Ok(id)
    }

    pub(crate) fn retablir(&mut self, id: u32) -> Result<Vec<Suite>, Refus> {
        let echeance = self.registre.echeances.get(&id).cloned().ok_or(Refus::Inconnue)?;
        let mut suites = Vec::new();
        let taire = doit_taire(&echeance);
        if taire {
            // Avant tout le reste : une seconde de haut-parleur suffit à faire entendre une conversation.
            let _ = self.monde.ecrire("muet", "true");
        }
        for p in &echeance.reglages {
            if taire && p.reglage == "muet" {
                continue;
            }
            if let Err(raison) = self.monde.ecrire(&p.reglage, &p.permanente) {
                suites.push(Suite::Echec(id, p.reglage.clone(), raison));
            }
        }
        self.registre.echeances.remove(&id);
        self.garder()?;
        suites.push(if taire { Suite::SonCoupe(id) } else { Suite::Retabli(id) });
        Ok(suites)
    }

    /// La valeur provisoire devient permanente.
    pub(crate) fn conserver(&mut self, id: u32) -> Result<(), Refus> {
        self.registre.echeances.remove(&id).ok_or(Refus::Inconnue)?;
        self.garder()
    }

    pub(crate) fn prolonger(&mut self, id: u32, condition: &str) -> Result<(), Refus> {
        let condition = Condition::lire(condition, &self.monde.moment()).ok_or(Refus::Condition)?;
        if !self.registre.prolonger(id, condition) {
            return Err(Refus::Inconnue);
        }
        self.garder()
    }

    fn finir(&mut self, finies: Vec<u32>) -> Vec<Suite> {
        finies.into_iter().flat_map(|id| self.retablir(id).unwrap_or_default()).collect()
    }

    /// Au lancement, avant l'affichage.
    pub(crate) fn reprendre(&mut self) -> Vec<Suite> {
        let finies = self.registre.reprendre(&self.monde.moment(), &self.monde.alentour());
        self.finir(finies)
    }

    /// Une fois par seconde tant qu'une échéance court.
    pub(crate) fn battre(&mut self) -> Vec<Suite> {
        if self.registre.echeances.is_empty() {
            return Vec::new();
        }
        let moment = self.monde.moment();
        let finies = self.registre.finies(&moment, &self.monde.alentour());
        let mut suites = self.finir(finies);
        let monde = &self.monde;
        if self.registre.observer(|r| monde.lire(r)) {
            let _ = self.garder();
        }
        suites.extend(self.registre.a_annoncer(&moment).into_iter().map(Suite::Bientot));
        suites
    }
}
