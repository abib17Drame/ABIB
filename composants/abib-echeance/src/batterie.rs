// SPDX-License-Identifier: GPL-3.0-or-later
//! La fin de la batterie : prévenir, laisser le temps d'enregistrer, éteindre proprement (ENE-004).
use std::io::Write;
use std::os::unix::net::UnixStream;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use abib_machine::Outil;

abib_textes::textes!("batterie");

/// Assez loin de 3 % pour ne pas hésiter autour du seuil.
const REPRIS: u8 = 8;
const COMPTE: Duration = Duration::from_secs(60);
/// Ce que la Barre laisse aux applications pour se fermer.
const LAISSEES: Duration = Duration::from_secs(10);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Acte {
    /// À 10 %.
    Bas,
    /// À 5 % : le travail non enregistré sera perdu (ENE-011).
    Tresbas,
    /// À 3 %, puis à mi-chemin : secondes avant l'extinction.
    Compte(u64),
    /// Le secteur est revenu pendant le compte.
    Sauve,
    /// La réserve est remontée sans le secteur.
    Remontee,
    Eteindre,
}

/// Ce qui a déjà été dit depuis le dernier branchement.
#[derive(Debug, Default)]
pub(crate) struct Garde {
    dit: u8,
    compte: Option<Instant>,
    rappele: bool,
}

impl Garde {
    pub(crate) fn pas(&mut self, part: u8, secteur: bool, maintenant: Instant) -> Option<Acte> {
        if secteur {
            let comptait = self.compte.is_some();
            *self = Self::default();
            return comptait.then_some(Acte::Sauve);
        }
        // Une seconde batterie prend le relais, ou la première mesure était fausse : rien ne presse plus.
        if self.compte.is_some() && part >= REPRIS {
            *self = Self { dit: 1, ..Self::default() };
            return Some(Acte::Remontee);
        }
        if let Some(debut) = self.compte {
            let passe = maintenant.saturating_duration_since(debut);
            if passe >= COMPTE {
                return Some(Acte::Eteindre);
            }
            if passe >= COMPTE / 2 && !self.rappele {
                self.rappele = true;
                return Some(Acte::Compte(30));
            }
            return None;
        }
        let palier = match part {
            0..=3 => 3,
            4..=5 => 2,
            6..=10 => 1,
            _ => 0,
        };
        if palier <= self.dit {
            return None;
        }
        self.dit = palier;
        match palier {
            3 => {
                self.compte = Some(maintenant);
                Some(Acte::Compte(COMPTE.as_secs()))
            }
            2 => Some(Acte::Tresbas),
            _ => Some(Acte::Bas),
        }
    }

    fn attente(&self) -> Duration {
        match (self.compte.is_some(), self.dit) {
            (true, _) => Duration::from_secs(1),
            (_, 0) => Duration::from_secs(60),
            _ => Duration::from_secs(20),
        }
    }
}

/// Un avis remplace le précédent : la batterie n'en laisse qu'un.
fn aviser(bus: &zbus::Connection, avant: u32, titre: &str, texte: &str, grave: bool) -> u32 {
    crate::avis(bus, avant, "battery-caution", titre, texte, grave).unwrap_or(avant)
}

/// ENE-006 : « Charger à 100 % cette fois » vaut jusqu'au prochain débranchement.
fn une_fois() -> Option<PathBuf> {
    std::env::var_os("XDG_RUNTIME_DIR").map(|d| PathBuf::from(d).join("abib-charge-une-fois"))
}

fn remettre_la_limite() {
    let Some(marque) = une_fois() else { return };
    let Ok(objet) = std::fs::read_to_string(&marque) else { return };
    let ordre = ["call", "org.freedesktop.UPower", objet.trim(), "org.freedesktop.UPower.Device"];
    if Outil::Busctl.faire(&[&ordre[..], &["EnableChargeThreshold", "b", "true"]].concat()).is_ok() {
        let _ = std::fs::remove_file(marque);
    }
}

/// La Barre prie chaque application de se fermer. Faux : elle n'est pas là, et rien n'est à attendre.
fn dire_a_la_barre(ordre: &[u8]) -> bool {
    let Some(dossier) = std::env::var_os("XDG_RUNTIME_DIR") else { return false };
    UnixStream::connect(PathBuf::from(dossier).join("abib-barre.sock"))
        .and_then(|mut prise| prise.write_all(ordre))
        .is_ok()
}

/// L'avis promet que brancher annule : cela reste vrai pendant que les fenêtres se ferment (ENE-S2).
fn revenu(delai: Duration, secteur: impl Fn() -> bool, dormir: impl Fn(Duration)) -> bool {
    (0..delai.as_secs()).any(|_| {
        dormir(Duration::from_secs(1));
        secteur()
    })
}

#[allow(clippy::print_stderr, reason = "journald recueille l'erreur standard")]
pub(crate) fn garder(bus: &zbus::Connection) {
    let (mut garde, mut avis) = (Garde::default(), 0);
    let t = textes();
    let mut vue = false;
    loop {
        let ici = abib_machine::batteries();
        // Une machine de bureau n'a rien à surveiller. Une batterie déjà vue peut se taire un moment, puis revenir.
        if ici.nombre == 0 && !vue {
            return;
        }
        vue = true;
        let Some(part) = ici.part else {
            std::thread::sleep(garde.attente());
            continue;
        };
        let secteur = abib_machine::secteur();
        if !secteur {
            remettre_la_limite();
        }
        match garde.pas(part, secteur, Instant::now()) {
            Some(Acte::Bas) => {
                let texte = t.dire("bas-dit", &[("n", u32::from(part).into())]);
                avis = aviser(bus, avis, &t.dire("bas", &[]), &texte, false);
            }
            Some(Acte::Tresbas) => {
                avis = aviser(bus, avis, &t.dire("tres-bas", &[]), &t.dire("tres-bas-dit", &[]), true);
            }
            Some(Acte::Compte(n)) => {
                let titre = t.dire("compte", &[("n", u32::try_from(n).unwrap_or(0).into())]);
                avis = aviser(bus, avis, &titre, &t.dire("compte-dit", &[]), true);
            }
            Some(Acte::Sauve) => {
                avis = aviser(bus, avis, &t.dire("sauve", &[]), &t.dire("sauve-dit", &[]), false);
            }
            Some(Acte::Remontee) => {
                let texte = t.dire("remontee-dit", &[("n", u32::from(part).into())]);
                avis = aviser(bus, avis, &t.dire("sauve", &[]), &texte, false);
            }
            Some(Acte::Eteindre) => {
                eprintln!("batterie à {part} % : extinction");
                if dire_a_la_barre(b"batterie-vide\n") {
                    // La Barre éteint dès que tout est fermé. Au-delà, personne n'est attendu (SES-007).
                    if revenu(LAISSEES, abib_machine::secteur, std::thread::sleep) {
                        dire_a_la_barre(b"batterie-revenue\n");
                        garde = Garde::default();
                        continue;
                    }
                }
                if let Err(e) = Outil::Systemctl.faire(&["poweroff", "--ignore-inhibitors"]) {
                    eprintln!("extinction : {e}");
                }
                std::thread::sleep(Duration::from_secs(30));
            }
            None => {}
        }
        std::thread::sleep(garde.attente());
    }
}

#[cfg(test)]
mod essais {
    use super::*;

    #[test]
    fn brancher_pendant_la_fermeture_annule_encore() {
        let secondes = std::cell::Cell::new(0);
        let dormir = |_| secondes.set(secondes.get() + 1);
        assert!(revenu(LAISSEES, || secondes.get() == 4, dormir));
        assert_eq!(secondes.get(), 4);
        secondes.set(0);
        assert!(!revenu(LAISSEES, || false, dormir));
        assert_eq!(secondes.get(), LAISSEES.as_secs());
    }

    #[test]
    fn ene_s2_le_secteur_annule_l_extinction() {
        let (mut g, t0) = (Garde::default(), Instant::now());
        let s = Duration::from_secs;
        assert_eq!(g.pas(11, false, t0), None);
        assert_eq!(g.pas(10, false, t0), Some(Acte::Bas));
        assert_eq!(g.pas(9, false, t0), None, "une seule fois");
        assert_eq!(g.pas(5, false, t0), Some(Acte::Tresbas));
        assert_eq!(g.pas(3, false, t0), Some(Acte::Compte(60)));
        assert_eq!(g.pas(3, false, t0 + s(31)), Some(Acte::Compte(30)));
        assert_eq!(g.pas(3, true, t0 + s(59)), Some(Acte::Sauve));
        assert_eq!(g.pas(3, false, t0 + s(61)), Some(Acte::Compte(60)), "débranché encore : tout le compte");
        assert_eq!(g.pas(2, false, t0 + s(121)), Some(Acte::Eteindre));
    }

    #[test]
    fn ene_004_une_reserve_revenue_annule_le_compte() {
        let (mut g, t0) = (Garde::default(), Instant::now());
        let s = Duration::from_secs;
        assert_eq!(g.pas(2, false, t0), Some(Acte::Compte(60)));
        assert_eq!(g.pas(5, false, t0 + s(20)), None, "une mesure qui hésite ne suffit pas");
        assert_eq!(g.pas(85, false, t0 + s(25)), Some(Acte::Remontee));
        assert_eq!(g.pas(85, false, t0 + s(90)), None);
        assert_eq!(g.pas(3, false, t0 + s(100)), Some(Acte::Compte(60)), "et la garde veille encore");
    }

    #[test]
    fn un_reveil_a_deux_pour_cent_laisse_la_minute_entiere() {
        let mut g = Garde::default();
        assert_eq!(g.pas(2, false, Instant::now()), Some(Acte::Compte(60)));
    }
}
