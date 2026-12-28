// SPDX-License-Identifier: GPL-3.0-or-later
//! Ce que la personne a choisi, et l'heure qu'il est (ADR-082, ADR-085).
use std::path::{Path, PathBuf};

use abib_jetons::{Matiere, Teinte};
use abib_machine::{configuration, preference};
use abib_mouvement::Mouvements;

pub(crate) const IMAGES: &str = "/usr/share/backgrounds/abib";
const SOMBRE: &str = "cosmic/com.system76.CosmicTheme.Mode/v1/is_dark";
const CALME: &str = "abib/moins-de-mouvement";
/// Une heure passe à l'autre en quarante minutes, par pas de cinq : la lumière avance sans que rien ne bouge.
const PASSAGE: u32 = 40;
pub(crate) const PAS: u32 = 5;

/// Les réglages dont un changement se voit dans le fond.
pub(crate) fn dossiers() -> [PathBuf; 4] {
    let c = configuration();
    [
        c.join("cosmic/com.system76.CosmicTheme.Mode/v1"),
        c.join("cosmic/com.system76.CosmicBackground.Light/v1"),
        c.join("cosmic/com.system76.CosmicBackground.Dark/v1"),
        c.join("abib"),
    ]
}

/// L'image voulue maintenant : un moment, ou deux qui se mêlent.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Ciel {
    pub matiere: Matiere,
    pub teinte: Teinte,
    pub moment: &'static str,
    /// Le moment d'avant, et ce qu'il en reste sur cent.
    pub reste: Option<(&'static str, u32)>,
}

pub(crate) fn sombre() -> bool {
    preference(SOMBRE).is_some_and(|v| v == "true")
}

pub(crate) fn mouvements() -> Mouvements {
    if preference(CALME).is_some_and(|v| v == "true") { Mouvements::Reduits } else { Mouvements::Vivants }
}

/// Des écarts plus grands, pour qui aime que ça bouge.
pub(crate) fn vivant() -> bool {
    preference("abib/mouvement").is_some_and(|v| v == "vivant")
}

impl Ciel {
    pub(crate) fn maintenant(sombre: bool, minutes: u32) -> Self {
        let matiere = preference("abib/ambiance").and_then(|n| Matiere::nommee(&n)).unwrap_or_default();
        let teinte = preference("abib/couleur").and_then(|n| Teinte::nommee(&n)).unwrap_or_default();
        let (moment, reste) = moment(sombre, minutes);
        Self { matiere, teinte, moment, reste }
    }

    pub(crate) fn image(&self, racine: &Path, moment: &str, couche: &str) -> PathBuf {
        racine.join(format!("{}-{moment}{couche}.jpg", self.matiere.nom()))
    }
}

/// Clair : aube de 5 à 9 heures, puis jour. Sombre : soir de 17 à 21 heures, puis nuit (ADR-062, gardé par ADR-085).
fn moment(sombre: bool, minutes: u32) -> (&'static str, Option<(&'static str, u32)>) {
    let (rare, long, de, a) =
        if sombre { ("soir", "nuit", 17 * 60, 21 * 60) } else { ("aube", "jour", 5 * 60, 9 * 60) };
    let (ici, avant, depuis) = if (de..a).contains(&minutes) {
        (rare, long, minutes - de)
    } else {
        (long, rare, (minutes + 24 * 60 - a) % (24 * 60))
    };
    (ici, (depuis < PASSAGE).then(|| (avant, 100 - (depuis - depuis % PAS) * 100 / PASSAGE)))
}

/// Un fond choisi par la personne n'est jamais remplacé (GOU-018). Le nôtre vient de ce dossier ou de nos images.
pub(crate) fn personnel(sombre: bool, etat: &Path) -> bool {
    let theme = if sombre { "Dark" } else { "Light" };
    let lu = |suite: &str| preference(&format!("cosmic/com.system76.CosmicBackground{suite}/v1/all"));
    // Choisi avant que cosmic-bg sépare les deux thèmes, il ne vit que dans l'ancien fichier.
    lu(&format!(".{theme}")).or_else(|| lu("")).is_some_and(|t| !a_nous(&t, etat))
}

fn a_nous(texte: &str, etat: &Path) -> bool {
    texte.contains(&format!("\"{IMAGES}/")) || texte.contains(&format!("\"{}/", etat.display()))
}

#[cfg(test)]
mod essais {
    use super::*;

    #[test]
    fn gou_022_la_lumiere_suit_l_heure_par_petits_pas() {
        assert_eq!(moment(false, 12 * 60), ("jour", None));
        assert_eq!(moment(true, 12 * 60), ("nuit", None));
        assert_eq!(moment(false, 5 * 60), ("aube", Some(("jour", 100))));
        assert_eq!(moment(false, 5 * 60 + 20), ("aube", Some(("jour", 50))));
        assert_eq!(moment(false, 5 * 60 + 24), ("aube", Some(("jour", 50))), "rien ne change entre deux pas");
        assert_eq!(moment(false, 5 * 60 + 40), ("aube", None));
        assert_eq!(moment(true, 21 * 60 + 10), ("nuit", Some(("soir", 75))));
        assert_eq!(moment(true, 2 * 60), ("nuit", None));
    }

    #[test]
    fn gou_018_un_fond_choisi_se_reconnait() {
        let etat = Path::new("/home/lea/.local/state/abib/fond");
        assert!(a_nous(r#"source: Path("/usr/share/backgrounds/abib/nuit.jpg")"#, etat));
        assert!(a_nous(r#"source: Path("/home/lea/.local/state/abib/fond/abib-nuit.jpg")"#, etat));
        assert!(!a_nous(r#"source: Path("/home/lea/Images/abib/nuit.jpg")"#, etat));
        assert!(!a_nous("source: Color(Single((0.1, 0.2, 0.3)))", etat));
    }
}
