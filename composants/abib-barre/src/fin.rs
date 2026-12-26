// SPDX-License-Identifier: GPL-3.0-or-later
//! Éteindre ou redémarrer, sans perdre un document (SES-007).
//!
//! Chaque fenêtre est priée de se fermer. Dès qu'il n'en reste aucune, la machine finit. Au bout de 10 s, la Barre
//! nomme celle qui bloque et laisse le choix. Une demande abandonnée est oubliée : elle n'éteint jamais plus tard.
use std::time::Duration;

use cosmic::app::Task;

use crate::affichage::{Bureau, Message};
use crate::barre::Mode;
use crate::feuille::Annonce;
use crate::menu::Geste;
use crate::services::textes;
use crate::systeme::{Fin, Ordre};

/// Ce que la spec laisse aux applications.
pub const LAISSEES: Duration = Duration::from_secs(10);
/// Fenêtres nommées au plus : le menu doit tenir sur l'écran.
const NOMMEES: usize = 4;
/// Le numéro de notre propre annonce. Les avis comptent depuis un et n'arrivent jamais là.
pub const ANNONCE: u32 = u32::MAX;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Etape {
    /// Les fenêtres se ferment.
    Attente,
    /// Le menu nomme celle qui bloque.
    Choix,
}

/// Ce qu'il faut faire maintenant.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Suite {
    Rien,
    Finir(Fin),
    Demander,
}

/// Une demande de fin, ou aucune. Sans affichage : ce type se teste seul.
#[derive(Debug, Default)]
pub struct Arret {
    demande: Option<(Fin, Etape)>,
    /// La batterie est vide : personne ne sera attendu au-delà de 10 s.
    urgent: bool,
    /// Compte les demandes : le délai d'une ancienne ne touche pas la suivante.
    rang: u32,
}

impl Arret {
    pub fn commencer(&mut self, quoi: Fin, urgent: bool) -> u32 {
        self.rang = self.rang.wrapping_add(1);
        self.demande = Some((quoi, Etape::Attente));
        self.urgent = urgent;
        self.rang
    }

    pub fn quoi(&self) -> Option<Fin> {
        self.demande.map(|(quoi, _)| quoi)
    }

    pub fn au_choix(&self) -> bool {
        matches!(self.demande, Some((_, Etape::Choix)))
    }

    /// Oublie la demande. Rend ce qui était demandé.
    pub fn abandonner(&mut self) -> Option<Fin> {
        self.demande.take().map(|(quoi, _)| quoi)
    }

    /// La liste des fenêtres a changé.
    pub fn restent(&mut self, fenetres: usize) -> Suite {
        match self.demande {
            Some(_) if fenetres == 0 => self.abandonner().map_or(Suite::Rien, Suite::Finir),
            Some((_, Etape::Choix)) => Suite::Demander,
            _ => Suite::Rien,
        }
    }

    /// Les 10 s de la demande `rang` sont passées.
    pub fn delai(&mut self, rang: u32) -> Suite {
        match self.demande {
            Some((quoi, Etape::Attente)) if rang == self.rang => {
                if self.urgent {
                    self.demande = None;
                    return Suite::Finir(quoi);
                }
                self.demande = Some((quoi, Etape::Choix));
                Suite::Demander
            }
            _ => Suite::Rien,
        }
    }

    /// La personne n'attend plus : le choix tout de suite.
    pub fn presser(&mut self) -> Suite {
        self.delai(self.rang)
    }
}

const fn suffixe(quoi: Fin) -> &'static str {
    if matches!(quoi, Fin::Redemarrer) { "redemarrer" } else { "eteindre" }
}

impl Bureau {
    /// Tout arrêt demandé dans la session passe par ici.
    pub fn finir(&mut self, quoi: Fin, urgent: bool) -> Task<Message> {
        self.barre.refermer();
        if matches!(quoi, Fin::Veille | Fin::Verrou) || self.fenetres.is_empty() {
            self.arret.abandonner();
            self.commander(Ordre::Finir(quoi));
            return self.accorder();
        }
        if let Some(gestes) = &self.gestes {
            self.fenetres.iter().for_each(|f| gestes.fermer(f));
        }
        let rang = self.arret.commencer(quoi, urgent);
        let t = textes();
        let forme = self.annoncer(Annonce {
            id: ANNONCE,
            application: String::new(),
            titre: t.dire(&format!("fin-attente-{}", suffixe(quoi)), &[]),
            corps: t.dire(if urgent { "fin-attente-urgente" } else { "fin-attente-dit" }, &[]),
            importante: true,
        });
        let delai = Task::perform(tokio::time::sleep(LAISSEES), move |()| {
            cosmic::Action::App(Message::FinAttente(rang))
        });
        Task::batch([forme, delai])
    }

    pub fn suivre_l_arret(&mut self, suite: Suite) -> Task<Message> {
        match suite {
            Suite::Rien => Task::none(),
            Suite::Finir(quoi) => {
                self.retirer_l_annonce();
                if self.barre.mode == Mode::Menu {
                    self.barre.refermer();
                }
                self.commander(Ordre::Finir(quoi));
                self.accorder()
            }
            Suite::Demander => self.demander_quoi_faire(),
        }
    }

    pub fn retirer_l_annonce(&mut self) {
        if self.barre.annonce.as_ref().is_some_and(|a| a.id == ANNONCE) {
            self.barre.annoncer(None);
        }
    }

    /// Ni « éteindre quand même », ni une fin : la demande est oubliée, et cela se dit.
    pub fn renoncer(&mut self) -> Task<Message> {
        self.retirer_l_annonce();
        let Some(quoi) = self.arret.abandonner() else { return Task::none() };
        self.annoncer(Annonce {
            id: 0,
            application: String::new(),
            titre: textes().dire(&format!("fin-abandon-{}", suffixe(quoi)), &[]),
            corps: String::new(),
            importante: false,
        })
    }

    /// La Barre devient le menu qui nomme celle qui bloque.
    fn demander_quoi_faire(&mut self) -> Task<Message> {
        let Some(quoi) = self.arret.quoi() else { return Task::none() };
        self.retirer_l_annonce();
        let t = textes();
        // La fenêtre de devant d'abord : c'est souvent elle qui demande d'enregistrer.
        let mut restantes: Vec<usize> = (0..self.fenetres.len()).collect();
        restantes.sort_by_key(|i| self.fenetres.get(*i).is_none_or(|f| !f.active));
        let nom = |i: &usize| {
            self.fenetres.get(*i).map_or_else(String::new, |f| {
                self.trouver(&f.application)
                    .and_then(|a| self.barre.applications.get(a))
                    .map_or_else(|| f.titre.clone(), |a| a.nom.clone())
            })
        };
        let premiere = restantes.first().map(nom).unwrap_or_default();
        let mut menu: Vec<_> = restantes
            .iter()
            .take(NOMMEES)
            .map(|i| (Geste::Montrer(*i), t.dire("fin-montrer", &[("nom", nom(i).into())])))
            .collect();
        menu.push((Geste::FinirQuandMeme, t.dire(&format!("fin-force-{}", suffixe(quoi)), &[])));
        menu.push((Geste::Rester, t.dire(&format!("fin-reste-{}", suffixe(quoi)), &[])));
        let vise = self.barre.tiroir.vise.filter(|_| self.barre.mode == Mode::Menu);
        self.barre.tiroir.menu_nom = t.dire("fin-bloque", &[("nom", premiere.into())]);
        self.barre.tiroir.menu = menu;
        self.barre.mode = Mode::Applications;
        self.barre.aller(Mode::Menu);
        // Le premier choix est le plus sûr : revoir la fenêtre. Une liste relue garde la place de la personne.
        self.barre.tiroir.vise = Some(vise.unwrap_or(0).min(self.barre.tiroir.menu.len().saturating_sub(1)));
        self.accorder()
    }
}

#[cfg(test)]
mod essais {
    use super::*;

    #[test]
    fn finit_des_que_la_derniere_fenetre_se_ferme() {
        let mut a = Arret::default();
        assert_eq!(a.restent(0), Suite::Rien, "personne n'a rien demandé");
        let rang = a.commencer(Fin::Eteindre, false);
        assert_eq!(a.restent(2), Suite::Rien);
        assert_eq!(a.restent(0), Suite::Finir(Fin::Eteindre));
        assert_eq!((a.delai(rang), a.restent(0)), (Suite::Rien, Suite::Rien), "une seule fois");
    }

    #[test]
    fn ses_007_au_bout_de_dix_secondes_la_personne_choisit() {
        let mut a = Arret::default();
        let rang = a.commencer(Fin::Redemarrer, false);
        assert_eq!(a.delai(rang), Suite::Demander);
        assert!(a.au_choix());
        assert_eq!(a.restent(1), Suite::Demander, "le menu se met à jour");
        assert_eq!(a.restent(0), Suite::Finir(Fin::Redemarrer), "enregistré pendant que le menu est là");
    }

    #[test]
    fn une_demande_abandonnee_n_eteint_jamais_plus_tard() {
        let mut a = Arret::default();
        let premiere = a.commencer(Fin::Eteindre, false);
        assert_eq!(a.abandonner(), Some(Fin::Eteindre));
        assert_eq!((a.restent(0), a.delai(premiere), a.presser()), (Suite::Rien, Suite::Rien, Suite::Rien));
        // Le délai de la première ne raccourcit pas celui de la seconde.
        let seconde = a.commencer(Fin::Redemarrer, false);
        assert_eq!(a.delai(premiere), Suite::Rien);
        assert_eq!(a.delai(seconde), Suite::Demander);
        a.abandonner();
        assert_eq!(a.restent(0), Suite::Rien);
    }

    #[test]
    fn a_batterie_vide_personne_n_est_attendu_au_dela() {
        let mut a = Arret::default();
        let rang = a.commencer(Fin::Eteindre, true);
        assert_eq!(a.restent(3), Suite::Rien);
        assert_eq!(a.delai(rang), Suite::Finir(Fin::Eteindre));
        assert_eq!(a.quoi(), None);
    }
}
