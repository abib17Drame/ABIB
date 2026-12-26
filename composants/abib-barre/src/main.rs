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
mod clavier;
mod dessin;
mod etats;
mod fenetres;
mod feuille;
mod fichiers;
mod menu;
mod pages;
mod services;
mod signal;
mod systeme;
mod textes;
mod tiroir;
mod trouve;
mod volets;

use std::os::unix::process::CommandExt;

fn main() -> cosmic::iced::Result {
    if let Some(ordre) = std::env::args().nth(1) {
        if let Err(erreur) = signal::envoyer(&ordre) {
            eprintln!("La Barre ne répond pas : {erreur}");
            std::process::exit(1);
        }
        return Ok(());
    }
    // Sans puce graphique, un pilote Vulkan logiciel coûte 200 Mo pour la même image. Le rendu au processeur en prend 35.
    if std::env::var_os("ICED_BACKEND").is_none()
        && !puce_graphique()
        && let Ok(moi) = std::env::current_exe()
    {
        let erreur = std::process::Command::new("/usr/bin/env").arg("ICED_BACKEND=tiny-skia").arg(moi).exec();
        eprintln!("Rendu au processeur refusé, on continue : {erreur}");
    }
    affichage::lancer()
}

/// Une vraie puce ouvre un nœud de rendu. Celui de `virtio_gpu` n'accélère rien sans aide de l'hôte.
fn puce_graphique() -> bool {
    std::fs::read_dir("/sys/class/drm").into_iter().flatten().flatten().any(|e| {
        let pilote = std::fs::read_link(e.path().join("device/driver")).unwrap_or_default();
        e.file_name().to_string_lossy().starts_with("renderD")
            && !matches!(pilote.file_name(), Some(n) if n == "virtio_gpu" || n == "vgem")
    })
}
