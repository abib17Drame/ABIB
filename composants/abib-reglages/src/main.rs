// SPDX-License-Identifier: GPL-3.0-or-later
//! Les Réglages d'ABIB.
//!
//!     abib-reglages             ouvre la première rubrique
//!     abib-reglages versions    ouvre celle-là
//!     abib-reglages aide lenteur  cherche la cause d'une panne
//!     abib-reglages accueil     le premier démarrage
//!     abib-reglages installer   l'installateur, sur la clé
//!     abib-reglages poser       pose les choix de l'accueil dans la session neuve
mod accueil;
mod aide;
mod catalogue;
mod communs;
mod copies;
mod ecran;
mod greetd;
mod installateur;
mod machine;
mod ouvrier;
mod reglages;
mod ron;
mod services;

abib_textes::textes!("reglages");

fn main() -> abib_widgets::Resultat {
    match std::env::args().nth(1).as_deref() {
        Some("accueil") => abib_widgets::lancer::<accueil::Accueil>(),
        Some("installer") => abib_widgets::lancer::<installateur::Installateur>(),
        Some("poser") => {
            accueil::poser();
            Ok(())
        }
        _ => abib_widgets::lancer::<reglages::Reglages>(),
    }
}
