// SPDX-License-Identifier: GPL-3.0-or-later
//! Noms des fichiers et des dossiers de la personne, gardés en mémoire. Jamais leur contenu (REC-005).
use std::fs::read_dir;
use std::path::{Path, PathBuf};
use std::sync::mpsc::Receiver;
use std::time::{Duration, Instant};

use crate::barre::plier;
use crate::etats::Etats;

/// Au-delà, la mémoire de la Barre passerait son budget (BUR-009).
const PLAFOND: usize = 60_000;
const PROFONDEUR: u8 = 10;
/// Entre deux lectures du disque.
const FRAICHEUR: Duration = Duration::from_mins(5);
const IGNORES: &[&str] = &["node_modules", "target", "__pycache__", "venv"];

#[derive(Debug)]
pub struct Fichier {
    pub nom: Box<str>,
    plie: Box<str>,
    parent: u32,
    pub dossier: bool,
}

#[derive(Debug, Default)]
pub struct Index {
    pub fichiers: Vec<Fichier>,
    parents: Vec<PathBuf>,
}

impl Index {
    /// Le document dont le nom est dans le titre d'une fenêtre. Le nom le plus long gagne (FIL-002). Deux documents du
    /// même nom : le titre ne dit pas lequel, et la personne choisit dans la liste.
    pub fn du_titre(&self, titre: &str) -> Option<PathBuf> {
        let dedans = |f: &&Fichier| !f.dossier && f.nom.contains('.') && titre.contains(&*f.nom);
        let trouve = self.fichiers.iter().filter(dedans).max_by_key(|f| f.nom.len())?;
        if self.fichiers.iter().filter(dedans).filter(|f| f.nom.len() == trouve.nom.len()).count() > 1 {
            return None;
        }
        Some(self.parents.get(usize::try_from(trouve.parent).ok()?)?.join(&*trouve.nom))
    }

    /// En largeur : les fichiers proches du dossier personnel entrent les premiers si le plafond est atteint.
    pub fn lire(racine: &Path, souffle: Duration) -> Self {
        let mut index = Self::default();
        let mut niveau = vec![racine.to_owned()];
        for _ in 0..PROFONDEUR {
            let mut suivant = Vec::new();
            for dossier in niveau {
                let Ok(entrees) = read_dir(&dossier) else { continue };
                let parent = u32::try_from(index.parents.len()).unwrap_or(u32::MAX);
                for entree in entrees.flatten() {
                    let nom = entree.file_name().to_string_lossy().into_owned();
                    // Un lien ne se suit pas : il peut boucler, ou mener hors du dossier personnel.
                    let Ok(type_) = entree.file_type() else { continue };
                    if nom.starts_with('.') || type_.is_symlink() {
                        continue;
                    }
                    if index.fichiers.len() >= PLAFOND {
                        index.parents.push(dossier);
                        return index;
                    }
                    if type_.is_dir() && !IGNORES.contains(&nom.as_str()) {
                        suivant.push(entree.path());
                    }
                    let plie = plier(&nom).into_boxed_str();
                    index.fichiers.push(Fichier { nom: nom.into(), plie, parent, dossier: type_.is_dir() });
                }
                index.parents.push(dossier);
                std::thread::sleep(souffle);
            }
            niveau = suivant;
        }
        index
    }

    pub fn chemin(&self, i: usize) -> Option<PathBuf> {
        let fichier = self.fichiers.get(i)?;
        Some(self.parents.get(usize::try_from(fichier.parent).ok()?)?.join(&*fichier.nom))
    }

    /// Le dossier qui le contient, écrit court : « ~/Documents/Mémoire ».
    pub fn ou(&self, i: usize) -> String {
        dossier_court(&self.chemin(i).unwrap_or_default())
    }

    /// Note et rang des meilleurs. À note égale, le nom le plus court. La demande est déjà pliée.
    pub fn chercher(&self, mots: &[String], combien: usize) -> Vec<(u8, usize)> {
        let entiere = mots.join(" ");
        if entiere.chars().count() < 2 {
            return Vec::new();
        }
        let mut trouves: Vec<(u8, usize)> = self
            .fichiers
            .iter()
            .enumerate()
            .filter(|(_, f)| mots.iter().all(|m| f.plie.contains(m.as_str())))
            .map(|(i, f)| {
                let debute = |m: &String| {
                    f.plie.split(|c: char| !c.is_alphanumeric()).any(|p| p.starts_with(m.as_str()))
                };
                let note =
                    if f.plie.starts_with(&entiere) { 3 } else { 1 + u8::from(mots.iter().all(debute)) };
                (note, i)
            })
            .collect();
        trouves.sort_by_key(|(note, i)| (std::cmp::Reverse(*note), self.fichiers[*i].plie.len()));
        trouves.truncate(combien);
        trouves
    }
}

pub fn dossier_court(chemin: &Path) -> String {
    let parent = chemin.parent().unwrap_or(Path::new("/"));
    let maison = std::env::var_os("HOME").map(PathBuf::from);
    match maison.and_then(|m| parent.strip_prefix(m).ok().map(Path::to_owned)) {
        Some(reste) if reste.as_os_str().is_empty() => "~".to_owned(),
        Some(reste) => format!("~/{}", reste.display()),
        None => parent.display().to_string(),
    }
}

fn faible() -> bool {
    matches!(Etats::lire().batterie, Some((n, false)) if n < 30)
}

/// Bloque son fil. Relit à la demande, jamais plus d'une fois en cinq minutes ni sur une batterie faible (REC-006).
pub fn suivre(demandes: &Receiver<()>, mut dire: impl FnMut(Index)) {
    let Some(maison) = std::env::var_os("HOME").map(PathBuf::from) else { return };
    let mut derniere: Option<Instant> = None;
    loop {
        if derniere.is_none_or(|d| d.elapsed() > FRAICHEUR) && !faible() {
            dire(Index::lire(&maison, Duration::from_millis(2)));
            derniere = Some(Instant::now());
        }
        if demandes.recv().is_err() {
            return;
        }
        while demandes.try_recv().is_ok() {}
    }
}

#[cfg(test)]
mod essais {
    use super::*;

    #[test]
    fn les_noms_se_trouvent_et_les_liens_ne_se_suivent_pas() {
        let racine = std::env::temp_dir().join(format!("abib-fichiers-{}", std::process::id()));
        for dossier in ["Documents/Mémoire", ".cache", "node_modules/x"] {
            std::fs::create_dir_all(racine.join(dossier)).unwrap();
        }
        for fichier in
            ["Documents/Mémoire/Chapitre 2.odt", ".cache/secret", "node_modules/x/memoire", "memo.txt"]
        {
            std::fs::write(racine.join(fichier), "").unwrap();
        }
        std::os::unix::fs::symlink(&racine, racine.join("boucle")).unwrap();
        let index = Index::lire(&racine, Duration::ZERO);
        let noms = |demande: &str| -> Vec<String> {
            let mots: Vec<String> = demande.split(' ').map(String::from).collect();
            index.chercher(&mots, 9).iter().map(|(_, i)| index.fichiers[*i].nom.to_string()).collect()
        };
        assert_eq!(noms("memo"), ["Mémoire", "memo.txt"]);
        assert_eq!(noms("2 chap"), ["Chapitre 2.odt"]);
        assert!(noms("secret").is_empty() && noms("m").is_empty() && noms("boucle").is_empty());
        let these = Some(racine.join("Documents/Mémoire/Chapitre 2.odt"));
        assert_eq!(index.du_titre("Chapitre 2.odt : LibreOffice"), these);
        std::fs::write(racine.join("Documents/Chapitre 2.odt"), "").unwrap();
        let deux = Index::lire(&racine, Duration::ZERO);
        assert_eq!(deux.du_titre("Chapitre 2.odt : LibreOffice"), None, "lequel ? la personne le dit");
        let (_, i) = index.chercher(&["chapitre".into()], 1)[0];
        assert_eq!(index.chemin(i).unwrap(), racine.join("Documents/Mémoire/Chapitre 2.odt"));
        std::fs::remove_dir_all(racine).unwrap();
    }
}
