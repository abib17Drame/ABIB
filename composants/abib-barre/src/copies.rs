// SPDX-License-Identifier: GPL-3.0-or-later
//! L'historique du presse-papiers, éteint d'origine (SAI-010, ADR-053).
//!
//! En mémoire seulement : rien ne touche le disque, et le verrouillage l'efface.
use std::collections::VecDeque;
use std::io::Write;
use std::process::Stdio;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::thread::JoinHandle;

use tokio::sync::mpsc::UnboundedSender;

use crate::systeme::{Outil, preference};

const REGLAGE: &str = "abib/historique-presse-papiers";
const GARDEES: usize = 20;

/// Une copie, et le tour de guet qui l'a vue. Un verrouillage change de tour : ce qui attendait dans la file est périmé.
pub type Vue = (u64, String);

/// Ce que le guet, dans son fil, sait de nous. Zéro : ne lis rien.
type Tour = Arc<AtomicU64>;

#[derive(Default)]
pub struct Copies {
    /// La plus récente d'abord. Le numéro ne ressert jamais.
    liste: VecDeque<(u32, String)>,
    prochain: u32,
    guet: Option<Guet>,
    /// Le tour en cours, et le dernier donné.
    tour: Tour,
    dernier: u64,
    /// Le verrouillage nous prévient.
    permises: bool,
    /// La session est verrouillée : ni lecture, ni mémoire.
    fermees: bool,
}

struct Guet {
    fil: JoinHandle<()>,
    reste: Arc<AtomicBool>,
}

impl Copies {
    pub fn active() -> bool {
        preference(REGLAGE).is_some_and(|t| t.trim() == "true")
    }

    pub fn permettre(&mut self, oui: bool) {
        self.permises = oui;
    }

    pub fn guette(&self) -> bool {
        self.guet.is_some()
    }

    /// Suit le réglage. Éteint, l'historique s'efface aussi.
    pub fn suivre_le_reglage(&mut self, dire: &UnboundedSender<Vue>) {
        self.accorder(Self::active(), |tour, reste| guetter(dire.clone(), tour, reste));
    }

    fn accorder(&mut self, voulues: bool, lancer: impl FnOnce(Tour, Arc<AtomicBool>) -> JoinHandle<()>) {
        if !self.permises || !voulues {
            self.arreter();
            self.vider();
            return;
        }
        // Le guet tombé se relance.
        if self.guet.as_ref().is_some_and(|g| g.fil.is_finished()) {
            self.arreter();
        }
        if self.guet.is_none() {
            let reste = Arc::new(AtomicBool::new(true));
            self.guet = Some(Guet { fil: lancer(Arc::clone(&self.tour), Arc::clone(&reste)), reste });
        }
        self.tourner();
    }

    /// Ouvre un tour s'il n'y en a pas, et s'il le faut.
    fn tourner(&mut self) {
        if !self.fermees && self.guet.is_some() && self.tour.load(Ordering::Acquire) == 0 {
            self.dernier = self.dernier.saturating_add(1);
            self.tour.store(self.dernier, Ordering::Release);
        }
    }

    /// Son fil dort dans le bureau : il s'en va au prochain bruit, sans rien lire.
    fn arreter(&mut self) {
        self.tour.store(0, Ordering::Release);
        if let Some(guet) = self.guet.take() {
            guet.reste.store(false, Ordering::Release);
        }
    }

    /// La session se verrouille : tout s'oublie, et rien n'entre avant `rouvrir`, pas même une copie déjà en route.
    pub fn fermer(&mut self) {
        self.fermees = true;
        self.tour.store(0, Ordering::Release);
        self.vider();
    }

    pub fn rouvrir(&mut self) {
        self.fermees = false;
        self.tourner();
    }

    pub fn fermees(&self) -> bool {
        self.fermees
    }

    /// Une copie de ce tour-ci. Les autres sont périmées.
    pub fn arriver(&mut self, (tour, texte): &Vue) {
        if *tour != 0 && *tour == self.tour.load(Ordering::Acquire) {
            self.recevoir(texte);
        }
    }

    /// Une copie déjà là remonte au lieu de se répéter.
    pub fn recevoir(&mut self, ligne: &str) {
        let texte = ligne.replace('\u{b}', "\n");
        if texte.trim().is_empty() || self.guet.is_none() {
            return;
        }
        self.liste.retain(|(_, t)| *t != texte);
        self.prochain = self.prochain.wrapping_add(1);
        self.liste.push_front((self.prochain, texte));
        self.liste.truncate(GARDEES);
    }

    pub fn vider(&mut self) {
        self.liste.clear();
    }

    pub fn oublier(&mut self, numero: u32) {
        self.liste.retain(|(n, _)| *n != numero);
    }

    /// Chaque copie, en une ligne.
    pub fn lignes(&self) -> impl Iterator<Item = (u32, String)> {
        self.liste.iter().map(|(n, t)| (*n, t.split_whitespace().collect::<Vec<_>>().join(" ")))
    }

    pub fn texte(&self, numero: u32) -> Option<String> {
        self.liste.iter().find(|(n, _)| *n == numero).map(|(_, t)| t.clone())
    }
}

/// Remet une copie dans le presse-papiers. Bloque le temps que `wl-copy` la tienne.
pub fn reprendre(texte: &str) -> std::io::Result<()> {
    let mut commande = Outil::WlCopy.commande();
    let mut enfant = commande.args(["--type", "text/plain;charset=utf-8"]).stdin(Stdio::piped()).spawn()?;
    if let Some(mut entree) = enfant.stdin.take() {
        entree.write_all(texte.as_bytes())?;
    }
    // Il rend la main dès qu'il tient le presse-papiers, et reste derrière.
    enfant.wait().map(drop)
}

impl Drop for Copies {
    fn drop(&mut self) {
        self.arreter();
    }
}

fn guetter(dire: UnboundedSender<Vue>, tour: Tour, reste: Arc<AtomicBool>) -> JoinHandle<()> {
    std::thread::spawn(move || {
        let ici = Arc::clone(&reste);
        // Le tour se lit avant la copie : verrouillée pendant la lecture, elle arrive périmée.
        let mut quand = 0;
        let recevoir = move |copie: Option<String>| match copie {
            None => {
                quand = tour.load(Ordering::Acquire);
                quand != 0
            }
            Some(texte) => dire.send((quand, texte)).is_ok(),
        };
        if let Err(erreur) = crate::presse::guetter(recevoir, || reste.load(Ordering::Acquire)) {
            eprintln!("copies : {erreur}");
        }
        ici.store(false, Ordering::Release);
    })
}

#[cfg(test)]
mod essais {
    use super::*;

    #[test]
    fn sai_s4_vingt_copies_sans_doublon_et_rien_apres_le_verrou() {
        let mut c = Copies::default();
        c.guet = Some(Guet { fil: std::thread::spawn(|| ()), reste: Arc::default() });
        for i in 0..30 {
            c.recevoir(&format!("copie {i}"));
        }
        c.recevoir("copie 25");
        c.recevoir("deux\u{b}lignes");
        c.recevoir("  \u{b} ");
        let lignes: Vec<_> = c.lignes().map(|(_, t)| t).collect();
        assert_eq!(lignes.len(), GARDEES);
        assert_eq!(lignes[..3], ["deux lignes", "copie 25", "copie 29"]);
        c.vider();
        assert_eq!(c.lignes().count(), 0);
    }

    #[test]
    fn sai_010_rien_n_entre_pendant_le_verrou() {
        let mut c = Copies::default();
        c.permettre(true);
        c.accorder(true, |_, _| std::thread::spawn(std::thread::park));
        let vue = |c: &Copies, t: &str| (c.tour.load(Ordering::Acquire), t.to_owned());
        c.arriver(&vue(&c, "avant"));
        assert_eq!(c.lignes().count(), 1);
        // Vue avant le verrou, livrée après : elle est périmée, même une fois la session rouverte.
        let en_route = vue(&c, "secret");
        c.fermer();
        c.arriver(&en_route);
        c.arriver(&vue(&c, "derrière le verrou"));
        c.accorder(true, |_, _| unreachable!("le guet tient toujours"));
        assert_eq!((c.lignes().count(), c.tour.load(Ordering::Acquire)), (0, 0));
        c.rouvrir();
        c.arriver(&en_route);
        assert_eq!(c.lignes().count(), 0);
        c.arriver(&vue(&c, "après"));
        assert_eq!(c.lignes().count(), 1);
        c.accorder(false, |_, _| unreachable!("éteint"));
        assert!(!c.guette() && c.lignes().count() == 0);
    }

    #[test]
    fn eteint_il_ne_retient_rien() {
        let mut c = Copies::default();
        c.recevoir("mot de passe");
        assert_eq!(c.lignes().count(), 0);
    }
}
