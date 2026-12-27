// SPDX-License-Identifier: GPL-3.0-or-later
//! Les trois idées d'ABIB, dites une fois chacune, au moment où elles servent (ACC-006).
use std::fs::{OpenOptions, create_dir_all};
use std::path::{Path, PathBuf};

use crate::feuille::{Annonce, Signes};
use crate::services::textes;
use crate::systeme::preference;

/// Le même fichier que la page Avis des Réglages : « false » les coupe toutes.
const PERMIS: &str = "abib/explications";
const SILENCE: &str = "cosmic/com.system76.CosmicNotifications/v1/do_not_disturb";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Idee {
    /// Un document a un état passé.
    Fil,
    /// Une application envoie des données.
    Sort,
    /// Un réglage reviendra seul.
    Provisoire,
}

impl Idee {
    const fn cle(self) -> &'static str {
        match self {
            Self::Fil => "fil",
            Self::Sort => "sort",
            Self::Provisoire => "provisoire",
        }
    }
}

fn dossier() -> PathBuf {
    let maison = PathBuf::from(std::env::var_os("HOME").unwrap_or_default());
    let etat = std::env::var_os("XDG_STATE_HOME").map_or_else(|| maison.join(".local/state"), PathBuf::from);
    etat.join("abib/expliquees")
}

fn dite(dossier: &Path, idee: Idee) -> bool {
    dossier.join(idee.cle()).exists()
}

/// Vrai une seule fois. Une idée qui ne peut pas se noter ne se dit pas : elle reviendrait sans fin.
fn noter(dossier: &Path, idee: Idee) -> bool {
    let neuve = || OpenOptions::new().write(true).create_new(true).open(dossier.join(idee.cle()));
    create_dir_all(dossier).and_then(|()| neuve()).is_ok()
}

fn permis() -> bool {
    let faux = |chemin, valeur| preference(chemin).is_some_and(|v| v.trim() == valeur);
    !faux(PERMIS, "false") && !faux(SILENCE, "true")
}

/// L'idée attend encore son moment. Se demande avant une question plus coûteuse.
pub fn attend(idee: Idee) -> bool {
    !dite(&dossier(), idee) && permis()
}

/// Ce que montrent les signes, et l'application en cause.
pub fn selon(signes: &Signes) -> Option<(Idee, String)> {
    let envoie = signes.envois.iter().find(|(nom, _)| nom != "systeme");
    let sort = envoie.map(|(nom, _)| (Idee::Sort, nom.clone()));
    let provisoire = (signes.echeances > 0).then(|| (Idee::Provisoire, String::new()));
    sort.into_iter().chain(provisoire).find(|(idee, _)| attend(*idee))
}

/// À appeler au moment de montrer : l'idée est notée, puis rendue.
pub fn dire(idee: Idee, application: String) -> Option<Annonce> {
    if !attend(idee) || !noter(&dossier(), idee) {
        return None;
    }
    let (t, cle) = (textes(), idee.cle());
    Some(Annonce {
        id: 0,
        application,
        titre: t.dire(&format!("idee-{cle}"), &[]),
        corps: t.dire(&format!("idee-{cle}-dit"), &[]),
        // Elle ne revient jamais : elle attend d'être lue.
        importante: true,
    })
}

#[cfg(test)]
mod essais {
    use super::*;

    #[test]
    fn acc_s2_une_idee_ne_se_dit_qu_une_fois() {
        let ici = std::env::temp_dir().join(format!("abib-idees-{}", std::process::id()));
        assert!(!dite(&ici, Idee::Fil) && noter(&ici, Idee::Fil));
        assert!(dite(&ici, Idee::Fil) && !noter(&ici, Idee::Fil));
        assert!(noter(&ici, Idee::Sort), "chacune a sa fois");
        std::fs::remove_dir_all(&ici).unwrap();
        assert!(!noter(Path::new("/proc/abib"), Idee::Fil), "sans trace possible, elle se tait");
    }
}
