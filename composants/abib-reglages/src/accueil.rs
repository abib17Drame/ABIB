// SPDX-License-Identifier: GPL-3.0-or-later
//! Le premier démarrage : cinq questions, puis le bureau (ACC-001 à ACC-007). Aucun compte en ligne, aucun
//! téléchargement. Rien n'est créé avant la dernière question.
use std::collections::BTreeMap;
use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixStream;
use std::path::PathBuf;
use std::time::Duration;

use abib_jetons::Contraste;
use abib_textes::{Langue, Textes};
use abib_widgets::page::Bouton;
use abib_widgets::{Apparence, Controle, Dire, Fenetre, Geste, Ligne, Page, Suite};
use serde::{Deserialize, Serialize};

use crate::catalogue::definition;
use crate::services::{Cle, Reseau, Secret, Services};
use crate::{communs, greetd, machine};

const PRISE: &str = "/run/abib-accueil.sock";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
enum Etape {
    #[default]
    Langue,
    Clavier,
    Nom,
    Reseau,
    Lire,
}

impl Etape {
    const TOUTES: [Self; 5] = [Self::Langue, Self::Clavier, Self::Nom, Self::Reseau, Self::Lire];

    fn rang(self) -> usize {
        Self::TOUTES.iter().position(|e| *e == self).unwrap_or(0)
    }

    fn voisine(self, avant: bool) -> Self {
        let rang = if avant { self.rang().checked_sub(1) } else { Some(self.rang() + 1) };
        rang.and_then(|r| Self::TOUTES.get(r)).copied().unwrap_or(self)
    }
}

/// Ce qui survit à une coupure. Jamais le mot de passe.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
struct Gardes {
    etape: Etape,
    nom: String,
    langue: String,
    clavier: String,
    #[serde(default = "pays_d_origine")]
    pays: String,
    texte: String,
    contraste: bool,
}

fn pays_d_origine() -> String {
    "sn".into()
}

impl Default for Gardes {
    fn default() -> Self {
        Self {
            etape: Etape::Langue,
            nom: String::new(),
            langue: "fr_FR.UTF-8".into(),
            clavier: "fr-oss".into(),
            pays: pays_d_origine(),
            texte: "100".into(),
            contraste: false,
        }
    }
}

impl Gardes {
    /// Les réglages que la première session recevra.
    fn reglages(&self) -> BTreeMap<&'static str, String> {
        BTreeMap::from([
            ("langue", self.langue.clone()),
            ("clavier", self.clavier.clone()),
            ("pays", self.pays.clone()),
            ("texte", self.texte.clone()),
            ("contraste", self.contraste.to_string()),
        ])
    }
}

fn memoire() -> PathBuf {
    abib_machine::configuration().join("abib/accueil.json")
}

/// Pose les choix de l'accueil dans la session neuve, puis rend la main.
pub(crate) fn poser() {
    let recus = std::env::var("ABIB_ACCUEIL").unwrap_or_default();
    let recus: BTreeMap<String, String> = serde_json::from_str(&recus).unwrap_or_default();
    for (id, valeur) in recus {
        if let Some(d) = definition(&id).filter(|d| d.origine != valeur) {
            #[expect(
                clippy::let_underscore_must_use,
                reason = "refusé, le réglage garde sa valeur d'origine : la session s'ouvre"
            )]
            let _ = d.ecrire(&valeur);
        }
    }
}

#[derive(Serialize)]
struct Demande<'a> {
    nom: &'a str,
    passe: &'a str,
    langue: &'a str,
    clavier: &'a str,
    fuseau: &'a str,
}

#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
enum Reponse {
    Compte(String),
    Erreur(String),
}

/// Demande le compte, puis la session. L'erreur est la clé d'un texte.
fn creer(gardes: &Gardes, passe: &str) -> Result<(), String> {
    let demande = Demande {
        nom: &gardes.nom,
        passe,
        langue: &gardes.langue,
        clavier: &gardes.clavier,
        fuseau: crate::pays::fuseau(&gardes.pays),
    };
    let demander = || -> std::io::Result<Reponse> {
        let mut voie = UnixStream::connect(PRISE)?;
        voie.set_read_timeout(Some(Duration::from_secs(120)))?;
        writeln!(voie, "{}", serde_json::to_string(&demande)?)?;
        let mut ligne = String::new();
        BufReader::new(voie).read_line(&mut ligne)?;
        Ok(serde_json::from_str(&ligne)?)
    };
    let compte = match demander() {
        Ok(Reponse::Compte(nom)) => nom,
        Ok(Reponse::Erreur(cle)) => return Err(cle),
        Err(e) => {
            eprintln!("premier compte : {e}");
            return Err("rate".into());
        }
    };
    abib_etat::oter(memoire());
    let choix = serde_json::to_string(&gardes.reglages()).map_err(crate::perdu("choix", "rate-session"))?;
    let environnement = [
        "XDG_SESSION_TYPE=wayland".to_owned(),
        "XDG_CURRENT_DESKTOP=COSMIC".to_owned(),
        "XDG_SESSION_DESKTOP=COSMIC".to_owned(),
        format!("LANG={}", gardes.langue),
        format!("ABIB_ACCUEIL={choix}"),
    ];
    greetd::ouvrir(&compte, passe, &environnement)
        .map_err(|e| crate::perdu("session", "rate-session")(e).into())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Attente {
    Rien,
    Reseaux,
    Entree,
    Creation,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Quoi {
    Langue(&'static str, &'static str),
    Lecteur,
    Essai,
    Clavier,
    Pays,
    Nom,
    Passe,
    Reseau(usize),
    Cle,
    Rejoindre,
    AutreReseau,
    Taille,
    Contraste,
    Suite,
    Passer,
    Retour,
}

#[derive(Clone, Debug)]
pub(crate) enum Message {
    /// Les réseaux sans fil, et si un câble marche déjà.
    Reseaux(Vec<Reseau>, bool),
    Entre(Result<(), String>),
    Cree(Result<(), String>),
}

pub(crate) struct Accueil {
    dire: Dire<Message>,
    t: Textes,
    gardes: Gardes,
    passe: String,
    essai: String,
    reseaux: Vec<Reseau>,
    cable: bool,
    choisi: Option<Reseau>,
    cle: String,
    attente: Attente,
    lecteur: bool,
    /// L'étape où une coupure a eu lieu, si le mot de passe est à retaper d'abord.
    apres_nom: Option<Etape>,
    mot: String,
    rate: bool,
}

fn textes(langue: &str) -> Textes {
    let langue = if langue.starts_with("fr") { Langue::Francais } else { Langue::Anglais };
    Textes::nouveau(
        langue,
        include_str!("../../../textes/fr/accueil.ftl"),
        include_str!("../../../textes/en/accueil.ftl"),
    )
}

impl Accueil {
    fn t(&self, cle: &str) -> String {
        self.t.dire(cle, &[])
    }

    fn garder(&self) {
        #[expect(
            clippy::let_underscore_must_use,
            reason = "un disque plein n'empêche pas de continuer : seule la reprise se perd"
        )]
        let _ = abib_etat::garder(&memoire(), &self.gardes);
    }

    fn regler(id: &str, valeur: &str) {
        if let Some(d) = definition(id) {
            crate::noter(id, d.ecrire(valeur));
        }
    }

    fn aller(&mut self, etape: Etape) -> Suite<Quoi> {
        self.gardes.etape = etape;
        (self.mot, self.rate) = (String::new(), false);
        self.garder();
        match etape {
            Etape::Langue => Suite::Rien,
            Etape::Clavier => {
                self.essai.clear();
                Suite::Tenir(Quoi::Essai)
            }
            Etape::Nom => Suite::Tenir(Quoi::Nom),
            Etape::Reseau => {
                self.choisi = None;
                self.attente = Attente::Reseaux;
                let dire = self.dire.clone();
                std::thread::spawn(move || {
                    let services = Services::ouvrir();
                    dire.dire(Message::Reseaux(services.reseaux(), services.cable()));
                });
                Suite::Tenir(Quoi::Passer)
            }
            Etape::Lire => Suite::Tenir(Quoi::Suite),
        }
    }

    fn suite(&mut self) -> Suite<Quoi> {
        match self.gardes.etape {
            Etape::Nom if self.gardes.nom.trim().is_empty() => Suite::Tenir(Quoi::Nom),
            Etape::Nom if self.passe.is_empty() => Suite::Tenir(Quoi::Passe),
            Etape::Nom => {
                let suivante = self.apres_nom.take().unwrap_or(Etape::Reseau);
                self.aller(suivante)
            }
            Etape::Lire => {
                self.attente = Attente::Creation;
                (self.mot, self.rate) = (String::new(), false);
                let (dire, gardes, passe) = (self.dire.clone(), self.gardes.clone(), self.passe.clone());
                std::thread::spawn(move || dire.dire(Message::Cree(creer(&gardes, &passe))));
                Suite::Rien
            }
            etape => self.aller(etape.voisine(false)),
        }
    }

    fn entrer(&mut self) -> Suite<Quoi> {
        let Some(reseau) = self.choisi.clone() else { return Suite::Rien };
        if reseau.cle == Cle::MotDePasse && self.cle.is_empty() {
            return Suite::Tenir(Quoi::Cle);
        }
        self.attente = Attente::Entree;
        (self.mot, self.rate) = (String::new(), false);
        let secret = Secret { passe: self.cle.clone(), ..Secret::default() };
        let dire = self.dire.clone();
        std::thread::spawn(move || {
            dire.dire(Message::Entre(Services::ouvrir().rejoindre(&reseau, Some(&secret))));
        });
        Suite::Rien
    }

    fn page_nom(&self, page: &mut Page<Quoi>) {
        page.titre(&self.t("nom-titre"));
        page.champ(&self.t("nom"), &self.gardes.nom, "", false, Quoi::Nom);
        page.champ(&self.t("passe"), &self.passe, "", true, Quoi::Passe);
        page.note(&self.t("passe-note"));
        self.boutons(page, "nom-suite");
    }

    fn page_reseau(&self, page: &mut Page<Quoi>) {
        if let Some(reseau) = &self.choisi {
            page.titre(&self.t.dire("reseau-entrer", &[("nom", reseau.nom.clone().into())]));
            if reseau.cle == Cle::MotDePasse {
                page.champ(&self.t("passe"), &self.cle, "", true, Quoi::Cle);
            }
            if self.attente == Attente::Entree {
                page.progres(None, &self.t("reseau-attente"));
                page.note(&self.t("reseau-attente"));
            } else {
                page.boutons([
                    (self.t("reseau-rejoindre"), Bouton::Principal, Quoi::Rejoindre),
                    (self.t("reseau-autre"), Bouton::Lien, Quoi::AutreReseau),
                ]);
            }
            return;
        }
        page.titre(&self.t(if self.cable { "reseau-titre-cable" } else { "reseau-titre" }));
        if self.attente == Attente::Reseaux {
            page.progres(None, &self.t("reseau-cherche"));
            page.note(&self.t("reseau-cherche"));
        } else if self.cable {
            page.texte(&self.t("reseau-cable"));
        } else if self.reseaux.is_empty() {
            page.note(&self.t("reseau-vide"));
        }
        for (i, r) in self.reseaux.iter().enumerate().take(4) {
            let detail = match r.cle {
                Cle::Aucune => "reseau-ouvert",
                Cle::MotDePasse => "reseau-passe",
                Cle::Entreprise => "reseau-entreprise",
            };
            page.option(&r.nom, &self.t(detail), r.ici, Quoi::Reseau(i));
            if r.cle == Cle::Entreprise {
                page.eteindre(&self.t("reseau-entreprise"));
            }
        }
        page.note(&self.t("reseau-applications"));
        page.boutons([
            if self.cable {
                (self.t("reseau-suite"), Bouton::Principal, Quoi::Passer)
            } else {
                (self.t("plus-tard"), Bouton::Simple, Quoi::Passer)
            },
            (self.t("retour"), Bouton::Lien, Quoi::Retour),
        ]);
    }

    fn page_lire(&self, page: &mut Page<Quoi>) {
        page.titre(&self.t("lire-titre"));
        page.texte(&self.t("lire-exemple"));
        let valeurs = communs::valeurs("texte");
        let noms = valeurs.iter().map(|v| format!("{v} %")).collect();
        let ici = valeurs.iter().position(|v| *v == self.gardes.texte);
        page.ligne(Ligne::nouvelle(self.t("lire-taille"), Controle::Choix(noms, ici), Quoi::Taille));
        let oui = self.gardes.contraste;
        let mot = self.t(if oui { "oui" } else { "non" });
        page.ligne(Ligne::nouvelle(self.t("lire-contraste"), Controle::Bascule(oui, mot), Quoi::Contraste));
        if self.attente == Attente::Creation {
            page.progres(None, &self.t("creation"));
            page.note(&self.t("creation"));
        } else {
            self.boutons(page, "lire-suite");
        }
    }

    fn boutons(&self, page: &mut Page<Quoi>, suite: &str) {
        page.boutons([
            (self.t(suite), Bouton::Principal, Quoi::Suite),
            (self.t("retour"), Bouton::Lien, Quoi::Retour),
        ]);
    }
}

impl Fenetre for Accueil {
    type Quoi = Quoi;
    type Message = Message;
    const ID: &'static str = "io.github.abib17drame.Abib.Accueil";
    const PLEINE: bool = true;

    fn ouvrir(dire: Dire<Message>) -> Self {
        // Un fichier abîmé ne bloque pas le premier démarrage : on recommence.
        let lus = abib_etat::lire::<Gardes>(&memoire()).ok().flatten();
        let repris = lus.is_some();
        let mut gardes = lus.unwrap_or_default();
        let t = textes(&gardes.langue);
        let apres_nom = (gardes.etape.rang() > Etape::Nom.rang()).then_some(gardes.etape);
        if apres_nom.is_some() {
            gardes.etape = Etape::Nom;
        }
        let mot = match (repris && gardes.etape != Etape::Langue, apres_nom) {
            (_, Some(_)) => t.dire("repris-passe", &[]),
            (true, None) => t.dire("repris", &[]),
            _ => String::new(),
        };
        Self {
            dire,
            t,
            gardes,
            passe: String::new(),
            essai: String::new(),
            reseaux: Vec::new(),
            cable: false,
            choisi: None,
            cle: String::new(),
            attente: Attente::Rien,
            lecteur: false,
            apres_nom,
            mot,
            rate: false,
        }
    }

    fn nom(&self) -> String {
        "ABIB".into()
    }

    fn apparence(&self) -> Apparence {
        Apparence {
            contraste: if self.gardes.contraste { Contraste::Eleve } else { Contraste::Normal },
            echelle: self.gardes.texte.parse().unwrap_or(100),
            ..Apparence::default()
        }
    }

    fn lieu(&self) -> usize {
        self.gardes.etape.rang()
    }

    /// Le jour se lève pendant les questions.
    fn ciel(&self) -> Option<f64> {
        const LEVER: [f64; 5] = [0.0, 0.3, 0.55, 0.8, 1.0];
        LEVER.get(self.gardes.etape.rang()).copied()
    }

    fn page(&self, page: &mut Page<Quoi>) {
        match self.gardes.etape {
            Etape::Langue => {
                page.titre(&self.t("bonjour"));
                let francais = self.gardes.langue.starts_with("fr");
                page.option(
                    &self.t("francais"),
                    &self.t("francais-clavier"),
                    francais,
                    Quoi::Langue("fr_FR.UTF-8", "fr-oss"),
                );
                page.option(
                    &self.t("anglais"),
                    &self.t("anglais-clavier"),
                    !francais,
                    Quoi::Langue("en_US.UTF-8", "us"),
                );
                page.boutons([(self.t("lecteur"), Bouton::Lien, Quoi::Lecteur)]);
            }
            Etape::Clavier => {
                let quoi = (Quoi::Essai, Quoi::Clavier);
                communs::clavier(page, &self.t, &self.essai, &self.gardes.clavier, quoi);
                let valeurs = communs::valeurs("pays");
                let noms = valeurs.iter().map(|v| self.t(&format!("pays-{v}"))).collect();
                let rang = valeurs.iter().position(|v| *v == self.gardes.pays);
                page.ligne(Ligne::nouvelle(self.t("pays"), Controle::Choix(noms, rang), Quoi::Pays));
                self.boutons(page, "clavier-suite");
            }
            Etape::Nom => self.page_nom(page),
            Etape::Reseau => self.page_reseau(page),
            Etape::Lire => self.page_lire(page),
        }
        if self.rate {
            page.erreur(&self.mot);
        } else {
            page.note(&self.mot);
        }
    }

    fn annonce(&self) -> String {
        self.mot.clone()
    }

    fn geste(&mut self, quoi: Quoi, geste: Geste) -> Suite<Quoi> {
        if matches!(self.attente, Attente::Entree | Attente::Creation) {
            return Suite::Rien;
        }
        match (quoi, geste) {
            (Quoi::Essai, Geste::Ecrire(texte)) => self.essai = texte,
            (Quoi::Nom, Geste::Ecrire(texte)) => self.gardes.nom = texte,
            (Quoi::Passe, Geste::Ecrire(texte)) => self.passe = texte,
            (Quoi::Cle, Geste::Ecrire(texte)) => self.cle = texte,
            (Quoi::Nom, Geste::Valider) => return Suite::Tenir(Quoi::Passe),
            (Quoi::Essai | Quoi::Passe, Geste::Valider) => return self.suite(),
            (Quoi::Cle, Geste::Valider) => return self.entrer(),
            (Quoi::Clavier, Geste::Choisir(i)) => {
                if let Some(valeur) = communs::valeurs("clavier").get(i) {
                    (*valeur).clone_into(&mut self.gardes.clavier);
                    Self::regler("clavier", valeur);
                    self.essai.clear();
                    self.garder();
                    return Suite::Tenir(Quoi::Essai);
                }
            }
            (Quoi::Pays, Geste::Choisir(i)) => {
                if let Some(valeur) = communs::valeurs("pays").get(i) {
                    (*valeur).clone_into(&mut self.gardes.pays);
                    self.garder();
                }
            }
            (Quoi::Taille, Geste::Choisir(i)) => {
                if let Some(valeur) = communs::valeurs("texte").get(i) {
                    (*valeur).clone_into(&mut self.gardes.texte);
                    self.garder();
                }
            }
            (quoi, Geste::Toucher) => return self.toucher(quoi),
            _ => {}
        }
        Suite::Rien
    }

    fn recevoir(&mut self, message: Message) -> Suite<Quoi> {
        self.attente = Attente::Rien;
        match message {
            Message::Reseaux(vus, cable) => {
                (self.reseaux, self.cable) = (vus, cable);
                Suite::Rien
            }
            Message::Entre(Ok(())) => self.aller(Etape::Lire),
            Message::Cree(Ok(())) => Suite::Fermer,
            Message::Entre(Err(cle)) | Message::Cree(Err(cle)) => {
                (self.mot, self.rate) = (self.t(&cle), true);
                Suite::Rien
            }
        }
    }
}

impl Accueil {
    fn toucher(&mut self, quoi: Quoi) -> Suite<Quoi> {
        match quoi {
            Quoi::Langue(langue, clavier) => {
                langue.clone_into(&mut self.gardes.langue);
                clavier.clone_into(&mut self.gardes.clavier);
                self.t = textes(langue);
                Self::regler("clavier", clavier);
                return self.suite();
            }
            Quoi::Lecteur => {
                self.lecteur = !self.lecteur;
                let oui = self.lecteur;
                std::thread::spawn(move || machine::lecteur_d_ecran(oui));
            }
            Quoi::Reseau(i) => {
                self.choisi = self.reseaux.get(i).cloned();
                self.cle.clear();
                (self.mot, self.rate) = (String::new(), false);
                let demande = self.choisi.as_ref().is_some_and(|r| r.cle == Cle::MotDePasse);
                return if demande { Suite::Tenir(Quoi::Cle) } else { self.entrer() };
            }
            Quoi::Rejoindre => return self.entrer(),
            Quoi::AutreReseau => return self.aller(Etape::Reseau),
            Quoi::Contraste => {
                self.gardes.contraste = !self.gardes.contraste;
                self.garder();
            }
            Quoi::Passer => return self.aller(Etape::Lire),
            Quoi::Suite => return self.suite(),
            Quoi::Retour => return self.aller(self.gardes.etape.voisine(true)),
            _ => {}
        }
        Suite::Rien
    }
}

#[cfg(test)]
mod essais {
    use super::*;

    #[test]
    fn ins_s1_la_page_du_reseau_dit_ce_qui_attend_internet() {
        for langue in ["fr_FR.UTF-8", "en_US.UTF-8"] {
            let accueil = Accueil {
                dire: Dire::nouvelle(|_| {}),
                t: textes(langue),
                gardes: Gardes { etape: Etape::Reseau, ..Gardes::default() },
                passe: String::new(),
                essai: String::new(),
                reseaux: Vec::new(),
                cable: false,
                choisi: None,
                cle: String::new(),
                attente: Attente::Rien,
                lecteur: false,
                apres_nom: None,
                mot: String::new(),
                rate: false,
            };
            let mut page = Page::nouvelle(700.0, |t, _| t.chars().count() as f64 * 8.0);
            accueil.page(&mut page);
            // La phrase entière, pas sa clé : elle s'écrit sur plusieurs lignes, mais se lit d'un trait.
            let dit: Vec<_> = page.pieces.iter().map(|p| p.nom.clone()).collect();
            let voulu = accueil.t("reseau-applications");
            assert!(dit.contains(&voulu), "{dit:?}");
            assert!(!voulu.contains("reseau-applications"));
        }
    }

    #[test]
    fn res_005_un_cable_deja_branche_se_dit() {
        let mut accueil = Accueil::ouvrir(Dire::nouvelle(|_| {}));
        accueil.gardes.etape = Etape::Reseau;
        let titre = |a: &Accueil| {
            let mut page = Page::nouvelle(700.0, |t, _| t.chars().count() as f64 * 8.0);
            a.page(&mut page);
            page.pieces.iter().map(|p| p.nom.clone()).collect::<Vec<_>>()
        };
        assert!(titre(&accueil).contains(&accueil.t("reseau-titre")));
        let _ = accueil.recevoir(Message::Reseaux(Vec::new(), true));
        let dit = titre(&accueil);
        assert!(
            dit.contains(&accueil.t("reseau-titre-cable")) && dit.contains(&accueil.t("reseau-suite")),
            "{dit:?}"
        );
        assert!(
            !dit.contains(&accueil.t("reseau-vide")) && !dit.contains(&accueil.t("plus-tard")),
            "{dit:?}"
        );
    }
}
