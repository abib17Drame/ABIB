// SPDX-License-Identifier: GPL-3.0-or-later
//! La Barre et ses volets, sur un compositeur COSMIC non modifié.
//!
//!     abib-barre             affiche la Barre
//!     abib-barre basculer    ouvre ou ferme la Recherche de la Barre en marche
mod acces;
mod affichage;
mod barre;
mod calcul;
mod captures;
mod carte;
mod clavier;
mod copies;
mod dessin;
mod etats;
mod expliquer;
mod fenetres;
mod feuille;
mod fichiers;
mod fin;
mod menu;
mod pages;
mod prise;
mod services;
mod signal;
mod systeme;
mod textes;
mod tiroir;
mod trouve;
mod volets;
mod zoneur;

fn main() -> cosmic::iced::Result {
    if let Some(ordre) = std::env::args().nth(1) {
        if let Err(erreur) = signal::envoyer(&ordre) {
            eprintln!("La Barre ne répond pas : {erreur}");
            std::process::exit(1);
        }
        return Ok(());
    }
    abib_widgets::rendu::choisir();
    affichage::lancer()
}
