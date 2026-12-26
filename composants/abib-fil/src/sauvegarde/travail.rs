// SPDX-License-Identifier: GPL-3.0-or-later
//! Sauvegarder, relire, restaurer. Une opération à la fois, chacune arrêtable.
use std::ffi::OsStr;
use std::fs::File;
use std::path::{Path, PathBuf};
use std::sync::PoisonError;

use rustix::fs::Advice;
use serde_json::Value;

use crate::depot::identiques;

use super::domaine::{self, Destination, GROS, Tirage};
use super::restic::Depot;
use super::{Partage, lieux};

pub(crate) type Bilan = Result<(), &'static str>;

/// Étape et part de 0 à 100.
pub(crate) type Dire = dyn Fn(&str, u8) + Send + Sync;

/// Ce qu'une opération peut dire et entendre pendant qu'elle tourne.
#[derive(Clone)]
pub(crate) struct Suivi {
    pub(crate) partage: Partage,
    pub(crate) dire: std::sync::Arc<Dire>,
}

impl Suivi {
    fn partir(&self, pid: u32) {
        let mut etat = self.partage.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(operation) = &mut etat.operation {
            operation.pid = pid;
            // L'arrêt a pu être demandé juste avant que restic ne parte.
            if operation.annulee {
                operation.interrompre();
            }
        }
    }

    fn annulee(&self) -> bool {
        let etat = self.partage.lock().unwrap_or_else(PoisonError::into_inner);
        etat.operation.as_ref().is_none_or(|o| o.annulee)
    }

    fn etape(&self, nom: &str, part: f64) {
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "borné entre 0 et 100")]
        (self.dire)(nom, (part * 100.0).clamp(0.0, 100.0) as u8);
    }

    /// Lance restic et rend sa fin. Une annulation n'est pas un échec du dépôt.
    fn lancer(
        &self,
        depot: &Depot,
        etape: &str,
        arguments: &[&OsStr],
        dans: &Path,
        mut voir: impl FnMut(&Value),
    ) -> Result<super::restic::Issue, &'static str> {
        if self.annulee() {
            return Err("annulee");
        }
        let mut dite = 101;
        let issue = depot.suivre(
            arguments,
            dans,
            |pid| self.partir(pid),
            |v| {
                if let Some(part) = v.get("percent_done").and_then(Value::as_f64) {
                    #[allow(clippy::cast_possible_truncation, reason = "borné entre 0 et 100")]
                    let part_dite = (part * 100.0) as i32;
                    if part_dite != dite {
                        dite = part_dite;
                        self.etape(etape, part);
                    }
                } else {
                    voir(v);
                }
            },
        );
        // Ce numéro peut resservir à un autre programme : on ne le garde pas.
        self.partir(0);
        let issue = issue?;
        if self.annulee() { Err("annulee") } else { Ok(issue) }
    }
}

fn mots<'a>(textes: &[&'a str]) -> Vec<&'a OsStr> {
    textes.iter().map(|t| OsStr::new(*t)).collect()
}

/// Débranché pendant le travail : c'est la cause, quoi que restic en dise.
fn cause(d: &Destination, dite: &'static str) -> &'static str {
    if en_place(d, "config") { dite } else { "erreur-sauvegarde-debranchee" }
}

/// Une pièce du dépôt est-elle là où elle doit être ? Un service en ligne répond lui-même de ses pièces.
fn en_place(d: &Destination, piece: &str) -> bool {
    d.genre == super::Genre::S3 || lieux::dossier(d).is_some_and(|p| p.join("depot").join(piece).is_file())
}

/// Rend les fichiers que l'on n'a pas pu lire, et l'identifiant de la version.
pub(crate) fn sauvegarder(
    suivi: &Suivi,
    d: &Destination,
    etiquette: &str,
) -> Result<(Vec<String>, String), &'static str> {
    let depot = lieux::depot(d).ok_or("erreur-sauvegarde-absente")?;
    // Un arrêt brutal laisse un verrou. Seul un verrou sans propriétaire vivant s'enlève.
    let _ = depot.dire(&["unlock"]);
    if d.inachevee {
        // Les octets arrivés avant la coupure retrouvent leur place au catalogue : la copie reprend (SAU-S4).
        let issue = suivi.lancer(&depot, "copie", &mots(&["repair", "index"]), Path::new("/"), |_| {})?;
        if issue.code != 0 {
            return Err(cause(d, issue.cause()));
        }
    }
    suivi.partage.lock().unwrap_or_else(PoisonError::into_inner).marquer(&d.id);
    let maison = lieux::maison();
    let base = maison.to_string_lossy();
    let mut exclus: Vec<String> = lieux::laisses().iter().map(|(r, c)| exclure(&base, r, c)).collect();
    if let Some(dossier) = lieux::dossier(d) {
        exclus.extend(dossier.strip_prefix(&maison).ok().map(|p| exclure(&base, "", &p.to_string_lossy())));
    }
    let liste = lieux::etat().join("exclus");
    abib_etat::ecrire(&liste, exclus.join("\n").as_bytes()).map_err(|_| "erreur-sauvegarde-place-locale")?;
    let mut illisibles = Vec::new();
    let arguments = ["backup", ".", "--host", "abib", "--tag", etiquette, "--exclude-file"];
    let mut arguments = mots(&arguments);
    arguments.push(liste.as_os_str());
    let issue = suivi.lancer(&depot, "copie", &arguments, &maison, |_| {})?;
    for ligne in issue.erreurs.lines() {
        let Ok(v) = serde_json::from_str::<Value>(ligne) else { continue };
        if illisibles.len() < 100
            && let Some(chemin) = v.get("item").and_then(Value::as_str)
        {
            illisibles.push(chemin.to_owned());
        }
    }
    let version = issue.resume.get("snapshot_id").and_then(Value::as_str).unwrap_or_default();
    // 3 : la version existe, mais des fichiers n'ont pas pu être lus.
    if !matches!(issue.code, 0 | 3) || version.is_empty() {
        return Err(cause(d, issue.cause()));
    }
    // Quand le disque part, restic peut recréer ses dossiers à la place vide et finir sans erreur. Une version ne
    // compte que si elle est dans le dépôt d'origine, à côté de sa configuration.
    if !en_place(d, "config") || !en_place(d, &format!("snapshots/{version}")) {
        return Err("erreur-sauvegarde-debranchee");
    }
    Ok((illisibles, version.to_owned()))
}

/// Les chemins de la table gardent leurs `*`. Un vrai nom de fichier ne désigne que lui.
fn exclure(maison: &str, raison: &str, relatif: &str) -> String {
    if domaine::EXCLUS.iter().any(|(r, c)| *r == raison && *c == relatif) {
        return domaine::ligne_exclue(maison, relatif);
    }
    domaine::ligne_exclue(maison, domaine::motif(relatif).trim_start_matches('/'))
}

struct Tire {
    chemin: String,
    taille: u64,
    date: String,
}

/// Oublie ce que le noyau garde en mémoire : on veut relire le disque, pas le souvenir de l'écriture.
fn oublier(dossier: &Path) {
    let mut a_voir = vec![dossier.to_path_buf()];
    while let Some(dossier) = a_voir.pop() {
        for entree in std::fs::read_dir(dossier).into_iter().flatten().flatten() {
            let chemin = entree.path();
            if chemin.is_dir() {
                a_voir.push(chemin);
            } else if let Ok(fichier) = File::open(&chemin) {
                let _ = fichier.sync_data();
                let _ = rustix::fs::fadvise(&fichier, 0, None, Advice::DontNeed);
            }
        }
    }
}

/// Restaure un tirage à part et le compare à l'original (SAU-004). Rend le nombre de fichiers comparés.
pub(crate) fn relire(suivi: &Suivi, d: &Destination, version: &str) -> Result<usize, &'static str> {
    let depot = lieux::depot(d).ok_or("erreur-sauvegarde-debranchee")?;
    let mut hasard = [0; 8];
    let _ = rustix::rand::getrandom(&mut hasard, rustix::rand::GetRandomFlags::empty());
    let mut tirage = Tirage::nouveau(u64::from_le_bytes(hasard));
    let mots_ls = mots(&["ls", version]);
    let issue = suivi.lancer(&depot, "relecture", &mots_ls, Path::new("/"), |v| {
        let mot = |cle: &str| v.get(cle).and_then(Value::as_str);
        let taille = v.get("size").and_then(Value::as_u64).unwrap_or(0);
        if mot("type") == Some("file") && (1..GROS).contains(&taille) {
            let chemin = mot("path").unwrap_or_default().trim_start_matches('/').to_owned();
            tirage.voir(Tire { chemin, taille, date: mot("mtime").unwrap_or_default().to_owned() });
        }
    })?;
    if issue.code != 0 {
        return Err(cause(d, issue.cause()));
    }
    if tirage.tires.is_empty() {
        return Ok(0);
    }
    if let Some(dossier) = lieux::dossier(d) {
        oublier(&dossier.join("depot/data"));
    }
    let essai = lieux::etat().join("relecture");
    let _ = std::fs::remove_dir_all(&essai);
    std::fs::create_dir_all(&essai).map_err(|_| "erreur-sauvegarde-place-locale")?;
    let rendu = comparer(suivi, &depot, version, &tirage.tires, &essai);
    let _ = std::fs::remove_dir_all(&essai);
    rendu.map_err(|e| if e == "annulee" { e } else { cause(d, e) })
}

fn comparer(
    suivi: &Suivi,
    depot: &Depot,
    version: &str,
    tires: &[Tire],
    essai: &Path,
) -> Result<usize, &'static str> {
    let motifs: Vec<String> = tires.iter().map(|t| domaine::motif(&t.chemin)).collect();
    // --verify relit chaque fichier restauré et le compare à ses empreintes SHA-256.
    let mut arguments = mots(&["restore", version, "--verify", "--target"]);
    arguments.push(essai.as_os_str());
    for motif in &motifs {
        arguments.extend([OsStr::new("--include"), OsStr::new(motif)]);
    }
    let issue = suivi.lancer(depot, "relecture", &arguments, Path::new("/"), |_| {})?;
    if issue.code != 0 {
        return Err(issue.cause());
    }
    let maison = lieux::maison();
    let mut compares = 0;
    for t in tires {
        let rendu = essai.join(&t.chemin);
        if std::fs::metadata(&rendu).map_or(0, |m| m.len()) != t.taille {
            return Err("erreur-sauvegarde-abimee");
        }
        let original = maison.join(&t.chemin);
        let date = |c: &Path| {
            std::fs::metadata(c).and_then(|m| m.modified()).map(chrono::DateTime::<chrono::Utc>::from)
        };
        let inchange =
            date(&original).ok() == chrono::DateTime::parse_from_rfc3339(&t.date).ok().map(|d| d.to_utc());
        // Un original modifié depuis ne prouve rien : les empreintes de restic suffisent pour lui.
        if inchange && identiques(&original, &rendu).is_ok_and(|b| !b) {
            return Err("erreur-sauvegarde-abimee");
        }
        compares += 1;
    }
    Ok(compares)
}

/// Garde 14 jours, 8 semaines et 24 mois de versions. Appelé seulement après une relecture réussie.
pub(crate) fn alleger(suivi: &Suivi, d: &Destination, rendre_la_place: bool) -> Bilan {
    let depot = lieux::depot(d).ok_or("erreur-sauvegarde-debranchee")?;
    let mut arguments = vec![
        "forget",
        "--host",
        "abib",
        "--group-by",
        "host",
        "--keep-daily",
        "14",
        "--keep-weekly",
        "8",
        "--keep-monthly",
        "24",
        "--keep-within",
        "2d",
    ];
    if rendre_la_place {
        arguments.push("--prune");
    }
    let issue = suivi.lancer(&depot, "allegement", &mots(&arguments), Path::new("/"), |_| {})?;
    if issue.code == 0 { Ok(()) } else { Err(cause(d, issue.cause())) }
}

/// Relit tout, par vingtièmes, et nomme les fichiers touchés (SAU-S2).
pub(crate) fn verifier(suivi: &Suivi, d: &Destination) -> Result<Vec<String>, &'static str> {
    const PARTS: u8 = 20;
    let depot = lieux::depot(d).ok_or("erreur-sauvegarde-absente")?;
    let _ = depot.dire(&["unlock"]);
    if let Some(dossier) = lieux::dossier(d) {
        oublier(&dossier.join("depot"));
    }
    let mut paquets = Vec::new();
    let mut abime = false;
    for part in 1..=PARTS {
        suivi.etape("verification", f64::from(part - 1) / f64::from(PARTS));
        let quoi = format!("--read-data-subset={part}/{PARTS}");
        let issue = suivi.lancer(&depot, "verification", &mots(&["check", &quoi]), Path::new("/"), |_| {})?;
        if issue.code != 0 {
            let trouves = domaine::abimes(&issue.erreurs);
            if trouves.is_empty() && !issue.erreurs.contains("repository contains errors") {
                return Err(cause(d, issue.cause()));
            }
            abime = true;
            paquets.extend(trouves);
        }
    }
    paquets.sort();
    paquets.dedup();
    let mut fichiers = Vec::new();
    for (paquet, morceaux) in &paquets {
        let mut chercher = |quoi: Vec<&str>| {
            let mut arguments = vec!["find"];
            arguments.extend(quoi);
            let mut trouves = 0;
            // Un catalogue abîmé ne dit plus à quoi le paquet servait.
            suivi.lancer(&depot, "verification", &mots(&arguments), Path::new("/"), |v| {
                for objet in v.as_array().into_iter().flatten() {
                    let chemin = objet.get("path").and_then(Value::as_str);
                    fichiers.extend(chemin.map(|p| p.trim_start_matches('/').to_owned()));
                    trouves += 1;
                }
            })?;
            Ok::<_, &'static str>(trouves)
        };
        let trouves = if morceaux.is_empty() {
            0
        } else {
            chercher(std::iter::once("--blob").chain(morceaux.iter().map(String::as_str)).collect())?
        };
        // Un paquet perdu en entier, ou un morceau qui décrit un dossier : tout ce qu'il porte est suspect.
        if trouves == 0 {
            chercher(vec!["--pack", paquet])?;
        }
    }
    fichiers.sort();
    fichiers.dedup();
    if abime && fichiers.is_empty() {
        // Le catalogue, ou une version déjà oubliée : le dire vaut mieux qu'une liste vide.
        fichiers.push(String::from("."));
    }
    Ok(fichiers)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Facon {
    /// Dans un dossier neuf.
    ACote(PathBuf),
    /// À leur place, seulement ce qui n'y est plus.
    Manquants,
    /// À leur place, même par-dessus. L'état d'avant part d'abord dans la sauvegarde.
    Remplacer,
}

/// Ce que la copie d'avant n'a pas pu prendre ne s'écrase pas. Rend les motifs à laisser en place quand on reprend tout.
pub(super) fn epargner(chemins: &[String], illisibles: &[String]) -> Result<Vec<String>, &'static str> {
    let maison = lieux::maison();
    let touche = |c: &str| chemins.is_empty() || chemins.iter().any(|v| domaine::se_touchent(v, c));
    let mut epargnes = Vec::new();
    for (raison, chemin) in lieux::laisses() {
        match raison.as_str() {
            "machine-allumee" if touche(&chemin) => return Err("erreur-sauvegarde-machine"),
            "autre-disque" => epargnes.push(chemin),
            _ => {}
        }
    }
    let sous = |c: &String| {
        let chemin = Path::new(c);
        chemin.strip_prefix(&maison).unwrap_or(chemin).to_string_lossy().trim_start_matches("./").to_owned()
    };
    epargnes.extend(illisibles.iter().map(sous));
    // restic ne sait pas à la fois choisir et exclure.
    if !chemins.is_empty() && epargnes.iter().any(|c| touche(c)) {
        return Err("erreur-sauvegarde-ecraserait");
    }
    Ok(if chemins.is_empty() { epargnes.iter().map(|c| domaine::motif(c)).collect() } else { Vec::new() })
}

/// La dernière version d'aujourd'hui. La copie d'avant la restauration deviendra la dernière à son tour.
fn derniere(depot: &Depot) -> Result<String, &'static str> {
    let lues = depot.dire(&["snapshots", "latest", "--no-lock"])?;
    let id = lues.as_array().and_then(|v| v.last()).and_then(|v| v.get("id")).and_then(Value::as_str);
    id.map(str::to_owned).ok_or("erreur-sauvegarde-introuvable")
}

pub(crate) fn restaurer(
    suivi: &Suivi,
    d: &Destination,
    version: &str,
    chemins: &[String],
    facon: &Facon,
) -> Bilan {
    let depot = lieux::depot(d).ok_or("erreur-sauvegarde-absente")?;
    let _ = depot.dire(&["unlock"]);
    let (mut epargnes, mut version) = (Vec::new(), version.to_owned());
    let (cible, regle) = match facon {
        Facon::ACote(dossier) => {
            std::fs::create_dir_all(dossier).map_err(|_| "erreur-sauvegarde-place-locale")?;
            (dossier.clone(), "never")
        }
        Facon::Manquants => (lieux::maison(), "never"),
        Facon::Remplacer => {
            if version == "latest" {
                version = derniere(&depot)?;
            }
            // Une machine virtuelle allumée n'entre pas dans la copie d'avant : l'écraser perdrait son état (SAU-008).
            epargner(chemins, &[])?;
            let (illisibles, _) = sauvegarder(suivi, d, "avant-restauration")?;
            epargnes = epargner(chemins, &illisibles)?;
            (lieux::maison(), "if-changed")
        }
    };
    let motifs: Vec<String> = chemins.iter().map(|c| domaine::motif(c)).collect();
    let mut arguments = mots(&["restore", &version, "--verify", "--overwrite", regle, "--target"]);
    arguments.push(cible.as_os_str());
    for motif in &motifs {
        arguments.extend([OsStr::new("--include"), OsStr::new(motif)]);
    }
    for motif in &epargnes {
        arguments.extend([OsStr::new("--exclude"), OsStr::new(motif)]);
    }
    let issue = suivi.lancer(&depot, "restauration", &arguments, Path::new("/"), |_| {})?;
    if issue.code == 0 { Ok(()) } else { Err(cause(d, issue.cause())) }
}

/// Le contenu d'un dossier d'une version : nom, genre, taille, date.
pub(crate) fn contenu(
    d: &Destination,
    version: &str,
    dossier: &str,
) -> Result<Vec<(String, String, u64, i64)>, &'static str> {
    let depot = lieux::depot(d).ok_or("erreur-sauvegarde-absente")?;
    let voulu = format!("/{}", dossier.trim_matches('/'));
    let mut lignes = Vec::new();
    let issue = depot.suivre(
        &mots(&["ls", version, &voulu]),
        Path::new("/"),
        |_| {},
        |v| {
            let mot = |cle: &str| v.get(cle).and_then(Value::as_str);
            // restic rend aussi le dossier demandé.
            if let (Some(nom), Some(genre), Some(chemin)) = (mot("name"), mot("type"), mot("path"))
                && chemin != voulu
            {
                let date = mot("mtime").and_then(|d| chrono::DateTime::parse_from_rfc3339(d).ok());
                let taille = v.get("size").and_then(Value::as_u64).unwrap_or(0);
                lignes.push((nom.to_owned(), genre.to_owned(), taille, date.map_or(0, |d| d.timestamp())));
            }
        },
    )?;
    if issue.code == 0 { Ok(lignes) } else { Err(cause(d, issue.cause())) }
}
