// SPDX-License-Identifier: MPL-2.0

/// Une couleur opaque de la table. L'opacité partielle n'existe pas (JET-003).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Couleur {
    r: u8,
    v: u8,
    b: u8,
}

impl Couleur {
    const fn hexa(valeur: u32) -> Self {
        let [_, r, v, b] = valeur.to_be_bytes();
        Self { r, v, b }
    }

    /// Rouge, vert, bleu et opacité, de 0 à 1 : la forme que lisent les moteurs graphiques.
    #[must_use]
    pub fn rvba(self, opacite: f32) -> [f32; 4] {
        let [r, v, b] = self.rvb().map(|c| f32::from(c) / 255.0);
        [r, v, b, opacite.clamp(0.0, 1.0)]
    }

    /// Composantes sRVB, pour les remettre à la bibliothèque graphique.
    #[must_use]
    pub const fn rvb(self) -> [u8; 3] {
        [self.r, self.v, self.b]
    }

    /// Rapport de contraste WCAG 2.2, de 1 à 21.
    #[must_use]
    pub fn contraste(self, autre: Self) -> f64 {
        let (a, b) = (self.luminance(), autre.luminance());
        (a.max(b) + 0.05) / (a.min(b) + 0.05)
    }

    fn luminance(self) -> f64 {
        0.2126 * lineaire(self.r) + 0.7152 * lineaire(self.v) + 0.0722 * lineaire(self.b)
    }
}

fn lineaire(composante: u8) -> f64 {
    let c = f64::from(composante) / 255.0;
    if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Ambiance {
    #[default]
    Jour,
    Nuit,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Contraste {
    #[default]
    Normal,
    Eleve,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Palette {
    pub fond: Couleur,
    pub fond_forme: Couleur,
    pub plan: Couleur,
    pub champ: Couleur,
    pub encre: Couleur,
    pub encre_2: Couleur,
    pub trait_: Couleur,
    /// Où suis-je ? Jamais seul : aplat avec texte `sur_ici`, ou anneau doublé d'un filet `encre`.
    pub ici: Couleur,
    /// Ce qui quitte la machine ou capte (JET-002). Jamais un bouton principal.
    pub sort: Couleur,
    pub irreversible: Couleur,
    pub barre: Couleur,
    pub barre_texte: Couleur,
    pub barre_sort: Couleur,
    pub barre_forme: Couleur,
    pub sur_ici: Couleur,
}

impl Palette {
    /// Les mêmes rôles sur la laque de la Barre : la colonne des fenêtres, un volet.
    #[must_use]
    pub const fn sur_laque(&self) -> Self {
        Self {
            plan: self.barre,
            champ: self.barre_forme,
            encre: self.barre_texte,
            encre_2: self.barre_texte,
            // La laque est sombre de jour comme de nuit : les rôles de la nuit s'y lisent.
            irreversible: NUIT.irreversible,
            sort: NUIT.sort,
            ..*self
        }
    }
}

const ENCRE_JOUR: Couleur = Couleur::hexa(0x0C_18_20);
const ENCRE_NUIT: Couleur = Couleur::hexa(0xF0_F5_F7);

const JOUR: Palette = Palette {
    fond: Couleur::hexa(0xCB_D5_DA),
    fond_forme: Couleur::hexa(0xBE_CA_CF),
    plan: Couleur::hexa(0xF6_F9_FA),
    champ: Couleur::hexa(0xFF_FF_FF),
    encre: ENCRE_JOUR,
    encre_2: Couleur::hexa(0x4C_5D_67),
    trait_: Couleur::hexa(0x5C_6D_77),
    ici: Couleur::hexa(0xFF_C8_00),
    sort: Couleur::hexa(0x1F_66_E5),
    irreversible: Couleur::hexa(0xB3_12_1D),
    barre: Couleur::hexa(0x0C_15_1C),
    barre_texte: Couleur::hexa(0xF2_F6_F8),
    barre_sort: Couleur::hexa(0x7D_B0_FF),
    barre_forme: Couleur::hexa(0x1B_2D_39),
    sur_ici: Couleur::hexa(0x14_13_0A),
};

const NUIT: Palette = Palette {
    fond: Couleur::hexa(0x0A_12_17),
    fond_forme: Couleur::hexa(0x10_1B_22),
    plan: Couleur::hexa(0x16_21_2A),
    champ: Couleur::hexa(0x10_1A_22),
    encre: ENCRE_NUIT,
    encre_2: Couleur::hexa(0xA9_BA_C5),
    trait_: Couleur::hexa(0x66_7A_87),
    sort: Couleur::hexa(0x7D_B0_FF),
    irreversible: Couleur::hexa(0xFF_8A_84),
    ..JOUR
};

const JOUR_ELEVE: Palette = Palette {
    encre_2: Couleur::hexa(0x2F_3E_48),
    sort: Couleur::hexa(0x07_32_7F),
    irreversible: Couleur::hexa(0x7D_0B_13),
    trait_: ENCRE_JOUR,
    ..JOUR
};

const NUIT_ELEVE: Palette = Palette {
    encre_2: Couleur::hexa(0xC3_D0_D8),
    sort: Couleur::hexa(0xA9_CB_FF),
    irreversible: Couleur::hexa(0xFF_B3_AF),
    trait_: ENCRE_NUIT,
    ..NUIT
};

#[must_use]
pub const fn palette(ambiance: Ambiance, contraste: Contraste) -> &'static Palette {
    match (ambiance, contraste) {
        (Ambiance::Jour, Contraste::Normal) => &JOUR,
        (Ambiance::Nuit, Contraste::Normal) => &NUIT,
        (Ambiance::Jour, Contraste::Eleve) => &JOUR_ELEVE,
        (Ambiance::Nuit, Contraste::Eleve) => &NUIT_ELEVE,
    }
}
