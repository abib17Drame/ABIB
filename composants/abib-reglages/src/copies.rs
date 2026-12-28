// SPDX-License-Identifier: GPL-3.0-or-later
//! La sauvegarde, dans « Stockage et Fil » : trois dates distinctes, une clé recopiée, une restauration qui n'écrase rien.
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::mpsc::Sender;

use abib_widgets::page::Bouton;
use abib_widgets::{Dire, Geste, Page, Suite};
use chrono::{DateTime, Local};

use crate::services::{Issue, Services};

abib_textes::textes!("sauvegarde");

/// Une destination, telle que le service la rend.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Copie {
    pub id: String,
    pub nom: String,
    pub presence: String,
    pub cause: String,
    pub terminee: i64,
    pub echantillon: i64,
    pub complete: i64,
    pub echecs: u32,
}

type Version = (String, i64, u64, u64);
/// Nom, genre, taille, date.
type Element = (String, String, u64, i64);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Champ {
    Adresse,
    Acces,
    Secret,
    Cle,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Facon {
    ACote,
    Manquants,
    Remplacer,
}

impl Facon {
    const fn nom(self) -> &'static str {
        match self {
            Self::ACote => "a-cote",
            Self::Manquants => "manquants",
            Self::Remplacer => "remplacer",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Quoi {
    Liste,
    Choisir,
    Rouvrir,
    /// Genre, nom, lieu.
    Lieu(&'static str, String, String),
    Service,
    Champ(Champ),
    Poser,
    CopierCle,
    Imprimer,
    CleNotee,
    Confirmer,
    Faire(String),
    Verifier(String),
    Arreter,
    Versions(String),
    Version(usize),
    Entrer(String),
    Remonter,
    Reprendre(Option<String>),
    Facon(Facon),
    Restaurer,
    Retirer(String),
    RetirerOui(String),
    Laisses,
    Abimes(String),
    /// L'endroit choisi porte déjà une sauvegarde : l'ouvrir, ou en commencer une à côté.
    AvecCle,
    ACote,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Demande {
    Disques,
    Poser {
        genre: &'static str,
        nom: String,
        lieu: String,
        acces: Vec<(String, String)>,
        cle: Option<String>,
    },
    Confirmer(String, String),
    Faire(String),
    Verifier(String),
    Arreter(u32),
    Versions(String),
    Contenu(String, String, String),
    Restaurer(String, String, Vec<String>, Facon),
    Retirer(String),
    Laisses,
    Abimes(String),
    Imprimer(String, String),
}

#[derive(Clone, Debug)]
pub(crate) enum Reponse {
    Disques(Vec<(String, String, u64)>, Vec<(String, String)>),
    Neuve(String, String),
    Rouverte,
    Confirmee,
    Partie(u32, Option<String>),
    Versions(Vec<Version>),
    Contenu(Vec<Element>),
    Laisses(Vec<(String, String)>),
    Abimes(Vec<String>),
    Retiree,
    Imprimee,
    Ratee(String),
    Progression(u32, String, u8),
    /// Ce qui se lit dans une sauvegarde, et où on l'a demandé.
    De(Demande, Box<Reponse>),
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
enum Vue {
    #[default]
    Liste,
    Choisir,
    Service,
    Lire,
    Cle,
    Retaper,
    Versions,
    Dossier,
    Facon,
    Retirer(String),
    Laisses,
    Abimes,
}

#[derive(Debug, Default)]
pub(crate) struct Copies {
    vue: Vue,
    attend: bool,
    mot: String,
    rate: bool,
    disques: Vec<(String, String, u64)>,
    partages: Vec<(String, String)>,
    /// Vrai : on rouvre une sauvegarde faite ailleurs.
    rouvre: bool,
    lieu: Option<(&'static str, String, String)>,
    adresse: String,
    acces: String,
    secret: String,
    id: String,
    /// Montrée une fois, oubliée dès qu'elle est confirmée.
    cle: String,
    tapee: String,
    versions: Vec<Version>,
    version: Option<(String, i64)>,
    dossier: String,
    contenu: Vec<Element>,
    repris: Option<String>,
    facon: Option<Facon>,
    laisses: Vec<(String, String)>,
    abimes: Vec<String>,
    /// Une sauvegarde existe déjà à l'endroit choisi.
    deja_la: bool,
    operation: Option<(u32, String, u8)>,
    /// La restauration en cours, et où elle va.
    vers: Option<(u32, String)>,
    /// Les fins arrivées avant le numéro de leur opération.
    finies: Vec<(u32, String)>,
    /// Une copie a échoué, et la liste ne l'a pas encore dit.
    echec: bool,
}

fn dire(cle: &str) -> String {
    textes().dire(cle, &[])
}

fn quand(date: i64) -> String {
    let Some(date) = DateTime::from_timestamp(date, 0) else { return dire("copie-jamais") };
    textes().quand(date.with_timezone(&Local), Local::now().date_naive())
}

fn date(date: i64) -> String {
    if date == 0 { dire("copie-jamais") } else { quand(date) }
}

/// La phrase d'une erreur du service : sa clé suit le nom de l'erreur.
fn cause(erreur: &str) -> String {
    let debut = erreur.find("erreur-sauvegarde");
    let cle = debut.and_then(|d| erreur.get(d..)).map(|r| {
        r.split(|c: char| !c.is_ascii_lowercase() && c != '-').next().unwrap_or_default().to_owned()
    });
    match cle {
        Some(cle) => dire(&cle),
        None if erreur.contains("DejaEnCours") => dire("copie-occupee"),
        None if erreur.contains("ServiceUnknown") || erreur.contains("bus absent") => dire("copie-arretee"),
        None => dire("erreur-sauvegarde-inconnue"),
    }
}

/// Les partages déjà ouverts dans Fichiers : nom à lire, dossier.
fn partages() -> Vec<(String, String)> {
    let racine = PathBuf::from(std::env::var_os("XDG_RUNTIME_DIR").unwrap_or_default()).join("gvfs");
    let nom = |brut: &str| {
        let lire = |cle: &str| {
            let morceaux = brut.split([':', ',']);
            morceaux.filter_map(|m| m.strip_prefix(cle)).next().map(str::to_owned)
        };
        match (lire("share="), lire("server=").or_else(|| lire("host="))) {
            (Some(partage), Some(serveur)) => format!("{partage}, {serveur}"),
            (None, Some(serveur)) => serveur,
            _ => brut.to_owned(),
        }
    };
    let entrees = std::fs::read_dir(racine).into_iter().flatten().flatten();
    entrees
        .map(|e| (nom(&e.file_name().to_string_lossy()), e.path().to_string_lossy().into_owned()))
        .collect()
}

/// La feuille à garder : la procédure, puis la clé. Elle passe par l'entrée de `lp`, jamais par un fichier à nous.
fn imprimer(services: &Services, id: &str, cle: &str) -> Issue<()> {
    use std::io::Write;
    let texte = services.procedure(id)?;
    let mut lp = std::process::Command::new("/usr/bin/lp")
        .args(["-s", "-o", "media=a4", "-"])
        .env_clear()
        .stdin(std::process::Stdio::piped())
        .spawn()
        .map_err(|e| e.to_string())?;
    let mot = textes().dire("copie-cle-feuille", &[("cle", cle.to_owned().into())]);
    let issue = lp.stdin.take().ok_or("lp")?.write_all(format!("{texte}\n\n{mot}\n").as_bytes());
    issue.map_err(|e| e.to_string())?;
    let fin = lp.wait().map_err(|e| e.to_string())?;
    if fin.success() { Ok(()) } else { Err(fin.to_string()) }
}

/// Sur son propre fil : ouvrir un dépôt prend des secondes, et la fenêtre reste vivante.
pub(crate) fn servir<M: Send + 'static>(demande: Demande, voix: Dire<M>, emballer: fn(Reponse) -> M) {
    std::thread::spawn(move || {
        let s = Services::ouvrir();
        // Une clé ou un mot de passe ne fait pas l'aller et retour.
        let lit = matches!(demande, Demande::Versions(_) | Demande::Contenu(..) | Demande::Abimes(_));
        let pour = lit.then(|| demande.clone());
        let reponse = match demande {
            Demande::Disques => s.disques_de_copie().map(|d| Reponse::Disques(d, partages())),
            Demande::Poser { genre, nom, lieu, acces, cle } => {
                let acces: HashMap<String, String> = acces.into_iter().collect();
                match cle {
                    None => s.ajouter_copie(genre, &nom, &lieu, &acces).map(|(i, c)| Reponse::Neuve(i, c)),
                    Some(cle) => s.rouvrir_copie(genre, &nom, &lieu, &acces, &cle).map(|_| Reponse::Rouverte),
                }
            }
            Demande::Confirmer(id, cle) => s.confirmer_cle(&id, &cle).map(|()| Reponse::Confirmee),
            Demande::Faire(id) => s.sauvegarder(&id).map(|n| Reponse::Partie(n, None)),
            Demande::Verifier(id) => s.verifier_copie(&id).map(|n| Reponse::Partie(n, None)),
            Demande::Arreter(n) => match s.annuler_copie(n) {
                Ok(()) => return,
                Err(e) => Err(e),
            },
            Demande::Versions(id) => s.versions_de_copie(&id).map(Reponse::Versions),
            Demande::Contenu(id, v, d) => s.contenu_de_copie(&id, &v, &d).map(Reponse::Contenu),
            Demande::Restaurer(id, v, chemins, facon) => s
                .restaurer(&id, &v, &chemins, facon.nom())
                .map(|(n, ou)| Reponse::Partie(n, (facon == Facon::ACote).then_some(ou))),
            Demande::Retirer(id) => s.retirer_copie(&id).map(|()| Reponse::Retiree),
            Demande::Laisses => s.laisses().map(Reponse::Laisses),
            Demande::Abimes(id) => s.abimes_de_copie(&id).map(Reponse::Abimes),
            Demande::Imprimer(id, cle) => imprimer(&s, &id, &cle)
                .map(|()| Reponse::Imprimee)
                .map_err(|e| crate::perdu("clé à imprimer", "impression")(e).into()),
        };
        let reponse = reponse.unwrap_or_else(Reponse::Ratee);
        voix.dire(emballer(match pour {
            Some(pour) => Reponse::De(pour, Box::new(reponse)),
            None => reponse,
        }));
    });
}

impl Copies {
    /// Vrai quand la page entière est à la sauvegarde.
    pub(crate) fn occupe(&self) -> bool {
        self.vue != Vue::Liste
    }

    pub(crate) fn lieu(&self) -> usize {
        match self.vue {
            Vue::Liste => 0,
            Vue::Choisir => 1,
            Vue::Service => 2,
            Vue::Lire => 3,
            Vue::Cle => 4,
            Vue::Retaper => 5,
            Vue::Versions => 6,
            Vue::Dossier => 7,
            Vue::Facon => 8,
            Vue::Retirer(_) => 9,
            Vue::Laisses => 10,
            Vue::Abimes => 11,
        }
    }

    pub(crate) fn annonce(&self) -> &str {
        &self.mot
    }

    fn mot(&mut self, texte: String, rate: bool) {
        self.mot = texte;
        self.rate = rate;
    }

    fn aller(&mut self, vue: Vue) {
        self.vue = vue;
        self.mot.clear();
        self.rate = false;
        if self.vue == Vue::Liste && std::mem::take(&mut self.echec) {
            self.mot(dire("copie-fin-echec"), true);
        }
    }

    fn titre(&self) -> String {
        dire(match self.vue {
            Vue::Liste | Vue::Retirer(_) => "copie-titre",
            Vue::Choisir | Vue::Service if self.rouvre => "copie-rouvrir",
            Vue::Choisir | Vue::Service => "copie-choisir-titre",
            Vue::Lire => "copie-rouvrir",
            Vue::Cle => "copie-cle-titre",
            Vue::Retaper => "copie-retaper-titre",
            Vue::Versions => "copie-versions-titre",
            Vue::Dossier => "copie-dossier-titre",
            Vue::Facon => "copie-facon-titre",
            Vue::Laisses => "copie-laisses-titre",
            Vue::Abimes => "copie-abimes-titre",
        })
    }

    pub(crate) fn page(&self, page: &mut Page<Quoi>, copies: Option<&[Copie]>) {
        if self.occupe() {
            page.tete(&self.titre(), &self.sous_titre());
        } else {
            page.section(&dire("copie-titre"));
        }
        if !self.mot.is_empty() {
            if self.rate { page.erreur(&self.mot) } else { page.note(&self.mot) }
        }
        let Some(copies) = copies else { return page.note(&dire("copie-arretee")) };
        if self.attend {
            page.progres(None, &dire("copie-attente"));
        }
        match &self.vue {
            Vue::Liste | Vue::Retirer(_) => self.liste(page, copies),
            Vue::Choisir => self.choisir(page),
            Vue::Service => {
                page.note(&dire("copie-service-dit"));
                let champs = [
                    (Champ::Adresse, "copie-adresse", &self.adresse, false),
                    (Champ::Acces, "copie-acces", &self.acces, false),
                    (Champ::Secret, "copie-secret", &self.secret, true),
                ];
                for (champ, cle, valeur, cache) in champs {
                    let indice =
                        if champ == Champ::Adresse { dire("copie-adresse-indice") } else { String::new() };
                    page.champ(&dire(cle), valeur, &indice, cache, Quoi::Champ(champ));
                }
                self.suite(page, "copie-service-suite", Quoi::Poser, Quoi::Choisir);
            }
            Vue::Lire => {
                page.texte(&dire("copie-lire-dit"));
                page.champ(
                    &dire("copie-cle"),
                    &self.tapee,
                    &dire("copie-cle-indice"),
                    false,
                    Quoi::Champ(Champ::Cle),
                );
                self.suite(page, "copie-ouvrir", Quoi::Poser, Quoi::Choisir);
            }
            Vue::Cle => {
                page.texte(&dire("copie-cle-dit"));
                // Trois groupes par ligne : c'est ainsi qu'on les recopie sans se perdre.
                let groupes: Vec<&str> = self.cle.split('-').collect();
                for trois in groupes.chunks(3) {
                    page.titre(&trois.join(" - "));
                }
                page.boutons([
                    (dire("copie-cle-notee"), Bouton::Principal, Quoi::CleNotee),
                    (dire("copie-imprimer"), Bouton::Simple, Quoi::Imprimer),
                    (dire("copie-copier"), Bouton::Lien, Quoi::CopierCle),
                ]);
                page.note(&dire("copie-cle-perdue"));
            }
            Vue::Retaper => {
                page.texte(&dire("copie-retaper-dit"));
                page.champ(
                    &dire("copie-cle"),
                    &self.tapee,
                    &dire("copie-cle-indice"),
                    false,
                    Quoi::Champ(Champ::Cle),
                );
                self.suite(page, "copie-confirmer", Quoi::Confirmer, Quoi::Liste);
            }
            Vue::Versions => {
                if self.versions.is_empty() && !self.attend {
                    page.note(&dire("copie-versions-vide"));
                }
                for (i, (_, date, fichiers, octets)) in self.versions.iter().enumerate() {
                    let detail = textes().dire("copie-fichiers", &[("n", (*fichiers).into())]);
                    page.rangee(
                        &quand(*date),
                        &detail,
                        &textes().taille(*octets),
                        i == 0,
                        Some(Quoi::Version(i)),
                    );
                }
                page.espace(12.0);
                page.boutons([(dire("copie-retour"), Bouton::Lien, Quoi::Liste)]);
            }
            Vue::Dossier => self.dossier(page),
            Vue::Facon => self.facon(page),
            Vue::Abimes => self.abimes(page),
            Vue::Laisses => {
                page.texte(&dire("copie-laisses-dit"));
                for (raison, chemin) in &self.laisses {
                    page.rangee(chemin, &dire(&format!("copie-laisse-{raison}")), "", false, None);
                }
                page.espace(12.0);
                page.boutons([(dire("copie-retour"), Bouton::Lien, Quoi::Liste)]);
            }
        }
    }

    fn abimes(&self, page: &mut Page<Quoi>) {
        if self.abimes.iter().any(|a| a == ".") {
            page.texte(&dire("copie-abimes-inconnus"));
        } else {
            page.texte(&dire("copie-abimes-dit"));
            for chemin in &self.abimes {
                page.rangee(chemin, "", "", false, None);
            }
        }
        page.espace(12.0);
        page.boutons([
            (dire("copie-verifier"), Bouton::Simple, Quoi::Verifier(self.id.clone())),
            (dire("copie-retour"), Bouton::Lien, Quoi::Liste),
        ]);
    }

    fn sous_titre(&self) -> String {
        match (&self.vue, &self.version, &self.lieu) {
            (Vue::Dossier, Some((_, d)), _) if self.dossier.is_empty() => quand(*d),
            (Vue::Dossier, ..) => self.dossier.clone(),
            (Vue::Facon, Some((_, d)), _) => {
                self.repris.clone().map_or_else(|| quand(*d), |r| format!("{r}, {}", quand(*d)))
            }
            (Vue::Cle | Vue::Retaper | Vue::Lire, _, Some((_, nom, _))) => nom.clone(),
            _ => String::new(),
        }
    }

    fn suite(&self, page: &mut Page<Quoi>, cle: &str, fait: Quoi, retour: Quoi) {
        page.boutons([(dire(cle), Bouton::Principal, fait), (dire("copie-retour"), Bouton::Lien, retour)]);
    }

    fn liste(&self, page: &mut Page<Quoi>, copies: &[Copie]) {
        let t = textes();
        if copies.is_empty() {
            page.texte(&dire("copie-aucune"));
            page.boutons([
                (dire("copie-commencer"), Bouton::Principal, Quoi::Choisir),
                (dire("copie-rouvrir"), Bouton::Simple, Quoi::Rouvrir),
            ]);
            return;
        }
        for c in copies {
            let etat = dire(&format!("copie-etat-{}", c.presence));
            page.rangee(&c.nom, &etat, "", false, None);
            page.espace(8.0);
            // SAU-005 : trois dates, et « vérifiée » réservé à la troisième.
            let dates = [
                ("terminee", date(c.terminee).into()),
                ("echantillon", date(c.echantillon).into()),
                ("complete", date(c.complete).into()),
            ];
            let abimee = c.cause == "erreur-sauvegarde-abimee";
            // Une sauvegarde abîmée ne se lit pas « vérifiée », même si elle l'a été un jour.
            let troisieme = if abimee { "copie-date-saine" } else { "copie-date-complete" };
            for cle in ["copie-date-terminee", "copie-date-echantillon", troisieme] {
                page.note(&t.dire(cle, &dates));
            }
            if abimee {
                page.erreur(&dire("copie-abimee"));
                page.boutons([(dire("copie-abimes"), Bouton::Simple, Quoi::Abimes(c.id.clone()))]);
            } else if c.echecs > 0 && !c.cause.is_empty() {
                let mots = [("n", c.echecs.into()), ("cause", dire(&c.cause).into())];
                page.erreur(&t.dire("copie-echecs", &mots));
            } else if !c.cause.is_empty() {
                page.erreur(&dire(&c.cause));
            }
            match (&self.operation, c.presence.as_str()) {
                (Some((_, etape, part)), "en-cours") => {
                    let nom = t.dire(&format!("copie-etape-{etape}"), &[("part", u32::from(*part).into())]);
                    page.progres(Some(f32::from(*part) / 100.0), &nom);
                    page.note(&nom);
                    page.boutons([(dire("copie-arreter"), Bouton::Simple, Quoi::Arreter)]);
                }
                (None, "en-cours") => page.progres(None, &dire("copie-etat-en-cours")),
                (_, "cle-a-confirmer") => {
                    page.boutons([
                        (
                            dire("copie-retaper-titre"),
                            Bouton::Principal,
                            Quoi::Lieu("cle", c.nom.clone(), c.id.clone()),
                        ),
                        (dire("copie-retirer"), Bouton::Lien, Quoi::Retirer(c.id.clone())),
                    ]);
                }
                _ if self.vue == Vue::Retirer(c.id.clone()) => {
                    page.texte(&dire("copie-retirer-dit"));
                    page.boutons([
                        (dire("copie-garder"), Bouton::Principal, Quoi::Liste),
                        (dire("copie-retirer-oui"), Bouton::Irreversible, Quoi::RetirerOui(c.id.clone())),
                    ]);
                }
                _ => {
                    let prete = c.presence == "prete";
                    let mut boutons = Vec::new();
                    if prete {
                        boutons.push((dire("copie-faire"), Bouton::Principal, Quoi::Faire(c.id.clone())));
                        if c.terminee > 0 {
                            boutons.push((
                                dire("copie-retrouver"),
                                Bouton::Simple,
                                Quoi::Versions(c.id.clone()),
                            ));
                            boutons.push((
                                dire("copie-verifier"),
                                Bouton::Simple,
                                Quoi::Verifier(c.id.clone()),
                            ));
                        }
                    }
                    boutons.push((dire("copie-retirer"), Bouton::Lien, Quoi::Retirer(c.id.clone())));
                    page.boutons(boutons);
                }
            }
        }
        page.boutons([
            (dire("copie-autre"), Bouton::Lien, Quoi::Choisir),
            (dire("copie-rouvrir"), Bouton::Lien, Quoi::Rouvrir),
            (dire("copie-laisses"), Bouton::Lien, Quoi::Laisses),
        ]);
    }

    fn choisir(&self, page: &mut Page<Quoi>) {
        if self.deja_la {
            page.boutons([
                (dire("copie-rouvrir"), Bouton::Principal, Quoi::AvecCle),
                (dire("copie-neuve-a-cote"), Bouton::Simple, Quoi::ACote),
            ]);
            page.note(&dire("copie-neuve-a-cote-dit"));
            return page.boutons([(dire("copie-retour"), Bouton::Lien, Quoi::Choisir)]);
        }
        page.texte(&dire(if self.rouvre { "copie-rouvrir-dit" } else { "copie-choisir-dit" }));
        for (uuid, nom, libre) in &self.disques {
            let detail = textes().dire("copie-libre", &[("taille", textes().taille(*libre).into())]);
            page.option(nom, &detail, false, Quoi::Lieu("disque", nom.clone(), uuid.clone()));
        }
        for (nom, chemin) in &self.partages {
            page.option(
                nom,
                &dire("copie-partage"),
                false,
                Quoi::Lieu("partage", nom.clone(), chemin.clone()),
            );
        }
        if self.disques.is_empty() && self.partages.is_empty() && !self.attend {
            page.note(&dire("copie-aucun-disque"));
        }
        page.option(&dire("copie-service"), &dire("copie-service-detail"), false, Quoi::Service);
        page.boutons([(dire("copie-retour"), Bouton::Lien, Quoi::Liste)]);
    }

    fn dossier(&self, page: &mut Page<Quoi>) {
        if !self.dossier.is_empty() {
            page.rangee(&dire("copie-remonter"), "", "", false, Some(Quoi::Remonter));
        }
        for (nom, genre, taille, date) in &self.contenu {
            let dossier = genre == "dir";
            let chemin = self.sous(nom);
            let droite = if dossier { String::new() } else { textes().taille(*taille) };
            let detail = if dossier { dire("copie-dossier") } else { quand(*date) };
            let quoi = if dossier { Quoi::Entrer(chemin) } else { Quoi::Reprendre(Some(chemin)) };
            page.rangee(nom, &detail, &droite, false, Some(quoi));
        }
        if self.contenu.is_empty() && !self.attend {
            page.note(&dire("copie-dossier-vide"));
        }
        page.espace(12.0);
        let (cle, quoi) = if self.dossier.is_empty() {
            ("copie-tout-reprendre", Quoi::Reprendre(None))
        } else {
            ("copie-reprendre-dossier", Quoi::Reprendre(Some(self.dossier.clone())))
        };
        page.boutons([
            (dire(cle), Bouton::Principal, quoi),
            (dire("copie-versions-retour"), Bouton::Lien, Quoi::Versions(self.id.clone())),
        ]);
    }

    fn facon(&self, page: &mut Page<Quoi>) {
        for (facon, cle) in [
            (Facon::ACote, "copie-a-cote"),
            (Facon::Manquants, "copie-manquants"),
            (Facon::Remplacer, "copie-remplacer"),
        ] {
            let ici = self.facon == Some(facon);
            page.option(&dire(cle), &dire(&format!("{cle}-dit")), ici, Quoi::Facon(facon));
        }
        self.suite(page, "copie-restaurer", Quoi::Restaurer, Quoi::Entrer(self.dossier.clone()));
    }

    fn sous(&self, nom: &str) -> String {
        if self.dossier.is_empty() { nom.to_owned() } else { format!("{}/{nom}", self.dossier) }
    }

    fn ordonner(&mut self, voie: &Sender<Demande>, demande: Demande) {
        self.attend = true;
        // Sans numéro reconnu, un échec est celui d'une autre copie : il reste à dire.
        self.echec |= self.finies.drain(..).any(|(_, etape)| etape == "echec");
        self.mot.clear();
        #[expect(clippy::let_underscore_must_use, reason = "la voie est fermée : personne n'attend plus")]
        let _ = voie.send(demande);
    }

    /// La page montre-t-elle encore ce qui a été demandé ?
    fn vaut(&self, pour: &Demande) -> bool {
        match pour {
            Demande::Versions(id) => self.vue == Vue::Versions && *id == self.id,
            Demande::Abimes(id) => self.vue == Vue::Abimes && *id == self.id,
            Demande::Contenu(id, version, dossier) => {
                self.vue == Vue::Dossier
                    && *id == self.id
                    && *dossier == self.dossier
                    && self.version.as_ref().is_some_and(|(v, _)| v == version)
            }
            _ => true,
        }
    }

    fn finir(&mut self, n: u32, etape: &str) {
        let ou = self.vers.take_if(|(m, _)| *m == n).map(|(_, ou)| ou);
        let mot = match (etape, ou) {
            ("prete", Some(ou)) => textes().dire("copie-reprise-ici", &[("ou", ou.into())]),
            (etape, _) => dire(&format!("copie-fin-{etape}")),
        };
        // La fin d'une copie ne coupe pas la lecture d'une autre page. Un échec attend le retour à la liste.
        if self.vue == Vue::Liste {
            self.mot(mot, etape == "echec");
        } else if etape == "echec" {
            self.echec = true;
        }
    }

    fn ouvrir_dossier(&mut self, voie: &Sender<Demande>, dossier: String) {
        let Some((version, _)) = self.version.clone() else { return };
        self.dossier.clone_from(&dossier);
        self.contenu.clear();
        self.aller(Vue::Dossier);
        self.ordonner(voie, Demande::Contenu(self.id.clone(), version, dossier));
    }

    fn poser(&mut self, voie: &Sender<Demande>, a_cote: bool) {
        if self.vue == Vue::Service {
            if !self.adresse.starts_with("https://") || self.acces.is_empty() || self.secret.is_empty() {
                return self.mot(dire("copie-service-manque"), true);
            }
            let nom = self.adresse.trim_start_matches("https://").trim_end_matches('/').to_owned();
            self.lieu = Some(("s3", nom, self.adresse.clone()));
        }
        let Some((genre, nom, lieu)) = self.lieu.clone() else { return };
        if self.rouvre && self.vue != Vue::Lire {
            self.tapee.clear();
            return self.aller(Vue::Lire);
        }
        let acces = if genre == "s3" {
            vec![
                ("AWS_ACCESS_KEY_ID".to_owned(), self.acces.clone()),
                ("AWS_SECRET_ACCESS_KEY".to_owned(), self.secret.clone()),
            ]
        } else if a_cote {
            vec![("a-cote".to_owned(), "1".to_owned())]
        } else {
            Vec::new()
        };
        self.deja_la = false;
        let cle = self.rouvre.then(|| self.tapee.clone());
        self.ordonner(voie, Demande::Poser { genre, nom, lieu, acces, cle });
    }

    #[allow(clippy::too_many_lines, reason = "une branche par bouton")]
    pub(crate) fn geste(&mut self, quoi: Quoi, geste: Geste, voie: &Sender<Demande>) -> Suite<Quoi> {
        match (quoi, geste) {
            (Quoi::Champ(champ), Geste::Ecrire(texte)) => match champ {
                Champ::Adresse => texte.trim().clone_into(&mut self.adresse),
                Champ::Acces => texte.trim().clone_into(&mut self.acces),
                Champ::Secret => self.secret = texte,
                Champ::Cle => self.tapee = texte,
            },
            (Quoi::Champ(Champ::Adresse), Geste::Valider) => return Suite::Tenir(Quoi::Champ(Champ::Acces)),
            (Quoi::Champ(Champ::Acces), Geste::Valider) => return Suite::Tenir(Quoi::Champ(Champ::Secret)),
            (Quoi::Champ(Champ::Cle), Geste::Valider) if self.vue == Vue::Retaper => {
                return self.geste(Quoi::Confirmer, Geste::Toucher, voie);
            }
            (Quoi::Champ(_), Geste::Valider) => self.poser(voie, false),
            // Un double appui n'ouvre pas deux dépôts.
            (_, Geste::Toucher) if self.attend => {}
            (quoi, Geste::Toucher) => match quoi {
                Quoi::Liste => {
                    self.cle.clear();
                    self.tapee.clear();
                    self.aller(Vue::Liste);
                }
                Quoi::Choisir | Quoi::Rouvrir => {
                    // « Retour » depuis une étape garde l'intention de départ.
                    if self.vue == Vue::Liste {
                        self.rouvre = quoi == Quoi::Rouvrir;
                    }
                    self.deja_la = false;
                    self.aller(Vue::Choisir);
                    self.ordonner(voie, Demande::Disques);
                }
                // Une clé montrée, puis la fenêtre fermée : la personne reprend avec son papier.
                Quoi::Lieu("cle", nom, id) => {
                    (self.id, self.lieu) = (id, Some(("cle", nom, String::new())));
                    self.tapee.clear();
                    self.aller(Vue::Retaper);
                    return Suite::Tenir(Quoi::Champ(Champ::Cle));
                }
                Quoi::Lieu(genre, nom, lieu) => {
                    self.lieu = Some((genre, nom, lieu));
                    self.poser(voie, false);
                    if self.vue == Vue::Lire {
                        return Suite::Tenir(Quoi::Champ(Champ::Cle));
                    }
                }
                Quoi::Service => {
                    self.aller(Vue::Service);
                    return Suite::Tenir(Quoi::Champ(Champ::Adresse));
                }
                Quoi::Poser => self.poser(voie, false),
                Quoi::CopierCle => {
                    self.mot(dire("copie-copiee"), false);
                    return Suite::Copier(self.cle.clone());
                }
                Quoi::Imprimer => {
                    let demande = Demande::Imprimer(self.id.clone(), self.cle.clone());
                    self.ordonner(voie, demande);
                }
                Quoi::CleNotee => {
                    self.tapee.clear();
                    self.aller(Vue::Retaper);
                    return Suite::Tenir(Quoi::Champ(Champ::Cle));
                }
                Quoi::Confirmer => {
                    let demande = Demande::Confirmer(self.id.clone(), self.tapee.clone());
                    self.ordonner(voie, demande);
                }
                Quoi::Faire(id) => self.ordonner(voie, Demande::Faire(id)),
                Quoi::Verifier(id) => self.ordonner(voie, Demande::Verifier(id)),
                Quoi::Arreter => {
                    if let Some((n, ..)) = self.operation {
                        #[expect(
                            clippy::let_underscore_must_use,
                            reason = "la voie est fermée : personne n'attend plus"
                        )]
                        let _ = voie.send(Demande::Arreter(n));
                    }
                }
                Quoi::Versions(id) => {
                    self.id.clone_from(&id);
                    self.versions.clear();
                    self.aller(Vue::Versions);
                    self.ordonner(voie, Demande::Versions(id));
                }
                Quoi::Version(i) => {
                    self.version = self.versions.get(i).map(|v| (v.0.clone(), v.1));
                    self.ouvrir_dossier(voie, String::new());
                }
                Quoi::Entrer(dossier) => self.ouvrir_dossier(voie, dossier),
                Quoi::Remonter => {
                    let haut = self.dossier.rsplit_once('/').map(|(h, _)| h.to_owned()).unwrap_or_default();
                    self.ouvrir_dossier(voie, haut);
                }
                Quoi::Reprendre(chemin) => {
                    self.repris = chemin;
                    self.facon = Some(Facon::ACote);
                    self.aller(Vue::Facon);
                    return Suite::Tenir(Quoi::Facon(Facon::ACote));
                }
                Quoi::Facon(facon) => self.facon = Some(facon),
                Quoi::Restaurer => {
                    if let (Some((version, _)), Some(facon)) = (self.version.clone(), self.facon) {
                        let chemins = self.repris.clone().into_iter().collect();
                        self.ordonner(voie, Demande::Restaurer(self.id.clone(), version, chemins, facon));
                    }
                }
                Quoi::Retirer(id) => {
                    self.aller(Vue::Retirer(id));
                    return Suite::Tenir(Quoi::Liste);
                }
                Quoi::RetirerOui(id) => self.ordonner(voie, Demande::Retirer(id)),
                Quoi::Laisses => {
                    self.aller(Vue::Laisses);
                    self.ordonner(voie, Demande::Laisses);
                }
                Quoi::Abimes(id) => {
                    self.id.clone_from(&id);
                    self.abimes.clear();
                    self.aller(Vue::Abimes);
                    self.ordonner(voie, Demande::Abimes(id));
                }
                Quoi::ACote => self.poser(voie, true),
                Quoi::AvecCle => {
                    (self.rouvre, self.deja_la) = (true, false);
                    self.poser(voie, false);
                    return Suite::Tenir(Quoi::Champ(Champ::Cle));
                }
                Quoi::Champ(_) => {}
            },
            _ => {}
        }
        Suite::Rien
    }

    pub(crate) fn recevoir(&mut self, reponse: Reponse) -> Suite<Quoi> {
        if let Reponse::Progression(n, etape, part) = reponse {
            if !matches!(etape.as_str(), "prete" | "echec" | "annulee") {
                self.operation = Some((n, etape, part));
                return Suite::Rien;
            }
            let connue = self.vers.as_ref().is_some_and(|(m, _)| *m == n);
            let suivie = self.operation.take_if(|(m, ..)| *m == n).is_some();
            if self.attend && !connue {
                // Peut-être la réponse que l'on attend, finie avant de dire son numéro.
                self.finies.push((n, etape));
            } else if connue || suivie || self.operation.is_none() || etape == "echec" {
                self.finir(n, &etape);
            }
            return Suite::Rien;
        }
        let reponse = match reponse {
            Reponse::De(pour, _) if !self.vaut(&pour) => return Suite::Rien,
            Reponse::De(_, reponse) => *reponse,
            autre => autre,
        };
        self.attend = false;
        match reponse {
            Reponse::Disques(disques, partages) => (self.disques, self.partages) = (disques, partages),
            Reponse::Neuve(id, cle) => {
                (self.id, self.cle) = (id, cle);
                self.secret.clear();
                self.aller(Vue::Cle);
                return Suite::Tenir(Quoi::CleNotee);
            }
            Reponse::Rouverte => {
                self.tapee.clear();
                self.secret.clear();
                self.aller(Vue::Liste);
                self.mot(dire("copie-rouverte"), false);
            }
            Reponse::Confirmee => {
                self.cle.clear();
                self.tapee.clear();
                self.aller(Vue::Liste);
                self.mot(dire("copie-confirmee"), false);
                return Suite::Tenir(Quoi::Faire(self.id.clone()));
            }
            Reponse::Partie(n, vers) => {
                self.vers = vers.map(|ou| (n, ou));
                self.aller(Vue::Liste);
                if let Some(i) = self.finies.iter().position(|(m, _)| *m == n) {
                    let (_, etape) = self.finies.swap_remove(i);
                    self.finir(n, &etape);
                } else if self.operation.as_ref().is_none_or(|(m, ..)| *m != n) {
                    self.operation = Some((n, "copie".into(), 0));
                }
            }
            Reponse::Versions(versions) => self.versions = versions,
            Reponse::Contenu(mut contenu) => {
                contenu.sort_by_key(|(nom, genre, ..)| {
                    (nom.starts_with('.'), genre != "dir", nom.to_lowercase())
                });
                self.contenu = contenu;
            }
            Reponse::Laisses(laisses) => self.laisses = laisses,
            Reponse::Abimes(abimes) => self.abimes = abimes,
            Reponse::Retiree => {
                self.aller(Vue::Liste);
                self.mot(dire("copie-retiree"), false);
            }
            Reponse::Imprimee => self.mot(dire("copie-imprimee"), false),
            Reponse::Ratee(e) if e == "impression" => self.mot(dire("copie-impression-ratee"), true),
            Reponse::Ratee(e) => {
                self.deja_la = self.vue == Vue::Choisir && e.contains("erreur-sauvegarde-deja-la");
                self.mot(cause(&e), true);
            }
            Reponse::Progression(..) | Reponse::De(..) => {}
        }
        Suite::Rien
    }
}

#[cfg(test)]
mod essais {
    use std::sync::mpsc::channel;

    use super::*;

    #[test]
    fn la_cause_se_lit_dans_l_erreur_du_service() {
        let lue = cause("sn.abib.Erreur.Sauvegarde.Refusee: erreur-sauvegarde-place");
        assert_eq!(lue, dire("erreur-sauvegarde-place"));
        assert_ne!(lue, "erreur-sauvegarde-place");
        assert_eq!(cause("n'importe quoi"), dire("erreur-sauvegarde-inconnue"));
    }

    #[test]
    fn une_restauration_finie_avant_son_numero_s_annonce_une_fois() {
        let (voie, _demandes) = channel();
        let mut c = Copies::default();
        c.ordonner(&voie, Demande::Restaurer("a".into(), "v".into(), Vec::new(), Facon::ACote));
        c.recevoir(Reponse::Progression(7, "prete".into(), 100));
        assert!(c.mot.is_empty());
        c.recevoir(Reponse::Partie(7, Some("/ici".into())));
        assert!(c.mot.contains("/ici") && c.operation.is_none(), "{}", c.mot);

        // Une copie d'à côté finit pendant une restauration : elle ne prend ni sa place ni son adresse.
        c.recevoir(Reponse::Partie(9, Some("/la".into())));
        c.recevoir(Reponse::Progression(8, "prete".into(), 100));
        assert!(c.mot.is_empty() && c.operation.as_ref().is_some_and(|o| o.0 == 9));
        c.recevoir(Reponse::Progression(9, "prete".into(), 100));
        assert!(c.mot.contains("/la") && c.operation.is_none());

        // L'échec d'une autre copie se dit toujours, même pendant une attente.
        c.recevoir(Reponse::Partie(12, None));
        c.recevoir(Reponse::Progression(11, "echec".into(), 0));
        assert_eq!((c.mot.as_str(), c.rate), (dire("copie-fin-echec").as_str(), true));
        c.ordonner(&voie, Demande::Laisses);
        c.recevoir(Reponse::Progression(10, "echec".into(), 0));
        c.ordonner(&voie, Demande::Laisses);
        c.aller(Vue::Liste);
        assert_eq!((c.mot.as_str(), c.rate), (dire("copie-fin-echec").as_str(), true));
    }

    #[test]
    fn sau_003_la_cle_disparait_une_fois_confirmee() {
        let (voie, demandes) = channel();
        let mut c = Copies::default();
        c.geste(Quoi::Choisir, Geste::Toucher, &voie);
        c.recevoir(Reponse::Disques(vec![("1234".into(), "Disque bleu".into(), 9)], Vec::new()));
        c.geste(Quoi::Lieu("disque", "Disque bleu".into(), "1234".into()), Geste::Toucher, &voie);
        c.recevoir(Reponse::Neuve("a".into(), "ABCDE-FGHJK".into()));
        assert_eq!(c.vue, Vue::Cle);
        c.geste(Quoi::CleNotee, Geste::Toucher, &voie);
        assert_eq!(c.vue, Vue::Retaper);
        c.geste(Quoi::Champ(Champ::Cle), Geste::Ecrire("faux".into()), &voie);
        c.geste(Quoi::Champ(Champ::Cle), Geste::Valider, &voie);
        assert_eq!(demandes.try_iter().last(), Some(Demande::Confirmer("a".into(), "faux".into())));
        c.recevoir(Reponse::Ratee("erreur-sauvegarde-cle".into()));
        assert_eq!((c.vue.clone(), c.rate), (Vue::Retaper, true));
        c.recevoir(Reponse::Confirmee);
        assert!(c.cle.is_empty() && c.tapee.is_empty());
    }

    #[test]
    fn une_cle_perdue_ne_condamne_pas_le_disque() {
        let (voie, demandes) = channel();
        let mut c = Copies::default();
        c.geste(Quoi::Choisir, Geste::Toucher, &voie);
        c.recevoir(Reponse::Disques(vec![("1234".into(), "Disque bleu".into(), 9)], Vec::new()));
        c.geste(Quoi::Lieu("disque", "Disque bleu".into(), "1234".into()), Geste::Toucher, &voie);
        c.recevoir(Reponse::Ratee("sn.abib.X: erreur-sauvegarde-deja-la".into()));
        assert!(c.deja_la && c.rate);
        c.geste(Quoi::ACote, Geste::Toucher, &voie);
        let Some(Demande::Poser { acces, cle: None, .. }) = demandes.try_iter().last() else { panic!() };
        assert_eq!(acces, [("a-cote".to_owned(), "1".to_owned())]);
        // Ou bien la clé est retrouvée : on l'ouvre.
        c.recevoir(Reponse::Ratee("erreur-sauvegarde-deja-la".into()));
        c.geste(Quoi::AvecCle, Geste::Toucher, &voie);
        assert_eq!((c.vue.clone(), c.rouvre), (Vue::Lire, true));
    }

    #[test]
    fn sau_008_restaurer_part_a_cote_sans_autre_choix() {
        let (voie, demandes) = channel();
        let mut c = Copies { version: Some(("abcdef12".into(), 0)), ..Copies::default() };
        c.geste(Quoi::Reprendre(Some("Cours".into())), Geste::Toucher, &voie);
        c.geste(Quoi::Restaurer, Geste::Toucher, &voie);
        let attendue =
            Demande::Restaurer(String::new(), "abcdef12".into(), vec!["Cours".into()], Facon::ACote);
        assert_eq!(demandes.try_iter().last(), Some(attendue));
    }
}
