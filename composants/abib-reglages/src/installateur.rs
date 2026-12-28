// SPDX-License-Identifier: GPL-3.0-or-later
//! L'installateur (INS). Il demande et montre. Le programme qui écrit revérifie tout avant de commencer.
use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixStream;
use std::path::Path;
use std::time::Duration;

use abib_disques::{Choix, Contenu, Disque, Examen, Mode, PHRASE_MIN};
use abib_textes::{Langue, Textes};
use abib_widgets::page::Bouton;
use abib_widgets::{Dire, Fenetre, Geste, Page, Suite};
use serde::Deserialize;

use crate::catalogue::definition;
use crate::{communs, machine};

const PRISE: &str = "/run/abib-installation.sock";
/// Ce que la relecture de la clé a donné, posé par `abib-support`.
const SAIN: &str = "/run/abib-support-sain";
const ABIME: &str = "/run/abib-support-abime";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Etape {
    Langue,
    Clavier,
    Quoi,
    /// Ce qui manque à la machine : rien ne s'installe (MAT-001).
    Manques,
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
    /// La clé elle-même est abîmée : rien ne s'installe (INS-008).
    CleAbimee,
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
    Eteindre,
}

/// Ce que dit le programme qui installe, une ligne à la fois.
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum Message {
    #[serde(skip)]
    Disques(Vec<Disque>),
    #[serde(skip)]
    SupportAbime,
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
    /// Lus une fois : une machine ne change pas en route.
    manques: Vec<&'static str>,
    petit_ecran: bool,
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

/// Garder ce qui est sur ce disque est possible : la personne choisit la place.
fn a_le_choix(disque: &Disque) -> bool {
    disque.accueille_a_cote() || disque.reprise.is_some()
}

/// Attend la fin de la relecture. Hors de la clé, aucune des deux marques ne vient et rien ne change.
fn surveiller_support(dire: &Dire<Message>, sain: &'static str, abime: &'static str) {
    let dire = dire.clone();
    std::thread::spawn(move || {
        while !Path::new(sain).exists() {
            if Path::new(abime).exists() {
                return dire.dire(Message::SupportAbime);
            }
            std::thread::sleep(Duration::from_secs(2));
        }
    });
}

impl Installateur {
    fn sur(dire: Dire<Message>, sain: &'static str, abime: &'static str) -> Self {
        surveiller_support(&dire, sain, abime);
        Self::neuf(dire)
    }

    fn neuf(dire: Dire<Message>) -> Self {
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
            manques: Vec::new(),
            petit_ecran: false,
            mot: String::new(),
            rate: false,
        }
    }

    /// Changer le démarrage peut réveiller BitLocker même sur un autre disque interne (INS-011).
    fn windows_chiffre(&self) -> bool {
        let ici = |d: &Disque| d.contient(Contenu::BitLocker);
        self.choisi.as_ref().is_some_and(ici)
            || self.disques.iter().flatten().any(|d| !d.externe && !d.support && ici(d))
    }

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
                Contenu::Inacheve => "contenu-inacheve",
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

    /// Un bouton qui ne fait rien laisserait la personne devant un écran mort.
    fn arreter(&mut self, ordre: &str) -> Suite<Quoi> {
        match abib_machine::Outil::Systemctl.faire(&[ordre]) {
            Ok(()) => Suite::Rien,
            Err(e) => self.refuser(crate::perdu("arrêt", "arret-rate")(e)),
        }
    }

    fn tirer(&mut self) {
        self.phrase = abib_disques::phrase(self.langue.starts_with("fr")).unwrap_or_default();
    }

    fn a_recopier(&self) -> bool {
        self.mode == Mode::Entier && self.choisi.as_ref().is_some_and(|d| !d.vide())
    }

    fn retour(&mut self) -> Suite<Quoi> {
        let a_cote = self.choisi.as_ref().is_some_and(a_le_choix);
        self.aller(match self.etape {
            Etape::Quoi => Etape::Clavier,
            Etape::Avant | Etape::Manques => Etape::Quoi,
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
            Etape::Phrase if abib_disques::phrase_courte(&self.phrase) => {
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
        let a_cote = a_le_choix(&disque);
        let mourant = self.examen(&disque).is_some_and(|e| e.mourant);
        self.choisi = Some(disque);
        let chiffre = self.windows_chiffre();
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
        for disque in disques.iter().filter(|d| d.contient(Contenu::Inacheve)) {
            let mots = [("nom", disque.nom_a_recopier().to_owned().into())];
            let cle = if disque.reprise.is_some() { "disque-inacheve-a-cote" } else { "disque-inacheve" };
            page.texte(&self.t.dire(cle, &mots));
        }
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
            let autres = [Mode::ACote, Mode::Reprise].iter().any(|m| disque.convient(*m).is_ok());
            if let (Err(refus), false) = (disque.convient(Mode::Entier), autres) {
                page.eteindre(&self.t(refus.cle()));
            } else if disque.mecanique {
                page.texte(&self.t("lent-disque"));
            }
        }
        if disques.iter().all(|d| d.externe) {
            page.texte(&self.t("disque-aucun"));
        }
        if self.petit_ecran {
            page.texte(&self.t("lent-ecran"));
        }
    }

    fn page_resume(&self, page: &mut Page<Quoi>) {
        page.titre(&self.t("resume-titre"));
        let Some(disque) = &self.choisi else { return };
        let nom = disque.nom_a_recopier().to_owned();
        let detail = self.detail(disque);
        let place = disque.reprise.as_ref().filter(|_| self.mode == Mode::Reprise);
        let libre = self.t.taille(place.map_or(disque.libre, |r| r.taille));
        let cle = match self.mode {
            Mode::ACote => "resume-a-cote",
            Mode::Reprise => "resume-reprendre",
            Mode::Entier if disque.vide() => "resume-vide",
            Mode::Entier => "resume-entier",
        };
        let valeurs = [("nom", nom.clone().into()), ("detail", detail.into()), ("libre", libre.into())];
        page.texte(&self.t.dire(cle, &valeurs));
        if self.a_recopier() {
            let demande = self.t.dire("recopie", &[("nom", nom.into())]);
            page.champ(&demande, &self.recopie, "", false, Quoi::Recopie);
        }
        let (mot, genre) = match self.mode {
            _ if self.a_recopier() => ("effacer", Bouton::Irreversible),
            // Vide, mais il sera effacé quand même : le bouton le dit.
            Mode::Entier => ("effacer", Bouton::Principal),
            _ => ("poser", Bouton::Principal),
        };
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
            manques: abib_disques::machine::manques(),
            petit_ecran: abib_disques::machine::petit_ecran(),
            ..Self::sur(dire, SAIN, ABIME)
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
            Etape::Avant | Etape::Manques => 7,
            Etape::Disque | Etape::Mourant | Etape::Place | Etape::BitLocker => 3,
            Etape::Phrase => 4,
            Etape::Cle | Etape::Retape => 5,
            Etape::Resume => 6,
            Etape::CleAbimee => 8,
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
            Etape::Manques => {
                page.titre(&self.t("manques-titre"));
                for cle in &self.manques {
                    page.texte(&self.t(cle));
                }
                page.texte(&self.t("manques-note"));
                page.boutons([(self.t("retour"), Bouton::Principal, Quoi::Retour)]);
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
                let reprise = self.choisi.as_ref().and_then(|d| d.reprise.as_ref());
                let (nom, detail, mode, place) = match reprise {
                    Some(r) => ("reprendre", "reprendre-detail", Mode::Reprise, r.taille),
                    None => {
                        let libre = self.choisi.as_ref().map_or(0, |d| d.libre);
                        ("a-cote", "a-cote-detail", Mode::ACote, libre)
                    }
                };
                let detail = self.t.dire(detail, &[("libre", self.t.taille(place).into())]);
                page.option(&self.t(nom), &detail, false, Quoi::Mode(mode));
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
                page.texte(&self.t("copie-note"));
            }
            Etape::CleAbimee => {
                page.titre(&self.t("support-titre"));
                page.texte(&self.t("support-dit"));
                page.boutons([(self.t("support-eteindre"), Bouton::Principal, Quoi::Eteindre)]);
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
            Message::Examens(examens) => {
                self.examens = examens;
                // La santé arrive après la liste : un disque déjà choisi se revoit, sauf si la personne a insisté.
                let mourant = self.choisi.as_ref().and_then(|d| self.examen(d)).is_some_and(|e| e.mourant);
                let avant_l_ecriture =
                    !matches!(self.etape, Etape::Copie | Etape::Fin | Etape::Mourant | Etape::CleAbimee);
                if mourant && avant_l_ecriture && !self.malgre_panne {
                    let _ = self.aller(Etape::Mourant);
                    return Suite::Tenir(Quoi::Retour);
                }
            }
            // Une installation déjà lancée vérifie elle-même la marque : on ne lui coupe pas la parole.
            Message::SupportAbime if self.etape == Etape::Copie => {}
            Message::SupportAbime => {
                let _ = self.aller(Etape::CleAbimee);
                return Suite::Tenir(Quoi::Eteindre);
            }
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
            crate::noter("clavier", d.ecrire(valeur));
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
            // L'ouvreur de la clé lit cette marque : le bureau d'essai, ou le Secours. Sans marque, c'est une panne.
            Quoi::Essayer | Quoi::Secours => {
                let nom = if quoi == Quoi::Secours { "abib-secours" } else { "abib-essai" };
                let marque = std::env::var_os("XDG_RUNTIME_DIR").map(std::path::PathBuf::from);
                if marque.is_some_and(|m| std::fs::write(m.join(nom), self.langue).is_ok()) {
                    return Suite::Fermer;
                }
                return self.refuser("rate");
            }
            Quoi::Installer if !self.manques.is_empty() => {
                let _ = self.aller(Etape::Manques);
                return Suite::Tenir(Quoi::Retour);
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
                let chiffre = self.windows_chiffre();
                return self.aller(if chiffre { Etape::BitLocker } else { Etape::Phrase });
            }
            Quoi::AutrePhrase => self.tirer(),
            Quoi::Suite => return self.suite(),
            Quoi::Retour => return self.retour(),
            Quoi::Ecrire => return self.ecrire(),
            Quoi::Redemarrer => {
                return self.arreter("reboot");
            }
            Quoi::Eteindre => {
                return self.arreter("poweroff");
            }
            _ => {}
        }
        Suite::Rien
    }
}

#[cfg(test)]
mod essais {
    use abib_disques::Reprise;
    use abib_widgets::page::Forme;

    use super::*;

    fn interne() -> Disque {
        Disque {
            noyau: "nvme0n1".into(),
            modele: "Samsung SSD 980".into(),
            serie: "S1".into(),
            taille: 256_000_000_000,
            externe: false,
            support: false,
            mecanique: false,
            contenus: vec![Contenu::Windows],
            occupe: 190_000_000_000,
            libre: 60_000_000_000,
            esp: Some("nvme0n1p1".into()),
            gpt: true,
            reprise: None,
            illisible: false,
        }
    }

    fn devant(disques: Vec<Disque>) -> Installateur {
        let mut i = Installateur::neuf(Dire::nouvelle(|_| {}));
        i.etape = Etape::Disque;
        i.recevoir(Message::Disques(disques));
        i
    }

    fn lue(i: &Installateur) -> Page<Quoi> {
        let mut page = Page::nouvelle(700.0, |texte, _| texte.chars().count() as f64 * 8.0);
        i.page(&mut page);
        page
    }

    fn dit(i: &Installateur) -> String {
        lue(i).pieces.iter().map(|p| format!("{} {}\n", p.nom, p.detail)).collect()
    }

    #[test]
    fn ins_s2_le_resume_nomme_le_contenu_et_exige_le_nom() {
        let mut i = devant(vec![interne()]);
        i.toucher(Quoi::Disque(0));
        assert_eq!(i.etape, Etape::Place);
        i.toucher(Quoi::Mode(Mode::Entier));
        assert_eq!(i.aller(Etape::Resume), Suite::Tenir(Quoi::Recopie));
        let texte = dit(&i);
        for mot in ["Samsung SSD 980", "256", "Windows", "190", "effacé", "ne s'annule pas"] {
            assert!(texte.contains(mot), "{mot} dans {texte}");
        }
        assert!(lue(&i).pieces.iter().any(|p| p.quoi == Some(Quoi::Recopie)));
        // Sans le nom, l'ordre d'écrire ne part pas.
        i.toucher(Quoi::Ecrire);
        assert!(i.rate && i.etape == Etape::Resume);
    }

    /// Tout est juste sauf le nom du disque : c'est lui, et rien d'autre, qui retient l'ordre d'écrire.
    #[test]
    fn ins_s2_le_nom_seul_retient_l_effacement() {
        let mut i = devant(vec![interne()]);
        i.toucher(Quoi::Disque(0));
        i.toucher(Quoi::Mode(Mode::Entier));
        i.phrase = "canard violon pluie".into();
        i.cle = "cbde-fghi-jkln-rtuv-cbde-fghi-jkln-rtuv".into();
        i.retapee = i.cle.clone();
        i.aller(Etape::Resume);
        for faux in ["", "Samsung", "Windows"] {
            i.recopie = faux.into();
            i.toucher(Quoi::Ecrire);
            assert_eq!(
                (i.etape, &i.mot),
                (Etape::Resume, &i.t(abib_disques::Refus::Recopie.cle())),
                "{faux}"
            );
        }
        i.recopie = interne().nom_a_recopier().to_owned();
        i.toucher(Quoi::Ecrire);
        assert_eq!(i.etape, Etape::Copie);
    }

    /// La liste vient tout de suite, la santé plus tard : choisir vite ne cache pas la panne annoncée.
    #[test]
    fn une_panne_apprise_apres_le_choix_se_dit_quand_meme() {
        let examens = |mourant| -> Message {
            let json = format!(r#"{{"examens":[{{"noyau":"nvme0n1","mourant":{mourant},"creux":0}}]}}"#);
            serde_json::from_str(&json).unwrap()
        };
        let mut i = devant(vec![interne()]);
        i.toucher(Quoi::Disque(0));
        i.toucher(Quoi::Mode(Mode::Entier));
        let avant = i.etape;
        assert_eq!(i.recevoir(examens(false)), Suite::Rien);
        assert_eq!(i.etape, avant);
        assert_eq!(i.recevoir(examens(true)), Suite::Tenir(Quoi::Retour));
        assert_eq!(i.etape, Etape::Mourant);
        // La personne a lu et insiste : on ne le lui redit pas.
        i.toucher(Quoi::Insister);
        let suite = i.etape;
        assert_ne!(suite, Etape::Mourant);
        i.recevoir(examens(true));
        assert_eq!(i.etape, suite);
    }

    #[test]
    fn ins_003_a_cote_le_resume_dit_aussi_la_taille_et_le_contenu() {
        let mut i = devant(vec![interne()]);
        i.toucher(Quoi::Disque(0));
        i.toucher(Quoi::Mode(Mode::ACote));
        i.aller(Etape::Resume);
        let texte = dit(&i);
        for mot in ["Samsung SSD 980", "256", "Windows", "190", "60"] {
            assert!(texte.contains(mot), "{mot} dans {texte}");
        }
        assert!(!texte.contains("effacé"));
    }

    #[test]
    fn ins_s3_l_externe_est_a_part_et_rien_n_est_choisi() {
        let externe =
            Disque { noyau: "sdb".into(), modele: "My Passport".into(), externe: true, ..interne() };
        let cle = Disque { noyau: "sda".into(), modele: "Cruzer".into(), support: true, ..externe.clone() };
        let i = devant(vec![interne(), externe, cle]);
        let page = lue(&i);
        let ou = |mot: &str| page.pieces.iter().position(|p| p.nom.contains(mot));
        assert!(ou("Samsung") < ou("Disques externes") && ou("Disques externes") < ou("My Passport"));
        assert_eq!(ou("Cruzer"), None, "la clé qui démarre n'est jamais proposée");
        let choisis = page.pieces.iter().filter(|p| matches!(p.forme, Forme::Option { ici: true, .. }));
        assert_eq!(choisis.count(), 0);
        assert_eq!(i.choisi, None);
    }

    #[test]
    fn ins_s4_une_installation_coupee_s_explique() {
        let i = devant(vec![Disque { contenus: vec![Contenu::Inacheve, Contenu::Linux], ..interne() }]);
        let texte = dit(&i);
        assert!(texte.contains("arrêtée en route") && texte.contains("Samsung SSD 980"), "{texte}");
        assert!(!dit(&devant(vec![interne()])).contains("arrêtée en route"));
    }

    /// Windows est toujours là : l'écran ne pousse pas à l'effacer.
    #[test]
    fn ins_s4_a_cote_d_un_windows_seul_abib_se_reprend() {
        let laisse = Reprise { boot: "nvme0n1p4".into(), coffre: "nvme0n1p5".into(), taille: 60_000_000_000 };
        let disque = Disque {
            contenus: vec![Contenu::Inacheve, Contenu::Windows],
            libre: 0,
            reprise: Some(laisse),
            ..interne()
        };
        let mut i = devant(vec![disque]);
        assert!(dit(&i).contains("Le reste du disque n'a pas changé"), "{}", dit(&i));
        i.toucher(Quoi::Disque(0));
        assert_eq!(i.etape, Etape::Place);
        i.toucher(Quoi::Mode(Mode::Reprise));
        assert_eq!(i.aller(Etape::Resume), Suite::Tenir(Quoi::Ecrire));
        let texte = dit(&i);
        assert!(texte.contains("Windows") && texte.contains("60") && !texte.contains("effacé"), "{texte}");
        assert_eq!(i.choisi.as_ref().map(|d| d.convient(Mode::Reprise)), Some(Ok(())));
    }

    #[test]
    fn mat_001_une_machine_trop_faible_n_atteint_jamais_les_disques() {
        let mut i = Installateur::neuf(Dire::nouvelle(|_| {}));
        i.manques = vec!["manque-uefi", "manque-memoire"];
        assert_eq!(i.toucher(Quoi::Installer), Suite::Tenir(Quoi::Retour));
        let texte = dit(&i);
        assert!(texte.contains("UEFI") && texte.contains("mémoire"), "chaque manque est nommé : {texte}");
        let gestes: Vec<_> = lue(&i).pieces.into_iter().filter_map(|p| p.quoi).collect();
        assert_eq!(gestes, [Quoi::Retour]);
        i.toucher(Quoi::Retour);
        assert_eq!(i.etape, Etape::Quoi, "essayer reste possible");
    }

    #[test]
    fn mat_002_un_disque_mecanique_ou_un_petit_ecran_previennent_sans_arreter() {
        let mut i = devant(vec![Disque { mecanique: true, ..interne() }]);
        i.petit_ecran = true;
        let texte = dit(&i);
        assert!(texte.contains("mécanique") && texte.contains("1366"), "{texte}");
        i.toucher(Quoi::Disque(0));
        assert_eq!(i.etape, Etape::Place);
        assert!(!dit(&devant(vec![interne()])).contains("mécanique"));
    }

    #[test]
    fn ins_s6_l_ecran_surveille_la_relecture_de_la_cle() {
        let abime = std::env::temp_dir().join(format!("abib-abime-{}", std::process::id()));
        std::fs::write(&abime, "").unwrap();
        let chemin: &'static str = Box::leak(abime.to_string_lossy().into_owned().into_boxed_str());
        let (envoi, recu) = std::sync::mpsc::channel();
        let _i = Installateur::sur(
            Dire::nouvelle(move |m| {
                let _ = envoi.send(m);
            }),
            "/absent/sain",
            chemin,
        );
        let message = recu.recv_timeout(Duration::from_secs(5));
        std::fs::remove_file(&abime).unwrap();
        assert!(matches!(message, Ok(Message::SupportAbime)), "{message:?}");
    }

    #[test]
    fn ins_s6_une_cle_abimee_arrete_l_installateur() {
        let mut i = Installateur::neuf(Dire::nouvelle(|_| {}));
        assert_eq!(i.recevoir(Message::SupportAbime), Suite::Tenir(Quoi::Eteindre));
        assert!(dit(&i).contains("Recrée-la"));
        let gestes: Vec<_> = lue(&i).pieces.into_iter().filter_map(|p| p.quoi).collect();
        assert_eq!(gestes, [Quoi::Eteindre], "aucun chemin vers l'installation");
        // La santé des disques arrive après : elle ne rouvre pas le chemin.
        let mut i = devant(vec![interne()]);
        i.toucher(Quoi::Disque(0));
        i.recevoir(Message::SupportAbime);
        i.recevoir(Message::Examens(vec![Examen { noyau: interne().noyau, mourant: true, creux: 0 }]));
        assert_eq!(i.etape, Etape::CleAbimee);
    }

    #[test]
    fn ins_s7_le_rappel_bitlocker_vaut_pour_un_autre_disque() {
        let chiffre = Disque { contenus: vec![Contenu::BitLocker], libre: 0, ..interne() };
        let vide =
            Disque { noyau: "nvme1n1".into(), contenus: Vec::new(), occupe: 0, esp: None, ..interne() };
        for choix in [0, 1] {
            let mut i = devant(vec![chiffre.clone(), vide.clone()]);
            i.toucher(Quoi::Disque(choix));
            assert_eq!(i.etape, Etape::BitLocker);
            assert!(dit(&i).contains("clé de récupération"));
        }
        let mut i = devant(vec![interne(), vide]);
        i.toucher(Quoi::Disque(1));
        assert_eq!(i.etape, Etape::Phrase);
    }
}
