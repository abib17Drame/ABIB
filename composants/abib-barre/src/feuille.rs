// SPDX-License-Identifier: GPL-3.0-or-later
//! Le Tiroir : une liste, ce qu'elle dit et ce qu'on peut y faire. Sans affichage ni service.
use std::path::PathBuf;

use crate::barre::Zone;
use crate::carte::{COLONNES, RANGEES};
use crate::tiroir::{Cadre, MARGE};

pub const LARGEUR: f64 = 640.0;
const TETE: f64 = 64.0;
pub const RANGEE: f64 = 44.0;
const MONTREES: usize = 6;
const PIED: f64 = 60.0;
const ONGLET: f64 = 40.0;
/// La carte du clavier : une touche, puis la grille des signes.
pub const TOUCHE: (f64, f64) = ((LARGEUR - 2.0 * MARGE) / COLONNES, 38.0);
const CLAVIER: f64 = RANGEES as f64 * TOUCHE.1 + 10.0;
const SIGNE: f64 = 23.0;
const SIGNES_DE_FRONT: usize = 3;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Onglet {
    #[default]
    Fil,
    Echeances,
    Sort,
    Avis,
    Raccourcis,
    Carte,
    Copies,
}

impl Onglet {
    pub const TOUS: [Self; 4] = [Self::Fil, Self::Echeances, Self::Sort, Self::Avis];
}

/// Tout ce que le Tiroir demande aux services.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Demande {
    Montrer(Onglet),
    /// Un document, ou les derniers changés.
    MontrerFil(Option<PathBuf>),
    Fermer,
    Apercu(String),
    /// Point, mode du contrat, puis la date déjà écrite.
    Restaurer(String, &'static str, String),
    Oublier(String),
    /// Ce que veut dire oublier ce document, avant de le faire (C4).
    AvantOubli(PathBuf),
    /// Vrai : il ne sera plus jamais suivi.
    OublierFichier(PathBuf, bool),
    Garder(u32),
    Retablir(u32),
    Prolonger(u32),
    Appliquer(String, String, String),
    /// Application, secondes. Zéro : jusqu'à nouvel ordre.
    Couper(String, u32),
    Rendre(String),
    /// Le chemin de la session d'un partage d'écran (AUD-009).
    FinirPartage(String),
    ToutCouper,
    Repondre(u32, String),
    RetirerAvis(u32),
    CouperAvis(String),
    Relancer(&'static str),
    OublierRappel(u32),
    /// Remettre une copie dans le presse-papiers, par son numéro.
    Reprendre(u32),
    OublierCopie(u32),
    OublierCopies,
    /// Le réglage de l'historique vient de changer.
    RelireCopies,
    /// Une phrase tapée dans la Recherche.
    Comprendre(String),
    /// Le numéro d'une proposition que la personne accepte.
    Faire(u32),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Acte {
    pub mot: String,
    pub quoi: Demande,
}

impl Acte {
    pub fn nouveau(mot: String, quoi: Demande) -> Self {
        Self { mot, quoi }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Rangee {
    pub gauche: String,
    pub milieu: String,
    pub droite: String,
    /// Le premier part avec Entrée.
    pub actes: Vec<Acte>,
    /// Des hachures en marge : c'est provisoire.
    pub provisoire: bool,
    /// En cobalt : des données sortent.
    pub sort: bool,
    /// L'aperçu se demande au moment où la ligne est choisie.
    pub point: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Feuille {
    pub onglet: Onglet,
    pub titre: String,
    pub sous: String,
    /// À la place de la liste vide.
    pub vide: String,
    pub rangees: Vec<Rangee>,
    pub choix: usize,
    /// La première rangée visible.
    pub haut: usize,
    /// Le bouton tenu au clavier.
    pub acte: usize,
    /// Ce qui vient de se passer. Remplace le sous-titre.
    pub phrase: Option<String>,
    /// Le clavier dessiné au-dessus des signes.
    pub carte: Option<crate::carte::Carte>,
}

impl Feuille {
    /// La liste relue garde la place de la personne.
    pub fn remplacer(&mut self, mut neuve: Self) {
        if neuve.onglet == self.onglet && neuve.titre == self.titre {
            neuve.choix = self.choix.min(neuve.rangees.len().saturating_sub(1));
            neuve.haut = self.haut;
            neuve.phrase = neuve.phrase.or_else(|| self.phrase.take());
            // L'aperçu déjà lu reste, sinon la ligne clignote à chaque relecture.
            for rangee in neuve.rangees.iter_mut().filter(|r| r.point.is_some() && r.milieu.is_empty()) {
                if let Some(connue) = self.rangees.iter().find(|r| r.point == rangee.point) {
                    rangee.milieu.clone_from(&connue.milieu);
                }
            }
        }
        *self = neuve;
        self.cadrer();
    }

    pub fn choisie(&self) -> Option<&Rangee> {
        self.rangees.get(self.choix)
    }

    pub fn deplacer(&mut self, bas: bool) {
        self.choix = if bas {
            (self.choix + 1).min(self.rangees.len().saturating_sub(1))
        } else {
            self.choix.saturating_sub(1)
        };
        self.acte = 0;
        self.cadrer();
    }

    /// Dans la grille, haut et bas sautent une rangée. À gauche et à droite, le signe voisin.
    pub fn grille(&mut self, pas: isize) {
        let vise = self.choix.saturating_add_signed(pas);
        if vise < self.rangees.len() && (pas > 0 || self.choix >= pas.unsigned_abs()) {
            self.choix = vise;
        }
    }

    fn cadrer(&mut self) {
        if self.carte.is_some() {
            return;
        }
        self.haut = self.haut.clamp(self.choix.saturating_sub(MONTREES - 1), self.choix);
        self.haut = self.haut.min(self.rangees.len().saturating_sub(MONTREES));
    }

    /// La molette et le pavé tactile : la liste bouge, le choix reste dans la vue.
    pub fn defiler(&mut self, bas: bool) {
        if self.carte.is_some() {
            return;
        }
        let fin = self.rangees.len().saturating_sub(MONTREES);
        self.haut = if bas { (self.haut + 1).min(fin) } else { self.haut.saturating_sub(1) };
        self.choix =
            self.choix.clamp(self.haut, (self.haut + MONTREES - 1).min(self.rangees.len().max(1) - 1));
    }

    fn montrees(&self) -> usize {
        self.rangees.len().clamp(1, MONTREES)
    }

    pub fn visibles(&self) -> impl Iterator<Item = (usize, &Rangee)> {
        let montrees = if self.carte.is_some() { usize::MAX } else { MONTREES };
        self.rangees.iter().enumerate().skip(self.haut).take(montrees)
    }

    /// Où finit la liste, ou la grille des signes.
    fn bas(&self) -> f64 {
        if self.carte.is_some() {
            return TETE + CLAVIER + nombre(self.rangees.len().div_ceil(SIGNES_DE_FRONT)) * SIGNE;
        }
        TETE + nombre(self.montrees()) * RANGEE
    }

    pub fn taille(&self) -> (f64, f64) {
        (LARGEUR, self.bas() + PIED)
    }

    /// `large` : la largeur d'un mot de bouton.
    pub fn disposition(&self, large: fn(&str) -> f64) -> Vec<(Zone, Cadre)> {
        let mut tout = Vec::new();
        for (i, _) in self.visibles() {
            if self.carte.is_some() {
                let large = (LARGEUR - 16.0) / nombre(SIGNES_DE_FRONT);
                let (x, y) = (nombre(i % SIGNES_DE_FRONT) * large, nombre(i / SIGNES_DE_FRONT) * SIGNE);
                tout.push((Zone::Rangee(i), (8.0 + x, TETE + CLAVIER + y, large, SIGNE)));
                continue;
            }
            let y = TETE + nombre(i - self.haut) * RANGEE;
            tout.push((Zone::Rangee(i), (8.0, y, LARGEUR - 16.0, RANGEE)));
        }
        let mut x = MARGE;
        let y = self.bas() + 10.0;
        for (i, acte) in self.choisie().into_iter().flat_map(|r| &r.actes).enumerate() {
            let l = large(&acte.mot) + 32.0;
            tout.push((Zone::Acte(i), (x, y, l, 40.0)));
            x += l + 8.0;
        }
        for (i, onglet) in Onglet::TOUS.into_iter().enumerate() {
            let x = LARGEUR - MARGE - (4.0 - nombre(i)) * (ONGLET + 4.0) + 4.0;
            tout.push((Zone::Onglet(onglet), (x, 12.0, ONGLET, ONGLET)));
        }
        tout
    }
}

fn nombre(n: usize) -> f64 {
    f64::from(u32::try_from(n).unwrap_or(u32::MAX))
}

/// Un avis qui vient d'arriver. La Barre s'agrandit pour lui, sans prendre le clavier (AVI-001).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Annonce {
    pub id: u32,
    pub application: String,
    pub titre: String,
    pub corps: String,
    /// Reste jusqu'à un geste.
    pub importante: bool,
}

/// Ce que la Barre montre à gauche du réseau.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Signes {
    pub echeances: usize,
    pub avis: usize,
    /// Le Témoin a répondu au moins une fois, puis s'est tu (TEM-005).
    pub temoin_arrete: bool,
    /// Ce qui envoie en ce moment, et combien.
    pub envois: Vec<(String, u64)>,
    /// Micro, caméra, écran : les mots, tant que la capture dure.
    pub captures: Vec<String>,
    /// L'écran part ailleurs : aucun avis ne se montre (AVI-005).
    pub ecran_partage: bool,
}

#[cfg(test)]
mod essais {
    use super::*;

    fn feuille(n: usize) -> Feuille {
        let rangee = |i: usize| Rangee {
            gauche: i.to_string(),
            actes: vec![Acte::nouveau("Revenir".into(), Demande::Fermer)],
            ..Rangee::default()
        };
        Feuille { rangees: (0..n).map(rangee).collect(), ..Feuille::default() }
    }

    #[test]
    fn mille_etats_se_parcourent_sans_sortir_du_cadre() {
        let mut f = feuille(1000);
        for _ in 0..1200 {
            f.deplacer(true);
            assert!(f.visibles().any(|(i, _)| i == f.choix));
        }
        assert_eq!(f.choix, 999);
        f.defiler(false);
        assert!(f.visibles().any(|(i, _)| i == f.choix));
        assert!(f.taille().1 < 440.0);
    }

    #[test]
    fn une_relecture_garde_la_place() {
        let mut f = feuille(9);
        (0..7).for_each(|_| f.deplacer(true));
        f.remplacer(feuille(12));
        assert_eq!(f.choix, 7);
        f.remplacer(feuille(2));
        assert_eq!((f.choix, f.haut), (1, 0));
        f.remplacer(feuille(0));
        assert_eq!((f.choix, f.taille().0 > 0.0), (0, true));
    }

    #[test]
    fn chaque_zone_reste_dans_le_tiroir() {
        let f = feuille(9);
        let (l, h) = f.taille();
        for (_, c) in f.disposition(|_| 120.0) {
            assert!(c.0 >= 0.0 && c.0 + c.2 <= l && c.1 + c.3 <= h);
        }
    }
}
