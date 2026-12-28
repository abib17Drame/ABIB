// SPDX-License-Identifier: GPL-3.0-or-later
//! La matière d'ABIB, une seule pour toutes les surfaces (GOU-003).
//!
//! La forme est un champ de distances : une bande posée au bord de l'écran, et une goutte qui en sort. Leur union douce
//! fait le pont entre les deux. Le processeur la peint, donc elle est la même avec et sans carte graphique (GOU-004).
//! Le milieu est un aplat : la matière ne brille que sur ses bords (GOU-024).
#![cfg_attr(
    test,
    allow(clippy::let_underscore_must_use, reason = "un essai range ses restes sans s'y arrêter")
)]
mod forme;
mod lumiere;
mod peinture;

pub use forme::{Goutte, Scene};
pub use lumiere::Lumiere;
pub use peinture::{Fond, Habit, LISERE, OMBRE, Zone, peindre};
