// SPDX-License-Identifier: MPL-2.0

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Famille {
    NotoSans,
    /// Code et identifiants, jamais l'interface courante.
    NotoSansMono,
}

impl Famille {
    #[must_use]
    pub const fn nom(self) -> &'static str {
        match self {
            Self::NotoSans => "Noto Sans",
            Self::NotoSansMono => "Noto Sans Mono",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Style {
    /// Le nom d'une page de fenêtre, venu du prototype (ADR-024).
    Page,
    Titre,
    Section,
    Texte,
    TexteFort,
    Note,
    Barre,
    Mesure,
    /// Ce que l'on tape dans la Recherche : les lettres des résultats, en plus grand (ADR-090).
    Recherche,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct StyleTexte {
    /// Largeur de l'axe `wdth`, en millièmes : 750, 875 ou 1000.
    pub largeur_millieme: u16,
    pub graisse: u16,
    pub taille_px: u16,
    pub ligne_px: u16,
    /// Chiffres de même chasse (`tnum`).
    pub chiffres_alignes: bool,
}

impl Style {
    pub const TOUS: &[Self] =
        &[Self::Titre, Self::Section, Self::Texte, Self::TexteFort, Self::Note, Self::Barre, Self::Mesure];

    #[must_use]
    pub const fn valeurs(self) -> StyleTexte {
        let (largeur_millieme, graisse, taille_px, ligne_px) = match self {
            Self::Page => (1000, 600, 34, 40),
            Self::Titre => (750, 700, 26, 30),
            Self::Section => (750, 700, 18, 24),
            Self::Texte => (1000, 400, 15, 22),
            Self::TexteFort => (1000, 600, 15, 22),
            Self::Note => (1000, 400, 13, 18),
            Self::Barre => (875, 500, 14, 20),
            Self::Mesure => (1000, 500, 15, 22),
            Self::Recherche => (1000, 500, 20, 28),
        };
        StyleTexte {
            largeur_millieme,
            graisse,
            taille_px,
            ligne_px,
            chiffres_alignes: matches!(self, Self::Mesure),
        }
    }
}

/// Le réglage de taille du texte, borné entre 80 % et 200 %.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct EchelleTexte(u16);

impl EchelleTexte {
    pub const NORMALE: Self = Self(100);

    #[must_use]
    pub fn pour_cent(valeur: u16) -> Self {
        Self(valeur.clamp(80, 200))
    }

    /// Arrondi au pixel le plus proche.
    #[must_use]
    pub fn appliquer(self, px: u16) -> u16 {
        let mis_a_l_echelle = (u32::from(px) * u32::from(self.0) + 50) / 100;
        u16::try_from(mis_a_l_echelle).unwrap_or(u16::MAX)
    }
}

impl Default for EchelleTexte {
    fn default() -> Self {
        Self::NORMALE
    }
}
