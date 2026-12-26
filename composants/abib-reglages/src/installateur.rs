// SPDX-License-Identifier: GPL-3.0-or-later
//! L'installateur (INS). Il demande et montre. Le programme qui écrit revérifie tout avant de commencer.
use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixStream;

use abib_disques::{Choix, Contenu, Disque, Examen, Mode, PHRASE_MIN};
use abib_textes::{Langue, Textes};
use abib_widgets::page::Bouton;
use abib_widgets::{Dire, Fenetre, Geste, Page, Suite};
use serde::Deserialize;

use crate::catalogue::definition;
use crate::{communs, machine};

const PRISE: &str = "/run/abib-installation.sock";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Etape {
    Langue,
    Clavier,
    Quoi,
    Avant,
    Disque,
    /// Le disque choisi annonce sa panne.
    Mourant,
    Place,
    BitLocker,
    Phrase,
    Cle,
    Retape,
    Resume,
    Copie,
    Fin,
}

/// À mettre à l'abri avant de toucher un disque. Une aide, pas une barrière.
const AVANT: [&str; 5] = [
    "migration-avant-documents",
    "migration-avant-favoris",
    "migration-avant-mots-de-passe",
    "migration-avant-bitlocker",
    "migration-avant-licences",
];

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Quoi {
    Langue(&'static str, &'static str),
    Lecteur,
    Essai,
    Clavier,
    Essayer,
    Installer,
    Coche(usize),
    Secours,
    Disque(usize),
    Mode(Mode),
    Insister,
    Phrase,
    AutrePhrase,
    Retapee,
    Recopie,
    Suite,
    Retour,
    Ecrire,
    Redemarrer,
}

/// Ce que dit le programme qui installe, une ligne à la fois.
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum Message {
    #[serde(skip)]
    Disques(Vec<Disque>),
    Examens(Vec<Examen>),
    /// La clé d'un texte `copie-…`, et la part faite quand elle est connue.
    Etape(String, Option<f32>),
    Fini,
    Erreur(String),
}

pub(crate) struct Installateur {
    dire: Dire<Message>,
    t: Textes,
    etape: Etape,
    langue: &'static str,
    clavier: String,
    essai: String,
    disques: Option<Vec<Disque>>,
    examens: Vec<Examen>,
    choisi: Option<Disque>,
    malgre_panne: bool,
    mode: Mode,
    phrase: String,
    cle: String,
    retapee: String,
    recopie: String,
    avance: (String, Option<f32>),
    /// Ce que la personne dit avoir mis à l'abri (MIG-001).
    coches: [bool; AVANT.len()],
    lecteur: bool,
    mot: String,
    rate: bool,
}

fn textes(langue: &str) -> Textes {
    Textes::nouveau(
        if langue.starts_with("fr") { Langue::Francais } else { Langue::Anglais },
        include_str!("../../../textes/fr/installateur.ftl"),
        include_str!("../../../textes/en/installateur.ftl"),
    )
}

/// Envoie le choix et relaie chaque étape. Une voie coupée est un échec, jamais un succès.
fn installer(choix: &Choix, dire: &Dire<Message>) {
    let suivre = || -> std::io::Result<bool> {
        let mut voie = UnixStream::connect(PRISE)?;
        writeln!(voie, "{}", serde_json::to_string(choix)?)?;
        for ligne in BufReader::new(voie).lines() {
            let message: Message = serde_json::from_str(&ligne?)?;
            let fini = matches!(message, Message::Fini | Message::Erreur(_));
            dire.dire(message);
            if fini {
                return Ok(true);
            }
        }
        Ok(false)
    };
    if !suivre().unwrap_or(false) {
        dire.dire(Message::Erreur("rate-installation".into()));
    }
}

/// Demande la santé des disques au programme privilégié. Sans réponse, la liste reste comme elle est.
fn examiner() -> Option<Vec<Examen>> {
    let mut voie = UnixStream::connect(PRISE).ok()?;
    writeln!(voie, "\"examiner\"").ok()?;
    let ligne = BufReader::new(voie).lines().next()?.ok()?;
    match serde_json::from_str(&ligne).ok()? {
        Message::Examens(examens) => Some(examens),
        _ => None,
    }
}

impl Installateur {
    fn examen(&self, disque: &Disque) -> Option<&Examen> {
        self.examens.iter().find(|e| e.noyau == disque.noyau)
    }

    fn t(&self, cle: &str) -> String {
        self.t.dire(cle, &[])
    }

    /// « 256 Go, contient Windows et des fichiers sur 190 Go » (INS-003).
    fn detail(&self, disque: &Disque) -> String {
        let taille = self.t.taille(disque.taille);
        if disque.vide() {
            return self.t.dire("disque-vide", &[("taille", taille.into())]);
        }
        let nom = |c: &Contenu| {
            self.t(match c {
                Contenu::Windows => "contenu-windows",
                Contenu::BitLocker => "contenu-bitlocker",
                Contenu::Linux => "contenu-linux",
                Contenu::Fichiers => "contenu-fichiers",
                Contenu::Raid => "contenu-raid",
            })
        };
        let mut noms: Vec<String> = disque.contenus.iter().map(nom).collect();
        let contenus = match (noms.pop(), noms.is_empty()) {
            (None, _) => self.t("contenu-autre"),
            (Some(fin), true) => fin,
            (Some(fin), false) => {
                self.t.dire("et", &[("debut", noms.join(", ").into()), ("fin", fin.into())])
            }
        };
        let creux = self.examen(disque).map_or(0, |e| e.creux);
        let occupe = self.t.taille(disque.occupe.saturating_sub(creux));
        self.t.dire(
            "disque-plein",
            &[("taille", taille.into()), ("contenus", contenus.into()), ("occupe", occupe.into())],
        )
    }

    fn aller(&mut self, etape: Etape) -> Suite<Quoi> {
        self.etape = etape;
        (self.mot, self.rate) = (String::new(), false);
        match etape {
            Etape::Clavier => {
                self.essai.clear();
                return Suite::Tenir(Quoi::Essai);
            }
            Etape::Disque => {
                self.disques = None;
                self.choisi = None;
                self.malgre_panne = false;
                self.recopie.clear();
                let dire = self.dire.clone();
                std::thread::spawn(move || {
                    dire.dire(Message::Disques(abib_disques::lire().unwrap_or_default()));
                    dire.dire(Message::Examens(examiner().unwrap_or_default()));
                });
            }
            Etape::Phrase => {
                if self.phrase.is_empty() {
                    self.tirer();
                }
                return Suite::Tenir(Quoi::Suite);
            }
            Etape::Cle => {
                if self.cle.is_empty() {
                    match abib_disques::cle_de_secours() {
                        Ok(cle) => self.cle = cle,
                        Err(_) => return self.refuser("rate"),
                    }
                }
            }
            Etape::Retape => return Suite::Tenir(Quoi::Retapee),
            Etape::Resume if self.a_recopier() => return Suite::Tenir(Quoi::Recopie),
            Etape::Resume => return Suite::Tenir(Quoi::Ecrire),
            _ => {}
        }
        Suite::Rien
    }

    fn refuser(&mut self, cle: &str) -> Suite<Quoi> {
        (self.mot, self.rate) = (self.t(cle), true);
        Suite::Rien
    }

    fn tirer(&mut self) {
        self.phrase = abib_disques::phrase(self.langue.starts_with("fr")).unwrap_or_default();
    }

    fn a_recopier(&self) -> bool {
        self.mode == Mode::Entier && self.choisi.as_ref().is_some_and(|d| !d.vide())
    }

    fn retour(&mut self) -> Suite<Quoi> {
        let a_cote = self.choisi.as_ref().is_some_and(Disque::accueille_a_cote);
        self.aller(match self.etape {
            Etape::Quoi => Etape::Clavier,
            Etape::Avant => Etape::Quoi,
            Etape::Disque => Etape::Avant,
            Etape::Phrase if a_cote => Etape::Place,
            Etape::Mourant | Etape::Place | Etape::BitLocker | Etape::Phrase => Etape::Disque,
            Etape::Cle => Etape::Phrase,
            Etape::Retape => Etape::Cle,
            Etape::Resume => Etape::Phrase,
            _ => Etape::Langue,
        })
    }

    fn suite(&mut self) -> Suite<Quoi> {
        match self.etape {
            Etape::Clavier => self.aller(Etape::Quoi),
            Etape::Avant => self.aller(Etape::Disque),
            Etape::BitLocker => self.aller(Etape::Phrase),
            Etape::Phrase if self.phrase.chars().count() < PHRASE_MIN => {
                self.mot = self.t.dire("phrase-courte", &[("n", PHRASE_MIN.into())]);
                self.rate = true;
                Suite::Tenir(Quoi::Phrase)
            }
            Etape::Phrase => {
                let Some(signe) = abib_disques::signe_perdu(&self.phrase) else {
                    return self.aller(Etape::Cle);
                };
                self.mot = self.t.dire("phrase-signe", &[("signe", signe.to_string().into())]);
                self.rate = true;
                Suite::Tenir(Quoi::Phrase)
            }
            Etape::Cle => self.aller(Etape::Retape),
            Etape::Retape => {
                if Choix::cle_pareille(&self.retapee, &self.cle) {
                    self.aller(Etape::Resume)
                } else {
                    let _ = self.refuser("cle-fausse");
                    Suite::Tenir(Quoi::Retapee)
                }
            }
            _ => Suite::Rien,
        }
    }

    /// La dernière question. Après elle, le disque change.
    fn ecrire(&mut self) -> Suite<Quoi> {
        let Some(disque) = self.choisi.clone() else { return self.aller(Etape::Disque) };
        let choix = Choix {
            disque: disque.clone(),
            mode: self.mode,
            recopie: self.recopie.clone(),
            phrase: self.phrase.clone(),
            cle: self.cle.clone(),
            cle_retapee: self.retapee.clone(),
            langue: self.langue.to_owned(),
            clavier: self.clavier.clone(),
            malgre_panne: self.malgre_panne,
        };
        if let Err(refus) = choix.verifier(std::slice::from_ref(&disque)) {
            return self.refuser(refus.cle());
        }
        let suite = self.aller(Etape::Copie);
        self.avance = ("copie-disque".into(), None);
        let dire = self.dire.clone();
        std::thread::spawn(move || installer(&choix, &dire));
        suite
    }

    fn choisir(&mut self, disque: Disque) -> Suite<Quoi> {
        self.mode = Mode::Entier;
        let a_cote = disque.accueille_a_cote();
        let chiffre = disque.contient(Contenu::BitLocker);
        let mourant = self.examen(&disque).is_some_and(|e| e.mourant);
        self.choisi = Some(disque);
        if mourant && !self.malgre_panne {
            let _ = self.aller(Etape::Mourant);
            Suite::Tenir(Quoi::Retour)
        } else if a_cote {
            self.aller(Etape::Place)
        } else if chiffre {
            self.aller(Etape::BitLocker)
        } else {
            self.aller(Etape::Phrase)
        }
    }

    fn page_disques(&self, page: &mut Page<Quoi>) {
        page.titre(&self.t("disque-titre"));
        let Some(disques) = &self.disques else {
            page.progres(None, &self.t("disque-cherche"));
            return page.note(&self.t("disque-cherche"));
        };
        let mut externes = false;
        for (i, disque) in disques.iter().enumerate().filter(|(_, d)| !d.support) {
            if disque.externe && !externes {
                externes = true;
                page.section(&self.t("disque-externes"));
            }
            let mut detail = self.detail(disque);
            if self.examen(disque).is_some_and(|e| e.mourant) {
                detail = self.t.dire("disque-mourant", &[("detail", detail.into())]);
            }
            page.option(disque.nom_a_recopier(), &detail, false, Quoi::Disque(i));
            if let (Err(refus), Err(_)) = (disque.convient(Mode::Entier), disque.convient(Mode::ACote)) {
                page.eteindre(&self.t(refus.cle()));
            }
        }
        if disques.iter().all(|d| d.externe) {
            page.note(&self.t("disque-aucun"));
        }
    }

    fn page_resume(&self, page: &mut Page<Quoi>) {
        page.titre(&self.t("resume-titre"));
        let Some(disque) = &self.choisi else { return };
        let nom = disque.nom_a_recopier().to_owned();
        let detail = self.detail(disque);
        let libre = self.t.taille(disque.libre);
        let cle = match self.mode {
            Mode::ACote => "resume-a-cote",
            Mode::Entier if disque.vide() => "resume-vide",
            Mode::Entier => "resume-entier",
        };
        let valeurs = [("nom", nom.clone().into()), ("detail", detail.into()), ("libre", libre.into())];
        page.texte(&self.t.dire(cle, &valeurs));
        if self.a_recopier() {
            let demande = self.t.dire("recopie", &[("nom", nom.into())]);
            page.champ(&demande, &self.recopie, "", false, Quoi::Recopie);
        }
        let (mot, genre) =
            if self.a_recopier() { ("effacer", Bouton::Irreversible) } else { ("poser", Bouton::Principal) };
        page.boutons([(self.t(mot), genre, Quoi::Ecrire), (self.t("retour"), Bouton::Lien, Quoi::Retour)]);
    }
}

impl Fenetre for Installateur {
    type Quoi = Quoi;
    type Message = Message;
    const ID: &'static str = "io.github.abib17drame.Abib.Installateur";
    const PLEINE: bool = true;

    fn ouvrir(dire: Dire<Message>) -> Self {
        Self {
            dire,
            t: textes("fr"),
            etape: Etape::Langue,
            langue: "fr_FR.UTF-8",
            clavier: "fr-oss".into(),
            essai: String::new(),
            disques: None,
            examens: Vec::new(),
            choisi: None,
            malgre_panne: false,
            mode: Mode::Entier,
            phrase: String::new(),
            cle: String::new(),
            retapee: String::new(),
            recopie: String::new(),
            avance: (String::new(), None),
            coches: [false; AVANT.len()],
            lecteur: false,
            mot: String::new(),
            rate: false,
        }
    }

    fn nom(&self) -> String {
        "ABIB".into()
    }

    fn lieu(&self) -> usize {
        match self.etape {
            Etape::Langue | Etape::Copie => 0,
            Etape::Clavier => 1,
            Etape::Quoi | Etape::Fin => 2,
            Etape::Avant => 7,
            Etape::Disque | Etape::Mourant | Etape::Place | Etape::BitLocker => 3,
            Etape::Phrase => 4,
            Etape::Cle | Etape::Retape => 5,
            Etape::Resume => 6,
        }
    }

    /// La nuit avant d'installer, l'aube à la fin : l'accueil prend la suite.
    fn ciel(&self) -> Option<f64> {
        Some(match self.etape {
            Etape::Copie => 3.0 - 1.4 * f64::from(self.avance.1.unwrap_or(0.0)),
            Etape::Fin => 1.2,
            _ => 3.0,
        })
    }

    fn page(&self, page: &mut Page<Quoi>) {
        let suite = |cle: &str| {
            [(self.t(cle), Bouton::Principal, Quoi::Suite), (self.t("retour"), Bouton::Lien, Quoi::Retour)]
        };
        match self.etape {
            Etape::Langue => {
                page.titre(&self.t("bonjour"));
                let francais = self.langue.starts_with("fr");
                let fr = Quoi::Langue("fr_FR.UTF-8", "fr-oss");
                let en = Quoi::Langue("en_US.UTF-8", "us");
                page.option(&self.t("francais"), &self.t("francais-clavier"), francais, fr);
                page.option(&self.t("anglais"), &self.t("anglais-clavier"), !francais, en);
                page.boutons([(self.t("lecteur"), Bouton::Lien, Quoi::Lecteur)]);
            }
            Etape::Clavier => {
                communs::clavier(page, &self.t, &self.essai, &self.clavier, (Quoi::Essai, Quoi::Clavier));
                page.boutons(suite("clavier-suite"));
            }
            Etape::Quoi => {
                page.titre(&self.t("quoi-titre"));
                page.option(&self.t("essayer"), &self.t("essayer-detail"), false, Quoi::Essayer);
                page.option(&self.t("installer"), &self.t("installer-detail"), false, Quoi::Installer);
                page.option(&self.t("secours"), &self.t("secours-detail"), false, Quoi::Secours);
                page.boutons([(self.t("retour"), Bouton::Lien, Quoi::Retour)]);
            }
            Etape::Avant => {
                page.titre(&self.t("avant-titre"));
                page.texte(&self.t("avant-note"));
                let langue = if self.langue.starts_with("fr") { Langue::Francais } else { Langue::Anglais };
                let noms = crate::reprise::textes_en(langue);
                for (i, cle) in AVANT.iter().enumerate() {
                    let oui = self.coches.get(i).copied().unwrap_or(false);
                    page.option(&noms.dire(cle, &[]), "", oui, Quoi::Coche(i));
                }
                page.boutons(suite("avant-suite"));
            }
            Etape::Disque => {
                self.page_disques(page);
                page.boutons([(self.t("retour"), Bouton::Lien, Quoi::Retour)]);
            }
            Etape::Mourant => {
                page.titre(&self.t("mourant-titre"));
                page.texte(&self.t("mourant"));
                page.boutons([
                    (self.t("mourant-autre"), Bouton::Principal, Quoi::Retour),
                    (self.t("mourant-insister"), Bouton::Irreversible, Quoi::Insister),
                ]);
            }
            Etape::Place => {
                page.titre(&self.t("place-titre"));
                let libre = self.t.taille(self.choisi.as_ref().map_or(0, |d| d.libre));
                let detail = self.t.dire("a-cote-detail", &[("libre", libre.into())]);
                page.option(&self.t("a-cote"), &detail, false, Quoi::Mode(Mode::ACote));
                page.option(&self.t("entier"), &self.t("entier-detail"), false, Quoi::Mode(Mode::Entier));
                page.boutons([(self.t("retour"), Bouton::Lien, Quoi::Retour)]);
            }
            Etape::BitLocker => {
                page.titre(&self.t("contenu-windows"));
                page.texte(&self.t("bitlocker"));
                page.boutons(suite("bitlocker-suite"));
            }
            Etape::Phrase => {
                page.titre(&self.t("phrase-titre"));
                page.texte(&self.t("phrase-note"));
                // En clair : la personne doit la noter ou l'apprendre maintenant (CHI-006).
                page.champ(&self.t("phrase"), &self.phrase, "", false, Quoi::Phrase);
                page.boutons([
                    (self.t("phrase-suite"), Bouton::Principal, Quoi::Suite),
                    (self.t("phrase-autre"), Bouton::Simple, Quoi::AutrePhrase),
                    (self.t("retour"), Bouton::Lien, Quoi::Retour),
                ]);
            }
            Etape::Cle => {
                page.titre(&self.t("cle-titre"));
                // Deux lignes de quatre groupes : on la recopie sans se perdre.
                // En capitales : « fl » se collerait en une seule lettre.
                let cle = self.cle.to_uppercase();
                page.titre(cle.get(..19).unwrap_or(&cle));
                page.titre(cle.get(20..).unwrap_or_default());
                page.texte(&self.t("cle-note"));
                page.boutons(suite("cle-suite"));
            }
            Etape::Retape => {
                page.titre(&self.t("cle-retape-titre"));
                page.champ(&self.t("cle"), &self.retapee, "", false, Quoi::Retapee);
                page.boutons([
                    (self.t("cle-verifier"), Bouton::Principal, Quoi::Suite),
                    (self.t("cle-revoir"), Bouton::Lien, Quoi::Retour),
                ]);
            }
            Etape::Resume => self.page_resume(page),
            Etape::Copie => {
                page.titre(&self.t("copie-titre"));
                page.progres(self.avance.1, &self.t(&self.avance.0));
                page.texte(&self.t(&self.avance.0));
                page.note(&self.t("copie-note"));
            }
            Etape::Fin => {
                page.titre(&self.t("fin-titre"));
                page.texte(&self.t("fin-note"));
                page.boutons([(self.t("redemarrer"), Bouton::Principal, Quoi::Redemarrer)]);
            }
        }
        if self.rate {
            page.erreur(&self.mot);
        }
    }

    fn annonce(&self) -> String {
        if self.etape == Etape::Copie { self.t(&self.avance.0) } else { self.mot.clone() }
    }

    fn geste(&mut self, quoi: Quoi, geste: Geste) -> Suite<Quoi> {
        match (quoi, geste) {
            (Quoi::Essai, Geste::Ecrire(texte)) => self.essai = texte,
            (Quoi::Phrase, Geste::Ecrire(texte)) => self.phrase = texte,
            (Quoi::Retapee, Geste::Ecrire(texte)) => self.retapee = texte,
            (Quoi::Recopie, Geste::Ecrire(texte)) => self.recopie = texte,
            // Entrée dans le nom du disque n'efface rien : il faut le bouton (C4).
            (Quoi::Recopie, Geste::Valider) => return Suite::Tenir(Quoi::Ecrire),
            (Quoi::Essai | Quoi::Phrase | Quoi::Retapee, Geste::Valider) => return self.suite(),
            (Quoi::Clavier, Geste::Choisir(i)) => {
                if let Some(valeur) = communs::valeurs("clavier").get(i) {
                    self.regler_clavier(valeur);
                    self.essai.clear();
                    return Suite::Tenir(Quoi::Essai);
                }
            }
            (quoi, Geste::Toucher) => return self.toucher(quoi),
            _ => {}
        }
        Suite::Rien
    }

    fn recevoir(&mut self, message: Message) -> Suite<Quoi> {
        match message {
            Message::Disques(disques) => self.disques = Some(disques),
            Message::Examens(examens) => self.examens = examens,
            Message::Etape(cle, part) => self.avance = (cle, part),
            Message::Fini => {
                // Plus besoin des secrets : ils quittent la mémoire de l'écran.
                self.phrase.clear();
                self.cle.clear();
                self.retapee.clear();
                let _ = self.aller(Etape::Fin);
                return Suite::Tenir(Quoi::Redemarrer);
            }
            Message::Erreur(cle) => {
                let _ = self.aller(Etape::Disque);
                return self.refuser(&cle);
            }
        }
        Suite::Rien
    }

    /// Fermer pendant la copie laisserait un disque à moitié écrit sans personne pour le dire.
    fn fermer(&mut self) -> bool {
        self.etape != Etape::Copie
    }
}

impl Installateur {
    fn regler_clavier(&mut self, valeur: &str) {
        valeur.clone_into(&mut self.clavier);
        if let Some(d) = definition("clavier") {
            let _ = d.ecrire(valeur);
        }
    }

    fn toucher(&mut self, quoi: Quoi) -> Suite<Quoi> {
        match quoi {
            Quoi::Langue(langue, clavier) => {
                self.langue = langue;
                self.t = textes(langue);
                self.phrase.clear();
                self.regler_clavier(clavier);
                return self.aller(Etape::Clavier);
            }
            Quoi::Lecteur => {
                self.lecteur = !self.lecteur;
                let oui = self.lecteur;
                std::thread::spawn(move || machine::lecteur_d_ecran(oui));
            }
            // La session d'essai s'ouvre quand l'installateur se ferme.
            Quoi::Essayer => return Suite::Fermer,
            // L'ouvreur de la clé lit cette marque et montre le Secours à notre place.
            Quoi::Secours => {
                let marque = std::env::var_os("XDG_RUNTIME_DIR").map(std::path::PathBuf::from);
                if marque.is_some_and(|m| std::fs::write(m.join("abib-secours"), self.langue).is_ok()) {
                    return Suite::Fermer;
                }
                return self.refuser("rate");
            }
            Quoi::Installer => {
                let suite = self.aller(Etape::Avant);
                return if suite == Suite::Rien { Suite::Tenir(Quoi::Coche(0)) } else { suite };
            }
            Quoi::Coche(i) => {
                if let Some(coche) = self.coches.get_mut(i) {
                    *coche = !*coche;
                }
            }
            Quoi::Disque(i) => {
                if let Some(disque) = self.disques.as_ref().and_then(|d| d.get(i)).cloned() {
                    return self.choisir(disque);
                }
            }
            Quoi::Insister => {
                self.malgre_panne = true;
                if let Some(disque) = self.choisi.clone() {
                    return self.choisir(disque);
                }
            }
            Quoi::Mode(mode) => {
                self.mode = mode;
                let chiffre = self.choisi.as_ref().is_some_and(|d| d.contient(Contenu::BitLocker));
                return self.aller(if chiffre { Etape::BitLocker } else { Etape::Phrase });
            }
            Quoi::AutrePhrase => self.tirer(),
            Quoi::Suite => return self.suite(),
            Quoi::Retour => return self.retour(),
            Quoi::Ecrire => return self.ecrire(),
            Quoi::Redemarrer => {
                let _ = abib_machine::Outil::Systemctl.faire(&["reboot"]);
            }
            _ => {}
        }
        Suite::Rien
    }
}
