// SPDX-License-Identifier: GPL-3.0-or-later
//! La fenêtre des Réglages : une rubrique à la fois, et tout ce qu'elle change se voit et s'annule.
use std::collections::BTreeMap;
use std::sync::mpsc::Sender;

use abib_jetons::{Ambiance, Contraste, Matiere, Teinte};
use abib_mouvement::Mouvements;
use abib_widgets::page::Bouton;
use abib_widgets::{Apparence, Controle, Dire, Fenetre, Geste, Ligne, Page, Suite, sans_accents};

use crate::aide::{self, Aide};
use crate::applis::{self, Applis};
use crate::bluetooth::{self, Bluetooth};
use crate::catalogue::{CATALOGUE, Definition, Genre, RUBRIQUES, Rubrique, Valeur, definition};
use crate::chiffre::{self, Chiffre};
use crate::cles::{self, Cles};
use crate::comptes::{self, Comptes};
use crate::connexions::{self, Connexions};
use crate::copies::{self, Copies};
use crate::ecran::Affichage;
use crate::ecrans::{self, Ecrans};
use crate::energie::{self, Energie};
use crate::enligne::{self, EnLigne};
use crate::epreuve::{Acte, Dit, Epreuve, Etape};
use crate::famille::{self, Famille};
use crate::impression::{self, Impression};
use crate::materiel::{self, Muet};
use crate::micrologiciels::{self, Micrologiciels};
use crate::ouvrier::{self, Etat, Ordre};
use crate::reprise::{self, Reprise};
use crate::services::{Cle, Reseau, Secret};
use crate::son::{self, Son};
use crate::textes;

const MOMENTS: [(&str, &str); 4] = [
    ("moment-15", "duree:900"),
    ("moment-60", "duree:3600"),
    ("moment-180", "duree:10800"),
    ("moment-soir", "heure:07:00"),
];
const AVIS: [&str; 3] = ["normale", "coupee", "exception"];

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Quoi {
    Rubrique(usize),
    Modifies,
    Recherche,
    Reglage(&'static str),
    Retablir(&'static str),
    Garder(&'static str),
    GarderEssai,
    Revenir,
    Reseau(String),
    Oublier(String),
    Identite,
    Serveur,
    Passe,
    Rejoindre,
    Renoncer,
    Internet(String),
    AvisDe(String),
    OublierTemoin,
    PartDuFil(u32),
    Verifier,
    Preparer,
    Demarrer(&'static str),
    Epingler,
    Copier,
    Exporter,
    Importer,
    Ailleurs(&'static str),
    Confirmer(Box<Quoi>),
    Copies(copies::Quoi),
    Reprise(reprise::Quoi),
    Applis(applis::Quoi),
    Bluetooth(bluetooth::Quoi),
    Connexions(connexions::Quoi),
    Comptes(comptes::Quoi),
    Chiffre(chiffre::Quoi),
    Micrologiciels(micrologiciels::Quoi),
    Cles(cles::Quoi),
    Energie(energie::Quoi),
    Famille(famille::Quoi),
    EnLigne(enligne::Quoi),
    Ecrans(ecrans::Quoi),
    Son(son::Quoi),
    Impression(impression::Quoi),
    Aide(aide::Quoi),
}

/// Les parts du disque proposées pour l'historique, en pour cent.
const PARTS: [u32; 3] = [5, 10, 20];
/// Celle d'`abib-fil` quand personne n'a choisi.
const PART_D_ORIGINE: u32 = 10;

fn part_du_disque(total: u64, part: u32) -> u64 {
    total.saturating_mul(u64::from(part)) / 100
}

#[derive(Debug)]
struct Entree {
    reseau: Reseau,
    secret: Secret,
    en_cours: bool,
}

pub(crate) struct Reglages {
    voie: Sender<Ordre>,
    /// La même voie, pour chaque page qui a la sienne.
    vers_copies: Sender<copies::Demande>,
    vers_aide: Sender<aide::Demande>,
    copies: Copies,
    reprise: Reprise,
    applis: Applis,
    bluetooth: Bluetooth,
    connexions: Connexions,
    comptes: Comptes,
    chiffre: Chiffre,
    micrologiciels: Micrologiciels,
    cles: Cles,
    energie: Energie,
    famille: Famille,
    en_ligne: EnLigne,
    ecrans: Ecrans,
    son: Son,
    impression: Impression,
    /// `None` : pas encore regardé.
    muets: Option<Vec<Muet>>,
    /// Pour les fils qui travaillent longtemps sans la voie commune.
    voix: Dire<Message>,
    aide: Aide,
    ici: Rubrique,
    cherche: String,
    etat: Etat,
    epreuve: Epreuve,
    entree: Option<Entree>,
    a_confirmer: Option<Quoi>,
    /// La dernière chose faite ou ratée, dite et montrée.
    mot: String,
    rate: bool,
}

#[derive(Clone, Debug)]
pub(crate) enum Message {
    Etat(Box<Etat>),
    /// Clé de texte, puis réussite.
    Fait(String, bool),
    Entre(Result<(), String>),
    /// Le numéro de l'essai, et ce qu'il dit. `None` : une seconde de moins.
    Epreuve(u32, Option<Dit>),
    Importe(Vec<String>),
    Copies(copies::Reponse),
    Reprise(reprise::Reponse),
    Applis(applis::Reponse),
    Windows(crate::windows::Reponse),
    Bluetooth(bluetooth::Reponse),
    Connexions(connexions::Reponse),
    Comptes(comptes::Reponse),
    Chiffre(chiffre::Reponse),
    Micrologiciels(micrologiciels::Reponse),
    Cles(cles::Reponse),
    Energie(energie::Reponse),
    Famille(famille::Reponse),
    EnLigne(enligne::Reponse),
    Ecrans(ecrans::Reponse),
    Son(son::Reponse),
    Impression(impression::Reponse),
    Materiel(Vec<Muet>),
    Aide(aide::Reponse),
}

/// Fait passer les demandes d'une page dans la voie commune.
fn relier<D: Send + 'static>(voie: &Sender<Ordre>, en: fn(D) -> Ordre) -> Sender<D> {
    let (vers, demandes) = std::sync::mpsc::channel();
    let voie = voie.clone();
    std::thread::spawn(move || demandes.iter().all(|d| voie.send(en(d)).is_ok()));
    vers
}

pub(crate) fn cle_valeur(d: &Definition, valeur: &str) -> String {
    let prefixe = match d.id {
        "ecran-noir" | "veille-batterie" | "veille-secteur" => "attente",
        "clavier-second" => "clavier",
        id => id,
    };
    format!("v-{prefixe}-{}", valeur.split('.').next().unwrap_or(valeur))
        .to_lowercase()
        .replace(['_', '/'], "-")
}

pub(crate) fn ambiance(sombre: bool) -> Ambiance {
    if sombre { Ambiance::Nuit } else { Ambiance::Jour }
}

/// Ce qu'une fenêtre d'ABIB lit avant de se peindre.
pub(crate) const APPARENCE: [&str; 6] = ["nuit", "contraste", "calme", "texte", "ambiance", "couleur"];

pub(crate) fn apparence(valeurs: &BTreeMap<&'static str, Valeur>) -> Apparence {
    let vrai = |id: &str| valeurs.get(id).is_some_and(|v| v.brute == "true");
    let nom = |id: &str| valeurs.get(id).map_or("", |v| v.brute.trim());
    Apparence {
        matiere: Matiere::nommee(nom("ambiance")).unwrap_or_default(),
        teinte: Teinte::nommee(nom("couleur")).unwrap_or_default(),
        ambiance: ambiance(vrai("nuit")),
        contraste: if vrai("contraste") { Contraste::Eleve } else { Contraste::Normal },
        mouvements: if vrai("calme") { Mouvements::Reduits } else { Mouvements::Vivants },
        echelle: valeurs.get("texte").and_then(|v| v.brute.parse().ok()).unwrap_or(100),
    }
}

impl Reglages {
    fn ordonner(&self, ordre: Ordre) {
        #[expect(clippy::let_underscore_must_use, reason = "la voie est fermée : personne n'attend plus")]
        let _ = self.voie.send(ordre);
    }

    fn valeur_en_mots(&self, d: &Definition, valeur: &str) -> String {
        let t = textes();
        match d.genre {
            Genre::Bascule => t.dire(if valeur == "true" { "oui" } else { "non" }, &[]),
            Genre::Curseur => t.dire("pour-cent", &[("n", valeur.parse::<u32>().unwrap_or(0).into())]),
            Genre::Choix(valeurs) if valeurs.contains(&valeur) => t.dire(&cle_valeur(d, valeur), &[]),
            // « America/Port-au-Prince » : la ville suffit.
            Genre::Choix(_) if d.id == "fuseau" => {
                valeur.rsplit('/').next().unwrap_or(valeur).replace('_', " ")
            }
            Genre::Choix(_) => valeur.to_uppercase(),
            Genre::Materiel => {
                if let Some(a) = Affichage::depuis(valeur) {
                    let mots = [("l", a.large.into()), ("h", a.haut.into()), ("e", a.echelle.into())];
                    return t.dire("affichage-valeur", &mots);
                }
                self.etat
                    .sorties
                    .iter()
                    .find(|(id, _)| id == valeur)
                    .map_or_else(|| valeur.to_owned(), |(_, nom)| nom.clone())
            }
        }
    }

    fn options(&self, d: &Definition, valeur: &str) -> Vec<String> {
        match d.genre {
            Genre::Choix(valeurs) => {
                let mut tous: Vec<String> = valeurs.iter().map(|v| (*v).to_owned()).collect();
                if !valeurs.contains(&valeur) {
                    tous.insert(0, valeur.to_owned());
                }
                tous
            }
            Genre::Materiel if d.id == "affichage" => {
                self.etat.affichages.iter().map(Affichage::valeur).collect()
            }
            Genre::Materiel => self.etat.sorties.iter().map(|(id, _)| id.clone()).collect(),
            Genre::Bascule | Genre::Curseur => Vec::new(),
        }
    }

    fn modifie(&self, d: &Definition) -> bool {
        let v = self.etat.valeurs.get(d.id);
        v.is_some_and(|v| !d.origine.is_empty() && (v.brute != d.origine || v.abimee))
    }

    fn modifies(&self) -> Vec<&'static Definition> {
        CATALOGUE.iter().filter(|d| self.modifie(d)).collect()
    }

    /// Sous le titre : ce qui est vrai maintenant, en une ligne.
    fn resume(&self) -> String {
        let t = textes();
        let dit = |id: &str| {
            let d = definition(id)?;
            Some(self.valeur_en_mots(d, &self.etat.valeurs.get(id)?.brute))
        };
        let actif = |id: &str| self.etat.valeurs.get(id).is_some_and(|v| v.brute == "true");
        let fiche = |i: usize| self.etat.fiche.get(i).map(|(_, v)| v.clone());
        let texte = match self.ici {
            Rubrique::Reseau => Some(self.etat.reseaux.iter().find(|r| r.ici).map_or_else(
                || {
                    t.dire(
                        if self.etat.valeurs.contains_key("reseau") { "sans-wifi" } else { "sans-carte" },
                        &[],
                    )
                },
                |r| t.dire("connecte-a", &[("nom", r.nom.clone().into())]),
            )),
            Rubrique::Ecran => dit("affichage"),
            Rubrique::Son if actif("muet") => Some(t.dire("r-muet", &[])),
            Rubrique::Son => dit("volume").map(|v| t.dire("volume-a", &[("part", v.into())])),
            Rubrique::Imprimantes => self.impression.habituelle(),
            Rubrique::Clavier => dit("clavier"),
            Rubrique::Energie => {
                self.etat.batterie.map(|part| t.dire("batterie-a", &[("n", u32::from(part).into())]))
            }
            Rubrique::Avis => {
                Some(t.dire(if actif("silence") { "avis-silence" } else { "avis-ouverts" }, &[]))
            }
            Rubrique::Apparence => Some(t.dire(if actif("nuit") { "ciel-nuit" } else { "ciel-jour" }, &[])),
            Rubrique::Acces => dit("texte").map(|v| t.dire("texte-a", &[("taille", v.into())])),
            Rubrique::Applications => {
                let n = self.etat.temoin.iter().flatten().filter(|(.., coupee)| *coupee).count();
                Some(t.dire("coupees", &[("n", u32::try_from(n).unwrap_or(0).into())]))
            }
            Rubrique::Comptes => Some(self.etat.compte.0.clone()),
            Rubrique::Stockage => self.etat.place.map(|(total, libre)| {
                t.dire(
                    "stockage-place",
                    &[("libre", t.taille(libre).into()), ("total", t.taille(total).into())],
                )
            }),
            Rubrique::Versions => {
                self.etat.version.as_ref().and_then(|v| v.as_ref().ok()).map(|v| v.courante.clone())
            }
            Rubrique::Aide => None,
            Rubrique::Assistant => Some(self.en_ligne.etat()),
            Rubrique::Machine => fiche(0),
            Rubrique::Modifies => {
                let n = u32::try_from(self.changes()).unwrap_or(0);
                Some(t.dire("modifies-n", &[("n", n.into())]))
            }
        };
        texte.unwrap_or_default()
    }

    fn montrer_reglage(&self, page: &mut Page<Quoi>, d: &'static Definition) {
        let t = textes();
        let Some(valeur) = self.etat.valeurs.get(d.id) else { return };
        let mots = self.valeur_en_mots(d, &valeur.brute);
        let controle = match d.genre {
            Genre::Bascule => Controle::Bascule(valeur.brute == "true", mots),
            Genre::Curseur => Controle::Curseur(valeur.brute.parse().unwrap_or(0), mots),
            Genre::Choix(_) | Genre::Materiel => {
                let options = self.options(d, &valeur.brute);
                let ici = options.iter().position(|o| *o == valeur.brute);
                Controle::Choix(options.iter().map(|o| self.valeur_en_mots(d, o)).collect(), ici)
            }
        };
        let mut ligne = Ligne::nouvelle(t.dire(&format!("r-{}", d.id), &[]), controle, Quoi::Reglage(d.id));
        let provisoire =
            d.echeance().and_then(|r| self.etat.provisoires.iter().find(|p| p.reglage == r.nom()));
        if let Some(p) = provisoire {
            let retour = self.valeur_en_mots(d, &p.retour);
            let quand = moment(&p.condition, p.reste);
            ligne.detail = t.dire("provisoire", &[("quand", quand.into()), ("retour", retour.into())]);
            ligne.liens = vec![
                (t.dire("garder", &[]), Quoi::Garder(d.id)),
                (t.dire("retablir", &[]), Quoi::Retablir(d.id)),
            ];
            ligne.provisoire = true;
        } else if valeur.abimee {
            ligne.detail = t.dire("abimee", &[]);
            ligne.liens = vec![(t.dire("reparer", &[]), Quoi::Retablir(d.id))];
        } else if self.modifie(d) {
            ligne.detail = t.dire("origine", &[("valeur", self.valeur_en_mots(d, d.origine).into())]);
            ligne.liens = vec![(t.dire("retablir", &[]), Quoi::Retablir(d.id))];
        }
        page.ligne(ligne);
    }

    fn reseaux(&self, page: &mut Page<Quoi>) {
        let t = textes();
        if let Some(entree) = &self.entree {
            self.entrer(page, entree);
            return;
        }
        if self.etat.valeurs.get("wifi").is_none_or(|v| v.brute != "true") {
            return page.dans(Quoi::Connexions, |p| self.connexions.liste(p));
        }
        page.section(&t.dire("reseaux", &[]));
        if self.etat.reseaux.is_empty() {
            page.note(&t.dire("reseaux-vide", &[]));
        }
        for r in &self.etat.reseaux {
            let detail = match (r.ici, r.connu, r.cle) {
                (true, ..) => "reseau-ici",
                (_, true, _) => "reseau-connu",
                (_, _, Cle::Aucune) => "reseau-ouvert",
                (_, _, Cle::MotDePasse) => "reseau-passe",
                (_, _, Cle::Entreprise) => "reseau-entreprise",
            };
            let force = t.dire("reseau-force", &[("n", u32::from(r.force).into())]);
            page.rangee(&r.nom, &t.dire(detail, &[]), &force, r.ici, Some(Quoi::Reseau(r.nom.clone())));
        }
        page.dans(Quoi::Connexions, |p| self.connexions.liste(p));
    }

    fn entrer(&self, page: &mut Page<Quoi>, entree: &Entree) {
        let t = textes();
        page.section(&t.dire("rejoindre-titre", &[("nom", entree.reseau.nom.clone().into())]));
        if entree.reseau.cle == Cle::Entreprise {
            page.note(&t.dire("entreprise-aide", &[]));
            page.champ(
                &t.dire("identite", &[]),
                &entree.secret.identite,
                &t.dire("identite-indice", &[]),
                false,
                Quoi::Identite,
            );
            page.champ(
                &t.dire("serveur", &[]),
                &entree.secret.serveur,
                &t.dire("serveur-indice", &[]),
                false,
                Quoi::Serveur,
            );
        }
        if entree.reseau.cle != Cle::Aucune {
            page.champ(&t.dire("passe", &[]), &entree.secret.passe, "", true, Quoi::Passe);
        }
        if entree.en_cours {
            page.progres(None, &t.dire("rejoindre-attente", &[]));
            page.note(&t.dire("rejoindre-attente", &[]));
        }
        page.boutons([
            (t.dire("rejoindre", &[]), Bouton::Principal, Quoi::Rejoindre),
            (t.dire("renoncer", &[]), Bouton::Lien, Quoi::Renoncer),
        ]);
    }

    fn applications(&self, page: &mut Page<Quoi>) {
        let t = textes();
        if self.etat.temoin.is_none() {
            page.texte(&t.dire("temoin-arrete", &[]));
        }
        page.dans(Quoi::Applis, |p| self.applis.liste(p, &self.etat.ouvertes));
        page.section(&t.dire("internet-section", &[]));
        page.note(&t.dire("applications-aide", &[]));
        for (cle, nom, jour, coupee) in self.etat.temoin.iter().flatten() {
            let mot = t.dire(if *coupee { "internet-coupe" } else { "internet-permis" }, &[]);
            let mut ligne =
                Ligne::nouvelle(nom.clone(), Controle::Bascule(!coupee, mot), Quoi::Internet(cle.clone()));
            ligne.detail = t.dire("envoye", &[("taille", t.taille(*jour).into())]);
            page.ligne(ligne);
        }
        page.section(&t.dire("effacer-section", &[]));
        self.irreversible(page, Quoi::OublierTemoin, "effacer-temoin", "effacer-temoin-dit");
    }

    /// Un bouton qui dit d'abord ce qu'il fait perdre, puis demande une seconde fois (C4).
    fn irreversible(&self, page: &mut Page<Quoi>, quoi: Quoi, cle: &str, dit: &str) {
        let t = textes();
        page.note(&t.dire(dit, &[]));
        if self.a_confirmer.as_ref() == Some(&quoi) {
            page.boutons([
                (t.dire(&format!("{cle}-oui"), &[]), Bouton::Irreversible, Quoi::Confirmer(Box::new(quoi))),
                (t.dire("renoncer", &[]), Bouton::Lien, Quoi::Renoncer),
            ]);
        } else {
            page.boutons([(t.dire(cle, &[]), Bouton::Simple, quoi)]);
        }
    }

    fn avis(&self, page: &mut Page<Quoi>) {
        let t = textes();
        page.section(&t.dire("avis-applications", &[]));
        let options: Vec<String> = AVIS.iter().map(|a| t.dire(&format!("avis-{a}"), &[])).collect();
        for (id, nom) in &self.etat.applications {
            let etat =
                self.etat.regles_avis.iter().find(|(a, _)| a == id).map_or(AVIS[0], |(_, e)| e.as_str());
            let ici = AVIS.iter().position(|a| *a == etat);
            page.ligne(Ligne::nouvelle(
                nom.clone(),
                Controle::Choix(options.clone(), ici),
                Quoi::AvisDe(id.clone()),
            ));
        }
    }

    fn versions(&self, page: &mut Page<Quoi>) {
        let t = textes();
        if abib_machine::sur_la_cle() {
            return page.texte(&t.dire("maj-cle", &[]));
        }
        let v = match &self.etat.version {
            None => return page.progres(None, &t.dire("lecture", &[])),
            Some(Err(_)) => return page.texte(&t.dire("maj-absente", &[])),
            Some(Ok(v)) => v,
        };
        page.rangee(&v.courante, &t.dire("version-courante", &[]), "", true, None);
        if !v.precedente.is_empty() {
            page.rangee(&v.precedente, &t.dire("version-precedente", &[]), "", false, None);
        }
        page.espace(14.0);
        if !v.erreur.is_empty() {
            page.erreur(&t.dire(&v.erreur, &[]));
        }
        if !v.refusee.is_empty() {
            page.note(&t.dire("version-refusee", &[("nom", v.refusee.clone().into())]));
        }
        let nom = [("nom", v.visee.clone().into())];
        match v.etape.as_str() {
            "telechargement" => {
                page.progres(
                    self.etat.progression.map(|p| f32::from(p) / 100.0),
                    &t.dire("maj-telechargement", &nom),
                );
                page.note(&t.dire("maj-telechargement", &nom));
            }
            "prete" => page.texte(&t.dire("maj-prete", &nom)),
            "retour" => page.texte(&t.dire("maj-retour", &nom)),
            "proposee" => {
                page.texte(&t.dire("maj-proposee", &nom));
                page.boutons([(t.dire("maj-preparer", &[]), Bouton::Principal, Quoi::Preparer)]);
            }
            _ => {
                // Après un refus ou un silence, dire « la dernière » serait faux (C12).
                if v.erreur.is_empty() {
                    page.texte(&t.dire("maj-a-jour", &[]));
                }
                page.boutons([(t.dire("maj-verifier", &[]), Bouton::Principal, Quoi::Verifier)]);
            }
        }
        let epinglee = self.etat.gardes.epinglee;
        let mot = t.dire(if epinglee { "epingle-oui" } else { "epingle-non" }, &[]);
        let mut ligne =
            Ligne::nouvelle(t.dire("epingle", &[]), Controle::Bascule(epinglee, mot), Quoi::Epingler);
        ligne.detail = t.dire("epingle-dit", &[]);
        page.ligne(ligne);
        if v.etape == "retour" {
            page.boutons([(t.dire("maj-rester", &[]), Bouton::Simple, Quoi::Demarrer("courante"))]);
        } else if !v.precedente.is_empty() {
            page.section(&t.dire("maj-revenir-titre", &[]));
            page.note(&t.dire("maj-revenir-dit", &[]));
            page.boutons([(t.dire("maj-revenir", &[]), Bouton::Simple, Quoi::Demarrer("precedente"))]);
        }
    }

    /// L'historique : ce qu'il prend, et la part du disque qu'on lui laisse (FIL-009).
    fn fil(&self, page: &mut Page<Quoi>) {
        let t = textes();
        let Some((poids, part)) = self.etat.fil else { return page.note(&t.dire("fil-arrete", &[])) };
        page.section(&t.dire("fil-titre", &[]));
        if let Some(poids) = poids {
            page.note(&t.dire("stockage-fil", &[("taille", t.taille(poids).into())]));
        }
        for choix in PARTS {
            let vaut = self.etat.place.map_or(0, |(total, _)| part_du_disque(total, choix));
            let mots = [("part", choix.into()), ("taille", t.taille(vaut).into())];
            let quoi = Quoi::PartDuFil(choix);
            page.option(
                &t.dire("fil-part", &mots),
                &t.dire("fil-part-vaut", &mots),
                choix == part,
                quoi.clone(),
            );
            if self.a_confirmer.as_ref() == Some(&quoi) {
                self.confirmer_la_part(page, choix);
            }
        }
        self.part_changee(page);
    }

    fn part_modifiee(&self) -> bool {
        self.etat.fil.is_some_and(|(_, part)| part != PART_D_ORIGINE)
    }

    fn changes(&self) -> usize {
        self.modifies().len() + usize::from(self.part_modifiee())
    }

    /// La part de l'historique vit dans son service, pas au catalogue. Elle suit les mêmes règles (REG-003, REG-006).
    fn part_changee(&self, page: &mut Page<Quoi>) {
        let Some((_, part)) = self.etat.fil.filter(|_| self.part_modifiee()) else { return };
        let t = textes();
        let en_mots = |part: u32| t.dire("fil-part", &[("part", part.into())]);
        let quoi = Quoi::PartDuFil(PART_D_ORIGINE);
        let valeur = Controle::Valeur(en_mots(part));
        let mut ligne =
            Ligne::nouvelle(t.dire("fil-titre", &[]), valeur, Quoi::Rubrique(self.rang_du_stockage()));
        ligne.detail = t.dire("origine", &[("valeur", en_mots(PART_D_ORIGINE).into())]);
        ligne.liens = vec![(t.dire("retablir", &[]), quoi.clone())];
        page.ligne(ligne);
        if self.ici != Rubrique::Stockage && self.a_confirmer.as_ref() == Some(&quoi) {
            self.confirmer_la_part(page, PART_D_ORIGINE);
        }
    }

    fn rang_du_stockage(&self) -> usize {
        RUBRIQUES.iter().position(|(r, _)| *r == Rubrique::Stockage).unwrap_or(0)
    }

    fn confirmer_la_part(&self, page: &mut Page<Quoi>, part: u32) {
        let t = textes();
        let vaut = self.etat.place.map_or(0, |(total, _)| part_du_disque(total, part));
        page.erreur(&t.dire("fil-part-perd", &[("taille", t.taille(vaut).into())]));
        page.boutons([
            (
                t.dire("fil-part-oui", &[]),
                Bouton::Irreversible,
                Quoi::Confirmer(Box::new(Quoi::PartDuFil(part))),
            ),
            (t.dire("renoncer", &[]), Bouton::Lien, Quoi::Renoncer),
        ]);
    }

    /// Ce choix ferait-il partir des états gardés ? Alors il prévient d'abord (C4).
    fn part_perd(&self, part: u32) -> bool {
        let ici = self.etat.fil.and_then(|(poids, _)| poids).zip(self.etat.place);
        // Dans le doute, on prévient.
        ici.is_none_or(|(poids, (total, _))| poids > part_du_disque(total, part))
    }

    fn stockage(&self, page: &mut Page<Quoi>) {
        let t = textes();
        if self.copies.occupe() {
            return page.dans(Quoi::Copies, |p| self.copies.page(p, self.etat.copies.as_deref()));
        }
        if self.reprise.occupe() {
            return page.dans(Quoi::Reprise, |p| self.reprise.page(p));
        }
        if let Some((total, libre)) = self.etat.place {
            #[allow(clippy::cast_precision_loss, reason = "une part de disque à l'écran")]
            let part = (total.saturating_sub(libre)) as f32 / total.max(1) as f32;
            let mots = [("libre", t.taille(libre).into()), ("total", t.taille(total).into())];
            page.espace(8.0);
            page.progres(Some(part), &t.dire("stockage-place", &mots));
        }
        self.fil(page);
        page.dans(Quoi::Cles, |p| self.cles.page(p));
        page.dans(Quoi::Copies, |p| self.copies.page(p, self.etat.copies.as_deref()));
        page.dans(Quoi::Reprise, |p| self.reprise.page(p));
        page.dans(Quoi::Chiffre, |p| self.chiffre.liste(p));
        crate::entretien::page(page, &self.etat.entretien);
        page.section(&t.dire("mes-reglages", &[]));
        page.note(&t.dire("export-dit", &[]));
        page.boutons([
            (t.dire("exporter", &[]), Bouton::Simple, Quoi::Exporter),
            (t.dire("importer", &[]), Bouton::Simple, Quoi::Importer),
        ]);
    }

    fn machine(&self, page: &mut Page<Quoi>) {
        let t = textes();
        for (nom, valeur) in &self.etat.fiche {
            page.ligne(Ligne::nouvelle(nom.clone(), Controle::Valeur(valeur.clone()), Quoi::Copier));
        }
        page.boutons([(t.dire("copier-resume", &[]), Bouton::Principal, Quoi::Copier)]);
        materiel::page(page, self.muets.as_deref());
        page.espace(12.0);
        page.note(&t.dire("licences", &[]));
    }

    fn appliquer(&mut self, d: &'static Definition, valeur: String) {
        if d.risque {
            // Sans la valeur d'avant, rien ne pourrait revenir : on n'essaie pas.
            let Some(avant) = self.etat.valeurs.get(d.id).map(|v| v.brute.clone()) else {
                return self.annoncer("rate-reglage", true);
            };
            if avant == valeur {
                return;
            }
            let retour = Acte::Regler(d.id.to_owned(), avant, d.garder_avant());
            if !self.epreuve.essayer(Acte::Regler(d.id.to_owned(), valeur.clone(), None), retour, &self.voix)
            {
                return self.annoncer("rate-reglage", true);
            }
            self.etat.valeurs.insert(d.id, Valeur { brute: valeur, abimee: false });
            return;
        }
        // La valeur se voit tout de suite. La relecture dira si elle a tenu.
        self.etat.valeurs.insert(d.id, Valeur { brute: valeur.clone(), abimee: false });
        self.ordonner(Ordre::Regler(d.id, valeur));
    }

    /// La question reste en haut de chaque page tant qu'elle attend.
    fn essai(&self, page: &mut Page<Quoi>) {
        let t = textes();
        let Some(etape) = self.epreuve.etape() else { return };
        page.section(&t.dire("essai", &[]));
        match etape {
            Etape::Pose => page.texte(&t.dire("essai-pose", &[])),
            Etape::Compte(n) => page.texte(&t.dire("essai-dit", &[("n", (n + 1).min(15).into())])),
            Etape::Rate => page.erreur(&t.dire("essai-reste", &[])),
        }
        page.boutons([
            (t.dire("essai-garder", &[]), Bouton::Principal, Quoi::GarderEssai),
            (t.dire("essai-revenir", &[]), Bouton::Simple, Quoi::Revenir),
        ]);
        if etape == Etape::Pose {
            page.eteindre_quoi(&Quoi::GarderEssai, &t.dire("essai-pose", &[]));
        }
    }

    fn annoncer(&mut self, cle: &str, rate: bool) {
        self.mot = textes().dire(cle, &[]);
        self.rate = rate;
    }

    fn aller(&mut self, ici: Rubrique) {
        self.ici = ici;
        self.cherche.clear();
        self.entree = None;
        self.a_confirmer = None;
        self.mot.clear();
        self.copies = Copies::default();
        self.reprise = Reprise::default();
        self.aide = Aide::default();
        self.ordonner(Ordre::Voir(ici));
        self.connexions = Connexions::default();
        self.comptes = Comptes::default();
        if ici == Rubrique::Comptes {
            Comptes::lire(&self.voix);
        }
        self.chiffre = Chiffre::default();
        self.micrologiciels = Micrologiciels::default();
        if ici == Rubrique::Versions {
            Micrologiciels::lire(&self.voix);
        }
        self.cles = Cles::default();
        if ici == Rubrique::Stockage {
            Cles::lire(&self.voix);
            Chiffre::lire(&self.voix);
        }
        self.energie = Energie::default();
        self.famille = Famille::default();
        self.en_ligne = EnLigne::default();
        if ici == Rubrique::Assistant {
            EnLigne::lire(&self.voix);
        }
        if ici == Rubrique::Comptes {
            Famille::lire(&self.voix);
        }
        if ici == Rubrique::Son {
            Son::suivre(&self.voix);
        }
        if ici == Rubrique::Ecran {
            Ecrans::lancer(&self.voix);
        }
        if ici == Rubrique::Machine {
            materiel::lancer(&self.voix);
        }
        if ici == Rubrique::Imprimantes {
            Impression::suivre(&self.voix);
        }
        if ici == Rubrique::Energie {
            Energie::suivre(&self.voix);
        }
        crate::origine::cesser();
        // L'ancienne page rend la radio invisible en partant.
        self.bluetooth = Bluetooth::default();
        if ici == Rubrique::Reseau {
            Connexions::lire(&self.voix);
            self.bluetooth = Bluetooth::suivre(&self.voix);
        }
        if ici == Rubrique::Applications {
            self.applis = Applis::nouvelles(None, None);
            Applis::lire(&self.voix);
        }
        if ici == Rubrique::Aide {
            self.ordonner(Ordre::Aide(aide::Demande::Pannes));
        }
    }

    fn rejoindre(&mut self) {
        if let Some(entree) = &mut self.entree {
            let manque = match entree.reseau.cle {
                Cle::Aucune => false,
                Cle::MotDePasse => entree.secret.passe.chars().count() < 8,
                Cle::Entreprise => {
                    entree.secret.passe.is_empty()
                        || entree.secret.identite.is_empty()
                        || !entree.secret.serveur.contains('.')
                }
            };
            if manque {
                let cle =
                    if entree.reseau.cle == Cle::Entreprise { "manque-entreprise" } else { "manque-passe" };
                return self.annoncer(cle, true);
            }
            entree.en_cours = true;
            let ordre = Ordre::Rejoindre(entree.reseau.clone(), Some(entree.secret.clone()));
            self.mot.clear();
            self.ordonner(ordre);
        }
    }

    fn geste_reglage(&mut self, d: &'static Definition, geste: Geste) -> Suite<Quoi> {
        let ancienne = self.etat.valeurs.get(d.id).map(|v| v.brute.clone()).unwrap_or_default();
        match geste {
            Geste::Toucher if d.genre == Genre::Bascule => {
                self.appliquer(d, (ancienne != "true").to_string());
            }
            Geste::Regler(v) => self.appliquer(d, v.to_string()),
            // Le menu des moments partage la voie des choix : une bascule n'en a pas d'autre.
            Geste::Choisir(i) if d.genre == Genre::Bascule => {
                if let (Some((_, condition)), Some(r)) = (MOMENTS.get(i), d.echeance()) {
                    let valeur = (ancienne != "true").to_string();
                    self.ordonner(Ordre::Provisoire(r.nom(), valeur, condition));
                }
            }
            Geste::Choisir(i) => {
                if let Some(v) = self.options(d, &ancienne).into_iter().nth(i) {
                    self.appliquer(d, v);
                }
            }
            Geste::Menu if d.genre == Genre::Bascule && d.echeance().is_some() => {
                let mots = MOMENTS.iter().map(|(cle, _)| textes().dire(cle, &[])).collect();
                return Suite::Proposer(Quoi::Reglage(d.id), mots);
            }
            _ => {}
        }
        Suite::Rien
    }

    fn faire(&mut self, quoi: Quoi) -> Suite<Quoi> {
        match quoi {
            Quoi::Rubrique(i) => {
                if let Some((r, _)) = RUBRIQUES.get(i) {
                    self.aller(*r);
                }
            }
            Quoi::Modifies => self.aller(Rubrique::Modifies),
            Quoi::Retablir(id) => {
                let Some(d) = definition(id) else { return Suite::Rien };
                let provisoire =
                    d.echeance().and_then(|r| self.etat.provisoires.iter().find(|p| p.reglage == r.nom()));
                match provisoire.map(|p| p.id) {
                    Some(n) => self.ordonner(Ordre::Finir(n)),
                    None if d.risque => self.appliquer(d, d.origine.to_owned()),
                    None => {
                        self.etat.valeurs.insert(id, Valeur { brute: d.origine.to_owned(), abimee: false });
                        self.ordonner(Ordre::Retablir(id));
                    }
                }
                return Suite::Tenir(Quoi::Reglage(id));
            }
            Quoi::Garder(id) => {
                let r = definition(id).and_then(Definition::echeance).map(abib_machine::Reglage::nom);
                if let Some(p) = self.etat.provisoires.iter().find(|p| Some(p.reglage.as_str()) == r) {
                    self.ordonner(Ordre::Garder(p.id));
                }
                return Suite::Tenir(Quoi::Reglage(id));
            }
            Quoi::GarderEssai => {
                if !self.epreuve.garder(&self.voix) {
                    self.annoncer("rate-reglage", true);
                }
            }
            Quoi::Revenir => {
                self.epreuve.revenir(&self.voix);
            }
            Quoi::Reseau(nom) => {
                let Some(r) = self.etat.reseaux.iter().find(|r| r.nom == nom).cloned() else {
                    return Suite::Rien;
                };
                if r.ici && self.connexions.ouvrir(&nom) {
                    return Suite::Rien;
                }
                if r.ici {
                    return Suite::Proposer(Quoi::Oublier(nom), vec![textes().dire("oublier-reseau", &[])]);
                }
                let direct = r.connu || r.cle == Cle::Aucune;
                self.entree = Some(Entree { reseau: r.clone(), secret: Secret::default(), en_cours: direct });
                self.mot.clear();
                if direct {
                    self.ordonner(Ordre::Rejoindre(r, None));
                } else {
                    return Suite::Tenir(if r.cle == Cle::Entreprise { Quoi::Identite } else { Quoi::Passe });
                }
            }
            Quoi::Rejoindre => self.rejoindre(),
            Quoi::Renoncer => {
                self.entree = None;
                self.a_confirmer = None;
                self.mot.clear();
            }
            Quoi::Internet(cle) => {
                if let Some(liste) = &mut self.etat.temoin
                    && let Some((_, _, _, coupee)) = liste.iter_mut().find(|(c, ..)| *c == cle)
                {
                    *coupee = !*coupee;
                    let ordre = Ordre::Couper(cle, *coupee);
                    self.ordonner(ordre);
                }
            }
            Quoi::PartDuFil(part) if !self.part_perd(part) => self.ordonner(Ordre::PartDuFil(part)),
            Quoi::OublierTemoin | Quoi::PartDuFil(_) => {
                self.a_confirmer = Some(quoi);
                // Jamais le bouton irréversible : le clavier attend sur « Renoncer ».
                return Suite::Tenir(Quoi::Renoncer);
            }
            Quoi::Confirmer(quoi) => {
                self.a_confirmer = None;
                match *quoi {
                    Quoi::OublierTemoin => self.ordonner(Ordre::OublierTemoin),
                    Quoi::PartDuFil(part) => self.ordonner(Ordre::PartDuFil(part)),
                    _ => {}
                }
            }
            Quoi::Verifier => {
                self.annoncer("maj-cherche", false);
                self.ordonner(Ordre::Verifier);
            }
            Quoi::Preparer => self.ordonner(Ordre::Preparer),
            Quoi::Epingler => self.ordonner(Ordre::Epingler(!self.etat.gardes.epinglee)),
            Quoi::Demarrer(version) => self.ordonner(Ordre::Demarrer(version)),
            Quoi::Copier => {
                self.annoncer("resume-copie", false);
                let lignes = self.etat.fiche.iter().map(|(n, v)| format!("{n}\u{a0}: {v}"));
                return Suite::Copier(lignes.collect::<Vec<_>>().join("\n"));
            }
            Quoi::Exporter => self.ordonner(Ordre::Exporter),
            Quoi::Importer => self.ordonner(Ordre::Importer),
            Quoi::Ailleurs(page) => self.ordonner(Ordre::Ouvrir(page)),
            Quoi::Reglage(_)
            | Quoi::Recherche
            | Quoi::Identite
            | Quoi::Serveur
            | Quoi::Passe
            | Quoi::AvisDe(_)
            | Quoi::Copies(_)
            | Quoi::Reprise(_)
            | Quoi::Applis(_)
            | Quoi::Bluetooth(_)
            | Quoi::Connexions(_)
            | Quoi::Comptes(_)
            | Quoi::Chiffre(_)
            | Quoi::Micrologiciels(_)
            | Quoi::Cles(_)
            | Quoi::Energie(_)
            | Quoi::Famille(_)
            | Quoi::EnLigne(_)
            | Quoi::Ecrans(_)
            | Quoi::Son(_)
            | Quoi::Impression(_)
            | Quoi::Aide(_)
            | Quoi::Oublier(_) => {}
        }
        Suite::Rien
    }
}

fn icone(rubrique: Rubrique) -> &'static [u8] {
    use abib_widgets::icone;
    match rubrique {
        Rubrique::Reseau => icone!("reseau"),
        Rubrique::Ecran => icone!("ecran"),
        Rubrique::Son => icone!("son"),
        Rubrique::Imprimantes => icone!("impression"),
        Rubrique::Clavier => icone!("clavier"),
        Rubrique::Energie => icone!("batterie"),
        Rubrique::Avis => icone!("avis"),
        Rubrique::Apparence => icone!("nuit"),
        Rubrique::Acces => icone!("accessibilite"),
        Rubrique::Applications => icone!("applications"),
        Rubrique::Comptes => icone!("compte"),
        Rubrique::Stockage => icone!("fil"),
        Rubrique::Versions => icone!("version"),
        Rubrique::Aide => icone!("secours"),
        Rubrique::Assistant => icone!("suivant"),
        Rubrique::Machine => icone!("disque"),
        Rubrique::Modifies => icone!("reglages"),
    }
}

/// La fin d'un réglage provisoire, en mots.
fn moment(condition: &str, reste: i64) -> String {
    let t = textes();
    if let Some(heure) = condition.strip_prefix("heure:") {
        return t.dire("jusqu-a", &[("heure", heure.into())]);
    }
    if reste < 0 {
        return t.dire("jusqu-a-la-suite", &[]);
    }
    t.dire("encore", &[("n", ((reste + 59) / 60).into())])
}

impl Fenetre for Reglages {
    type Quoi = Quoi;
    type Message = Message;
    const ID: &'static str = "io.github.abib17drame.Abib.Reglages";
    /// Toutes les rubriques se voient sans défiler.
    const TAILLE: (f64, f64) = (960.0, 740.0);

    fn ouvrir(dire: Dire<Message>) -> Self {
        let demandee = std::env::args().nth(1).and_then(|voulue| {
            RUBRIQUES
                .iter()
                .find(|(_, cle)| cle.strip_prefix("rub-") == Some(voulue.as_str()))
                .map(|(r, _)| *r)
        });
        // `etranger FICHIER` : un paquet fait pour un autre système.
        let etranger =
            std::env::args().nth(2).filter(|_| std::env::args().nth(1).as_deref() == Some("etranger"));
        // `ouvrir FICHIER` : aucune application ne le connaît.
        let sans_app =
            std::env::args().nth(2).filter(|_| std::env::args().nth(1).as_deref() == Some("ouvrir"));
        let defaut =
            if etranger.is_some() || sans_app.is_some() { Rubrique::Applications } else { Rubrique::Reseau };
        let ici = demandee.unwrap_or(defaut);
        if ici == Rubrique::Reseau {
            Connexions::lire(&dire);
        }
        if ici == Rubrique::Comptes {
            Comptes::lire(&dire);
        }
        if ici == Rubrique::Stockage {
            Cles::lire(&dire);
            Chiffre::lire(&dire);
        }
        if ici == Rubrique::Versions {
            Micrologiciels::lire(&dire);
        }
        if ici == Rubrique::Energie {
            Energie::suivre(&dire);
        }
        if ici == Rubrique::Comptes {
            Famille::lire(&dire);
        }
        if ici == Rubrique::Assistant {
            EnLigne::lire(&dire);
        }
        if ici == Rubrique::Son {
            Son::suivre(&dire);
        }
        if ici == Rubrique::Ecran {
            Ecrans::lancer(&dire);
        }
        if ici == Rubrique::Machine {
            materiel::lancer(&dire);
        }
        if ici == Rubrique::Imprimantes {
            Impression::suivre(&dire);
        }
        let bluetooth = if ici == Rubrique::Reseau { Bluetooth::suivre(&dire) } else { Bluetooth::default() };
        let applis = if ici == Rubrique::Applications {
            Applis::lire(&dire);
            Applis::nouvelles(etranger.as_deref(), sans_app.as_deref())
        } else {
            Applis::default()
        };
        let voie = ouvrier::lancer(ici, dire.clone());
        let (vers_copies, vers_aide) = (relier(&voie, Ordre::Copies), relier(&voie, Ordre::Aide));
        let mut aide = Aide::default();
        if ici == Rubrique::Aide {
            #[expect(clippy::let_underscore_must_use, reason = "la voie est fermée : personne n'attend plus")]
            let _ = vers_aide.send(aide::Demande::Pannes);
            // La Recherche ouvre une panne par son nom.
            if let Some(panne) = std::env::args().nth(2) {
                aide.chercher(panne, &vers_aide);
            }
        }
        Self {
            voie,
            vers_copies,
            vers_aide,
            copies: Copies::default(),
            reprise: Reprise::default(),
            applis,
            bluetooth,
            connexions: Connexions::default(),
            comptes: Comptes::default(),
            chiffre: Chiffre::default(),
            micrologiciels: Micrologiciels::default(),
            cles: Cles::default(),
            energie: Energie::default(),
            famille: Famille::default(),
            en_ligne: EnLigne::default(),
            ecrans: Ecrans::default(),
            son: Son::default(),
            impression: Impression::default(),
            muets: None,
            voix: dire,
            aide,
            ici,
            cherche: String::new(),
            etat: Etat::vite(),
            epreuve: Epreuve::default(),
            entree: None,
            a_confirmer: None,
            mot: String::new(),
            rate: false,
        }
    }

    fn nom(&self) -> String {
        let page = RUBRIQUES.iter().find(|(r, _)| *r == self.ici).map_or("", |(_, cle)| cle);
        textes().dire("reglages-page", &[("page", textes().dire(page, &[]).into())])
    }

    fn apparence(&self) -> Apparence {
        apparence(&self.etat.valeurs)
    }

    fn nuit(&mut self, sombre: bool) {
        let brute = sombre.to_string();
        self.etat.valeurs.insert("nuit", Valeur { brute, abimee: false });
    }

    fn lieu(&self) -> usize {
        let cherche = usize::from(!self.cherche.is_empty()) * 100;
        let etape = match self.ici {
            Rubrique::Stockage if self.chiffre.occupe() => self.chiffre.lieu(),
            Rubrique::Stockage if self.reprise.occupe() => self.reprise.lieu(),
            Rubrique::Stockage => self.copies.lieu(),
            Rubrique::Aide => self.aide.lieu(),
            Rubrique::Applications => self.applis.lieu(),
            Rubrique::Reseau if self.bluetooth.occupe() => self.bluetooth.lieu(),
            Rubrique::Reseau => self.connexions.lieu(),
            Rubrique::Comptes => self.comptes.lieu(),
            _ => 0,
        };
        cherche + etape * 1000 + RUBRIQUES.iter().position(|(r, _)| *r == self.ici).unwrap_or(99)
    }

    fn rubriques(&self) -> Vec<abib_widgets::Rubrique<Quoi>> {
        let t = textes();
        let libre = self.cherche.is_empty();
        let mut toutes: Vec<_> = RUBRIQUES
            .iter()
            .enumerate()
            .map(|(i, (r, cle))| abib_widgets::Rubrique {
                nom: t.dire(cle, &[]),
                icone: icone(*r),
                quoi: Quoi::Rubrique(i),
                ici: libre && self.ici == *r,
            })
            .collect();
        let n = self.changes();
        if n > 0 || self.ici == Rubrique::Modifies {
            toutes.push(abib_widgets::Rubrique {
                nom: t.dire("rub-modifies", &[("n", u32::try_from(n).unwrap_or(0).into())]),
                icone: icone(Rubrique::Modifies),
                quoi: Quoi::Modifies,
                ici: libre && self.ici == Rubrique::Modifies,
            });
        }
        toutes
    }

    fn recherche(&self) -> Option<(String, String, Quoi)> {
        Some((self.cherche.clone(), textes().dire("chercher", &[]), Quoi::Recherche))
    }

    fn page(&self, page: &mut Page<Quoi>) {
        let t = textes();
        self.essai(page);
        if !self.cherche.is_empty() {
            page.tete(&t.dire("trouve", &[]), &self.cherche);
            let mots: Vec<String> =
                sans_accents(&self.cherche).split_whitespace().map(str::to_owned).collect();
            let correspond = |d: &&Definition| {
                let valeurs: Vec<_> = self.options(d, "").iter().map(|v| self.valeur_en_mots(d, v)).collect();
                let (nom, mots_cles) =
                    (t.dire(&format!("r-{}", d.id), &[]), t.dire(&format!("m-{}", d.id), &[]));
                let texte = format!("{nom} {mots_cles} {}", valeurs.join(" "));
                let texte = sans_accents(&texte);
                mots.iter().all(|m| texte.contains(m)) && self.etat.valeurs.contains_key(d.id)
            };
            let trouves: Vec<_> = CATALOGUE.iter().filter(correspond).collect();
            for d in &trouves {
                self.montrer_reglage(page, d);
            }
            let rubriques: Vec<_> = RUBRIQUES
                .iter()
                .enumerate()
                .map(|(i, (_, cle))| (i, t.dire(cle, &[]), t.dire(&format!("m-{cle}"), &[])))
                .filter(|(_, nom, mots_cles)| {
                    let texte = sans_accents(&format!("{nom} {mots_cles}"));
                    mots.iter().all(|m| texte.contains(m))
                })
                .collect();
            for (i, nom, _) in &rubriques {
                page.rangee(nom, &t.dire("ouvrir-rubrique", &[]), "", false, Some(Quoi::Rubrique(*i)));
            }
            if trouves.is_empty() && rubriques.is_empty() {
                page.note(&t.dire("rien-trouve", &[]));
            }
            return;
        }
        if self.ici == Rubrique::Stockage && self.chiffre.occupe() {
            return page.dans(Quoi::Chiffre, |p| self.chiffre.page(p));
        }
        if self.ici == Rubrique::Comptes && self.famille.occupe() {
            return page.dans(Quoi::Famille, |p| self.famille.page(p));
        }
        if self.ici == Rubrique::Comptes && self.comptes.occupe() {
            return page.dans(Quoi::Comptes, |p| self.comptes.page(p));
        }
        if self.ici == Rubrique::Reseau && self.bluetooth.occupe() {
            return page.dans(Quoi::Bluetooth, |p| self.bluetooth.page(p));
        }
        if self.ici == Rubrique::Reseau && self.connexions.occupe() {
            return page.dans(Quoi::Connexions, |p| self.connexions.page(p));
        }
        if self.ici == Rubrique::Applications && self.applis.occupe() {
            return page.dans(Quoi::Applis, |p| self.applis.page(p, &self.etat.ouvertes));
        }
        if self.ici == Rubrique::Aide {
            return page.dans(Quoi::Aide, |p| self.aide.page(p));
        }
        if self.ici == Rubrique::Stockage && (self.copies.occupe() || self.reprise.occupe()) {
            return self.stockage(page);
        }
        let cle = RUBRIQUES.iter().find(|(r, _)| *r == self.ici).map_or("modifies-titre", |(_, cle)| cle);
        page.tete(&t.dire(cle, &[]), &self.resume());
        if !self.mot.is_empty() {
            if self.rate { page.erreur(&self.mot) } else { page.note(&self.mot) }
        }
        if self.ici == Rubrique::Modifies {
            let tous = self.modifies();
            for d in &tous {
                self.montrer_reglage(page, d);
            }
            self.part_changee(page);
            if tous.is_empty() && !self.part_modifiee() {
                page.note(&t.dire("modifies-vide", &[]));
            }
            return;
        }
        let avant = page.haut;
        for d in CATALOGUE.iter().filter(|d| d.rubrique == self.ici) {
            self.montrer_reglage(page, d);
        }
        let vide = (page.haut - avant).abs() < 1.0;
        match self.ici {
            Rubrique::Reseau if vide && !self.etat.valeurs.contains_key("reseau") => {
                page.note(&t.dire("reseau-absent", &[]))
            }
            Rubrique::Reseau => {
                self.reseaux(page);
                if self.entree.is_none() {
                    page.dans(Quoi::Bluetooth, |p| self.bluetooth.liste(p));
                }
            }
            Rubrique::Ecran => {
                page.dans(Quoi::Ecrans, |p| self.ecrans.page(p));
                page.espace(8.0);
                page.note(&t.dire("ecran-ailleurs", &[]));
                page.boutons([(t.dire("ecran-ouvrir", &[]), Bouton::Simple, Quoi::Ailleurs("displays"))]);
            }
            Rubrique::Son if vide => page.note(&t.dire("son-absent", &[])),
            Rubrique::Son => page.dans(Quoi::Son, |p| self.son.page(p)),
            Rubrique::Imprimantes => page.dans(Quoi::Impression, |p| self.impression.page(p)),
            Rubrique::Clavier => page.note(&t.dire("langue-dit", &[])),
            Rubrique::Energie => page.dans(Quoi::Energie, |p| self.energie.page(p)),
            Rubrique::Avis => self.avis(page),
            Rubrique::Applications => self.applications(page),
            Rubrique::Comptes => {
                page.dans(Quoi::Comptes, |p| self.comptes.liste(p));
                page.dans(Quoi::Famille, |p| self.famille.liste(p, self.comptes.personnes()));
                page.espace(12.0);
                page.boutons([(t.dire("compte-ouvrir", &[]), Bouton::Simple, Quoi::Ailleurs("users"))]);
            }
            Rubrique::Stockage => self.stockage(page),
            Rubrique::Versions => {
                self.versions(page);
                page.dans(Quoi::Micrologiciels, |p| self.micrologiciels.page(p));
            }
            Rubrique::Assistant => page.dans(Quoi::EnLigne, |p| self.en_ligne.page(p)),
            Rubrique::Machine => self.machine(page),
            _ => {}
        }
    }

    fn annonce(&self) -> String {
        match self.epreuve.etape() {
            // Une fois au début, une fois à cinq secondes : pas quinze.
            Some(Etape::Compte(..=5)) => return textes().dire("essai-bientot", &[]),
            Some(Etape::Rate) => return textes().dire("essai-reste", &[]),
            Some(_) => return textes().dire("essai", &[]),
            None => {}
        }
        match self.ici {
            Rubrique::Aide => self.aide.annonce(),
            Rubrique::Imprimantes if self.mot.is_empty() => self.impression.annonce().to_owned(),
            Rubrique::Assistant if self.mot.is_empty() => self.en_ligne.annonce().to_owned(),
            Rubrique::Energie if self.mot.is_empty() => self.energie.annonce().to_owned(),
            Rubrique::Comptes if self.mot.is_empty() && !self.famille.annonce().is_empty() => {
                self.famille.annonce().to_owned()
            }
            Rubrique::Comptes if self.mot.is_empty() => self.comptes.annonce().to_owned(),
            Rubrique::Reseau if !self.bluetooth.annonce().is_empty() => self.bluetooth.annonce(),
            Rubrique::Reseau if self.mot.is_empty() => self.connexions.annonce().to_owned(),
            Rubrique::Applications if self.mot.is_empty() => self.applis.annonce().to_owned(),
            Rubrique::Versions if !self.micrologiciels.annonce().is_empty() => {
                self.micrologiciels.annonce().to_owned()
            }
            Rubrique::Stockage if !self.chiffre.annonce().is_empty() => self.chiffre.annonce().to_owned(),
            Rubrique::Stockage if self.reprise.occupe() => self.reprise.annonce().to_owned(),
            Rubrique::Stockage if self.mot.is_empty() && !self.cles.annonce().is_empty() => {
                self.cles.annonce().to_owned()
            }
            Rubrique::Stockage if self.mot.is_empty() => self.copies.annonce().to_owned(),
            _ => self.mot.clone(),
        }
    }

    fn geste(&mut self, quoi: Quoi, geste: Geste) -> Suite<Quoi> {
        match (quoi, geste) {
            (Quoi::Recherche, Geste::Ecrire(texte)) => self.cherche = texte,
            (Quoi::Copies(quoi), geste) => {
                return self.copies.geste(quoi, geste, &self.vers_copies).vers(Quoi::Copies);
            }
            (Quoi::Impression(quoi), geste) => {
                return self.impression.geste(quoi, &geste, &self.voix).vers(Quoi::Impression);
            }
            (Quoi::Son(quoi), geste) => return self.son.geste(quoi, &geste, &self.voix).vers(Quoi::Son),
            (Quoi::Ecrans(quoi), geste) => {
                let Some((acte, retour)) = self.ecrans.essai(&quoi, &geste) else {
                    Ecrans::geste(quoi, &geste, &self.voix);
                    return Suite::Rien;
                };
                self.mot.clear();
                if !self.epreuve.essayer(acte, retour, &self.voix) {
                    self.annoncer("rate-reglage", true);
                    return Suite::Rien;
                }
                return Suite::Tenir(Quoi::GarderEssai);
            }
            (Quoi::Famille(quoi), geste) => {
                let suite = self.famille.geste(quoi, &geste, self.comptes.personnes(), &self.voix);
                return suite.vers(Quoi::Famille);
            }
            (Quoi::EnLigne(quoi), geste) => {
                return self.en_ligne.geste(quoi, &geste, &self.voix).vers(Quoi::EnLigne);
            }
            (Quoi::Energie(quoi), geste) => {
                return self.energie.geste(quoi, &geste, &self.voix).vers(Quoi::Energie);
            }
            (Quoi::Micrologiciels(quoi), geste) => {
                return self.micrologiciels.geste(&quoi, &geste, &self.voix).vers(Quoi::Micrologiciels);
            }
            (Quoi::Chiffre(quoi), geste) => {
                return self.chiffre.geste(quoi, geste, &self.voix).vers(Quoi::Chiffre);
            }
            (Quoi::Cles(quoi), geste) => {
                return self.cles.geste(quoi, &geste, &self.voix).vers(Quoi::Cles);
            }
            (Quoi::Comptes(quoi), geste) => {
                return self.comptes.geste(quoi, geste, &self.voix).vers(Quoi::Comptes);
            }
            (Quoi::Bluetooth(quoi), geste) => {
                return self.bluetooth.geste(quoi, geste).vers(Quoi::Bluetooth);
            }
            (Quoi::Connexions(quoi), geste) => {
                return self.connexions.geste(quoi, &geste, &self.voix).vers(Quoi::Connexions);
            }
            (Quoi::Applis(quoi), geste) => {
                let suite = self.applis.geste(quoi, &geste, &self.etat.ouvertes, &self.voix);
                return suite.vers(Quoi::Applis);
            }
            (Quoi::Reprise(quoi), geste) => {
                return self.reprise.geste(quoi, geste, &self.voix).vers(Quoi::Reprise);
            }
            (Quoi::Aide(quoi), geste) => match self.aide.geste(quoi, geste, &self.vers_aide) {
                Suite::Tenir(aide::Quoi::Aller(r)) => self.aller(r),
                suite => return suite.vers(Quoi::Aide),
            },
            (Quoi::Reglage(id), geste) => {
                if let Some(d) = definition(id) {
                    return self.geste_reglage(d, geste);
                }
            }
            (Quoi::AvisDe(id), Geste::Choisir(i)) => {
                if let Some(etat) = AVIS.get(i) {
                    self.etat.regles_avis.retain(|(a, _)| *a != id);
                    self.etat.regles_avis.push((id.clone(), (*etat).to_owned()));
                    self.ordonner(Ordre::Avis(id, etat));
                }
            }
            (Quoi::Oublier(nom), Geste::Choisir(_)) => self.ordonner(Ordre::OublierReseau(nom)),
            (champ @ (Quoi::Identite | Quoi::Serveur | Quoi::Passe), Geste::Ecrire(texte)) => {
                if let Some(entree) = &mut self.entree {
                    match champ {
                        Quoi::Identite => entree.secret.identite = texte,
                        Quoi::Serveur => entree.secret.serveur = texte,
                        _ => entree.secret.passe = texte,
                    }
                }
            }
            (Quoi::Identite, Geste::Valider) => return Suite::Tenir(Quoi::Serveur),
            (Quoi::Serveur, Geste::Valider) => return Suite::Tenir(Quoi::Passe),
            (Quoi::Passe, Geste::Valider) => self.rejoindre(),
            (quoi, Geste::Toucher) => return self.faire(quoi),
            _ => {}
        }
        Suite::Rien
    }

    fn recevoir(&mut self, message: Message) -> Suite<Quoi> {
        match message {
            Message::Etat(etat) => self.etat = *etat,
            Message::Copies(reponse) => {
                let confirmee = matches!(reponse, copies::Reponse::Confirmee);
                let suite = self.copies.recevoir(reponse);
                // La relecture du service suit d'une seconde : le bouton doit exister pour prendre le clavier.
                if let Suite::Tenir(copies::Quoi::Faire(id)) = &suite
                    && confirmee
                    && let Some(c) = self.etat.copies.iter_mut().flatten().find(|c| c.id == *id)
                {
                    "prete".clone_into(&mut c.presence);
                }
                return suite.vers(Quoi::Copies);
            }
            Message::Impression(reponse) => {
                return self.impression.recevoir(reponse).vers(Quoi::Impression);
            }
            Message::Materiel(muets) => self.muets = Some(muets),
            Message::Son(reponse) => return self.son.recevoir(reponse).vers(Quoi::Son),
            Message::Ecrans(reponse) => return self.ecrans.recevoir(reponse).vers(Quoi::Ecrans),
            Message::Famille(reponse) => return self.famille.recevoir(reponse).vers(Quoi::Famille),
            Message::EnLigne(reponse) => return self.en_ligne.recevoir(reponse).vers(Quoi::EnLigne),
            Message::Energie(reponse) => return self.energie.recevoir(reponse).vers(Quoi::Energie),
            Message::Micrologiciels(reponse) => {
                return self.micrologiciels.recevoir(reponse).vers(Quoi::Micrologiciels);
            }
            Message::Chiffre(reponse) => return self.chiffre.recevoir(reponse).vers(Quoi::Chiffre),
            Message::Cles(reponse) => return self.cles.recevoir(reponse).vers(Quoi::Cles),
            Message::Comptes(reponse) => return self.comptes.recevoir(reponse).vers(Quoi::Comptes),
            Message::Bluetooth(reponse) => return self.bluetooth.recevoir(reponse).vers(Quoi::Bluetooth),
            Message::Connexions(reponse) => {
                return self.connexions.recevoir(reponse).vers(Quoi::Connexions);
            }
            Message::Applis(reponse) => self.applis.recevoir(reponse),
            Message::Windows(reponse) => self.applis.windows(reponse),
            Message::Reprise(reponse) => {
                return self.reprise.recevoir(reponse, &self.voix).vers(Quoi::Reprise);
            }
            Message::Aide(reponse) => self.aide.recevoir(reponse, &self.vers_aide),
            Message::Fait(cle, bien) => self.annoncer(&cle, !bien),
            Message::Entre(Ok(())) => {
                self.entree = None;
                self.annoncer("wifi-entre", false);
            }
            Message::Entre(Err(cle)) => {
                if let Some(entree) = &mut self.entree {
                    entree.en_cours = false;
                    if entree.reseau.connu {
                        self.entree = None;
                    }
                }
                self.annoncer(&cle, true);
            }
            Message::Epreuve(_, None) => {}
            Message::Epreuve(numero, Some(dit)) => {
                let Some((dit, avant)) = self.epreuve.recevoir(numero, dit) else { return Suite::Rien };
                match dit {
                    Dit::Garde => self.annoncer("essai-garde", false),
                    Dit::Refuse(true) => self.annoncer("rate-reglage", true),
                    Dit::Revenu(true) => self.annoncer("essai-revenu", false),
                    _ => return Suite::Rien,
                }
                Ecrans::relire(&self.voix);
                if dit != Dit::Garde {
                    for acte in avant {
                        let Acte::Regler(id, brute, _) = acte else { continue };
                        if let Some(d) = definition(&id) {
                            self.etat.valeurs.insert(d.id, Valeur { brute, abimee: false });
                        }
                    }
                }
            }
            Message::Importe(refuses) => {
                let t = textes();
                let noms: Vec<_> =
                    refuses
                        .iter()
                        .map(|id| {
                            if definition(id).is_some() {
                                t.dire(&format!("r-{id}"), &[])
                            } else {
                                id.clone()
                            }
                        })
                        .collect();
                self.rate = false;
                self.mot = if noms.is_empty() {
                    t.dire("importe", &[])
                } else {
                    t.dire("importe-sauf", &[("noms", noms.join(", ").into())])
                };
            }
        }
        Suite::Rien
    }

    /// Une fermeture pendant un essai attend que l'ancien état soit revenu.
    fn fermer(&mut self) -> bool {
        let ferme = self.epreuve.fermer(&self.voix);
        if !ferme {
            self.annoncer("essai-reste", true);
        }
        ferme
    }
}
