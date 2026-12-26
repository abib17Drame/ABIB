// SPDX-License-Identifier: GPL-3.0-or-later
//! Épreuve F2 : une Barre et une Recherche ABIB sur un compositeur COSMIC non modifié.
//!
//!     epreuve-f2             affiche la Barre
//!     epreuve-f2 basculer    ouvre ou ferme la Recherche de la Barre en marche
mod acces;
mod affichage;
mod barre;
mod dessin;
mod etats;
mod fenetres;
mod signal;

fn main() -> cosmic::iced::Result {
    if let Some(ordre) = std::env::args().nth(1) {
        if let Err(erreur) = signal::envoyer(&ordre) {
            eprintln!("La Barre ne répond pas : {erreur}");
            std::process::exit(1);
        }
        return Ok(());
    }
    affichage::lancer()
}
