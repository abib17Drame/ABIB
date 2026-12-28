// SPDX-License-Identifier: MPL-2.0
//! Ce que l'installateur et le Secours savent des disques. Cette bibliothèque lit et décide, elle n'écrit rien.
#![cfg_attr(
    test,
    allow(clippy::let_underscore_must_use, reason = "un essai range ses restes sans s'y arrêter")
)]
mod dessous;
pub use dessous::{Illisible, partition_chiffree};
mod choix;
mod disque;
mod examen;
pub mod machine;
mod ntfs;
mod phrase;
pub mod secours;

pub use choix::{Choix, Mode, Refus};
pub use disque::{COFFRE, Contenu, DISQUE_MIN, Disque, INACHEVE, PLACE_MIN, Reprise, lire};
pub use examen::{Examen, examiner, mourant};
pub use phrase::{PHRASE_MIN, cle_de_secours, cle_formee, phrase, phrase_courte, signe_perdu};
