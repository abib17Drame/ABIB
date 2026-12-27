// SPDX-License-Identifier: GPL-3.0-or-later
//! Le fil qui parle au système. La fenêtre ne l'attend jamais.
use std::collections::{BTreeMap, VecDeque};
use std::path::PathBuf;
use std::sync::mpsc::{RecvTimeoutError, Sender, channel};
use std::time::{Duration, Instant};

use abib_machine::preference;
use abib_textes::Langue;
use abib_widgets::Dire;
use serde::{Deserialize, Serialize};

use crate::catalogue::{CATALOGUE, Definition, Rubrique, Valeur, definition};
use crate::copies::Copie;
use crate::ecran::{self, Affichage};
use crate::machine;
use crate::reglages::Message;
use crate::services::{Gardes, Provisoire, Reseau, Secret, Services, Version};
use crate::{aide, copies, flatpak, textes};

/// REG-007 : un changement fait ailleurs se voit en moins d'une seconde.
const RELECTURE: Duration = Duration::from_millis(900);
const FORMAT: u32 = 1;

type Application = (String, String, u64, bool);

#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Etat {
    pub(crate) valeurs: BTreeMap<&'static str, Valeur>,
    pub(crate) provisoires: Vec<Provisoire>,
    pub(crate) sorties: Vec<(String, String)>,
    pub(crate) affichages: Vec<Affichage>,
    pub(crate) reseaux: Vec<Reseau>,
    pub(crate) applications: Vec<(String, String)>,
    pub(crate) regles_avis: Vec<(String, String)>,
    /// Clé, nom, octets du jour, coupée.
    pub(crate) temoin: Option<Vec<Application>>,
    /// Les applications ouvertes, la plus lourde d'abord.
    pub(crate) ouvertes: Vec<flatpak::Ouverte>,
    pub(crate) version: Option<Result<Version, String>>,
    pub(crate) gardes: Gardes,
    pub(crate) progression: Option<u8>,
    pub(crate) place: Option<(u64, u64)>,
    pub(crate) entretien: crate::entretien::Etat,
    pub(crate) batterie: Option<u8>,
    /// Octets de l'historique, et part du disque qui lui est laissée.
    pub(crate) fil: Option<(Option<u64>, u32)>,
    /// Les destinations de sauvegarde. `None` : le service ne répond pas.
    pub(crate) copies: Option<Vec<Copie>>,
    pub(crate) fiche: machine::Lignes,
    pub(crate) compte: (String, bool),
}

#[derive(Debug)]
pub(crate) enum Ordre {
    Voir(Rubrique),
    Regler(&'static str, String),
    Retablir(&'static str),
    Provisoire(&'static str, String, &'static str),
    Finir(u32),
    Garder(u32),
    /// Un essai commence : dire chaque seconde pendant quinze secondes.
    Compter,
    Rejoindre(Reseau, Option<Secret>),
    OublierReseau(String),
    Couper(String, bool),
    OublierTemoin,
    /// La fin d'un essai : la valeur d'avant, et l'état entier s'il a été gardé.
    Revenir(&'static str, String, Option<String>),
    PartDuFil(u32),
    Avis(String, &'static str),
    Verifier,
    Preparer,
    /// `precedente` ou `courante`.
    Demarrer(&'static str),
    Epingler(bool),
    Exporter,
    Importer,
    Ouvrir(&'static str),
    Copies(copies::Demande),
    Aide(aide::Demande),
}

#[derive(Debug, Deserialize, Serialize)]
struct Export {
    format: u32,
    reglages: BTreeMap<String, String>,
}

impl Etat {
    /// Les fichiers seulement : la première image n'attend aucun service.
    pub(crate) fn vite() -> Self {
        let rapide = |d: &&Definition| d.echeance().is_none() && d.id != "affichage";
        let valeurs = CATALOGUE.iter().filter(rapide).filter_map(|d| Some((d.id, d.lire()?)));
        let mut etat = Self { valeurs: valeurs.collect(), temoin: Some(Vec::new()), ..Self::default() };
        // Le sombre compte dès la première image : un éclair blanc la nuit fait mal aux yeux.
        for (id, chemin) in [
            ("nuit", "cosmic/com.system76.CosmicTheme.Mode/v1/is_dark"),
            ("calme", "abib/moins-de-mouvement"),
        ] {
            let brute = preference(chemin).unwrap_or_else(|| "false".into());
            etat.valeurs.insert(id, Valeur { brute, abimee: false });
        }
        etat
    }

    fn relire(&mut self, services: &Services, ici: Rubrique, tout: bool) {
        for d in CATALOGUE {
            let fichier = d.echeance().is_none() && d.id != "affichage";
            if tout || fichier || d.rubrique == ici || ici == Rubrique::Modifies {
                match d.lire() {
                    Some(v) => drop(self.valeurs.insert(d.id, v)),
                    None => drop(self.valeurs.remove(d.id)),
                }
            }
        }
        if tout {
            self.fil = services.fil();
        }
        self.provisoires = services.provisoires();
        match ici {
            Rubrique::Reseau => self.reseaux = services.reseaux(),
            Rubrique::Ecran => self.affichages = ecran::choix(),
            Rubrique::Energie => self.batterie = abib_machine::batterie(),
            Rubrique::Son => self.sorties = abib_machine::sorties_nommees(),
            Rubrique::Avis => {
                if self.applications.is_empty() {
                    let noms = machine::applications(Langue::du_systeme() == Langue::Anglais);
                    self.applications = noms.into_iter().collect();
                    self.applications.sort_by_key(|(_, nom)| nom.to_lowercase());
                }
                self.regles_avis = services.regles_avis().unwrap_or_default();
            }
            Rubrique::Applications => {
                self.temoin = services.applications().ok();
                self.ouvertes = flatpak::ouvertes();
            }
            Rubrique::Versions => {
                self.version = Some(services.version());
                self.gardes = services.gardes().unwrap_or_default();
                if !matches!(&self.version, Some(Ok(v)) if v.etape == "telechargement") {
                    self.progression = None;
                }
            }
            Rubrique::Modifies => {
                self.place = machine::place("/var");
                self.fil = services.fil();
            }
            Rubrique::Stockage => {
                self.place = machine::place("/var");
                self.entretien = crate::entretien::lire();
                self.fil = services.fil();
                self.copies = services.copies();
            }
            Rubrique::Machine => self.fiche = machine::fiche(textes()),
            Rubrique::Comptes => self.compte = machine::compte(),
            _ => {}
        }
    }
}

fn documents() -> PathBuf {
    let home = PathBuf::from(std::env::var_os("HOME").unwrap_or_default());
    let dirs =
        std::fs::read_to_string(abib_machine::configuration().join("user-dirs.dirs")).unwrap_or_default();
    let voulu = dirs
        .lines()
        .find_map(|l| l.strip_prefix("XDG_DOCUMENTS_DIR=\"$HOME/"))
        .map(|v| v.trim_end_matches('"'));
    let dossier = home.join(voulu.unwrap_or("Documents"));
    if dossier.is_dir() { dossier } else { home }
}

/// Un nom fixe, au même endroit à l'aller et au retour. Aucun secret n'y entre : le catalogue n'en contient pas.
fn fichier_d_export() -> PathBuf {
    documents().join(textes().dire("export-fichier", &[]))
}

fn exporter(services: &Services) -> Result<(), String> {
    let garder = |d: &&Definition| d.exportable();
    let mut reglages: BTreeMap<_, _> =
        CATALOGUE.iter().filter(garder).filter_map(|d| Some((d.id.to_owned(), d.lire()?.brute))).collect();
    reglages.extend(services.fil().map(|(_, part)| (PART_DU_FIL.to_owned(), part.to_string())));
    let texte = serde_json::to_vec_pretty(&Export { format: FORMAT, reglages }).map_err(|e| e.to_string())?;
    abib_etat::ecrire(&fichier_d_export(), &texte).map_err(|e| e.to_string())
}

/// La part de l'historique, dans l'export.
const PART_DU_FIL: &str = "fil-part";

/// Une part plus petite efface des états anciens : cela se confirme à l'écran, jamais par un fichier (C4).
fn part_importee(valeur: &str, ici: Option<u32>, poser: impl Fn(u32) -> bool) -> bool {
    match (valeur.parse::<u32>(), ici) {
        (Ok(voulue), Some(ici)) => voulue == ici || voulue > ici && poser(voulue),
        _ => false,
    }
}

/// Les réglages que cette machine n'a pas pris (REG-S3).
fn importer(services: &Services) -> Result<Vec<String>, &'static str> {
    let texte = std::fs::read(fichier_d_export()).map_err(|_| "import-absent")?;
    let export: Export = serde_json::from_slice(&texte).map_err(|_| "import-illisible")?;
    if export.format > FORMAT {
        return Err("import-illisible");
    }
    let refuse = |(id, valeur): &(String, String)| {
        if id == PART_DU_FIL {
            return !part_importee(valeur, services.fil().map(|(_, part)| part), |p| {
                services.laisser_au_fil(p).is_ok()
            });
        }
        let Some(d) = definition(id).filter(|d| d.exportable()) else { return true };
        match d.lire() {
            None => true,
            Some(v) if v.brute == *valeur => false,
            Some(_) => d.ecrire(valeur).is_err(),
        }
    };
    Ok(export.reglages.into_iter().filter(refuse).map(|(id, _)| id).collect())
}

fn ouvrir_page(page: &str) -> Result<(), String> {
    let etat = std::process::Command::new("/usr/bin/systemd-run")
        .args(["--user", "--collect", "--quiet", "--slice=app.slice", "/usr/bin/cosmic-settings", page])
        .status();
    etat.map_err(|e| e.to_string()).and_then(|e| if e.success() { Ok(()) } else { Err(e.to_string()) })
}

pub(crate) fn lancer(depart: Rubrique, dire: Dire<Message>) -> Sender<Ordre> {
    let (voie, ordres) = channel::<Ordre>();
    std::thread::spawn(move || {
        let services = Services::ouvrir();
        let (vers, progres) = channel();
        services.suivre("Maj1", move |_, _, part| {
            let _ = vers.send(part);
        });
        let voix = dire.clone();
        services.suivre("Sauvegarde1", move |op, etape, part| {
            voix.dire(Message::Copies(copies::Reponse::Progression(op, etape, part)));
        });
        let voix = dire.clone();
        services.suivre("Assistant1", move |op, etape, part| {
            voix.dire(Message::Aide(aide::Reponse::Progression(op, etape, part)));
        });
        let mut ici = depart;
        let mut etat = Etat::default();
        let mut envoye = Etat::default();
        etat.relire(&services, ici, true);
        let mut essai: Option<Instant> = None;
        let mut file = VecDeque::new();
        loop {
            if let Some(part) = progres.try_iter().last() {
                etat.progression = Some(part);
            }
            if etat != envoye {
                envoye = etat.clone();
                dire.dire(Message::Etat(Box::new(etat.clone())));
            }
            let recu = file.pop_front().map_or_else(|| ordres.recv_timeout(RELECTURE), Ok);
            file.extend(ordres.try_iter());
            // Un curseur tiré envoie cent valeurs : seule la dernière compte.
            if let (Ok(Ordre::Regler(id, _)), Some(Ordre::Regler(suivant, _))) = (&recu, file.front())
                && id == suivant
            {
                continue;
            }
            if essai.is_some_and(|fin| Instant::now() > fin) {
                essai = None;
            }
            if essai.is_some() {
                dire.dire(Message::Seconde);
            }
            let fait = |issue: Result<(), String>, bien: &str, mal: &str| {
                if issue.is_err() {
                    dire.dire(Message::Fait(mal.to_owned(), false));
                } else if !bien.is_empty() {
                    dire.dire(Message::Fait(bien.to_owned(), true));
                }
            };
            match recu {
                Err(RecvTimeoutError::Disconnected) => return,
                Err(RecvTimeoutError::Timeout) => {}
                Ok(Ordre::Voir(rubrique)) => ici = rubrique,
                Ok(Ordre::Regler(id, valeur)) => {
                    fait(definition(id).map_or(Ok(()), |d| d.ecrire(&valeur)), "", "rate-reglage");
                }
                Ok(Ordre::Revenir(id, avant, entier)) => {
                    let issue = definition(id).map_or(Ok(()), |d| d.revenir(&avant, entier.as_deref()));
                    fait(issue, "", "rate-reglage");
                }
                Ok(Ordre::Retablir(id)) => {
                    fait(definition(id).map_or(Ok(()), Definition::retablir), "", "rate-reglage");
                }
                Ok(Ordre::Provisoire(r, v, condition)) => {
                    fait(services.appliquer(r, &v, condition), "", "rate-echeance")
                }
                Ok(Ordre::Finir(id)) => fait(services.finir(id), "", "rate-echeance"),
                Ok(Ordre::Garder(id)) => fait(services.garder(id), "", "rate-echeance"),
                Ok(Ordre::Compter) => essai = Some(Instant::now() + Duration::from_secs(17)),
                Ok(Ordre::Rejoindre(reseau, secret)) => {
                    dire.dire(Message::Entre(services.rejoindre(&reseau, secret.as_ref())));
                }
                Ok(Ordre::OublierReseau(nom)) => {
                    fait(services.oublier_reseau(&nom), "reseau-oublie", "rate-reglage")
                }
                Ok(Ordre::Couper(cle, oui)) => fait(services.couper(&cle, oui), "", "temoin-arrete"),
                Ok(Ordre::OublierTemoin) => fait(services.oublier_temoin(), "temoin-oublie", "temoin-arrete"),
                Ok(Ordre::PartDuFil(part)) => fait(services.laisser_au_fil(part), "", "fil-arrete"),
                Ok(Ordre::Avis(id, etat)) => fait(services.regler_avis(&id, etat), "", "rate-avis"),
                Ok(Ordre::Verifier) => fait(services.verifier(), "maj-cherchee", "erreur-maj-reseau"),
                Ok(Ordre::Preparer) => fait(services.preparer(), "", "erreur-maj-inconnue"),
                Ok(Ordre::Demarrer(v)) => fait(services.choisir_demarrage(v), "", "erreur-maj-inconnue"),
                Ok(Ordre::Epingler(oui)) => fait(services.epingler(oui), "", "rate-reglage"),
                Ok(Ordre::Exporter) => fait(exporter(&services), "exporte", "export-rate"),
                Ok(Ordre::Importer) => match importer(&services) {
                    Ok(refuses) => dire.dire(Message::Importe(refuses)),
                    Err(cle) => dire.dire(Message::Fait(cle.to_owned(), false)),
                },
                Ok(Ordre::Copies(demande)) => copies::servir(demande, dire.clone(), Message::Copies),
                Ok(Ordre::Aide(demande)) => aide::servir(demande, dire.clone(), Message::Aide),
                Ok(Ordre::Ouvrir(page)) => fait(ouvrir_page(page), "", "rate-ouvrir"),
            }
            etat.relire(&services, ici, false);
        }
    });
    voie
}

#[cfg(test)]
mod essais {
    use super::part_importee;

    #[test]
    fn un_import_n_efface_jamais_d_historique() {
        assert!(part_importee("20", Some(10), |_| true));
        assert!(part_importee("10", Some(10), |_| panic!("rien à écrire")));
        assert!(!part_importee("5", Some(10), |_| panic!("effacerait des états")));
        assert!(!part_importee("20", None, |_| true), "service arrêté");
        assert!(!part_importee("beaucoup", Some(10), |_| true));
    }
}
