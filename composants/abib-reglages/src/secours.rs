// SPDX-License-Identifier: GPL-3.0-or-later
//! Le Secours (SEC) : six actions, de la plus sûre à la plus grave. Chacune dit ce qu'elle change avant d'agir.
use std::io::{BufRead, BufReader, Write};
use std::net::Shutdown;
use std::os::unix::net::UnixStream;
use std::sync::mpsc::{Receiver, Sender, channel};

use abib_disques::secours::{
    Bilan, Constat, Demande, Ouvert, PRISE_SECOURS, Reponse, Sortie, Volume, Vue, nom_pareil,
};
use abib_textes::{Langue, Textes};
use abib_widgets::page::Bouton;
use abib_widgets::{Dire, Fenetre, Geste, Page, Suite};

use crate::catalogue::definition;

/// Dans l'ordre de l'écran, qui est celui de la gravité.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Action {
    Precedente,
    Verifier,
    Copier,
    Reparer,
    Reinstaller,
    Effacer,
    Terminal,
}

const ACTIONS: [Action; 6] = [
    Action::Precedente,
    Action::Verifier,
    Action::Copier,
    Action::Reparer,
    Action::Reinstaller,
    Action::Effacer,
];

impl Action {
    const fn cle(self) -> &'static str {
        match self {
            Self::Precedente => "precedente",
            Self::Verifier => "verifier",
            Self::Copier => "copier",
            Self::Reparer => "reparer",
            Self::Reinstaller => "reinstaller",
            Self::Effacer => "effacer",
            Self::Terminal => "terminal",
        }
    }

    const fn grave(self) -> bool {
        matches!(self, Self::Reinstaller | Self::Effacer)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Quoi {
    Langue,
    Agir(Action),
    Volume(usize),
    Phrase,
    Recopie,
    Ouvrir,
    Compte(usize),
    Sortie(usize),
    Relire,
    Confirmer,
    Rapport,
    Arreter,
    Liste,
    Redemarrer,
    Quitter,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum Etape {
    Liste,
    Volume,
    Phrase,
    /// Ce que l'action change, puis le bouton qui la lance.
    Avant,
    Travail,
    Constats,
    /// Sur quel disque poser le rapport.
    Rapport,
    Copie,
    Fait,
}

#[derive(Clone, Debug)]
pub(crate) enum Message {
    Reponse(Reponse),
    Coupe,
}

pub(crate) struct Secours {
    dire: Dire<Message>,
    ordres: Option<(Sender<Demande>, UnixStream)>,
    t: Textes,
    francais: bool,
    etape: Etape,
    action: Action,
    vue: Option<Vue>,
    volume: Option<Volume>,
    ouvert: Option<Ouvert>,
    phrase: String,
    recopie: String,
    /// Les comptes à copier, cochés.
    choisis: Vec<bool>,
    sortie: Option<String>,
    /// Le disque choisi n'est plus là : le suivant se choisit à la main.
    sortie_perdue: bool,
    constats: Vec<Constat>,
    bilan: Bilan,
    avance: (String, Option<f32>),
    /// Ce qui se dit quand c'est fait.
    fini: &'static str,
    copies: (u64, u64),
    mot: String,
    rate: bool,
}

fn textes(francais: bool) -> Textes {
    Textes::nouveau(
        if francais { Langue::Francais } else { Langue::Anglais },
        include_str!("../../../textes/fr/secours.ftl"),
        include_str!("../../../textes/en/secours.ftl"),
    )
}

/// Une demande, puis ses réponses jusqu'à la dernière. Le programme en root travaille dans l'ordre reçu.
fn parler(voie: &UnixStream, ordres: &Receiver<Demande>, dire: &Dire<Message>) -> std::io::Result<()> {
    let mut lignes = BufReader::new(voie.try_clone()?).lines();
    let mut voie = voie;
    for demande in ordres {
        writeln!(voie, "{}", serde_json::to_string(&demande)?)?;
        loop {
            let ligne =
                lignes.next().ok_or_else(|| std::io::Error::from(std::io::ErrorKind::UnexpectedEof))??;
            let reponse: Reponse = serde_json::from_str(&ligne)?;
            let suite = matches!(reponse, Reponse::Etape(..) | Reponse::Avance(..));
            dire.dire(Message::Reponse(reponse));
            if !suite {
                break;
            }
        }
    }
    Ok(())
}

fn joindre(dire: &Dire<Message>) -> Option<(Sender<Demande>, UnixStream)> {
    let voie = UnixStream::connect(PRISE_SECOURS).ok()?;
    let ici = voie.try_clone().ok()?;
    let (envoyer, ordres) = channel();
    let dire = dire.clone();
    std::thread::spawn(move || {
        if parler(&ici, &ordres, &dire).is_err() {
            dire.dire(Message::Coupe);
        }
    });
    Some((envoyer, voie))
}

/// Le clavier choisi à l'installation est écrit dans la ligne de démarrage : c'est celui de la phrase (CHI-005).
fn clavier() -> Option<String> {
    let ligne = std::fs::read_to_string("/proc/cmdline").ok()?;
    ligne.split_whitespace().find_map(|m| m.strip_prefix("rd.vconsole.keymap=")).map(str::to_owned)
}

impl Secours {
    fn t(&self, cle: &str) -> String {
        self.t.dire(cle, &[])
    }

    fn demander(&mut self, demande: Demande) {
        if self.ordres.as_ref().is_none_or(|(o, _)| o.send(demande.clone()).is_err()) {
            self.ordres = joindre(&self.dire);
            if self.ordres.as_ref().is_none_or(|(o, _)| o.send(demande).is_err()) {
                self.dire.dire(Message::Coupe);
            }
        }
    }

    fn refuser(&mut self, cle: &str) {
        (self.mot, self.rate) = (self.t(cle), true);
    }

    fn aller(&mut self, etape: Etape) -> Suite<Quoi> {
        (self.mot, self.rate) = (String::new(), false);
        self.etape = etape;
        match self.etape {
            Etape::Phrase => Suite::Tenir(Quoi::Phrase),
            Etape::Avant => {
                self.phrase.clear();
                self.recopie.clear();
                if self.action == Action::Copier {
                    self.demander(Demande::Regarder);
                }
                Suite::Rien
            }
            _ => Suite::Rien,
        }
    }

    fn travailler(&mut self, demande: Demande, cle: &str, fini: &'static str) -> Suite<Quoi> {
        self.fini = fini;
        let _ = self.aller(Etape::Travail);
        self.avance = (cle.to_owned(), None);
        self.copies = (0, 0);
        self.demander(demande);
        Suite::Rien
    }

    /// Le disque d'abord : rien ne se fait sans l'avoir ouvert (SEC-005).
    fn agir(&mut self, action: Action) -> Suite<Quoi> {
        self.action = action;
        if self.ouvert.is_some() {
            return self.pret();
        }
        let volumes = self.vue.as_ref().map(|v| v.volumes.as_slice()).unwrap_or_default();
        match volumes {
            [] => {
                self.refuser("aucun-disque");
                Suite::Rien
            }
            [seul] => {
                let seul = seul.clone();
                self.choisir(seul)
            }
            _ => self.aller(Etape::Volume),
        }
    }

    fn choisir(&mut self, volume: Volume) -> Suite<Quoi> {
        let deja = volume.clair.is_some();
        self.volume = Some(volume);
        if deja { self.ouvrir() } else { self.aller(Etape::Phrase) }
    }

    fn ouvrir(&mut self) -> Suite<Quoi> {
        let Some(volume) = &self.volume else { return self.aller(Etape::Liste) };
        let demande =
            Demande::Ouvrir { volume: volume.noyau.clone(), secret: std::mem::take(&mut self.phrase) };
        self.travailler(demande, "ouverture", "")
    }

    fn pret(&mut self) -> Suite<Quoi> {
        match self.action {
            Action::Verifier => self.travailler(Demande::Verifier, "verif-disque", ""),
            _ => self.aller(Etape::Avant),
        }
    }

    fn sorties(&self) -> Vec<&Sortie> {
        let malade = self.volume.as_ref().map(|v| v.disque.as_str()).unwrap_or_default();
        self.vue.as_ref().map(|v| v.sorties_hors(malade)).unwrap_or_default()
    }

    /// Un disque débranché emporte le choix. Un autre ne prend jamais sa place sans qu'on le dise (SEC-002).
    fn garder_la_sortie(&mut self) {
        let choisie = self.sortie.take();
        let presentes = self.sorties();
        let seule = match presentes.as_slice() {
            [seule] if choisie.is_none() && !self.sortie_perdue => Some(seule.id.clone()),
            _ => None,
        };
        let encore = choisie.clone().filter(|c| presentes.iter().any(|s| s.id == *c));
        self.sortie_perdue |= choisie.is_some() && encore.is_none();
        self.sortie = encore.or(seule);
    }

    fn confirmer(&mut self) -> Suite<Quoi> {
        let secret = self.phrase.clone();
        if self.etape == Etape::Rapport {
            let Some(vers) = self.sortie.clone() else { return Suite::Rien };
            return self.travailler(Demande::Rapport { vers }, "rapport-cours", "rapport-fait");
        }
        if self.action.grave() && secret.is_empty() {
            self.refuser("phrase-vide");
            return Suite::Tenir(Quoi::Phrase);
        }
        match self.action {
            Action::Precedente => self.travailler(Demande::Precedente, "precedente-cours", "precedente-fait"),
            Action::Reparer => self.travailler(Demande::Reparer, "reparer-cours", "reparer-fait"),
            Action::Terminal => {
                self.demander(Demande::Terminal);
                self.aller(Etape::Liste)
            }
            Action::Copier => {
                let Some(vers) = self.sortie.clone() else { return Suite::Rien };
                let noms = self.ouvert.as_ref().map(|o| o.comptes.clone()).unwrap_or_default();
                let comptes: Vec<String> =
                    noms.into_iter().zip(&self.choisis).filter(|(_, oui)| **oui).map(|(n, _)| n).collect();
                if comptes.is_empty() && self.ouvert.as_ref().is_some_and(|o| !o.comptes.is_empty()) {
                    self.refuser("copier-personne");
                    return Suite::Rien;
                }
                self.travailler(Demande::Copier { comptes, vers }, "copie-cours", "")
            }
            Action::Reinstaller => {
                let langue = if self.francais { "fr_FR.UTF-8" } else { "en_US.UTF-8" };
                let clavier = clavier()
                    .or_else(|| definition("clavier").and_then(|d| d.lire()).map(|v| v.brute))
                    .unwrap_or_else(|| "fr-oss".into());
                self.phrase.clear();
                self.travailler(
                    Demande::Reinstaller { secret, langue: langue.into(), clavier },
                    "garder-avant",
                    "reinstaller-fait",
                )
            }
            Action::Effacer => {
                let nom = self.volume.as_ref().map(|v| v.nom.clone()).unwrap_or_default();
                if !nom_pareil(&self.recopie, &nom) {
                    self.refuser("refus-recopie");
                    return Suite::Tenir(Quoi::Recopie);
                }
                let recopie = std::mem::take(&mut self.recopie);
                self.phrase.clear();
                self.travailler(Demande::Effacer { secret, recopie }, "effacer-cours", "effacer-fait")
            }
            Action::Verifier => self.pret(),
        }
    }

    fn page_liste(&self, page: &mut Page<Quoi>) {
        page.titre(&self.t("titre"));
        page.texte(&self.t("intro"));
        let cle = self.vue.as_ref().is_some_and(|v| v.cle);
        for action in ACTIONS {
            if action == Action::Reinstaller {
                page.section(&self.t("sans-retour"));
            }
            let nom = self.t(action.cle());
            page.option(&nom, &self.t(&format!("{}-detail", action.cle())), false, Quoi::Agir(action));
            if action == Action::Effacer {
                page.alerter();
            }
            if action == Action::Reinstaller && !cle {
                page.eteindre(&self.t("refus-cle"));
            } else if action == Action::Precedente
                && self.ouvert.as_ref().is_some_and(|o| o.precedente.is_none())
            {
                page.eteindre(&self.t("rate-precedente"));
            }
        }
        let fin = if cle { ("quitter", Quoi::Quitter) } else { ("redemarrer", Quoi::Redemarrer) };
        page.boutons([
            (self.t(fin.0), Bouton::Simple, fin.1),
            (self.t("terminal"), Bouton::Lien, Quoi::Agir(Action::Terminal)),
            (self.t("autre-langue"), Bouton::Lien, Quoi::Langue),
        ]);
    }

    fn sortie_choix(&self, page: &mut Page<Quoi>) {
        page.section(&self.t("vers"));
        for (i, s) in self.sorties().into_iter().enumerate() {
            let ici = self.sortie.as_ref() == Some(&s.id);
            page.option(&s.nom, &self.t.taille(s.taille), ici, Quoi::Sortie(i));
        }
        if self.sorties().is_empty() {
            page.texte(&self.t("vers-aucun"));
        }
    }

    fn page_avant(&self, page: &mut Page<Quoi>) {
        let cle = self.action.cle();
        page.titre(&self.t(cle));
        let nom = self.volume.as_ref().map(|v| v.nom.clone()).unwrap_or_default();
        let ouvert = self.ouvert.clone().unwrap_or(Ouvert {
            comptes: Vec::new(),
            version: None,
            precedente: None,
            abime: false,
        });
        let version = ouvert.precedente.clone().unwrap_or_default();
        page.texte(
            &self
                .t
                .dire(&format!("{cle}-avant"), &[("nom", nom.clone().into()), ("version", version.into())]),
        );
        let mut genre = Bouton::Principal;
        match self.action {
            Action::Copier => {
                if ouvert.abime {
                    page.texte(&self.t("abime"));
                }
                if ouvert.comptes.is_empty() {
                    page.texte(&self.t("copier-tous"));
                }
                if ouvert.comptes.len() > 1 {
                    page.section(&self.t("copier-qui"));
                    for (i, compte) in ouvert.comptes.iter().enumerate() {
                        page.option(compte, "", self.choisis.get(i) == Some(&true), Quoi::Compte(i));
                    }
                }
                self.sortie_choix(page);
                if self.sortie.is_none() {
                    return page.boutons([
                        (self.t("relire"), Bouton::Principal, Quoi::Relire),
                        (self.t("retour"), Bouton::Lien, Quoi::Liste),
                    ]);
                }
            }
            Action::Reinstaller | Action::Effacer => {
                genre = Bouton::Irreversible;
                page.champ(&self.t("phrase"), &self.phrase, "", true, Quoi::Phrase);
                if self.action == Action::Effacer {
                    let demande = self.t.dire("recopie", &[("nom", nom.into())]);
                    page.champ(&demande, &self.recopie, "", false, Quoi::Recopie);
                }
            }
            _ => {}
        }
        page.boutons([
            (self.t(&format!("{cle}-oui")), genre, Quoi::Confirmer),
            (self.t("retour"), Bouton::Lien, Quoi::Liste),
        ]);
    }

    fn page_copie(&self, page: &mut Page<Quoi>) {
        let b = &self.bilan;
        page.titre(&self.t(if b.plein { "copie-pleine" } else { "copie-finie" }));
        let taille = self.t.taille(b.octets);
        page.texte(&self.t.dire(
            "copie-bilan",
            &[("n", b.fichiers.into()), ("taille", taille.into()), ("dossier", b.dossier.clone().into())],
        ));
        if b.etendue_inconnue {
            page.texte(&self.t("copie-inconnue"));
        }
        let perdus = b.illisibles.saturating_add(b.incomplets);
        if perdus > 0 {
            page.section(&self.t.dire("copie-perdus", &[("n", perdus.into())]));
            page.texte(&self.t("copie-liste"));
            for nom in b.noms.iter().take(12) {
                page.note(nom);
            }
        } else if !b.etendue_inconnue && !b.plein {
            page.texte(&self.t("copie-entiere"));
        }
        page.boutons([(self.t("retour-liste"), Bouton::Principal, Quoi::Liste)]);
    }

    fn reponse(&mut self, reponse: Reponse) -> Suite<Quoi> {
        match reponse {
            Reponse::Vue(vue) => {
                self.vue = Some(vue);
                self.garder_la_sortie();
            }
            Reponse::Ouvert(ouvert) => {
                self.choisis = vec![true; ouvert.comptes.len()];
                self.ouvert = Some(ouvert);
                return self.pret();
            }
            Reponse::Constats(constats) => {
                self.constats = constats;
                return self.aller(Etape::Constats);
            }
            Reponse::Etape(cle, part) => self.avance = (cle, part),
            Reponse::Avance(fichiers, octets) => self.copies = (fichiers, octets),
            Reponse::Copie(bilan) => {
                self.bilan = bilan;
                return self.aller(Etape::Copie);
            }
            Reponse::Fait if self.etape == Etape::Travail => {
                if self.action == Action::Effacer {
                    (self.ouvert, self.volume) = (None, None);
                }
                return self.aller(Etape::Fait);
            }
            Reponse::Fait => {}
            Reponse::Erreur(cle) => {
                let retour = if self.ouvert.is_some() { Etape::Avant } else { Etape::Phrase };
                let retour = if self.action == Action::Verifier && self.ouvert.is_some() {
                    Etape::Liste
                } else {
                    retour
                };
                let suite = self.aller(retour);
                self.refuser(&cle);
                return suite;
            }
        }
        Suite::Rien
    }
}

impl Fenetre for Secours {
    type Quoi = Quoi;
    type Message = Message;
    const ID: &'static str = "io.github.abib17drame.Abib.Secours";
    const PLEINE: bool = true;

    fn ouvrir(dire: Dire<Message>) -> Self {
        let francais = !std::env::var("LANG").is_ok_and(|l| l.starts_with("en"));
        if let (Some(clavier), Some(d)) = (clavier(), definition("clavier")) {
            crate::noter("clavier", d.ecrire(&clavier));
        }
        let mut ici = Self {
            dire,
            ordres: None,
            t: textes(francais),
            francais,
            etape: Etape::Liste,
            action: Action::Verifier,
            vue: None,
            volume: None,
            ouvert: None,
            phrase: String::new(),
            recopie: String::new(),
            choisis: Vec::new(),
            sortie: None,
            sortie_perdue: false,
            constats: Vec::new(),
            bilan: Bilan::default(),
            avance: (String::new(), None),
            fini: "",
            copies: (0, 0),
            mot: String::new(),
            rate: false,
        };
        ici.demander(Demande::Regarder);
        ici
    }

    fn nom(&self) -> String {
        self.t("titre")
    }

    fn lieu(&self) -> usize {
        match self.etape {
            Etape::Liste => 0,
            Etape::Volume => 1,
            Etape::Phrase => 2,
            Etape::Avant | Etape::Rapport => 3,
            Etape::Travail => 4,
            Etape::Constats | Etape::Copie | Etape::Fait => 5,
        }
    }

    /// La nuit tant que rien n'est réglé, l'aube quand c'est fait.
    fn ciel(&self) -> Option<f64> {
        Some(match self.etape {
            Etape::Copie | Etape::Fait => 1.2,
            _ => 3.0,
        })
    }

    fn page(&self, page: &mut Page<Quoi>) {
        let retour = || (self.t("retour"), Bouton::Lien, Quoi::Liste);
        match self.etape {
            Etape::Liste => self.page_liste(page),
            Etape::Volume => {
                page.titre(&self.t("volume-titre"));
                for (i, v) in self.vue.iter().flat_map(|v| &v.volumes).enumerate() {
                    page.option(&v.nom, &self.t.taille(v.taille), false, Quoi::Volume(i));
                }
                page.boutons([retour()]);
            }
            Etape::Phrase => {
                page.titre(&self.t("phrase-titre"));
                page.texte(&self.t("phrase-note"));
                page.champ(&self.t("phrase"), &self.phrase, "", true, Quoi::Phrase);
                page.boutons([(self.t("ouvrir"), Bouton::Principal, Quoi::Ouvrir), retour()]);
            }
            Etape::Avant => self.page_avant(page),
            Etape::Travail => {
                page.titre(&self.t(self.action.cle()));
                page.progres(self.avance.1, &self.t(&self.avance.0));
                page.texte(&self.t(&self.avance.0));
                if self.copies.0 > 0 {
                    let taille = self.t.taille(self.copies.1);
                    let cle = if self.copies.1 > 0 { "avance" } else { "avance-lus" };
                    page.note(&self.t.dire(cle, &[("n", self.copies.0.into()), ("taille", taille.into())]));
                }
                if self.action == Action::Copier && self.ouvert.is_some() {
                    page.boutons([(self.t("arreter"), Bouton::Simple, Quoi::Arreter)]);
                }
            }
            Etape::Constats => {
                page.titre(&self.t("constats-titre"));
                for c in &self.constats {
                    let cle = match c {
                        Constat::DisqueMourant => "constat-mourant",
                        Constat::Arborescence => "constat-arborescence",
                        Constat::Demarrage => "constat-demarrage",
                        Constat::Plein => "constat-plein",
                        Constat::Sain => "constat-sain",
                    };
                    page.texte(&self.t(cle));
                }
                page.texte(&self.t("constats-note"));
                let suite = match self.constats.first() {
                    Some(Constat::DisqueMourant | Constat::Arborescence) => Action::Copier,
                    Some(Constat::Demarrage) => Action::Reparer,
                    _ => Action::Precedente,
                };
                page.boutons([
                    (self.t(suite.cle()), Bouton::Principal, Quoi::Agir(suite)),
                    (self.t("rapport"), Bouton::Simple, Quoi::Rapport),
                    retour(),
                ]);
            }
            Etape::Rapport => {
                page.titre(&self.t("rapport"));
                page.texte(&self.t("rapport-avant"));
                self.sortie_choix(page);
                let suite = if self.sortie.is_some() {
                    (self.t("rapport-oui"), Bouton::Principal, Quoi::Confirmer)
                } else {
                    (self.t("relire"), Bouton::Principal, Quoi::Relire)
                };
                page.boutons([suite, retour()]);
            }
            Etape::Copie => self.page_copie(page),
            Etape::Fait => {
                page.titre(&self.t("fait-titre"));
                page.texte(&self.t(self.fini));
                page.boutons([(self.t("redemarrer"), Bouton::Principal, Quoi::Redemarrer), retour()]);
            }
        }
        if self.rate {
            page.erreur(&self.mot);
        }
    }

    fn annonce(&self) -> String {
        if self.etape == Etape::Travail { self.t(&self.avance.0) } else { self.mot.clone() }
    }

    fn geste(&mut self, quoi: Quoi, geste: Geste) -> Suite<Quoi> {
        match (quoi, geste) {
            (Quoi::Phrase, Geste::Ecrire(texte)) => self.phrase = texte,
            (Quoi::Recopie, Geste::Ecrire(texte)) => self.recopie = texte,
            (Quoi::Phrase, Geste::Valider) if self.etape == Etape::Phrase => return self.ouvrir(),
            // Entrée n'efface rien : il faut le bouton (C4).
            (Quoi::Phrase, Geste::Valider) if self.action == Action::Effacer => {
                return Suite::Tenir(Quoi::Recopie);
            }
            (Quoi::Phrase | Quoi::Recopie, Geste::Valider) => return Suite::Tenir(Quoi::Confirmer),
            (quoi, Geste::Toucher) => return self.toucher(quoi),
            _ => {}
        }
        Suite::Rien
    }

    fn recevoir(&mut self, message: Message) -> Suite<Quoi> {
        match message {
            Message::Reponse(reponse) => self.reponse(reponse),
            Message::Coupe => {
                self.ordres = None;
                (self.ouvert, self.phrase) = (None, String::new());
                let _ = self.aller(Etape::Liste);
                self.refuser("coupe");
                Suite::Rien
            }
        }
    }

    /// Une écriture commencée va au bout.
    fn fermer(&mut self) -> bool {
        self.etape != Etape::Travail
    }
}

impl Secours {
    fn toucher(&mut self, quoi: Quoi) -> Suite<Quoi> {
        match quoi {
            Quoi::Langue => {
                self.francais = !self.francais;
                self.t = textes(self.francais);
            }
            Quoi::Agir(action) => return self.agir(action),
            Quoi::Volume(i) => {
                if let Some(v) = self.vue.as_ref().and_then(|v| v.volumes.get(i)).cloned() {
                    return self.choisir(v);
                }
            }
            Quoi::Ouvrir => return self.ouvrir(),
            Quoi::Compte(i) => {
                if let Some(oui) = self.choisis.get_mut(i) {
                    *oui = !*oui;
                }
            }
            Quoi::Sortie(i) => {
                self.sortie = self.sorties().get(i).map(|s| s.id.clone());
                self.sortie_perdue = false;
            }
            Quoi::Relire => self.demander(Demande::Regarder),
            Quoi::Confirmer => return self.confirmer(),
            Quoi::Rapport => {
                self.demander(Demande::Regarder);
                return self.aller(Etape::Rapport);
            }
            Quoi::Arreter => {
                // Couper la voie arrête la copie, démonte et referme tout. Ce qui est déjà copié reste.
                if let Some((_, voie)) = self.ordres.take() {
                    #[expect(clippy::let_underscore_must_use, reason = "déjà coupée : c'est l'état voulu")]
                    let _ = voie.shutdown(Shutdown::Both);
                }
            }
            Quoi::Liste => return self.aller(Etape::Liste),
            Quoi::Redemarrer => self.demander(Demande::Redemarrer),
            Quoi::Quitter => return Suite::Fermer,
            Quoi::Phrase | Quoi::Recopie => {}
        }
        Suite::Rien
    }
}

#[cfg(test)]
mod essais {
    use super::*;

    /// SEC-002 : le disque choisi débranché, l'autre ne reçoit rien tant que personne ne l'a choisi.
    #[test]
    fn sec_002_un_autre_disque_ne_prend_jamais_la_place_de_celui_choisi() {
        let sortie = |d: &str| Sortie {
            id: d.into(),
            noyau: format!("{d}1"),
            disque: d.into(),
            nom: d.into(),
            format: "exfat".into(),
            taille: 1,
        };
        let vue = |d: &[&str]| {
            Reponse::Vue(Vue { sorties: d.iter().map(|d| sortie(d)).collect(), ..Vue::default() })
        };
        let mut s = <Secours as Fenetre>::ouvrir(Dire::nouvelle(|_| {}));
        s.reponse(vue(&["sdb"]));
        assert_eq!(s.sortie.as_deref(), Some("sdb"), "seul, il est proposé");
        s.sortie = None;
        s.reponse(vue(&["sdb", "sdc"]));
        assert_eq!(s.sortie, None, "deux disques : la personne choisit");
        s.toucher(Quoi::Sortie(0));
        s.reponse(vue(&["sdc"]));
        s.reponse(vue(&["sdc"]));
        assert_eq!(s.sortie, None);
        s.toucher(Quoi::Sortie(0));
        assert_eq!(s.sortie.as_deref(), Some("sdc"));
    }
}
