// SPDX-License-Identifier: MPL-2.0
use std::time::Duration;

use crate::{Contraste, EchelleTexte};

macro_rules! echelle {
    ($(#[$doc:meta])* $nom:ident { $($variante:ident = $valeur:literal),+ $(,)? }) => {
        $(#[$doc])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
        pub enum $nom { $($variante),+ }

        impl $nom {
            pub const TOUS: &[Self] = &[$(Self::$variante),+];

            /// Pixels logiques.
            #[must_use]
            pub const fn px(self) -> u16 {
                match self { $(Self::$variante => $valeur),+ }
            }
        }
    };
}

echelle!(Espace { E2 = 2, E4 = 4, E8 = 8, E12 = 12, E16 = 16, E24 = 24, E40 = 40 });

echelle!(
    /// La forme dit ce qui bouge.
    Rayon { Ancre = 0, Controle = 10, Fenetre = 18, Avis = 24, Volet = 26, Recherche = 33 }
);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Filet {
    Normal,
    Focus,
}

impl Filet {
    #[must_use]
    pub const fn px(self, contraste: Contraste) -> u16 {
        match (self, contraste) {
            (Self::Normal, Contraste::Normal) => 1,
            (Self::Focus, _) | (_, Contraste::Eleve) => 2,
        }
    }
}

/// Le signe du provisoire : en marge, jamais sous un texte.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Hachures {
    pub bande_px: u16,
    pub pas_px: u16,
    pub angle_degres: u16,
}

impl Hachures {
    pub const SIGNE: Self = Self { bande_px: 4, pas_px: 8, angle_degres: 45 };
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Duree {
    Nulle,
    Breve,
    Courante,
    Longue,
}

impl Duree {
    pub const TOUTES: &[Self] = &[Self::Nulle, Self::Breve, Self::Courante, Self::Longue];

    #[must_use]
    pub const fn duree(self) -> Duration {
        Duration::from_millis(match self {
            Self::Nulle => 0,
            Self::Breve => 90,
            Self::Courante => 160,
            Self::Longue => 220,
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Pointage {
    Souris,
    /// Souris, densité compacte : 4 px de moins, jamais sous 28.
    SourisCompacte,
    Tactile,
}

#[must_use]
pub const fn hauteur_controle(pointage: Pointage) -> u16 {
    match pointage {
        Pointage::Souris => 32,
        Pointage::SourisCompacte => 28,
        Pointage::Tactile => 44,
    }
}

/// Entre la Barre et une goutte posée : on voit qu'elle s'est détachée (ADR-081).
pub const ECART_GOUTTE: u16 = 8;

/// 56 px, puis 56 × l'échelle du texte au-dessus de 100 %.
#[must_use]
pub fn hauteur_barre(echelle: EchelleTexte) -> u16 {
    56_u16.max(echelle.appliquer(56))
}

/// La matière d'un mouvement (ADR-015).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Ressort {
    /// Bord avant du soufre, valeur, appui.
    Net,
    /// Tiroir, menu, avis, ligne, bord arrière du soufre.
    Souple,
    /// Fenêtre, pièce du Cran, objet lancé.
    Vif,
    /// Lumière et décor, rien d'autre.
    Ample,
}

impl Ressort {
    pub const TOUS: &[Self] = &[Self::Net, Self::Souple, Self::Vif, Self::Ample];

    /// Période du ressort sans frottement.
    #[must_use]
    pub const fn reponse(self) -> Duration {
        Duration::from_millis(match self {
            Self::Net => 200,
            Self::Souple => 340,
            Self::Vif => 440,
            Self::Ample => 1300,
        })
    }

    /// 1 se pose sans dépasser. Moins de 1 dépasse un peu.
    #[must_use]
    pub const fn amortissement(self) -> f64 {
        match self {
            Self::Net => 1.0,
            Self::Souple => 0.86,
            Self::Vif => 0.68,
            Self::Ample => 0.92,
        }
    }
}
