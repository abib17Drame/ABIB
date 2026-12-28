// SPDX-License-Identifier: GPL-3.0-or-later
//! La Barre et ses volets, sur un compositeur COSMIC non modifié.
//!
//!     abib-barre             affiche la Barre
//!     abib-barre basculer    ouvre ou ferme la Recherche de la Barre en marche
#![cfg_attr(
    test,
    allow(clippy::let_underscore_must_use, reason = "un essai range ses restes sans s'y arrêter")
)]
mod acces;
mod affichage;
mod allure;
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
mod garde;
mod matiere;
mod menu;
mod pages;
mod pouls;
mod presse;
mod prise;
mod services;
mod signal;
mod systeme;
mod textes;
mod tiroir;
mod trouve;
mod volets;
mod zoneur;

/// La Barre est arrêtée : la touche Super et la sortie de session restent utilisables (SES-002, ARC-005).
fn relayer(ordre: &str) {
    use std::os::unix::process::CommandExt;
    let mut remplacant = match ordre {
        "basculer" => std::process::Command::new("/usr/bin/cosmic-launcher"),
        "arret" => std::process::Command::new("/usr/bin/cosmic-osd"),
        _ => return,
    };
    if ordre == "arret" {
        remplacant.arg("shutdown");
    }
    eprintln!("{}", remplacant.exec());
}

fn main() -> cosmic::iced::Result {
    if let Some(ordre) = std::env::args().nth(1) {
        if let Err(erreur) = signal::envoyer(&ordre) {
            eprintln!("La Barre ne répond pas : {erreur}");
            relayer(&ordre);
            std::process::exit(1);
        }
        return Ok(());
    }
    abib_widgets::rendu::choisir();
    affichage::lancer()
}
