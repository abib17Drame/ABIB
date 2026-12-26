// SPDX-License-Identifier: GPL-3.0-or-later
//! Les Réglages d'ABIB.
//!
//!     abib-reglages             ouvre la première rubrique
//!     abib-reglages versions    ouvre celle-là
mod catalogue;
mod ecran;
mod machine;
mod ouvrier;
mod reglages;
mod ron;
mod services;

abib_textes::textes!("reglages");

fn main() -> abib_widgets::Resultat {
    abib_widgets::lancer::<reglages::Reglages>()
}
