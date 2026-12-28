// SPDX-License-Identifier: MPL-2.0
//! Le mouvement d'ABIB : des ressorts, jamais des durées fixes (ADR-015).
//!
//! Chaque image est calculée par la solution exacte de l'équation du ressort amorti. Le résultat ne
//! dépend donc pas de la cadence, et changer de cible conserve la position et la vitesse.
//!
//! ```
//! use std::time::Duration;
//! use abib_jetons::Ressort;
//! use abib_mouvement::{Mobile, Mouvements};
//!
//! let mut tiroir = Mobile::pose(400.0, Ressort::Souple);
//! tiroir.viser(0.0, Mouvements::Vivants);
//! while !tiroir.au_repos() {
//!     tiroir.avancer(Duration::from_millis(16));
//! }
//! assert_eq!(tiroir.valeur(), 0.0);
//! ```
#![cfg_attr(
    test,
    allow(clippy::let_underscore_must_use, reason = "un essai range ses restes sans s'y arrêter")
)]

mod coulee;
mod mobile;

pub use coulee::Coulee;
pub use mobile::{Mobile, Mouvements, cascade};
