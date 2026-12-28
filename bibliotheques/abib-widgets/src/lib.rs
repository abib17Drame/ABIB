// SPDX-License-Identifier: MPL-2.0
//! Une fenêtre d'ABIB se décrit en pièces. Le dessin, le clavier, le lecteur d'écran et le mouvement
//! se déduisent de la même description : ce qui se voit se lit et s'atteint toujours.
#![cfg_attr(
    test,
    allow(clippy::let_underscore_must_use, reason = "un essai range ses restes sans s'y arrêter")
)]
mod acces;
mod decor;
pub mod dessin;
pub mod fenetre;
pub mod page;
mod peinture;
pub mod rendu;
mod silence;

pub use cosmic::iced::Result as Resultat;
pub use fenetre::sans_accents;
pub use fenetre::{Apparence, Dire, Fenetre, Geste, Suite, lancer};
pub use page::{Controle, Ligne, Page, Points, Rubrique};

abib_textes::textes!("fenetres");

/// Existe tant que l'écran est filmé, partagé ou pris en image. La Barre le pose et l'ôte (AUD-010).
#[must_use]
pub fn regard() -> Option<std::path::PathBuf> {
    std::env::var_os("XDG_RUNTIME_DIR").map(|d| std::path::PathBuf::from(d).join("abib-ecran-regarde"))
}

/// Une page qui montre un secret le demande ici, et ne le montre pas si c'est vrai. Elle est alors
/// reconstruite dès que la réponse change.
#[must_use]
pub fn regarde() -> bool {
    fenetre::SURVEILLE.store(true, std::sync::atomic::Ordering::Relaxed);
    regard().is_some_and(|marque| marque.exists())
}

/// Une icône d'ABIB, dans le programme.
#[macro_export]
macro_rules! icone {
    ($nom:literal) => {
        include_bytes!(concat!("../../../design/icones/", $nom, ".svg")).as_slice()
    };
}
