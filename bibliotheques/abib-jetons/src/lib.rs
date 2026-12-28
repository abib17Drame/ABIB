// SPDX-License-Identifier: MPL-2.0
//! Les valeurs visuelles d'ABIB, et rien d'autre.
//!
//! `specs/03-design/jetons.md`, corrigé par l'ADR-016, est la source : `tests/spec.rs` échoue au moindre écart.
//! Une [`Couleur`] n'a pas de constructeur public (JET-001) :
//!
//! ```compile_fail
//! let violet = abib_jetons::Couleur { r: 120, v: 60, b: 220 };
//! ```
//!
//! ```compile_fail
//! let violet = abib_jetons::Couleur::hexa(0x78_3C_DC);
//! ```
#![cfg_attr(
    test,
    allow(clippy::let_underscore_must_use, reason = "un essai range ses restes sans s'y arrêter")
)]

mod couleurs;
mod matieres;
mod mesures;
mod typographie;

pub use couleurs::{Ambiance, Contraste, Couleur, Palette, palette};
pub use matieres::{Matiere, Reflets, Teinte};
pub use mesures::{
    Duree, ECART_GOUTTE, Espace, Filet, Hachures, Pointage, Rayon, Ressort, hauteur_barre, hauteur_controle,
};
pub use typographie::{EchelleTexte, Famille, Style, StyleTexte};
