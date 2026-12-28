// SPDX-License-Identifier: GPL-3.0-or-later
//! Aide et diagnostic : une panne, la mesure qui l'explique, puis un geste.
use std::sync::mpsc::Sender;

use abib_widgets::page::Bouton;
use abib_widgets::{Dire, Geste, Page, Suite};

use crate::catalogue::Rubrique;
use crate::services::Services;

abib_textes::textes!("assistant");

/// Phrase, bouton, action, cible, annulable.
pub(crate) type Cause = (String, String, String, String, bool);
/// La panne, ses causes, puis les contrôles faits.
pub(crate) type Conclusion = (String, Vec<Cause>, Vec<(String, String)>);

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Quoi {
    Demande,
    Panne(String),
    Agir(usize),
    Autres,
    Defaire,
    Rapport,
    Texte,
    CopierRapport,
    Page(String),
    Arreter,
    Retour,
    /// Une rubrique des Réglages.
    Aller(Rubrique),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Demande {
    Pannes,
    Chercher(String),
    Diagnostiquer(String),
    Observer(String),
    Arreter(u32),
    Conclure(u32),
    Agir(u32, u32),
    Defaire(u32),
    Rapport(u32),
    Page(String),
    Ouvrir(String),
}

#[derive(Clone, Debug)]
pub(crate) enum Reponse {
    Pannes(Vec<(String, String)>),
    Trouvees(String, Vec<(String, String)>),
    Partie(u32),
    Conclue(Conclusion),
    /// Vrai : la dernière action peut s'annuler.
    Faite(bool),
    Defaite,
    Rapport(String),
    Page(String),
    Ouverte,
    Ratee(String),
    Progression(u32, String, u8),
    /// La demande, et ce qu'elle a donné.
    De(Demande, Box<Reponse>),
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Vue {
    #[default]
    Liste,
    Mesure,
    Conclusion,
    Rapport,
    Page,
}

#[derive(Debug, Default)]
pub(crate) struct Aide {
    vue: Vue,
    demande: String,
    pannes: Vec<(String, String)>,
    trouvees: Vec<(String, String)>,
    operation: Option<u32>,
    /// Le diagnostic demandé, tant qu'il n'a pas dit son numéro.
    attendue: Option<Demande>,
    part: u8,
    observe: bool,
    conclusion: Conclusion,
    toutes: bool,
    defaisable: bool,
    texte: String,
    /// La page d'où l'on vient.
    avant: Vue,
    mot: String,
    rate: bool,
}

fn dire(cle: &str) -> String {
    textes().dire(cle, &[])
}

/// Où mène « ouvrir », quand c'est ici.
fn rubrique(cible: &str) -> Option<Rubrique> {
    Some(match cible {
        "reseau" | "tout-coupe" => Rubrique::Reseau,
        "stockage" | "sauvegarde" => Rubrique::Stockage,
        "son" => Rubrique::Son,
        "mises-a-jour" => Rubrique::Versions,
        "imprimante" | "imprimantes" => Rubrique::Imprimantes,
        "ecran" => Rubrique::Ecran,
        "clavier" => Rubrique::Clavier,
        "applications" | "temoin" => Rubrique::Applications,
        "accessibilite" => Rubrique::Acces,
        "peripheriques" => Rubrique::Machine,
        _ => return None,
    })
}

fn dossier(nom: &str) -> Option<String> {
    let dirs = std::fs::read_to_string(abib_machine::configuration().join("user-dirs.dirs")).ok()?;
    let brut = dirs
        .lines()
        .find_map(|l| l.strip_prefix(&format!("{nom}=\"$HOME/")))?
        .trim_end_matches('"')
        .to_owned();
    Some(format!("{}/{brut}", std::env::var("HOME").ok()?))
}

/// Ce qui s'ouvre ailleurs que dans les Réglages. La liste est fermée.
fn ouvrir(services: &Services, cible: &str) -> Result<(), String> {
    let commande: Vec<String> = match cible {
        "corbeille" => vec!["/usr/bin/gio".into(), "open".into(), "trash:///".into()],
        "telechargements" => {
            let lieu = dossier("XDG_DOWNLOAD_DIR").ok_or("dossier absent")?;
            vec!["/usr/bin/gio".into(), "open".into(), lieu]
        }
        "heure" => vec!["/usr/bin/cosmic-settings".into(), "time".into()],
        // L'adresse que NetworkManager interroge déjà : aucune destination de plus (C3).
        "portail" => {
            let adresse =
                services.adresse_du_portail().filter(|a| a.starts_with("http")).ok_or("sans adresse")?;
            vec!["/usr/bin/gio".into(), "open".into(), adresse]
        }
        _ => return Err("cible inconnue".into()),
    };
    let etat = std::process::Command::new("/usr/bin/systemd-run")
        .args(["--user", "--collect", "--quiet", "--slice=app.slice", "--"])
        .args(commande)
        .status()
        .map_err(|e| e.to_string())?;
    if etat.success() { Ok(()) } else { Err(etat.to_string()) }
}

pub(crate) fn servir<M: Send + 'static>(demande: Demande, voix: Dire<M>, emballer: fn(Reponse) -> M) {
    std::thread::spawn(move || {
        let s = Services::ouvrir();
        let pour = demande.clone();
        let reponse = match demande {
            Demande::Pannes => s.aide("Pannes", &()).map(Reponse::Pannes),
            Demande::Chercher(q) => s.aide("Aide", &q.as_str()).map(|t| Reponse::Trouvees(q.clone(), t)),
            Demande::Diagnostiquer(p) => s.aide("Diagnostiquer", &p.as_str()).map(Reponse::Partie),
            Demande::Observer(p) => s.aide("Observer", &p.as_str()).map(Reponse::Partie),
            Demande::Arreter(n) => match s.aide::<_, ()>("Arreter", &n) {
                Ok(()) => return,
                Err(e) => Err(e),
            },
            Demande::Conclure(n) => s.aide("Conclusion", &n).map(Reponse::Conclue),
            Demande::Agir(n, rang) => s.aide("Agir", &(n, rang)).map(Reponse::Faite),
            Demande::Defaire(n) => s.aide::<_, ()>("Defaire", &n).map(|()| Reponse::Defaite),
            Demande::Rapport(n) => s.aide("Rapport", &n).map(Reponse::Rapport),
            Demande::Page(id) => s.aide("Page", &id.as_str()).map(Reponse::Page),
            Demande::Ouvrir(cible) => ouvrir(&s, &cible).map(|()| Reponse::Ouverte),
        };
        voix.dire(emballer(Reponse::De(pour, Box::new(reponse.unwrap_or_else(Reponse::Ratee)))));
    });
}

impl Aide {
    pub(crate) fn lieu(&self) -> usize {
        self.vue as usize
    }

    pub(crate) fn annonce(&self) -> String {
        match (self.vue, self.conclusion.1.first()) {
            _ if !self.mot.is_empty() => self.mot.clone(),
            (Vue::Conclusion, Some((phrase, ..))) => phrase.clone(),
            (Vue::Mesure, _) => dire("aide-mesure"),
            _ => String::new(),
        }
    }

    fn titre_de(&self, panne: &str) -> String {
        self.pannes.iter().find(|(id, _)| id == panne).map_or_else(|| dire("aide-titre"), |(_, t)| t.clone())
    }

    fn aller(&mut self, vue: Vue) {
        self.avant = self.vue;
        self.vue = vue;
        self.mot.clear();
    }

    pub(crate) fn page(&self, page: &mut Page<Quoi>) {
        let titre = match self.vue {
            Vue::Liste => dire("aide-titre"),
            Vue::Rapport => dire("aide-rapport-titre"),
            Vue::Page => String::new(),
            Vue::Mesure | Vue::Conclusion => self.titre_de(&self.conclusion.0),
        };
        if self.vue != Vue::Page {
            page.tete(&titre, &dire(if self.vue == Vue::Liste { "aide-sous-titre" } else { "aide-ici" }));
        }
        if !self.mot.is_empty() {
            if self.rate { page.erreur(&self.mot) } else { page.note(&self.mot) }
        }
        match self.vue {
            Vue::Liste => self.liste(page),
            Vue::Mesure => {
                let cle = if self.observe { "aide-observe" } else { "aide-mesure" };
                page.progres(Some(f32::from(self.part) / 100.0), &dire(cle));
                page.texte(&dire(cle));
                page.boutons([(dire("aide-arreter"), Bouton::Simple, Quoi::Arreter)]);
            }
            Vue::Conclusion => self.conclusion(page),
            Vue::Rapport => {
                page.note(&dire("aide-rapport-dit"));
                for ligne in self.texte.lines().filter(|l| !l.is_empty()) {
                    page.texte(ligne);
                }
                page.boutons([
                    (dire("aide-copier"), Bouton::Principal, Quoi::CopierRapport),
                    (dire("aide-retour"), Bouton::Lien, Quoi::Retour),
                ]);
            }
            Vue::Page => {
                let mut lignes = self.texte.lines();
                page.tete(lignes.next().unwrap_or_default().trim_start_matches("# "), &dire("aide-ici"));
                for ligne in lignes.filter(|l| !l.is_empty()) {
                    page.texte(ligne);
                }
                let mut boutons = Vec::new();
                if self.pannes.iter().any(|(id, _)| *id == self.conclusion.0) && self.avant == Vue::Liste {
                    boutons.push((
                        dire("aide-chercher"),
                        Bouton::Principal,
                        Quoi::Panne(self.conclusion.0.clone()),
                    ));
                }
                boutons.push((dire("aide-retour"), Bouton::Lien, Quoi::Retour));
                page.boutons(boutons);
            }
        }
    }

    fn liste(&self, page: &mut Page<Quoi>) {
        page.champ(&dire("aide-demande"), &self.demande, &dire("aide-indice"), false, Quoi::Demande);
        if self.demande.trim().is_empty() {
            page.section(&dire("aide-pannes"));
            for (id, titre) in &self.pannes {
                page.rangee(titre, "", "", false, Some(Quoi::Panne(id.clone())));
            }
            return;
        }
        for (id, titre) in &self.trouvees {
            let panne = self.pannes.iter().any(|(p, _)| p == id);
            let detail = dire(if panne { "aide-genre-panne" } else { "aide-genre-page" });
            let quoi = if panne { Quoi::Panne(id.clone()) } else { Quoi::Page(id.clone()) };
            page.rangee(titre, &detail, "", false, Some(quoi));
        }
        if self.trouvees.is_empty() {
            page.note(&dire("assistant-inconnue"));
        }
    }

    fn conclusion(&self, page: &mut Page<Quoi>) {
        let (_, causes, controles) = &self.conclusion;
        let montrees = if self.toutes { causes.len() } else { 1 };
        for (i, (phrase, bouton, action, _, annulable)) in causes.iter().take(montrees).enumerate() {
            page.texte(phrase);
            // DIA-004 : le mot est à côté du bouton, avant l'appui.
            if !matches!(action.as_str(), "aide" | "ouvrir" | "observer") {
                page.note(&dire(if *annulable { "aide-annulable" } else { "aide-definitif" }));
            }
            let genre = if i == 0 { Bouton::Principal } else { Bouton::Simple };
            page.boutons([(bouton.clone(), genre, Quoi::Agir(i))]);
        }
        if self.defaisable {
            page.boutons([(dire("aide-defaire"), Bouton::Simple, Quoi::Defaire)]);
        }
        if !self.toutes && causes.len() > 1 {
            page.boutons([(dire("aide-autres"), Bouton::Lien, Quoi::Autres)]);
        }
        page.section(&dire("aide-controles"));
        for (nom, valeur) in controles {
            page.rangee(nom, "", valeur, false, None);
        }
        page.espace(12.0);
        page.boutons([
            (dire("aide-lire"), Bouton::Simple, Quoi::Texte),
            (dire("aide-rapport"), Bouton::Simple, Quoi::Rapport),
            (dire("aide-retour"), Bouton::Lien, Quoi::Retour),
        ]);
    }

    fn demander(&mut self, voie: &Sender<Demande>, demande: Demande) {
        self.mot.clear();
        #[expect(clippy::let_underscore_must_use, reason = "la voie est fermée : personne n'attend plus")]
        let _ = voie.send(demande);
    }

    /// Un nouveau diagnostic. Plus rien de l'ancien ne vaut.
    fn lancer(&mut self, voie: &Sender<Demande>, demande: Demande) {
        (self.operation, self.attendue) = (None, Some(demande.clone()));
        self.demander(voie, demande);
    }

    /// Cette réponse concerne-t-elle ce qui est à l'écran ?
    fn vaut(&self, pour: &Demande) -> bool {
        match pour {
            Demande::Diagnostiquer(_) | Demande::Observer(_) => self.attendue.as_ref() == Some(pour),
            Demande::Conclure(n) | Demande::Agir(n, _) | Demande::Defaire(n) | Demande::Rapport(n) => {
                self.operation == Some(*n)
            }
            _ => true,
        }
    }

    pub(crate) fn chercher(&mut self, panne: String, voie: &Sender<Demande>) {
        self.aller(Vue::Mesure);
        (self.part, self.observe, self.toutes, self.defaisable) = (0, false, false, false);
        self.conclusion = (panne.clone(), Vec::new(), Vec::new());
        self.lancer(voie, Demande::Diagnostiquer(panne));
    }

    pub(crate) fn geste(&mut self, quoi: Quoi, geste: Geste, voie: &Sender<Demande>) -> Suite<Quoi> {
        match (quoi, geste) {
            (Quoi::Demande, Geste::Ecrire(texte)) => {
                self.demande.clone_from(&texte);
                self.demander(voie, Demande::Chercher(texte));
            }
            (Quoi::Demande, Geste::Valider) => {
                if let Some((id, _)) = self.trouvees.first().cloned() {
                    self.chercher(id, voie);
                }
            }
            (quoi, Geste::Toucher) => match quoi {
                Quoi::Panne(id) => self.chercher(id, voie),
                Quoi::Page(id) => self.demander(voie, Demande::Page(id)),
                Quoi::Texte => self.demander(voie, Demande::Page(self.conclusion.0.clone())),
                Quoi::Autres => self.toutes = true,
                Quoi::Arreter => {
                    if let Some(n) = self.operation {
                        self.demander(voie, Demande::Arreter(n));
                    }
                    (self.operation, self.attendue) = (None, None);
                    self.vue = Vue::Liste;
                }
                Quoi::Retour => {
                    self.vue =
                        if matches!(self.vue, Vue::Page | Vue::Rapport) && self.avant == Vue::Conclusion {
                            Vue::Conclusion
                        } else {
                            Vue::Liste
                        };
                    self.mot.clear();
                }
                Quoi::Agir(rang) => return self.agir(rang, voie),
                Quoi::Defaire => {
                    if let Some(n) = self.operation {
                        self.demander(voie, Demande::Defaire(n));
                    }
                }
                Quoi::Rapport => {
                    if let Some(n) = self.operation {
                        self.demander(voie, Demande::Rapport(n));
                    }
                }
                Quoi::CopierRapport => {
                    self.mot = dire("aide-copie");
                    return Suite::Copier(self.texte.clone());
                }
                Quoi::Demande | Quoi::Aller(_) => {}
            },
            _ => {}
        }
        Suite::Rien
    }

    fn agir(&mut self, rang: usize, voie: &Sender<Demande>) -> Suite<Quoi> {
        let Some((_, _, action, cible, _)) = self.conclusion.1.get(rang).cloned() else { return Suite::Rien };
        match (action.as_str(), self.operation) {
            ("aide", _) => self.demander(voie, Demande::Page(cible)),
            ("observer", _) => {
                self.aller(Vue::Mesure);
                (self.observe, self.part) = (true, 0);
                self.lancer(voie, Demande::Observer(cible));
            }
            ("ouvrir", _) if cible == "redemarrer" => {
                (self.mot, self.rate) = (dire("aide-redemarrer"), false);
            }
            ("ouvrir", _) => match rubrique(&cible) {
                Some(r) => return Suite::Tenir(Quoi::Aller(r)),
                None => self.demander(voie, Demande::Ouvrir(cible)),
            },
            (_, Some(n)) => {
                self.demander(voie, Demande::Agir(n, u32::try_from(rang).unwrap_or(0)));
            }
            _ => {}
        }
        Suite::Rien
    }

    pub(crate) fn recevoir(&mut self, reponse: Reponse, voie: &Sender<Demande>) {
        match reponse {
            Reponse::De(pour, reponse) if self.vaut(&pour) => {
                if matches!(*reponse, Reponse::Partie(_)) {
                    self.attendue = None;
                }
                self.recevoir(*reponse, voie);
            }
            // Arrêté avant d'avoir dit son numéro : il s'arrête maintenant.
            Reponse::De(_, reponse) => {
                if let Reponse::Partie(n) = *reponse {
                    #[expect(
                        clippy::let_underscore_must_use,
                        reason = "la voie est fermée : personne n'attend plus"
                    )]
                    let _ = voie.send(Demande::Arreter(n));
                }
            }
            Reponse::Pannes(pannes) => self.pannes = pannes,
            // Une réponse en retard sur la frappe ne remplace pas la bonne.
            Reponse::Trouvees(demande, trouvees) if demande == self.demande => self.trouvees = trouvees,
            Reponse::Trouvees(..) => {}
            Reponse::Partie(n) => {
                self.operation = Some(n);
                // Un diagnostic très court finit avant cette réponse : on demande, le service dit s'il n'a pas fini.
                self.demander(voie, Demande::Conclure(n));
            }
            Reponse::Progression(n, etape, part) if Some(n) == self.operation => match etape.as_str() {
                "prete" if self.vue == Vue::Mesure => self.demander(voie, Demande::Conclure(n)),
                "mesure" | "observation" => self.part = part,
                _ => {}
            },
            Reponse::Progression(..) => {}
            Reponse::Conclue(conclusion) if self.vue == Vue::Mesure => {
                self.conclusion = conclusion;
                self.aller(Vue::Conclusion);
            }
            Reponse::Conclue(_) => {}
            Reponse::Faite(annulable) => {
                self.defaisable = annulable;
                (self.mot, self.rate) = (dire("aide-faite"), false);
            }
            Reponse::Defaite => {
                self.defaisable = false;
                (self.mot, self.rate) = (dire("aide-defaite"), false);
            }
            Reponse::Rapport(texte) => {
                self.aller(Vue::Rapport);
                self.texte = texte;
            }
            Reponse::Page(texte) => {
                self.aller(Vue::Page);
                self.texte = texte;
            }
            Reponse::Ouverte => {}
            Reponse::Ratee(e) if e.contains("EnCours") => {}
            Reponse::Ratee(e) => {
                let absent = e.contains("ServiceUnknown") || e.contains("bus absent");
                if self.vue == Vue::Mesure {
                    self.vue = Vue::Liste;
                }
                let cle = if absent {
                    "aide-absente"
                } else if e.contains("assistant-inconnue") {
                    "assistant-inconnue"
                } else if e.contains("cause-partie") {
                    "aide-changee"
                } else if e.contains("reste-ouverte") {
                    "aide-reste-ouverte"
                } else if e.contains("change-depuis") {
                    "aide-change-depuis"
                } else {
                    "aide-ratee"
                };
                (self.mot, self.rate) = (dire(cle), true);
            }
        }
    }
}

#[cfg(test)]
mod essais {
    use std::sync::mpsc::channel;

    use super::*;

    fn cause(action: &str, cible: &str) -> Cause {
        ("La mémoire est pleine.".into(), "Fermer".into(), action.into(), cible.into(), false)
    }

    #[test]
    fn une_cause_mene_a_son_geste_et_a_lui_seul() {
        let (voie, demandes) = channel();
        let mut aide = Aide::default();
        aide.geste(Quoi::Panne("lenteur".into()), Geste::Toucher, &voie);
        aide.recevoir(Reponse::Partie(4), &voie);
        aide.recevoir(Reponse::Ratee("sn.abib.Erreur.Assistant.EnCours: 4".into()), &voie);
        assert_eq!(aide.vue, Vue::Mesure);
        let causes = vec![cause("fermer", "app-x.scope"), cause("ouvrir", "stockage")];
        aide.recevoir(Reponse::Conclue(("lenteur".into(), causes, Vec::new())), &voie);
        demandes.try_iter().for_each(drop);
        aide.geste(Quoi::Agir(0), Geste::Toucher, &voie);
        assert_eq!(demandes.try_iter().collect::<Vec<_>>(), [Demande::Agir(4, 0)]);
        let suite = aide.geste(Quoi::Agir(1), Geste::Toucher, &voie);
        assert!(matches!(suite, Suite::Tenir(Quoi::Aller(Rubrique::Stockage))));
        assert_eq!(demandes.try_iter().count(), 0);
    }

    #[test]
    fn dia_004_une_vieille_conclusion_ne_commande_pas_le_diagnostic_d_apres() {
        let (voie, demandes) = channel();
        let mut aide = Aide::default();
        let de = |d: Demande, r: Reponse| Reponse::De(d, Box::new(r));
        let panne = |p: &str| Demande::Diagnostiquer(p.into());
        let conclue = |p: &str| Reponse::Conclue((p.into(), vec![cause("fermer", p)], Vec::new()));
        aide.geste(Quoi::Panne("a".into()), Geste::Toucher, &voie);
        aide.recevoir(de(panne("a"), Reponse::Partie(4)), &voie);
        aide.geste(Quoi::Arreter, Geste::Toucher, &voie);
        aide.geste(Quoi::Panne("b".into()), Geste::Toucher, &voie);
        aide.recevoir(de(Demande::Conclure(4), conclue("a")), &voie);
        aide.recevoir(de(panne("b"), Reponse::Partie(5)), &voie);
        aide.recevoir(de(Demande::Conclure(4), conclue("a")), &voie);
        assert_eq!(aide.vue, Vue::Mesure);
        aide.recevoir(de(Demande::Conclure(5), conclue("b")), &voie);
        demandes.try_iter().for_each(drop);
        aide.geste(Quoi::Agir(0), Geste::Toucher, &voie);
        assert_eq!(demandes.try_iter().collect::<Vec<_>>(), [Demande::Agir(5, 0)]);
        assert_eq!(aide.conclusion.0, "b");

        aide.geste(Quoi::Panne("a".into()), Geste::Toucher, &voie);
        aide.geste(Quoi::Arreter, Geste::Toucher, &voie);
        demandes.try_iter().for_each(drop);
        aide.recevoir(de(panne("a"), Reponse::Partie(6)), &voie);
        assert_eq!(demandes.try_iter().collect::<Vec<_>>(), [Demande::Arreter(6)]);
    }

    #[test]
    fn chaque_page_que_le_diagnostic_ouvre_existe() {
        let pannes: serde_json::Value =
            serde_json::from_str(include_str!("../../abib-assistant/pannes.json")).expect("lisible");
        let ailleurs = ["corbeille", "telechargements", "heure", "portail", "redemarrer"];
        let regles = pannes["pannes"].as_array().expect("liste").iter();
        for r in regles.flat_map(|p| p["regles"].as_array().expect("liste")) {
            let cible = r["cible"].as_str().expect("texte");
            let connue = r["action"] != "ouvrir" || rubrique(cible).is_some() || ailleurs.contains(&cible);
            assert!(connue, "{cible}");
        }
    }
}
