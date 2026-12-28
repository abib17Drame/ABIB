// SPDX-License-Identifier: GPL-3.0-or-later
//! Propose, attend l'accord, puis agit (C6). L'interface ne reçoit qu'un numéro : elle ne peut rien injecter.
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::sync::{Mutex, PoisonError};

use abib_machine::Reglage;
use abib_textes::{Langue, Textes};
use chrono::Local;
use zbus::Connection;

use crate::demande::{Application, Contexte, Demande, comprendre, dater, effet, secondes, valide};
use crate::domaine::Savoir;
use crate::local;
use crate::moteur::{Modele, dire};

/// Les propositions gardées, en mémoire seulement : une par lettre tapée, la dernière compte.
const GARDEES: usize = 16;
const PERIMEE: &str = "la proposition n'est plus valable";

/// Ce que la personne a lu, et ce qui était vrai à ce moment-là.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Proposition {
    demande: Demande,
    /// La valeur montrée comme « avant ». Si elle a changé, la phrase lue n'est plus vraie.
    avant: Option<String>,
    /// Le nom sur le bus de l'interface qui l'a montrée : aucune autre ne peut l'accepter (ASS-004).
    pour: String,
}

#[derive(Debug, Default)]
struct Etat {
    derniere: u32,
    demandes: BTreeMap<u32, Proposition>,
}

type Compris = Option<(Demande, String, Option<String>)>;

#[derive(Debug, Default)]
pub(crate) struct Propositions {
    etat: Mutex<Etat>,
    /// Un seul modèle en mémoire à la fois.
    moteur: Mutex<()>,
}

fn avec_contexte<R>(savoir: &Savoir, faire: impl FnOnce(&Contexte<'_>) -> R) -> R {
    let applications: Vec<Application> = local::applications();
    // Lu une seule fois : le calcul, la phrase et la valeur gardée parlent du même instant.
    let lus: RefCell<Vec<(Reglage, Option<String>)>> = RefCell::default();
    let lire = |r: Reglage| {
        let deja = lus.borrow().iter().find(|(d, _)| *d == r).map(|(_, v)| v.clone());
        deja.unwrap_or_else(|| {
            let valeur = r.lire();
            lus.borrow_mut().push((r, valeur.clone()));
            valeur
        })
    };
    faire(&Contexte {
        applications: &applications,
        maintenant: Local::now().naive_local(),
        lire: &lire,
        savoir,
    })
}

fn actuelle(demande: &Demande, c: &Contexte<'_>) -> Option<String> {
    let Demande::Regler { cle, .. } = demande else { return None };
    (c.lire)(Reglage::trouver(cle)?)
}

/// Encore vraie : possible, et partie de la même valeur que celle lue par la personne.
fn tient(p: &Proposition, c: &Contexte<'_>) -> bool {
    valide(&p.demande, c) && actuelle(&p.demande, c) == p.avant
}

impl Propositions {
    /// Numéro, effet, et ce que l'action change. Zéro : on ne sait pas (ASS-007).
    pub(crate) fn proposer(
        &self,
        texte: &str,
        savoir: &Savoir,
        t: &Textes,
        pour: &str,
    ) -> (u32, String, String) {
        let compris = avec_contexte(savoir, |c| {
            let demande = comprendre(texte, c)?;
            let dit = effet(&demande, c, t, Local::now());
            let avant = actuelle(&demande, c);
            Some((demande, dit, avant))
        });
        self.garder(compris, t, pour)
    }

    /// La même chose avec le modèle local, en quelques secondes. Zéro aussi quand il n'y en a pas.
    pub(crate) fn approfondir(
        &self,
        texte: &str,
        savoir: &Savoir,
        t: &Textes,
        pour: &str,
    ) -> (u32, String, String) {
        let langue = if Langue::du_systeme() == Langue::Francais { "fr" } else { "en" };
        let libre = self.moteur.try_lock();
        let modele = Modele::installe(&local::donnees(), langue).filter(|_| libre.is_ok());
        let compris = modele.and_then(|modele| {
            avec_contexte(savoir, |c| match modele.demander(texte, c) {
                // L'effet vient de la demande contrôlée, jamais du modèle (ASS-004).
                Ok(demande) => demande.map(|d| {
                    let dit = effet(&d, c, t, Local::now());
                    let avant = actuelle(&d, c);
                    (d, dit, avant)
                }),
                Err(erreur) => {
                    dire(&erreur);
                    None
                }
            })
        });
        self.garder(compris, t, pour)
    }

    fn garder(&self, compris: Compris, t: &Textes, pour: &str) -> (u32, String, String) {
        let Some((demande, dit, avant)) = compris else { return (0, String::new(), String::new()) };
        let marque = if demande.a_ouvrir().is_some() { "demande-ouvre" } else { "assistant-annulable" };
        let mut etat = self.etat.lock().unwrap_or_else(PoisonError::into_inner);
        etat.derniere = etat.derniere.checked_add(1).unwrap_or(1);
        let numero = etat.derniere;
        let demande = dater(demande, Local::now().naive_local());
        etat.demandes.insert(numero, Proposition { demande, avant, pour: pour.to_owned() });
        while etat.demandes.len() > GARDEES {
            etat.demandes.pop_first();
        }
        (numero, dit, t.dire(marque, &[]))
    }

    /// Une proposition ne sert qu'une fois : deux `Entrée` ne règlent pas deux fois.
    pub(crate) fn prendre(&self, numero: u32, pour: &str) -> Option<Proposition> {
        let mut etat = self.etat.lock().unwrap_or_else(PoisonError::into_inner);
        etat.demandes.get(&numero).filter(|p| p.pour == pour)?;
        etat.demandes.remove(&numero)
    }

    /// La personne a éteint les propositions : celles d'avant ne servent plus (ASS-008).
    pub(crate) fn oublier(&self) {
        self.etat.lock().unwrap_or_else(PoisonError::into_inner).demandes.clear();
    }
}

async fn appeler<C>(bus: &Connection, service: &str, methode: &str, corps: &C) -> Result<(), String>
where
    C: serde::Serialize + zbus::Type + Sync,
{
    let (nom, chemin) = (format!("sn.abib.{service}"), format!("/sn/abib/{service}"));
    let appel = bus.call_method(Some(nom.as_str()), chemin.as_str(), Some(nom.as_str()), methode, corps);
    appel.await.map(drop).map_err(|e| e.to_string())
}

/// Agit, ou dit à l'interface quoi ouvrir : genre et cible. `dit` : c'est fait, et voici ce qui a changé.
pub(crate) async fn faire(
    proposition: Proposition,
    session: &Connection,
    savoir: &Savoir,
    t: &Textes,
) -> Result<(String, String), String> {
    // Le monde a pu changer depuis l'affichage : la demande est contrôlée une seconde fois.
    let maintenant = Local::now();
    let dit = avec_contexte(savoir, |c| {
        tient(&proposition, c).then(|| effet(&proposition.demande, c, t, maintenant))
    })
    .ok_or(PERIMEE)?;
    let Proposition { demande, .. } = proposition;
    if let Some((genre, cible)) = demande.a_ouvrir() {
        return Ok((genre.into(), cible));
    }
    match demande {
        Demande::Regler { cle, valeur, fin: Some(fin) } => {
            appeler(session, "Echeance1", "Appliquer", &(vec![(cle, valeur)], fin)).await?;
        }
        Demande::Regler { cle, valeur, fin: None } => {
            Reglage::trouver(&cle).ok_or("réglage inconnu")?.ecrire(&valeur)?;
        }
        Demande::Couper { application, fin } => {
            let systeme = zbus::connection::Builder::system()
                .method_timeout(std::time::Duration::from_secs(120))
                .build()
                .await
                .map_err(|e| e.to_string())?;
            let duree = secondes(fin.as_deref(), Local::now().naive_local()).ok_or(PERIMEE)?;
            appeler(&systeme, "Temoin1", "Couper", &(application, duree)).await?;
        }
        Demande::Rappeler { texte, quand } => {
            appeler(session, "Echeance1", "Rappeler", &(texte, quand)).await?;
        }
        _ => return Err("demande sans effet".into()),
    }
    Ok(("dit".into(), dit))
}

#[cfg(test)]
mod essais {
    use chrono::NaiveDateTime;

    use super::*;

    /// « Jusqu'à 18 h » acceptée à 18 h 01 ne coupe pas le réseau vingt-quatre heures.
    #[test]
    fn une_heure_proposee_ne_glisse_pas_au_lendemain() {
        let a = |t: &str| NaiveDateTime::parse_from_str(t, "%Y-%m-%dT%H:%M").unwrap();
        let couper =
            Demande::Couper { application: "org.mozilla.firefox".into(), fin: Some("heure:18:00".into()) };
        let datee = dater(couper, a("2026-12-26T17:55"));
        let Demande::Couper { fin, .. } = &datee else { unreachable!() };
        assert_eq!(fin.as_deref(), Some("date:2026-12-26T18:00"));
        crate::demande::essais::a_l_heure(a("2026-12-26T17:59"), |c| assert!(valide(&datee, c)));
        crate::demande::essais::a_l_heure(a("2026-12-26T18:01"), |c| assert!(!valide(&datee, c)));
    }

    #[test]
    fn une_proposition_ne_sert_qu_une_fois() {
        let p = Propositions::default();
        let savoir = crate::domaine::savoir().unwrap();
        let t = crate::textes();
        assert_eq!(p.proposer("envoie un message", &savoir, t, ":1.1").0, 0);
        let (premiere, dit, _) = p.proposer("où est mon mémoire", &savoir, t, ":1.1");
        assert!(dit.contains("mémoire"));
        assert_eq!(p.prendre(premiere, ":1.2"), None, "montrée à une autre interface");
        let prise = p.prendre(premiere, ":1.1").map(|p| p.demande);
        assert_eq!(prise, Some(Demande::Chercher { texte: "mémoire".into() }));
        assert_eq!(p.prendre(premiere, ":1.1"), None);
        for _ in 0..40 {
            p.proposer("où est mon mémoire", &savoir, t, ":1.1");
        }
        assert_eq!(p.prendre(premiere + 1, ":1.1"), None, "les anciennes partent");
        p.oublier();
        assert_eq!(p.prendre(premiere + 40, ":1.1"), None, "éteintes, elles ne servent plus");
    }

    /// « Monte le son » lue à 30 %, acceptée à 80 % : la faire baisserait le son.
    #[test]
    fn un_reglage_change_entre_temps_n_est_pas_ecrase() {
        crate::demande::essais::avec(|c| {
            let demande = comprendre("monte le son", c).unwrap();
            let lue = |avant: &str| Proposition {
                demande: demande.clone(),
                avant: Some(avant.into()),
                pour: String::new(),
            };
            assert_eq!(actuelle(&demande, c).as_deref(), Some("30"));
            assert!(tient(&lue("30"), c));
            assert!(!tient(&lue("80"), c));
        });
    }

    /// Une seconde entamée ne retire pas une minute, et une nuit de changement d'heure garde l'heure dite.
    #[test]
    fn une_fin_garde_l_heure_dite() {
        let a = |t: &str| NaiveDateTime::parse_from_str(t, "%Y-%m-%dT%H:%M:%S%.f").unwrap();
        for (maintenant, voulue) in [
            ("2026-12-26T17:55:00.5", "date:2026-12-26T18:00"),
            ("2026-12-26T17:59:59.9", "date:2026-12-26T18:00"),
            ("2026-12-26T18:00:00", "date:2026-12-27T18:00"),
            ("2027-03-27T19:00:00", "date:2027-03-28T18:00"),
            ("2027-10-30T19:00:00", "date:2027-10-31T18:00"),
        ] {
            let couper = Demande::Couper { application: "a".into(), fin: Some("heure:18:00".into()) };
            let Demande::Couper { fin, .. } = dater(couper, a(maintenant)) else { unreachable!() };
            assert_eq!(fin.as_deref(), Some(voulue), "{maintenant}");
        }
        assert_eq!(secondes(None, a("2026-12-26T18:00:00")), Some(0), "sans fin dite");
        assert_eq!(secondes(Some("date:2026-12-26T18:00"), a("2026-12-26T18:00:01")), None, "passée");
    }
}
