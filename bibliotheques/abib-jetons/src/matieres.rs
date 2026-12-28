// SPDX-License-Identifier: MPL-2.0
//! Les sept ambiances et les sept couleurs de Goutte (ADR-082). La source est `specs/04-fonctions/goutte.md`.
use crate::couleurs::Couleur;

/// Une ambiance : la matière du fond et des surfaces.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Matiere {
    #[default]
    Abib,
    Huile,
    Nacre,
    Braise,
    Abysse,
    Mercure,
    Sahel,
}

/// Ce qu'une ambiance colore.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Reflets {
    /// Les deux reflets du bord.
    pub c1: Couleur,
    pub c2: Couleur,
    /// Barre, volets et cadres, la nuit puis le jour.
    pub plan_nuit: Couleur,
    pub plan_jour: Couleur,
    /// La teinte du décor.
    pub fond_nuit: Couleur,
    pub fond_jour: Couleur,
}

impl Matiere {
    pub const TOUTES: &[Self] =
        &[Self::Abib, Self::Huile, Self::Nacre, Self::Braise, Self::Abysse, Self::Mercure, Self::Sahel];

    /// Le nom du réglage et des images.
    #[must_use]
    pub const fn nom(self) -> &'static str {
        match self {
            Self::Abib => "abib",
            Self::Huile => "huile",
            Self::Nacre => "nacre",
            Self::Braise => "braise",
            Self::Abysse => "abysse",
            Self::Mercure => "mercure",
            Self::Sahel => "sahel",
        }
    }

    #[must_use]
    pub fn nommee(nom: &str) -> Option<Self> {
        Self::TOUTES.iter().copied().find(|m| m.nom() == nom)
    }

    #[must_use]
    pub const fn reflets(self) -> Reflets {
        let [c1, c2, plan_nuit, plan_jour, fond_nuit, fond_jour] = match self {
            Self::Abib => [
                Couleur::hexa(0x6F_94_A8),
                Couleur::hexa(0xB9_C9_D2),
                Couleur::hexa(0x0D_1B_24),
                Couleur::hexa(0xEE_F2_F4),
                Couleur::hexa(0x14_25_30),
                Couleur::hexa(0xC6_D2_D8),
            ],
            Self::Huile => [
                Couleur::hexa(0x2F_D6_C8),
                Couleur::hexa(0xFF_9A_5C),
                Couleur::hexa(0x0B_11_13),
                Couleur::hexa(0xEE_F3_F2),
                Couleur::hexa(0x0D_15_17),
                Couleur::hexa(0xC9_D8_D6),
            ],
            Self::Nacre => [
                Couleur::hexa(0xE8_70_9F),
                Couleur::hexa(0x5B_9D_F0),
                Couleur::hexa(0x1D_1A_26),
                Couleur::hexa(0xF8_F4_F8),
                Couleur::hexa(0x2B_26_37),
                Couleur::hexa(0xE9_E2_EC),
            ],
            Self::Braise => [
                Couleur::hexa(0xFF_5A_36),
                Couleur::hexa(0xFF_B3_40),
                Couleur::hexa(0x1A_0F_0B),
                Couleur::hexa(0xFA_F1_EA),
                Couleur::hexa(0x24_11_0B),
                Couleur::hexa(0xEC_D3_C0),
            ],
            Self::Abysse => [
                Couleur::hexa(0x4D_7C_FF),
                Couleur::hexa(0x38_D0_E0),
                Couleur::hexa(0x09_10_22),
                Couleur::hexa(0xED_F2_FB),
                Couleur::hexa(0x0A_14_30),
                Couleur::hexa(0xC4_D3_EC),
            ],
            Self::Mercure => [
                Couleur::hexa(0xA9_C4_E6),
                Couleur::hexa(0xE2_E8_F2),
                Couleur::hexa(0x1A_1D_22),
                Couleur::hexa(0xEC_EE_F1),
                Couleur::hexa(0x3A_3F_47),
                Couleur::hexa(0xC9_CE_D5),
            ],
            Self::Sahel => [
                Couleur::hexa(0xE0_71_3A),
                Couleur::hexa(0x2F_9C_86),
                Couleur::hexa(0x20_17_11),
                Couleur::hexa(0xF8_F1_E4),
                Couleur::hexa(0x38_26_1A),
                Couleur::hexa(0xE4_D2_B4),
            ],
        };
        Reflets { c1, c2, plan_nuit, plan_jour, fond_nuit, fond_jour }
    }
}

/// La couleur de la personne. Le bleu et le rouge n'y sont pas : ils veulent déjà dire quelque chose (GOU-010).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Teinte {
    #[default]
    Soufre,
    Orange,
    Vert,
    Turquoise,
    Rose,
    Lilas,
    Zinc,
}

impl Teinte {
    pub const TOUTES: &[Self] =
        &[Self::Soufre, Self::Orange, Self::Vert, Self::Turquoise, Self::Rose, Self::Lilas, Self::Zinc];

    #[must_use]
    pub const fn nom(self) -> &'static str {
        match self {
            Self::Soufre => "soufre",
            Self::Orange => "orange",
            Self::Vert => "vert",
            Self::Turquoise => "turquoise",
            Self::Rose => "rose",
            Self::Lilas => "lilas",
            Self::Zinc => "zinc",
        }
    }

    #[must_use]
    pub fn nommee(nom: &str) -> Option<Self> {
        Self::TOUTES.iter().copied().find(|t| t.nom() == nom)
    }

    #[must_use]
    pub const fn couleur(self) -> Couleur {
        match self {
            Self::Soufre => Couleur::hexa(0xF5_C4_00),
            Self::Orange => Couleur::hexa(0xFF_8A_3C),
            Self::Vert => Couleur::hexa(0x3F_D0_8F),
            Self::Turquoise => Couleur::hexa(0x33_CF_D6),
            Self::Rose => Couleur::hexa(0xF5_8A_C0),
            Self::Lilas => Couleur::hexa(0xC9_B6_FF),
            Self::Zinc => Couleur::hexa(0xB4_C2_CB),
        }
    }
}
