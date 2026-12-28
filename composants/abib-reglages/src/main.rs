// SPDX-License-Identifier: GPL-3.0-or-later
//! Les Réglages d'ABIB.
//!
//!     abib-reglages             ouvre la première rubrique
//!     abib-reglages versions    ouvre celle-là
//!     abib-reglages aide lenteur  cherche la cause d'une panne
//!     abib-reglages etranger FICHIER  dit ce qu'est un paquet fait pour un autre système
//!     abib-reglages ouvrir FICHIER  propose de quoi l'ouvrir, quand rien ne l'ouvre
//!     abib-reglages garder-par-defaut  note qui ouvre quoi, sans fenêtre
//!     abib-reglages mettre-a-jour-applications  le passage quotidien, sans fenêtre
//!     abib-reglages copier FICHIERS  copie, relit, et reprend après un arrêt
//!     abib-reglages imprimer FICHIER  l'aperçu d'un PDF ou d'une image, puis l'impression
//!     abib-reglages examiner-versions  dit une fois par semaine que des mises à jour sont retenues
//!     abib-reglages miniature COTE FICHIER IMAGE  pour Fichiers, dans le même bac
//!     abib-reglages miniatures [DOSSIER]  celles des images reçues, avant que le dossier s'ouvre
//!     abib-reglages decoder     un aperçu, dans son bac : une image entre, des points sortent
//!     abib-reglages accueil     le premier démarrage
//!     abib-reglages installer   l'installateur, sur la clé
//!     abib-reglages secours     quand plus rien ne démarre, sur la clé ou au menu de démarrage
//!     abib-reglages retour      propose la version d'avant, `retour-propose` dit s'il le faut (MAJ-S6)
//!     abib-reglages poser       pose les choix de l'accueil dans la session neuve
#![cfg_attr(
    test,
    allow(clippy::let_underscore_must_use, reason = "un essai range ses restes sans s'y arrêter")
)]
mod accord;
mod accueil;
mod aide;
mod apercu;
mod applis;
mod bluetooth;
mod catalogue;
mod chiffre;
mod cles;
mod communs;
mod comptes;
mod connexions;
mod copier;
mod copies;
mod ecran;
mod ecrans;
mod energie;
mod enligne;
mod entretien;
mod epreuve;
mod famille;
mod feuille;
mod flatpak;
mod greetd;
mod impression;
mod imprimer;
mod installateur;
mod ipp;
mod jeton;
mod machine;
mod materiel;
mod micrologiciels;
mod miniatures;
mod numeriser;
mod origine;
mod ouvrier;
mod ouvrir;
mod pays;
mod perte;
mod reglages;
mod reprise;
mod retour;
mod ron;
mod secours;
mod services;
mod son;
mod trousseau;
mod windows;

abib_textes::textes!("reglages");

/// La panne au journal, et la phrase que l'écran doit montrer.
fn perdu<E: std::fmt::Display>(etape: &'static str, cle: &'static str) -> impl Fn(E) -> &'static str {
    move |e| {
        eprintln!("{etape} : {e}");
        cle
    }
}

/// Un geste dont la panne ne change rien à l'écran : elle se lit au journal.
fn noter<T>(etape: &str, issue: Result<T, impl std::fmt::Display>) {
    if let Err(e) = issue {
        eprintln!("{etape} : {e}");
    }
}

fn main() -> abib_widgets::Resultat {
    match std::env::args().nth(1).as_deref() {
        Some("accueil") => abib_widgets::lancer::<accueil::Accueil>(),
        Some("installer") => abib_widgets::lancer::<installateur::Installateur>(),
        Some("accord-question") => abib_widgets::lancer::<accord::Accord>(),
        Some("accord") => {
            if let Err(e) = accord::servir() {
                eprintln!("portail : {e}");
                std::process::exit(1);
            }
            Ok(())
        }
        Some("epreuve") => {
            epreuve::servir();
            Ok(())
        }
        Some("retour") => abib_widgets::lancer::<retour::Retour>(),
        Some("retour-propose") => std::process::exit(i32::from(!retour::propose())),
        Some("secours") => abib_widgets::lancer::<secours::Secours>(),
        Some("mettre-a-jour-applications") => {
            applis::passer();
            Ok(())
        }
        Some("garder-par-defaut") => {
            ouvrir::garder();
            copier::proposer();
            Ok(())
        }
        Some("copier") => abib_widgets::lancer::<copier::Copier>(),
        Some("imprimer") => abib_widgets::lancer::<imprimer::Imprimer>(),
        Some("miniature") => {
            let bien = miniatures::une().is_some();
            std::process::exit(i32::from(!bien));
        }
        Some("miniatures") => {
            miniatures::toutes();
            Ok(())
        }
        Some("decoder") => {
            // Sans un mot : l'appelant dit qu'il n'y a pas d'aperçu.
            let bien = apercu::decoder().is_ok();
            std::process::exit(i32::from(!bien));
        }
        Some("ouvrir") if std::env::args_os().nth(2).is_some_and(|f| ouvrir::donner(f.as_ref())) => Ok(()),
        Some("verifier-imprimante") => {
            impression::verifier();
            Ok(())
        }
        Some("famille-avis") => {
            famille::avertir();
            Ok(())
        }
        Some("examiner-cles") => {
            cles::examiner();
            Ok(())
        }
        Some("examiner-materiel") => {
            materiel::examiner();
            Ok(())
        }
        Some("examiner-versions") => {
            services::dire_retenue();
            Ok(())
        }
        Some("examiner-disque") => {
            entretien::examiner();
            Ok(())
        }
        Some("corbeille") => {
            cles::vider_les_anciens();
            Ok(())
        }
        Some("poser") => {
            accueil::poser();
            Ok(())
        }
        Some("essai-rate" | "essai-tombe") => abib_widgets::lancer::<perte::EssaiRate>(),
        Some("perte") => abib_widgets::lancer::<perte::Perte>(),
        Some("dire-barre-arretee") => {
            let dit = services::dire_barre_arretee();
            std::process::exit(i32::from(!dit));
        }
        Some("dire-rien-a-verrouiller") => {
            std::process::exit(i32::from(!services::dire_rien_a_verrouiller()));
        }
        Some("pays") => {
            pays::preparer();
            Ok(())
        }
        _ => abib_widgets::lancer::<reglages::Reglages>(),
    }
}
