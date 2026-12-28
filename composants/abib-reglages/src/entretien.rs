// SPDX-License-Identifier: GPL-3.0-or-later
//! Ce que la vérification du mois a trouvé : la date, les fichiers abîmés, et quoi faire (STO-004).
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};

use abib_widgets::Page;
use serde::Deserialize;

use crate::reglages::Quoi;
use crate::services::aviser;

abib_textes::textes!("entretien");

const MONTRES: usize = 8;

#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub(crate) struct Etat {
    finie: i64,
    commencee: i64,
    reparees: u64,
    perdues: u64,
    #[serde(skip)]
    fichiers: Vec<String>,
}

#[derive(Debug, Default, Deserialize)]
struct Abimes {
    finie: i64,
    fichiers: Vec<String>,
}

fn abimes() -> Abimes {
    let Ok(moi) = std::fs::metadata("/proc/self").map(|m| m.uid()) else { return Abimes::default() };
    let chemin = format!("/var/lib/abib/abimes/{moi}.json");
    let lu = abib_etat::lire(Path::new(&chemin)).inspect_err(|e| eprintln!("fichiers abîmés : {e}"));
    lu.ok().flatten().unwrap_or_default()
}

/// Un fichier déjà jeté, ou remplacé par un neuf, n'a plus à inquiéter. Modifié sur place, ou caché derrière un dossier
/// fermé, il peut l'être encore : l'avis reste jusqu'à la prochaine vérification.
fn encore_la(fichiers: Vec<String>, finie: i64) -> Vec<String> {
    let abime = |f: &String| match std::fs::symlink_metadata(f) {
        Err(e) => e.kind() != std::io::ErrorKind::NotFound,
        Ok(m) => {
            let ne = m.created().ok().and_then(|d| d.duration_since(std::time::UNIX_EPOCH).ok());
            ne.and_then(|d| i64::try_from(d.as_secs()).ok()).is_none_or(|ne| ne <= finie)
        }
    };
    fichiers.into_iter().filter(abime).collect()
}

pub(crate) fn lire() -> Etat {
    let etat: Option<Etat> = abib_etat::lire(Path::new("/var/lib/abib/entretien.json")).ok().flatten();
    let trouves = abimes();
    Etat { fichiers: encore_la(trouves.fichiers, trouves.finie), ..etat.unwrap_or_default() }
}

fn nom_court(chemin: &str) -> String {
    let maison = std::env::var("HOME").unwrap_or_default();
    let relatif = [maison.as_str(), &maison.replacen("/home/", "/var/home/", 1)]
        .iter()
        .find_map(|m| chemin.strip_prefix(*m).filter(|_| !m.is_empty()))
        .map_or(chemin, |r| r.trim_start_matches('/'));
    relatif.to_owned()
}

pub(crate) fn page(page: &mut Page<Quoi>, etat: &Etat) {
    let t = textes();
    page.section(&t.dire("titre", &[]));
    if etat.finie == 0 {
        return page.note(&t.dire(if etat.commencee == 0 { "pas-encore" } else { "en-cours" }, &[]));
    }
    let jour = chrono::DateTime::from_timestamp(etat.finie, 0).unwrap_or_default();
    let jour = jour.with_timezone(&chrono::Local).format("%d/%m/%Y").to_string();
    page.note(&t.dire("faite", &[("jour", jour.into())]));
    if etat.reparees > 0 {
        page.note(&t.dire("reparees", &[("n", etat.reparees.into())]));
    }
    if etat.fichiers.is_empty() {
        let mot = if etat.perdues == 0 { "saine" } else { "ailleurs" };
        return page.note(&t.dire(mot, &[]));
    }
    page.erreur(&t.dire("abimes", &[("n", etat.fichiers.len().into())]));
    for chemin in etat.fichiers.iter().take(MONTRES) {
        page.texte(&nom_court(chemin));
    }
    if etat.fichiers.len() > MONTRES {
        page.note(&t.dire("autres", &[("n", (etat.fichiers.len() - MONTRES).into())]));
    }
    page.note(&t.dire("quoi-faire", &[]));
}

fn deja_dit() -> Option<PathBuf> {
    let maison = std::env::var_os("HOME").map(|m| PathBuf::from(m).join(".local/state"));
    let etat = std::env::var_os("XDG_STATE_HOME").map(PathBuf::from).or(maison)?;
    Some(etat.join("abib/entretien-dit.json"))
}

/// À l'ouverture de la session, et dès qu'un fichier abîmé est trouvé. Le même résultat ne se dit qu'une fois.
pub(crate) fn examiner() {
    let trouves = abimes();
    let Some(marque) = deja_dit() else { return };
    let dit: Option<i64> = abib_etat::lire(&marque).ok().flatten();
    let fichiers = encore_la(trouves.fichiers, trouves.finie);
    let Some(premier) = fichiers.first().filter(|_| dit != Some(trouves.finie)) else { return };
    let t = textes();
    let mots = [("nom", nom_court(premier).into()), ("n", (fichiers.len() - 1).into())];
    match aviser(&t.dire("avis-titre", &[]), &t.dire("avis", &mots)) {
        Ok(()) => {
            if let Err(e) = abib_etat::garder(&marque, &trouves.finie) {
                eprintln!("entretien : {e}");
            }
        }
        Err(e) => eprintln!("entretien : {e}"),
    }
}

#[cfg(test)]
mod essais {
    use super::*;

    #[test]
    fn un_fichier_remplace_n_est_plus_abime() {
        let ici = std::env::temp_dir().join(format!("abib-entretien-{}", std::process::id()));
        std::fs::write(&ici, "neuf").unwrap();
        let nom = ici.display().to_string();
        assert_eq!(encore_la(vec![nom.clone()], 1000), Vec::<String>::new());
        assert_eq!(encore_la(vec![nom.clone()], i64::MAX), [nom]);
        std::fs::remove_file(ici).unwrap();
    }
}
