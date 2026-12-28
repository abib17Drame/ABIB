// SPDX-License-Identifier: GPL-3.0-or-later
//! Copier sans rien perdre, depuis le menu de Fichiers (FIC-001, FIC-002, FIC-010).
//!
//! Ce qui gêne se dit avant la première écriture. Une copie arrêtée se note et se reprend.
use std::collections::BTreeMap;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use abib_migration::surs::{self, Arrivee, Choix, Examen, Fiche};
use abib_migration::{Genre, Refus};
use abib_widgets::page::{Bouton, Controle, Ligne};
use abib_widgets::{Apparence, Dire, Fenetre, Geste, Page, Suite};
use chrono::{DateTime, Local};
use serde::{Deserialize, Serialize};

use crate::apercu::{self, Apercu};
use crate::reglages::{ambiance, apparence};

abib_textes::textes!("copier");

/// Assez pour comprendre, pas assez pour noyer la page.
const MONTRES: usize = 6;
const DOSSIERS: usize = 200;
const LIEUX: [Genre; 5] =
    [Genre::Documents, Genre::Bureau, Genre::Images, Genre::Videos, Genre::Telechargements];

fn dire(cle: &str) -> String {
    textes().dire(cle, &[])
}

fn nom(chemin: &Path) -> String {
    chemin.file_name().unwrap_or_default().to_string_lossy().into_owned()
}

/// Ce qu'il faut pour reprendre après une clé retirée ou une machine éteinte.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Attente {
    sources: Vec<PathBuf>,
    destination: PathBuf,
    /// Par nom d'arrivée : « remplacer », « passer ». Les autres gardent les deux.
    choix: BTreeMap<String, String>,
    /// Pour chaque « remplacer », l'ancien fichier tel que la personne l'a vu. Changé depuis, il se redemande (C1).
    #[serde(default)]
    vus: BTreeMap<String, String>,
    /// Les noms que la clé refuse : laissés de côté, ou corrigés.
    sans_les_refuses: bool,
}

fn carnet() -> PathBuf {
    let home = PathBuf::from(std::env::var_os("HOME").unwrap_or_default());
    let etat = std::env::var_os("XDG_STATE_HOME").map_or_else(|| home.join(".local/state"), PathBuf::from);
    etat.join("abib/copie-arretee.json")
}

/// La copie arrêtée, si sa destination est là.
pub(crate) fn arretee() -> Option<Attente> {
    let attente: Attente = abib_etat::lire(&carnet()).ok().flatten()?;
    attente.destination.is_dir().then_some(attente)
}

impl Attente {
    pub(crate) fn vers(&self, lieu: &Path) -> bool {
        self.destination.starts_with(lieu)
    }

    pub(crate) fn ou(&self) -> String {
        nom(&self.destination)
    }
}

pub(crate) fn reprendre() {
    if let Err(e) = Command::new("/usr/libexec/abib-reglages").args(["copier", "--reprendre"]).spawn() {
        eprintln!("reprise de la copie : {e}");
    }
}

/// Le menu de Fichiers, dans la langue de la session. Un menu que la personne a changé reste le sien.
pub(crate) fn proposer() {
    let chemin = abib_machine::configuration().join("cosmic/com.system76.CosmicFiles/v1/context_actions");
    let ecrit = |copier: &str, imprimer: &str| {
        let un = |mot, quoi, ordre| {
            format!(
                "(name: \"{mot}\", confirm: false, selection: {quoi}, steps: [\"/usr/libexec/abib-reglages {ordre}\"])"
            )
        };
        format!("[{}, {}]\n", un(copier, "Any", "copier %F"), un(imprimer, "Files", "imprimer %f"))
    };
    let (fr, en) =
        (include_str!("../../../textes/fr/copier.ftl"), include_str!("../../../textes/en/copier.ftl"));
    let mots = |t: &abib_textes::Textes| ecrit(&t.dire("menu", &[]), &t.dire("menu-imprimer", &[]));
    let siens = [abib_textes::Langue::Francais, abib_textes::Langue::Anglais]
        .map(|langue| mots(&abib_textes::Textes::nouveau(langue, fr, en)));
    let deja = std::fs::read_to_string(&chemin).unwrap_or_default();
    let voulu = mots(textes());
    if deja == voulu || !(deja.trim().is_empty() || deja.trim() == "[]" || siens.contains(&deja)) {
        return;
    }
    if let Err(e) = abib_etat::ecrire(&chemin, voulu.as_bytes()) {
        eprintln!("menu de Fichiers : {e}");
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Quoi {
    Lieu(PathBuf),
    Ici,
    Remonter,
    Corriger,
    Ecarter,
    Pareil,
    Conflit(u8),
    Arreter,
    Reprendre,
    Abandonner,
    Voir,
    Fermer,
}

#[derive(Clone, Debug)]
pub(crate) enum Message {
    Vus(usize),
    Examine(Box<Result<Examen, String>>),
    /// Le rang du conflit, puis les deux aperçus.
    Apercus(usize, Box<[Option<Apercu>; 2]>),
    Avance(u64, u64),
    Fini(Bilan),
    Arret(String),
}

#[derive(Clone, Debug, Default)]
pub(crate) struct Bilan {
    copies: u64,
    deja: u64,
    passes: u64,
    renommes: Vec<String>,
    illisibles: Vec<String>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Vue {
    #[default]
    Lieux,
    Lieu,
    Examen,
    Noms,
    Conflit,
    Copie,
    Arret,
    Fin,
}

pub(crate) struct Copier {
    voix: Dire<Message>,
    vue: Vue,
    apparence: Apparence,
    lieux: Vec<PathBuf>,
    /// Les clés d'abord : combien de `lieux` en sont.
    cles: usize,
    dossiers: Vec<PathBuf>,
    attente: Attente,
    examen: Examen,
    vus: usize,
    /// Le conflit en cours, dans `examen.conflits`.
    rang: usize,
    pareil: bool,
    apercus: Option<[Option<Apercu>; 2]>,
    /// L'état de l'ancien fichier quand il a été montré.
    ancien: Option<String>,
    faits: (u64, u64),
    arret: Arc<AtomicBool>,
    bilan: Bilan,
    mot: String,
    /// Quelque chose a pu être écrit : une reprise a un sens.
    commencee: bool,
}

fn refus(e: &Refus) -> String {
    let t = textes();
    match e {
        Refus::Place(manque) => t.dire("refus-place", &[("taille", t.taille(*manque).into())]),
        Refus::DansLuiMeme => dire("refus-dedans"),
        Refus::CopieDifferente(chemin) => t.dire("refus-difference", &[("nom", nom(chemin).into())]),
        Refus::Annule => dire("refus-arret"),
        Refus::Ecriture(e) => {
            eprintln!("copie : {e}");
            dire("refus-cle")
        }
        Refus::SourceOuverteEnEcriture | Refus::SourcePartie => dire("refus-source"),
    }
}

fn choix(attente: &Attente, fiche: &Fiche) -> Choix {
    match attente.choix.get(&*fiche.relatif.to_string_lossy()).map(String::as_str) {
        Some("remplacer") => Choix::Remplacer,
        Some("passer") => Choix::Passer,
        _ => Choix::LesDeux,
    }
}

/// Un fichier à cet instant : sa taille, sa dernière écriture et son dernier changement. Pas son numéro, qu'une clé en
/// FAT redonne à chaque branchement.
fn etat(chemin: &Path) -> Option<String> {
    let i = chemin.symlink_metadata().ok()?;
    Some(format!("{} {}.{} {}.{}", i.len(), i.mtime(), i.mtime_nsec(), i.ctime(), i.ctime_nsec()))
}

impl Attente {
    /// Ce fichier d'arrivée est-il encore celui que la personne a accepté de remplacer ?
    fn encore_vrai(&self, relatif: &Path) -> bool {
        let vu = self.vus.get(&*relatif.to_string_lossy());
        vu.is_some() && etat(&self.destination.join(relatif)).as_ref() == vu
    }

    /// Un accord donné pour un autre fichier ne vaut plus rien.
    fn oublier_les_perimes(&mut self) {
        let choix = std::mem::take(&mut self.choix);
        let garde = |(nom, quoi): &(String, String)| quoi != "remplacer" || self.encore_vrai(Path::new(nom));
        self.choix = choix.into_iter().filter(garde).collect();
    }
}

/// L'ancien fichier va à la corbeille : la personne peut encore changer d'avis (C1).
fn a_la_corbeille(fichier: &Path) -> std::io::Result<()> {
    let issue = Command::new("/usr/bin/gio").arg("trash").arg("--").arg(fichier).status()?;
    if issue.success() { Ok(()) } else { Err(std::io::ErrorKind::Unsupported.into()) }
}

fn copier(
    attente: &Attente,
    examen: &Examen,
    arret: &AtomicBool,
    voix: &Dire<Message>,
) -> Result<Bilan, Refus> {
    let ou = &attente.destination;
    for dossier in &examen.dossiers {
        surs::creer(ou, dossier)?;
    }
    let renommes = examen.dossiers_renommes.clone();
    let mut bilan = Bilan { deja: examen.deja, renommes, ..Bilan::default() };
    let (mut octets, mut dernier) = (0_u64, Instant::now());
    for fiche in &examen.fichiers {
        let faits = bilan.copies.saturating_add(bilan.passes);
        let mut avance = |n: u64| {
            octets = octets.saturating_add(n);
            if dernier.elapsed() > Duration::from_millis(200) {
                dernier = Instant::now();
                voix.dire(Message::Avance(faits, octets));
            }
            !arret.load(Ordering::Relaxed)
        };
        // Changé pendant la copie des autres : on garde les deux.
        let voulu = match choix(attente, fiche) {
            Choix::Remplacer if !attente.encore_vrai(&fiche.relatif) => Choix::LesDeux,
            voulu => voulu,
        };
        match surs::transporter(fiche, ou, voulu, &a_la_corbeille, &mut avance)? {
            Arrivee::Copie(chemin) => {
                bilan.copies = bilan.copies.saturating_add(1);
                if chemin != ou.join(&fiche.relatif) {
                    bilan.renommes.push(nom(&chemin));
                }
            }
            Arrivee::Deja => bilan.deja = bilan.deja.saturating_add(1),
            Arrivee::Passe => bilan.passes = bilan.passes.saturating_add(1),
            Arrivee::Illisible => bilan.illisibles.push(nom(&fiche.source)),
        }
    }
    surs::finir(ou)?;
    Ok(bilan)
}

fn sous_dossiers(dossier: &Path) -> Vec<PathBuf> {
    let entrees = std::fs::read_dir(dossier).into_iter().flatten().flatten();
    let visibles = entrees.filter(|e| {
        e.file_type().is_ok_and(|t| t.is_dir()) && !e.file_name().to_string_lossy().starts_with('.')
    });
    let mut tous: Vec<PathBuf> = visibles.map(|e| e.path()).take(DOSSIERS).collect();
    tous.sort_by_key(|d| nom(d).to_lowercase());
    tous
}

impl Copier {
    fn fiche(&self) -> Option<&Fiche> {
        self.examen.conflits.get(self.rang).and_then(|i| self.examen.fichiers.get(*i))
    }

    fn examiner(&mut self) -> Suite<Quoi> {
        (self.vue, self.vus) = (Vue::Examen, 0);
        self.mot.clear();
        self.arret = Arc::default();
        let (voix, arret, a) = (self.voix.clone(), self.arret.clone(), self.attente.clone());
        std::thread::spawn(move || {
            let mut dernier = Instant::now();
            let lu = surs::examiner(&a.sources, &a.destination, &mut |n| {
                if dernier.elapsed() > Duration::from_millis(200) {
                    dernier = Instant::now();
                    voix.dire(Message::Vus(n));
                }
                !arret.load(Ordering::Relaxed)
            });
            voix.dire(Message::Examine(Box::new(lu.map_err(|e| refus(&e)))));
        });
        Suite::Tenir(Quoi::Arreter)
    }

    /// Un choix déjà fait, ici ou avant l'arrêt, ne se redemande pas.
    fn conflit(&mut self) -> Suite<Quoi> {
        while let Some(fiche) = self.fiche() {
            if !self.attente.choix.contains_key(&*fiche.relatif.to_string_lossy()) {
                break;
            }
            self.rang += 1;
        }
        let Some(fiche) = self.fiche().cloned() else { return self.commencer() };
        self.vue = Vue::Conflit;
        self.apercus = None;
        self.ancien = etat(&self.attente.destination.join(&fiche.relatif));
        let (voix, rang, la) = (self.voix.clone(), self.rang, self.attente.destination.join(&fiche.relatif));
        std::thread::spawn(move || {
            let deux = [apercu::apercevoir(&fiche.source), apercu::apercevoir(&la)];
            voix.dire(Message::Apercus(rang, Box::new(deux)));
        });
        // Entrée garde les deux (FIC-S2).
        Suite::Tenir(Quoi::Conflit(0))
    }

    fn commencer(&mut self) -> Suite<Quoi> {
        (self.vue, self.commencee) = (Vue::Copie, true);
        self.faits = (0, 0);
        self.arret = Arc::default();
        // Noté avant d'écrire : une machine éteinte d'un coup se reprend aussi.
        if let Err(e) = abib_etat::garder(&carnet(), &self.attente) {
            eprintln!("copie sans reprise possible : {e}");
        }
        let (voix, arret) = (self.voix.clone(), self.arret.clone());
        let (attente, examen) = (self.attente.clone(), self.examen.clone());
        std::thread::spawn(move || {
            let issue = copier(&attente, &examen, &arret, &voix);
            voix.dire(match issue {
                Ok(bilan) => Message::Fini(bilan),
                Err(e) => Message::Arret(refus(&e)),
            });
        });
        Suite::Tenir(Quoi::Arreter)
    }

    /// Les fichiers d'attente partent avec le carnet : rien d'incomplet ne reste sur la clé.
    fn abandonner(&self) {
        surs::balayer(&self.attente.sources, &self.attente.destination);
        abib_etat::oter(carnet());
    }

    fn un_des_deux(&self, page: &mut Page<Quoi>, titre: &str, chemin: &Path, apercu: Option<&Apercu>) {
        let t = textes();
        page.section(&dire(titre));
        if let Ok(infos) = chemin.metadata() {
            let quand =
                infos.modified().map(|m| t.quand(DateTime::<Local>::from(m), Local::now().date_naive()));
            let mots =
                [("taille", t.taille(infos.len()).into()), ("quand", quand.unwrap_or_default().into())];
            page.texte(&t.dire("fiche", &mots));
        }
        match apercu {
            Some(Apercu::Image(taille, points)) => page.image(150.0, *taille, points, &dire("apercu-image")),
            Some(Apercu::Texte(debut)) => {
                page.note(&t.dire("apercu-texte", &[("debut", debut.clone().into())]))
            }
            None if self.apercus.is_none() => page.note(&dire("apercu-attend")),
            None => page.note(&dire("apercu-aucun")),
        }
    }

    fn page_conflit(&self, page: &mut Page<Quoi>) {
        let t = textes();
        let Some(fiche) = self.fiche() else { return };
        page.tete(&dire("conflit-titre"), &nom(&fiche.relatif));
        let [neuf, ancien] = self.apercus.as_ref().map_or([None, None], |[a, b]| [a.as_ref(), b.as_ref()]);
        self.un_des_deux(page, "conflit-neuf", &fiche.source, neuf);
        self.un_des_deux(page, "conflit-ancien", &self.attente.destination.join(&fiche.relatif), ancien);
        let restent = self.examen.conflits.len().saturating_sub(self.rang + 1);
        if restent > 0 {
            let etat = dire(if self.pareil { "oui" } else { "non" });
            let mot = t.dire("pareil", &[("n", restent.into())]);
            page.ligne(Ligne::nouvelle(mot, Controle::Bascule(self.pareil, etat), Quoi::Pareil));
        }
        page.boutons([
            (dire("les-deux"), Bouton::Principal, Quoi::Conflit(0)),
            (dire("remplacer"), Bouton::Simple, Quoi::Conflit(1)),
            (dire("passer"), Bouton::Simple, Quoi::Conflit(2)),
        ]);
        page.note(&dire("remplacer-dit"));
    }

    /// « Tout » ne se dit que si rien ne manque.
    fn titre_de_fin(&self) -> &'static str {
        let e = &self.examen;
        let tout = self.bilan.illisibles.is_empty()
            && self.bilan.passes == 0
            && e.trop_gros.is_empty()
            && e.laisses.is_empty();
        if tout { "fin-titre" } else { "fin-titre-manque" }
    }

    fn page_fin(&self, page: &mut Page<Quoi>) {
        let t = textes();
        let b = &self.bilan;
        page.tete(&dire(self.titre_de_fin()), &t.dire("fin-sous", &[("ou", self.attente.ou().into())]));
        page.texte(&t.dire("fin-dit", &[("n", b.copies.into())]));
        if b.deja > 0 {
            page.note(&t.dire("fin-deja", &[("n", b.deja.into())]));
        }
        if b.passes > 0 {
            page.note(&t.dire("fin-passes", &[("n", b.passes.into())]));
        }
        let laisses: Vec<String> = self.examen.laisses.iter().map(|(_, c)| nom(c)).collect();
        let gros: Vec<String> = self.examen.trop_gros.iter().map(|c| nom(c)).collect();
        let listes = [
            ("fin-renommes", &b.renommes),
            ("fin-illisibles", &b.illisibles),
            ("fin-gros", &gros),
            ("fin-laisses", &laisses),
        ];
        for (titre, noms) in listes.into_iter().filter(|(_, n)| !n.is_empty()) {
            page.section(&t.dire(titre, &[("n", noms.len().into())]));
            for n in noms.iter().take(MONTRES) {
                page.note(n);
            }
        }
        if self.attente.destination.starts_with("/run/media") {
            page.note(&dire("fin-ejecter"));
        }
        page.boutons([
            (dire("fermer"), Bouton::Principal, Quoi::Fermer),
            (dire("voir"), Bouton::Simple, Quoi::Voir),
        ]);
    }
}

impl Fenetre for Copier {
    type Quoi = Quoi;
    type Message = Message;
    const ID: &'static str = "io.github.abib17drame.Abib.Reglages";
    const TAILLE: (f64, f64) = (720.0, 720.0);

    fn ouvrir(voix: Dire<Message>) -> Self {
        let mots: Vec<PathBuf> = std::env::args_os().skip(2).map(PathBuf::from).collect();
        let reprise = mots.first().is_some_and(|m| m == Path::new("--reprendre"));
        let sources = if reprise {
            Vec::new()
        } else {
            mots.iter().filter_map(|m| std::path::absolute(m).ok()).collect()
        };
        let cles = crate::cles::lieux();
        let siens = LIEUX.iter().map(|g| crate::reprise::arrivee(*g)).filter(|d| d.is_dir());
        let lues = crate::reglages::APPARENCE.into_iter();
        let lues = lues.filter_map(|id| Some((id, crate::catalogue::definition(id)?.lire()?))).collect();
        let mut ici = Self {
            voix,
            vue: Vue::Lieux,
            apparence: apparence(&lues),
            cles: cles.len(),
            lieux: cles.into_iter().chain(siens).collect(),
            dossiers: Vec::new(),
            attente: Attente { sources, ..Attente::default() },
            examen: Examen::default(),
            vus: 0,
            rang: 0,
            pareil: false,
            apercus: None,
            ancien: None,
            faits: (0, 0),
            arret: Arc::default(),
            bilan: Bilan::default(),
            mot: String::new(),
            commencee: reprise,
        };
        if let Some(attente) = arretee().filter(|_| reprise) {
            ici.attente = attente;
            ici.examiner();
        } else if ici.attente.sources.is_empty() {
            ici.mot = dire("rien");
        }
        ici
    }

    fn nom(&self) -> String {
        dire("titre")
    }

    fn apparence(&self) -> Apparence {
        self.apparence
    }

    fn nuit(&mut self, sombre: bool) {
        self.apparence.ambiance = ambiance(sombre);
    }

    fn lieu(&self) -> usize {
        self.vue as usize * 100 + if self.vue == Vue::Conflit { self.rang } else { 0 }
    }

    fn page(&self, page: &mut Page<Quoi>) {
        let t = textes();
        match self.vue {
            Vue::Lieux => {
                let sous = match self.attente.sources.as_slice() {
                    [seul] => nom(seul),
                    plusieurs => t.dire("sources", &[("n", plusieurs.len().into())]),
                };
                page.tete(&dire("titre"), &sous);
                if self.attente.sources.is_empty() {
                    page.erreur(&self.mot);
                    return page.boutons([(dire("fermer"), Bouton::Principal, Quoi::Fermer)]);
                }
                let (cles, siens) = self.lieux.split_at_checked(self.cles).unwrap_or_default();
                page.section(&dire("cles"));
                if cles.is_empty() {
                    page.note(&dire("cles-aucune"));
                }
                let poser = |page: &mut Page<Quoi>, lieux: &[PathBuf]| {
                    for l in lieux {
                        let place = surs::libre(l)
                            .map_or_else(String::new, |n| t.dire("libre", &[("taille", t.taille(n).into())]));
                        page.rangee(&nom(l), "", &place, false, Some(Quoi::Lieu(l.clone())));
                    }
                };
                poser(page, cles);
                if !siens.is_empty() {
                    page.section(&dire("dossiers"));
                    poser(page, siens);
                }
            }
            Vue::Lieu => {
                page.tete(&self.attente.ou(), &dire("titre"));
                page.boutons([
                    (dire("ici"), Bouton::Principal, Quoi::Ici),
                    (dire("remonter"), Bouton::Lien, Quoi::Remonter),
                ]);
                for d in &self.dossiers {
                    page.rangee(&nom(d), "", "", false, Some(Quoi::Lieu(d.clone())));
                }
            }
            Vue::Examen => {
                page.tete(&dire("examen-titre"), &self.attente.ou());
                page.progres(None, &dire("examen-titre"));
                page.note(&t.dire("examen-dit", &[("n", self.vus.into())]));
                page.boutons([(dire("arreter"), Bouton::Simple, Quoi::Arreter)]);
            }
            Vue::Noms => {
                page.tete(&dire("noms-titre"), &self.attente.ou());
                page.texte(&dire("noms-dit"));
                for (avant, apres) in self.examen.noms.iter().take(MONTRES) {
                    page.note(&t.dire(
                        "noms-un",
                        &[("avant", avant.clone().into()), ("apres", apres.clone().into())],
                    ));
                }
                let plus = self.examen.noms.len().saturating_sub(MONTRES);
                if plus > 0 {
                    page.note(&t.dire("noms-plus", &[("n", plus.into())]));
                }
                page.boutons([
                    (dire("corriger"), Bouton::Principal, Quoi::Corriger),
                    (dire("ecarter"), Bouton::Simple, Quoi::Ecarter),
                    (dire("renoncer"), Bouton::Lien, Quoi::Fermer),
                ]);
                page.note(&dire("noms-original"));
            }
            Vue::Conflit => self.page_conflit(page),
            Vue::Copie => {
                page.tete(&dire("copie-titre"), &self.attente.ou());
                #[allow(clippy::cast_precision_loss, reason = "une barre d'avancement")]
                let part = (self.faits.1 as f32 / self.examen.octets.max(1) as f32).min(0.99);
                page.progres(Some(part), &dire("copie-titre"));
                let mots = [
                    ("n", self.faits.0.into()),
                    ("sur", self.examen.fichiers.len().into()),
                    ("taille", t.taille(self.faits.1).into()),
                    ("total", t.taille(self.examen.octets).into()),
                ];
                page.texte(&t.dire("copie-avance", &mots));
                page.note(&dire("copie-dit"));
                page.boutons([(dire("arreter"), Bouton::Simple, Quoi::Arreter)]);
            }
            Vue::Arret if !self.commencee => {
                page.tete(&dire("impossible-titre"), &self.attente.ou());
                page.erreur(&self.mot);
                page.boutons([
                    (dire("remonter"), Bouton::Principal, Quoi::Remonter),
                    (dire("reessayer"), Bouton::Simple, Quoi::Reprendre),
                    (dire("fermer"), Bouton::Lien, Quoi::Fermer),
                ]);
            }
            Vue::Arret => {
                page.tete(&dire("arret-titre"), &self.attente.ou());
                page.erreur(&self.mot);
                page.texte(&dire("arret-dit"));
                page.boutons([
                    (dire("reprendre"), Bouton::Principal, Quoi::Reprendre),
                    (dire("plus-tard"), Bouton::Simple, Quoi::Fermer),
                    (dire("abandonner"), Bouton::Lien, Quoi::Abandonner),
                ]);
            }
            Vue::Fin => self.page_fin(page),
        }
    }

    fn annonce(&self) -> String {
        self.mot.clone()
    }

    fn geste(&mut self, quoi: Quoi, geste: Geste) -> Suite<Quoi> {
        if geste != Geste::Toucher {
            return Suite::Rien;
        }
        match quoi {
            Quoi::Lieu(ou) => {
                self.dossiers = sous_dossiers(&ou);
                self.attente.destination = ou;
                self.vue = Vue::Lieu;
                return Suite::Tenir(Quoi::Ici);
            }
            Quoi::Ici => return self.examiner(),
            Quoi::Remonter => {
                let la = self.attente.destination.clone();
                let parent = la.parent().map(Path::to_path_buf);
                match parent {
                    _ if self.vue == Vue::Arret || self.lieux.contains(&la) => self.vue = Vue::Lieux,
                    Some(parent) => {
                        self.dossiers = sous_dossiers(&parent);
                        self.attente.destination = parent;
                    }
                    None => {}
                }
                return Suite::Tenir(Quoi::Lieu(la));
            }
            Quoi::Corriger => return self.conflit(),
            Quoi::Ecarter => {
                self.attente.sans_les_refuses = true;
                return self.examiner();
            }
            Quoi::Pareil => self.pareil = !self.pareil,
            Quoi::Conflit(choix) => {
                let mot = ["les-deux", "remplacer", "passer"]
                    .get(usize::from(choix))
                    .copied()
                    .unwrap_or("les-deux");
                let combien = if self.pareil { usize::MAX } else { 1 };
                let rangs = self.examen.conflits.iter().skip(self.rang).take(combien);
                let noms: Vec<String> = rangs
                    .filter_map(|i| self.examen.fichiers.get(*i))
                    .map(|f| f.relatif.to_string_lossy().into_owned())
                    .collect();
                for (i, nom) in noms.into_iter().enumerate() {
                    // Le premier est celui qui est à l'écran. Les autres sont acceptés tels qu'ils sont maintenant.
                    let vu =
                        if i == 0 { self.ancien.take() } else { etat(&self.attente.destination.join(&nom)) };
                    if let Some(vu) = vu {
                        self.attente.vus.insert(nom.clone(), vu);
                    }
                    self.attente.choix.insert(nom, mot.to_owned());
                }
                return self.conflit();
            }
            Quoi::Arreter => self.arret.store(true, Ordering::Relaxed),
            Quoi::Reprendre => return self.examiner(),
            Quoi::Abandonner => {
                self.abandonner();
                return Suite::Fermer;
            }
            Quoi::Voir => {
                crate::machine::ouvrir_dossier(&self.attente.destination);
                return Suite::Fermer;
            }
            Quoi::Fermer => return Suite::Fermer,
        }
        Suite::Rien
    }

    fn recevoir(&mut self, message: Message) -> Suite<Quoi> {
        match message {
            Message::Vus(n) => self.vus = n,
            Message::Examine(lu) => {
                self.rang = 0;
                match *lu {
                    Err(mot) => {
                        self.mot = mot;
                        // Rien n'est écrit : la personne choisit un autre endroit, ou réessaie.
                        self.vue = Vue::Arret;
                        return Suite::Tenir(if self.commencee { Quoi::Reprendre } else { Quoi::Remonter });
                    }
                    Ok(mut examen) => {
                        if self.attente.sans_les_refuses {
                            examen = sans_les_refuses(examen);
                        }
                        self.examen = examen;
                        self.attente.oublier_les_perimes();
                        // Une reprise a déjà eu la réponse.
                        if !self.commencee && !self.examen.noms.is_empty() {
                            self.vue = Vue::Noms;
                            return Suite::Tenir(Quoi::Corriger);
                        }
                        return self.conflit();
                    }
                }
            }
            Message::Apercus(rang, deux) if rang == self.rang => self.apercus = Some(*deux),
            Message::Apercus(..) => {}
            Message::Avance(n, octets) => self.faits = (n, octets),
            Message::Fini(bilan) => {
                abib_etat::oter(carnet());
                self.bilan = bilan;
                self.vue = Vue::Fin;
                self.mot = dire(self.titre_de_fin());
                return Suite::Tenir(Quoi::Fermer);
            }
            Message::Arret(mot) => {
                self.mot = mot;
                self.vue = Vue::Arret;
                return Suite::Tenir(Quoi::Reprendre);
            }
        }
        Suite::Rien
    }

    /// Le fil s'arrête entre deux morceaux. Le carnet garde de quoi reprendre.
    fn fermer(&mut self) -> bool {
        self.arret.store(true, Ordering::Relaxed);
        true
    }
}

/// Ce que la clé accepte tel quel. Le reste est nommé à la fin.
fn sans_les_refuses(e: Examen) -> Examen {
    let pris: Vec<PathBuf> =
        e.conflits.iter().filter_map(|i| e.fichiers.get(*i)).map(|f| f.relatif.clone()).collect();
    let (ecartes, fichiers): (Vec<Fiche>, Vec<Fiche>) = e.fichiers.into_iter().partition(|f| f.corrige);
    let conflits =
        fichiers.iter().enumerate().filter(|(_, f)| pris.contains(&f.relatif)).map(|(i, _)| i).collect();
    let mut laisses = e.laisses;
    laisses.extend(ecartes.into_iter().map(|f| (abib_migration::Raison::Technique, f.source)));
    let octets = fichiers.iter().fold(0_u64, |n, f| n.saturating_add(f.taille));
    let garde = |d: &PathBuf| {
        fichiers.iter().any(|f| f.relatif.starts_with(d))
            || !e.noms.iter().any(|(_, n)| d.iter().any(|m| m.to_string_lossy() == *n))
    };
    let dossiers = e.dossiers.iter().filter(|d| garde(d)).cloned().collect();
    Examen { dossiers, fichiers, conflits, noms: Vec::new(), laisses, octets, ..e }
}

#[cfg(test)]
mod essais {
    use super::*;

    #[test]
    fn fic_010_ecarter_ne_garde_que_les_noms_acceptes() {
        let fiche = |n: &str, corrige| Fiche { source: n.into(), relatif: n.into(), taille: 10, corrige };
        let e = Examen {
            fichiers: vec![fiche("a-b", true), fiche("c", false)],
            conflits: vec![0, 1],
            noms: vec![("a:b".into(), "a-b".into())],
            octets: 20,
            ..Examen::default()
        };
        let e = sans_les_refuses(e);
        assert_eq!((e.fichiers.len(), e.conflits.as_slice(), e.octets), (1, [0].as_slice(), 10));
        assert!(e.noms.is_empty() && e.laisses.len() == 1);
    }

    #[test]
    fn fic_001_un_accord_de_remplacer_ne_vaut_que_pour_le_fichier_vu() {
        let ici = std::env::temp_dir().join(format!("abib-accord-{}", std::process::id()));
        std::fs::create_dir_all(&ici).unwrap();
        let mut a = Attente { destination: ici.clone(), ..Attente::default() };
        for n in ["a", "b", "c"] {
            std::fs::write(ici.join(n), "vieux").unwrap();
            a.vus.insert(n.into(), etat(&ici.join(n)).unwrap());
            a.choix.insert(n.into(), if n == "c" { "passer" } else { "remplacer" }.into());
        }
        std::fs::write(ici.join("a"), "travail d'aujourd'hui").unwrap();
        a.oublier_les_perimes();
        assert_eq!(a.choix.keys().collect::<Vec<_>>(), ["b", "c"], "« a » se redemande");
        std::fs::remove_dir_all(ici).unwrap();
    }

    #[test]
    fn fic_001_un_fichier_passe_n_est_pas_dit_copie() {
        let mut c = Copier::ouvrir(Dire::nouvelle(|_| {}));
        c.examen = Examen::default();
        c.bilan = Bilan { copies: 2, ..Bilan::default() };
        assert_eq!(c.titre_de_fin(), "fin-titre");
        c.bilan.passes = 1;
        assert_eq!(c.titre_de_fin(), "fin-titre-manque");
    }

    #[test]
    fn un_choix_note_se_retrouve_a_la_reprise() {
        let mut a = Attente { destination: "/run/media/awa/CLE".into(), ..Attente::default() };
        a.choix.insert("Cours/a.pdf".into(), "remplacer".into());
        let lue: Attente = serde_json::from_slice(&serde_json::to_vec(&a).unwrap()).unwrap();
        let f = Fiche { source: "/x".into(), relatif: "Cours/a.pdf".into(), taille: 1, corrige: false };
        assert_eq!((choix(&lue, &f), lue.ou().as_str()), (Choix::Remplacer, "CLE"));
        assert_eq!(choix(&Attente::default(), &f), Choix::LesDeux);
    }
}
