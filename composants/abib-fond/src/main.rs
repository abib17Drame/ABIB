// SPDX-License-Identifier: GPL-3.0-or-later
//! Le fond d'écran vivant (GOU-020, GOU-022, GOU-023, ADR-085).
//!
//! Les images viennent de Blender, calculées à l'avance. Ce programme les assemble quand une pièce bouge, et dort sinon.
//! Un fond choisi par la personne reste à `cosmic-bg`, lancé d'ici.
#![cfg_attr(
    test,
    allow(clippy::let_underscore_must_use, reason = "un essai range ses restes sans s'y arrêter")
)]
mod atelier;
mod couches;
mod guet;
mod monde;
mod reglages;
mod scene;

/// Le journal de la session. Un fond qui ne peut rien écrire ne s'arrête pas pour autant.
fn journal(mot: &str) {
    use std::io::Write as _;
    drop(writeln!(std::io::stderr(), "abib-fond : {mot}"));
}

fn main() -> std::process::ExitCode {
    match monde::vivre() {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(e) => {
            journal(&e.to_string());
            std::process::ExitCode::FAILURE
        }
    }
}
