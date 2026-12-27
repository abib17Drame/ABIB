// SPDX-License-Identifier: GPL-3.0-or-later
//! Relie les règles, le disque et les réglages réels. Tout passe par des traits : les essais n'ont besoin de rien.
use std::path::PathBuf;

use crate::domaine::{Alentour, Condition, Moment, Registre, doit_taire, sonne};

pub(crate) trait Monde: Send {
    fn moment(&self) -> Moment;
    fn alentour(&self) -> Alentour;
    fn lire(&self, reglage: &str) -> Option<String>;
    fn ecrire(&self, reglage: &str, valeur: &str) -> Result<(), String>;

    /// Coupe le son, y compris celui de la sortie qui va servir, et le vérifie.
    fn taire(&self, _prochaine: Option<&str>) -> Result<(), String> {
        self.ecrire("muet", "true")?;
        if self.lire("muet").as_deref() == Some("true") {
            Ok(())
        } else {
            Err("le son ne se coupe pas".into())
        }
    }

    /// Ce que la machine a gardé d'un réglage tout juste écrit : elle borne et arrondit.
    fn relire(&self, reglage: &str, _avant: Option<&str>) -> Option<String> {
        self.lire(reglage)
    }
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
    /// Le disque n'a pas encore ce que la mémoire sait.
    a_garder: bool,
}

impl<M: Monde> Moteur<M> {
    /// Un registre illisible est une erreur dite, pas un registre vide : les valeurs à rétablir y sont.
    pub(crate) fn ouvrir(monde: M, chemin: PathBuf) -> std::io::Result<Self> {
        let registre = abib_etat::lire(&chemin)?.unwrap_or_default();
        Ok(Self { monde, registre, chemin, a_garder: false })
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
        // Ce qui est actif maintenant : un refus y ramène, même si c'était déjà provisoire.
        let actives: Vec<_> = demandes.iter().map(|(r, _)| (r.clone(), monde.lire(r))).collect();
        let id =
            self.registre.preparer(demandes.clone(), condition, |r| monde.lire(r)).map_err(Refus::Reglage)?;
        self.registre.demarrage = self.monde.moment().demarrage;
        // L'état d'origine est sur le disque avant le premier changement.
        if let Err(refus) = self.garder() {
            self.registre = avant;
            return Err(refus);
        }
        for (rang, (reglage, valeur)) in demandes.iter().enumerate() {
            if self.monde.ecrire(reglage, valeur).is_err() {
                return Err(self.defaire(id, avant, actives.get(..=rang).unwrap_or_default(), reglage));
            }
        }
        // La machine borne et arrondit : sans relire, l'écart passerait pour un geste de la personne (ECH-003).
        let mut borne = false;
        if let Some(echeance) = self.registre.echeances.get_mut(&id) {
            for p in &mut echeance.reglages {
                let active = actives.iter().find(|(r, _)| *r == p.reglage).and_then(|(_, v)| v.as_deref());
                let nombre = |t: &str| t.parse::<i32>().is_ok();
                let lue = Some(&p.provisoire).filter(|v| nombre(v));
                if let Some(v) = lue.and_then(|_| self.monde.relire(&p.reglage, active)).filter(|v| nombre(v))
                {
                    borne |= v != p.provisoire;
                    p.provisoire = v;
                }
            }
        }
        if borne {
            self.garder()?;
        }
        Ok(id)
    }

    /// Tout ou rien : ce qui a déjà changé reprend sa valeur d'avant, et l'échéance d'avant sa place. Ce qui ne
    /// revient pas garde la sienne, pour finir par revenir.
    fn defaire(
        &mut self,
        id: u32,
        avant: Registre,
        faits: &[(String, Option<String>)],
        refuse: &str,
    ) -> Refus {
        let reste = |(reglage, active): &&(String, Option<String>)| {
            let deja = self.monde.lire(reglage) == *active;
            !deja && active.as_ref().is_none_or(|v| self.monde.ecrire(reglage, v).is_err())
        };
        let restes: Vec<String> = faits.iter().filter(reste).map(|(r, _)| r.clone()).collect();
        if restes.is_empty() {
            self.registre = avant;
        } else if let Some(echeance) = self.registre.echeances.get_mut(&id) {
            echeance.reglages.retain(|p| restes.contains(&p.reglage));
        }
        match self.garder() {
            Ok(()) => Refus::Reglage(refuse.to_owned()),
            Err(disque) => disque,
        }
    }

    pub(crate) fn retablir(&mut self, id: u32) -> Result<Vec<Suite>, Refus> {
        let echeance = self.registre.echeances.get(&id).cloned().ok_or(Refus::Inconnue)?;
        let mut suites = Vec::new();
        let taire = doit_taire(&echeance);
        let prochaine =
            echeance.reglages.iter().find(|p| p.reglage == "sortie").map(|p| p.permanente.as_str());
        // Avant tout le reste : une seconde de haut-parleur suffit à faire entendre une conversation.
        let mut silence = if taire { self.monde.taire(prochaine) } else { Ok(()) };
        let mut restes = Vec::new();
        for p in &echeance.reglages {
            if taire && p.reglage == "muet" {
                continue;
            }
            // Sans silence prouvé, rien de ce qui sonne ne bouge.
            let issue = match &silence {
                Err(_) if sonne(p) => {
                    restes.push(p.clone());
                    continue;
                }
                _ => self.monde.ecrire(&p.reglage, &p.permanente),
            };
            if let Err(raison) = issue {
                suites.push(Suite::Echec(id, p.reglage.clone(), raison));
                restes.push(p.clone());
            }
        }
        if taire && silence.is_ok() {
            silence = self.monde.taire(None);
        }
        let muet = silence.is_ok();
        if let Err(raison) = silence {
            suites.push(Suite::Echec(id, "muet".into(), raison));
            if restes.is_empty() {
                // Le silence reste dû, même si tout le reste est revenu.
                restes.extend(echeance.reglages.iter().find(|p| sonne(p)).cloned());
            }
        }
        if restes.is_empty() {
            self.registre.echeances.remove(&id);
        } else if let Some(e) = self.registre.echeances.get_mut(&id) {
            (e.reglages, e.en_attente, e.tue) = (restes, true, taire && muet);
        }
        if muet {
            suites.push(if taire { Suite::SonCoupe(id) } else { Suite::Retabli(id) });
        }
        // Les réglages sont déjà revenus. Un disque plein ne change pas cela : l'écriture se refera.
        self.a_garder = self.garder().is_err();
        Ok(suites)
    }

    /// La valeur provisoire devient permanente.
    pub(crate) fn conserver(&mut self, id: u32) -> Result<(), Refus> {
        let avant = self.registre.clone();
        self.registre.echeances.remove(&id).ok_or(Refus::Inconnue)?;
        self.garder().inspect_err(|_| self.registre = avant)
    }

    pub(crate) fn prolonger(&mut self, id: u32, condition: &str) -> Result<(), Refus> {
        let condition = Condition::lire(condition, &self.monde.moment()).ok_or(Refus::Condition)?;
        let avant = self.registre.clone();
        if !self.registre.prolonger(id, condition) {
            return Err(Refus::Inconnue);
        }
        self.garder().inspect_err(|_| self.registre = avant)
    }

    /// Ce qui était en attente ne redit pas son échec : seul un succès se dit.
    fn finir(&mut self, finies: Vec<u32>) -> Vec<Suite> {
        let mut suites = Vec::new();
        for id in finies {
            let attendait = self.registre.echeances.get(&id).is_some_and(|e| e.en_attente);
            let neuves = self.retablir(id).unwrap_or_default();
            let tenue = attendait && self.registre.echeances.contains_key(&id);
            suites.extend(neuves.into_iter().filter(|_| !tenue));
        }
        suites
    }

    /// Le dernier geste de la personne gagne, même fait une seconde avant la fin (ECH-003).
    fn observer(&mut self, moment: &Moment, regarder: impl Fn(&str) -> bool) {
        let monde = &self.monde;
        let lire = |r: &str| regarder(r).then(|| monde.lire(r)).flatten();
        // L'alentour se relit après les valeurs : un appareil parti entre-temps explique l'écart.
        let parti = |c: &Condition| {
            matches!(c, Condition::Peripherique { .. }) && {
                let autour = monde.alentour();
                autour.inconnu.peripheriques || c.finie(moment, &autour)
            }
        };
        let rendu = lire("muet").as_deref() == Some("false");
        self.a_garder |= self.registre.observer(lire, parti);
        self.a_garder |= rendu && self.registre.son_rendu();
    }

    /// Au lancement, avant l'affichage.
    pub(crate) fn reprendre(&mut self) -> Vec<Suite> {
        let moment = self.monde.moment();
        // Après un redémarrage, la machine a pu changer sa lumière ou son volume sans personne. Les préférences, non.
        let meme = self.registre.demarrage == moment.demarrage;
        self.observer(&moment, |r| meme || matches!(r, "silence" | "nuit" | "calme"));
        let finies = self.registre.reprendre(&moment, &self.monde.alentour());
        let suites = self.finir(finies);
        self.regarder_le_disque();
        suites
    }

    fn regarder_le_disque(&mut self) {
        if self.a_garder {
            self.a_garder = self.garder().is_err();
        }
    }

    /// Faut-il battre maintenant ? Chaque battement interroge le son, le réseau et les applications.
    pub(crate) fn presse(&self) -> bool {
        let moment = self.monde.moment();
        self.registre.echeances.values().any(|e| !e.en_attente && e.condition.presse(&moment))
    }

    /// Une fois par seconde quand une fin approche, moins souvent sinon.
    pub(crate) fn battre(&mut self) -> Vec<Suite> {
        if self.registre.echeances.is_empty() {
            self.regarder_le_disque();
            return Vec::new();
        }
        let moment = self.monde.moment();
        self.observer(&moment, |_| true);
        let finies = self.registre.finies(&moment, &self.monde.alentour());
        let mut suites = self.finir(finies);
        self.regarder_le_disque();
        suites.extend(self.registre.a_annoncer(&moment).into_iter().map(Suite::Bientot));
        suites
    }
}
