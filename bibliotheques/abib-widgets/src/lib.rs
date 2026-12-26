// SPDX-License-Identifier: MPL-2.0
//! Une fenêtre d'ABIB se décrit en pièces. Le dessin, le clavier, le lecteur d'écran et le mouvement
//! se déduisent de la même description : ce qui se voit se lit et s'atteint toujours.
mod acces;
mod decor;
pub mod dessin;
pub mod fenetre;
pub mod page;
mod peinture;
pub mod rendu;

pub use cosmic::iced::Result as Resultat;
pub use fenetre::{Apparence, Dire, Fenetre, Geste, Suite, lancer};
pub use page::{Controle, Ligne, Page, Points, Rubrique};

abib_textes::textes!("fenetres");

/// Une icône d'ABIB, dans le programme.
#[macro_export]
macro_rules! icone {
    ($nom:literal) => {
        include_bytes!(concat!("../../../design/icones/", $nom, ".svg")).as_slice()
    };
}
