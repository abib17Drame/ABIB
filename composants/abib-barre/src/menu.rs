// SPDX-License-Identifier: GPL-3.0-or-later
//! Le clic secondaire : la Barre devient le menu de ce qu'on a touché.
use cosmic::app::Task;

use crate::affichage::{Bureau, Message};
use crate::barre::{Mode, Zone};
use crate::fenetres::Fenetre;
use crate::fin::Suite;
use crate::textes::TEXTES;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Geste {
    /// Le rang dans la liste du compositeur.
    Montrer(usize),
    Ouvrir(usize),
    Epingler(usize),
    Reduire(usize),
    Fermer(usize),
    Cote,
    Reglages,
    /// Un réglage pour un moment : son rang dans `MOMENTS`.
    Moment(usize),
    /// Une image, ou un film.
    Prendre(crate::prise::Cible, bool),
    /// Passer des images aux films, et retour.
    Filmer(bool),
    /// Éteindre ou redémarrer sans attendre celles qui restent.
    FinirQuandMeme,
    /// Ne pas éteindre.
    Rester,
}

/// Le rang d'aujourd'hui de ce qui avait ce rang-là.
pub fn retrouver<'a>(
    avant: &[String],
    rang: usize,
    mut maintenant: impl Iterator<Item = &'a str>,
) -> Option<usize> {
    let voulu = avant.get(rang).filter(|v| !v.is_empty())?;
    maintenant.position(|m| m == voulu)
}

impl Bureau {
    fn siennes(&self, application: usize) -> impl Iterator<Item = (usize, &Fenetre)> {
        self.fenetres
            .iter()
            .enumerate()
            .filter(move |(_, f)| self.trouver(&f.application) == Some(application))
    }

    pub fn ouvrir_menu(&mut self, zone: Option<Zone>) -> Task<Message> {
        if let Some(quoi) = zone.and_then(crate::pages::provisoire) {
            return self.menu_moment(quoi);
        }
        let t = &*TEXTES;
        let application = match zone {
            Some(Zone::Place(i)) => Some(self.barre.places[i].application),
            Some(Zone::Ligne(i)) => match self.barre.lignes[i].quoi {
                crate::trouve::Trouve::Application(a) => Some(a),
                _ => return Task::none(),
            },
            _ if self.barre.mode == Mode::Applications => None,
            _ => return Task::none(),
        };
        let mut menu = Vec::new();
        if let Some(a) = application {
            let ouvertes: Vec<_> = self.siennes(a).map(|(i, f)| (i, f.titre.clone())).collect();
            // Cinq fenêtres au plus : au-delà, la Recherche les trouve toutes par leur titre.
            self.nommees = self.fenetres.iter().map(|f| f.identifiant.clone()).collect();
            for (i, titre) in ouvertes.iter().take(5) {
                menu.push((Geste::Montrer(*i), titre.clone()));
            }
            menu.push((Geste::Ouvrir(a), if ouvertes.is_empty() { t.ouvrir } else { t.nouvelle }.to_owned()));
            let epinglee = self.barre.places.iter().any(|p| p.application == a && p.epinglee);
            menu.push((Geste::Epingler(a), if epinglee { t.detacher } else { t.epingler }.to_owned()));
            if !ouvertes.is_empty() {
                menu.push((Geste::Reduire(a), t.reduire.to_owned()));
                let fermer = if ouvertes.len() > 1 { t.fermer_tout } else { t.fermer };
                menu.push((Geste::Fermer(a), fermer.to_owned()));
            }
        } else {
            menu.push((
                Geste::Cote,
                if self.barre.en_haut { t.placer_en_bas } else { t.placer_en_haut }.to_owned(),
            ));
            menu.push((Geste::Reglages, t.reglages.to_owned()));
        }
        let nom = application.map_or_else(|| t.barre.to_owned(), |a| self.barre.applications[a].nom.clone());
        self.barre.ouvrir_le_menu(menu, nom);
        self.accorder()
    }

    pub fn choisir_menu(&mut self, rang: usize) -> Task<Message> {
        let Some((geste, _)) = self.barre.tiroir.menu.get(rang).cloned() else { return Task::none() };
        if let (Geste::FinirQuandMeme, Some(quoi)) = (geste, self.arret.quoi()) {
            if self.arret.trop_tot(std::time::Instant::now()) {
                return Task::none();
            }
            self.arret.abandonner();
            return self.suivre_l_arret(Suite::Finir(quoi));
        }
        if let Geste::Filmer(film) = geste {
            return self.menu_de_prise(film);
        }
        self.barre.refermer();
        let suite = match geste {
            Geste::Montrer(i) => {
                if let Some(i) = self.nommee(i) {
                    self.montrer_fenetre(i);
                }
                Task::none()
            }
            Geste::Ouvrir(a) => self.lancer_application(a),
            Geste::Epingler(a) => {
                self.barre.epingler(a);
                self.garder_epinglees();
                Task::none()
            }
            Geste::Reduire(a) | Geste::Fermer(a) => {
                if let Some(gestes) = &self.gestes {
                    for (_, fenetre) in self.siennes(a) {
                        if matches!(geste, Geste::Fermer(_)) {
                            gestes.fermer(fenetre)
                        } else {
                            gestes.reduire(fenetre)
                        }
                    }
                }
                Task::none()
            }
            Geste::Cote => self.changer_de_cote(),
            Geste::Reglages => self.ouvrir_reglages(),
            Geste::Prendre(cible, film) => self.prendre(cible, film),
            Geste::Moment(i) => self.choisir_moment(i),
            // Refermer le menu a déjà oublié la demande.
            Geste::FinirQuandMeme | Geste::Rester | Geste::Filmer(_) => Task::none(),
        };
        Task::batch([self.accorder(), suite])
    }

    /// Où se trouve maintenant la fenêtre que le menu a nommée. Partie, une autre ne prend pas sa place.
    pub fn nommee(&self, rang: usize) -> Option<usize> {
        retrouver(&self.nommees, rang, self.fenetres.iter().map(|f| f.identifiant.as_str()))
    }

    pub fn montrer_fenetre(&self, i: usize) {
        if let Some((fenetre, gestes)) = self.fenetres.get(i).zip(self.gestes.as_ref()) {
            gestes.activer(fenetre);
        }
    }
}

#[cfg(test)]
mod essais {
    use super::*;

    #[test]
    fn aud_007_le_menu_vise_la_fenetre_nommee_et_pas_son_rang() {
        let avant = ["a", "b", "c", ""].map(String::from);
        assert_eq!(retrouver(&avant, 1, ["b", "c"].into_iter()), Some(0), "a s'est fermée");
        assert_eq!(retrouver(&avant, 1, ["a", "c"].into_iter()), None, "b s'est fermée");
        assert_eq!(retrouver(&avant, 3, ["", "c"].into_iter()), None, "sans nom, on ne devine pas");
    }
}
