// SPDX-License-Identifier: GPL-3.0-or-later
//! Le cadre d'un enfant : le parent le pose, l'enfant le lit (FAM-001).
use std::collections::BTreeMap;
use std::path::Path;

use abib_widgets::page::{Bouton, Controle, Ligne};
use abib_widgets::{Dire, Geste, Page, Suite};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::comptes::{Personne, administrer};
use crate::reglages::Message;

abib_textes::textes!("famille");

const REGLES: &str = "/var/lib/abib/famille.json";
const RESTES: &str = "/run/abib-famille";
const DEBUTS: [u32; 7] = [360, 420, 480, 540, 600, 720, 960];
const FINS: [u32; 7] = [1080, 1140, 1200, 1230, 1260, 1320, 1380];
const DUREES: [u32; 7] = [0, 30, 60, 90, 120, 180, 240];
const AGES: [u32; 5] = [0, 3, 7, 12, 16];
const ACCORDS: [u32; 3] = [15, 30, 60];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Regles {
    debut: u32,
    fin: u32,
    minutes: u32,
    age: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Quoi {
    Ouvrir(String),
    Horaires,
    Debut,
    Fin,
    Duree,
    Age,
    Enregistrer,
    Retirer,
    Accorder(String, u32),
    Retour,
}

#[derive(Clone, Debug)]
pub(crate) enum Reponse {
    Lu(BTreeMap<String, Regles>, Option<i64>),
    Fait(&'static str),
    Rate(String),
}

#[derive(Debug, Default)]
pub(crate) struct Famille {
    regles: BTreeMap<String, Regles>,
    /// Secondes qui restent à la personne présente.
    reste: Option<i64>,
    /// L'enfant dont on règle le cadre : compte, nom, brouillon.
    ici: Option<(String, String, Regles)>,
    attend: bool,
    mot: String,
    rate: bool,
}

fn dire(cle: &str) -> String {
    textes().dire(cle, &[])
}

fn heure(minutes: u32) -> String {
    let (h, m) = (minutes / 60, format!("{:02}", minutes % 60));
    textes().dire("heure", &[("h", h.into()), ("m", m.into())])
}

fn duree(minutes: u32) -> String {
    if minutes == 0 {
        return dire("sans-limite");
    }
    textes().dire("duree", &[("h", (minutes / 60).into()), ("m", (minutes % 60).into())])
}

fn age(ans: u32) -> String {
    if ans == 0 { dire("tous-ages") } else { textes().dire("age", &[("n", ans.into())]) }
}

fn moi() -> String {
    std::env::var("USER").unwrap_or_default()
}

fn relever() -> Reponse {
    let regles = abib_etat::lire(Path::new(REGLES)).ok().flatten().unwrap_or_default();
    let reste = std::fs::read_to_string(Path::new(RESTES).join(moi())).ok().and_then(|t| t.parse().ok());
    Reponse::Lu(regles, reste)
}

/// Lancé dans la session de l'enfant : il lit combien il reste, dans sa langue (FAM-003).
pub(crate) fn avertir() {
    let Reponse::Lu(_, Some(reste)) = relever() else { return };
    let minutes = u32::try_from((reste + 59) / 60).unwrap_or(1).max(1);
    let titre = textes().dire("avis", &[("n", minutes.into())]);
    crate::noter("avis de l'enfant", crate::services::aviser(&titre, &dire("avis-dit")));
}

impl Famille {
    pub(crate) fn lire(voix: &Dire<Message>) {
        let voix = voix.clone();
        std::thread::spawn(move || voix.dire(Message::Famille(relever())));
    }

    pub(crate) fn occupe(&self) -> bool {
        self.ici.is_some()
    }

    pub(crate) fn annonce(&self) -> &str {
        &self.mot
    }

    fn mot(&self, page: &mut Page<Quoi>) {
        if !self.mot.is_empty() {
            if self.rate { page.erreur(&self.mot) } else { page.note(&self.mot) }
        }
    }

    fn resume(r: Regles) -> String {
        let t = textes();
        let mut mots = Vec::new();
        if r.debut != r.fin {
            mots.push(t.dire("de-a", &[("debut", heure(r.debut).into()), ("fin", heure(r.fin).into())]));
        }
        if r.minutes > 0 {
            mots.push(t.dire("par-jour", &[("duree", duree(r.minutes).into())]));
        }
        if r.age > 0 {
            mots.push(t.dire("applis", &[("age", age(r.age).into())]));
        }
        if mots.is_empty() { dire("aucune-regle") } else { mots.join(" ") }
    }

    /// Sous la liste des comptes. Un enfant voit son cadre, un parent celui de chacun.
    pub(crate) fn liste(&self, page: &mut Page<Quoi>, personnes: &[Personne]) {
        let Some(moi) = personnes.iter().find(|p| p.ici) else { return };
        let mien = self.regles.get(&moi.compte);
        let autres: Vec<_> = personnes.iter().filter(|p| !p.ici && !p.administre).collect();
        if mien.is_none() && (!moi.administre || autres.is_empty()) {
            return;
        }
        page.section(&dire("famille"));
        self.mot(page);
        if let Some(regles) = mien {
            page.rangee(&dire("mon-cadre"), &Self::resume(*regles), "", false, None);
            if let Some(reste) = self.reste {
                let minutes = u32::try_from(reste / 60).unwrap_or(0);
                page.texte(&textes().dire("reste", &[("n", minutes.into())]));
            }
            page.note(&dire("demander-dit"));
            self.accords(page, &moi.compte);
        }
        if moi.administre {
            for p in autres {
                let regles = self.regles.get(&p.compte).copied().unwrap_or_default();
                page.rangee(&p.nom, &Self::resume(regles), "", false, Some(Quoi::Ouvrir(p.compte.clone())));
            }
        }
    }

    fn accords(&self, page: &mut Page<Quoi>, compte: &str) {
        if self.attend {
            return page.note(&dire("attente"));
        }
        page.boutons(ACCORDS.map(|n| {
            let mot = textes().dire("accorder", &[("n", n.into())]);
            (mot, Bouton::Simple, Quoi::Accorder(compte.to_owned(), n))
        }));
    }

    pub(crate) fn page(&self, page: &mut Page<Quoi>) {
        let Some((compte, nom, r)) = &self.ici else { return };
        page.tete(nom, &dire("cadre"));
        self.mot(page);
        page.texte(&dire("visible"));
        let horaires = r.debut != r.fin;
        let mot = dire(if horaires { "oui" } else { "non" });
        page.ligne(Ligne::nouvelle(dire("horaires"), Controle::Bascule(horaires, mot), Quoi::Horaires));
        let choix = |valeurs: &[u32], ici: u32, mot: fn(u32) -> String| {
            let place = valeurs.iter().position(|v| *v == ici);
            Controle::Choix(valeurs.iter().map(|v| mot(*v)).collect(), place)
        };
        if horaires {
            page.ligne(Ligne::nouvelle(dire("debut"), choix(&DEBUTS, r.debut, heure), Quoi::Debut));
            page.ligne(Ligne::nouvelle(dire("fin"), choix(&FINS, r.fin, heure), Quoi::Fin));
        }
        page.ligne(Ligne::nouvelle(dire("chaque-jour"), choix(&DUREES, r.minutes, duree), Quoi::Duree));
        let mut ligne = Ligne::nouvelle(dire("applications"), choix(&AGES, r.age, age), Quoi::Age);
        ligne.detail = dire("applications-dit");
        page.ligne(ligne);
        page.note(&dire("web"));
        page.espace(12.0);
        if self.attend {
            page.note(&dire("attente"));
        }
        page.boutons([
            (dire("enregistrer"), Bouton::Principal, Quoi::Enregistrer),
            (dire("retour"), Bouton::Lien, Quoi::Retour),
        ]);
        if self.regles.contains_key(compte) {
            page.section(&dire("en-plus"));
            page.note(&dire("en-plus-dit"));
            self.accords(page, compte);
            page.section(&dire("fin-du-cadre"));
            page.note(&dire("retirer-dit"));
            page.boutons([(dire("retirer"), Bouton::Simple, Quoi::Retirer)]);
        }
    }

    fn demander(&mut self, demande: Value, fait: &'static str, voix: &Dire<Message>) {
        if std::mem::replace(&mut self.attend, true) {
            return;
        }
        let voix = voix.clone();
        std::thread::spawn(move || {
            let issue = administrer("famille", &demande);
            let issue =
                issue.and_then(|v| v.get("fait").filter(|f| **f == true).map(drop).ok_or("rate".into()));
            voix.dire(Message::Famille(relever()));
            voix.dire(Message::Famille(issue.map_or_else(Reponse::Rate, |_| Reponse::Fait(fait))));
        });
    }

    pub(crate) fn geste(
        &mut self,
        quoi: Quoi,
        geste: &Geste,
        personnes: &[Personne],
        voix: &Dire<Message>,
    ) -> Suite<Quoi> {
        self.mot.clear();
        let place = |valeurs: &[u32], i: usize| valeurs.get(i).copied().unwrap_or_default();
        match (quoi, geste) {
            (Quoi::Ouvrir(compte), Geste::Toucher) => {
                let nom = personnes.iter().find(|p| p.compte == compte).map(|p| p.nom.clone());
                let regles = self.regles.get(&compte).copied().unwrap_or_default();
                self.ici = nom.map(|nom| (compte, nom, regles));
                return Suite::Tenir(Quoi::Horaires);
            }
            (Quoi::Accorder(compte, minutes), Geste::Toucher) => {
                let demande = json!({ "acte": "accorder", "compte": compte, "minutes": minutes });
                self.demander(demande, "accorde", voix);
            }
            (Quoi::Retour, Geste::Toucher) => {
                let compte = self.ici.take().map(|(compte, ..)| compte).unwrap_or_default();
                return Suite::Tenir(Quoi::Ouvrir(compte));
            }
            (Quoi::Enregistrer, Geste::Toucher) => {
                if let Some((compte, _, regles)) = self.ici.clone() {
                    let demande = json!({ "acte": "regler", "compte": compte, "regles": regles });
                    self.demander(demande, "enregistre", voix);
                }
            }
            (Quoi::Retirer, Geste::Toucher) => {
                if let Some((compte, _, regles)) = &mut self.ici {
                    *regles = Regles::default();
                    let demande = json!({ "acte": "retirer", "compte": compte });
                    self.demander(demande, "retire", voix);
                }
            }
            (quoi, geste) => {
                let Some((.., r)) = &mut self.ici else { return Suite::Rien };
                match (quoi, geste) {
                    (Quoi::Horaires, Geste::Toucher) => {
                        (r.debut, r.fin) = if r.debut == r.fin { (480, 1200) } else { (0, 0) };
                    }
                    (Quoi::Debut, Geste::Choisir(i)) => r.debut = place(&DEBUTS, *i),
                    (Quoi::Fin, Geste::Choisir(i)) => r.fin = place(&FINS, *i),
                    (Quoi::Duree, Geste::Choisir(i)) => r.minutes = place(&DUREES, *i),
                    (Quoi::Age, Geste::Choisir(i)) => r.age = place(&AGES, *i),
                    _ => {}
                }
            }
        }
        Suite::Rien
    }

    pub(crate) fn recevoir(&mut self, reponse: Reponse) -> Suite<Quoi> {
        match reponse {
            Reponse::Lu(regles, reste) => (self.regles, self.reste) = (regles, reste),
            Reponse::Fait(cle) => (self.mot, self.rate, self.attend) = (dire(cle), false, false),
            Reponse::Rate(cle) => {
                let cle =
                    if ["refuse", "rate-age"].contains(&cle.as_str()) { cle } else { "rate".to_owned() };
                (self.mot, self.rate, self.attend) = (dire(&cle), true, false);
            }
        }
        Suite::Rien
    }
}
