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
pub const TOUCHE: (f64, f64) = ((LARGEUR - 2.0 * MARGE) / COLONNES, 35.0);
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
    /// Une question avant d'effacer : elle ne reprend jamais la place tenue sur la page d'avant (FIL-006, C4).
    pub question: bool,
    /// L'état choisi est parti : Entrée ne vaut pas pour celui qui a pris sa place.
    pub partie: bool,
}

impl Demande {
    /// La feuille que l'on attend après cette demande. `None` : elle n'y change rien.
    pub fn feuille(&self) -> Option<Option<Self>> {
        match self {
            Self::Fermer => Some(None),
            Self::Montrer(_) | Self::MontrerFil(_) | Self::AvantOubli(_) => Some(Some(self.clone())),
            Self::OublierFichier(document, _) => Some(Some(Self::MontrerFil(Some(document.clone())))),
            _ => None,
        }
    }

    /// Le même geste, sur la même chose ou sur une autre.
    fn meme_geste(&self, autre: &Self) -> bool {
        match (self, autre) {
            (Self::Restaurer(_, ici, _), Self::Restaurer(_, la, _)) => ici == la,
            _ => std::mem::discriminant(self) == std::mem::discriminant(autre),
        }
    }
}

impl Rangee {
    fn est(&self, autre: &Self) -> bool {
        match (&self.point, &autre.point) {
            (None, None) => self.actes.first().map(|a| &a.quoi) == autre.actes.first().map(|a| &a.quoi),
            (ici, la) => ici == la,
        }
    }
}

impl Feuille {
    /// Où est maintenant ce que la personne avait choisi : la rangée, puis le bouton.
    fn retrouver(&self, neuve: &Self) -> Option<(usize, usize)> {
        let tenue = self.choisie()?;
        let ici = neuve.rangees.get(self.choix).filter(|r| r.est(tenue)).map(|_| self.choix);
        let rang = ici.or_else(|| {
            // Deux rangées pareilles ne se distinguent pas : mieux vaut la place que le hasard.
            let mut pareilles = neuve.rangees.iter().enumerate().filter(|(_, r)| r.est(tenue));
            pareilles.next().filter(|_| pareilles.next().is_none()).map(|(i, _)| i)
        })?;
        let geste = tenue.actes.get(self.acte);
        let acte = geste
            .and_then(|g| neuve.rangees.get(rang)?.actes.iter().position(|a| a.quoi.meme_geste(&g.quoi)));
        (geste.is_none() || acte.is_some()).then_some((rang, acte.unwrap_or(0)))
    }

    /// La liste relue garde la place de la personne.
    pub fn remplacer(&mut self, mut neuve: Self) {
        let meme = (neuve.onglet, neuve.question) == (self.onglet, self.question);
        if meme && neuve.titre == self.titre {
            let trouve = self.retrouver(&neuve);
            // Un état du Fil disparu emporte le choix : la première action de son voisin remplace un document.
            neuve.partie =
                self.partie || trouve.is_none() && self.choisie().is_some_and(|r| r.point.is_some());
            let sinon = (self.choix.min(neuve.rangees.len().saturating_sub(1)), 0);
            (neuve.choix, neuve.acte) = trouve.unwrap_or(sinon);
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
        (self.acte, self.partie) = (0, false);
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
            let x = LARGEUR - MARGE - (5.0 - nombre(i)) * (ONGLET + 4.0) + 4.0;
            tout.push((Zone::Onglet(onglet), (x, 12.0, ONGLET, ONGLET)));
        }
        tout.push((Zone::Fermer, (LARGEUR - MARGE - ONGLET, 12.0, ONGLET, ONGLET)));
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
    /// Le guet des captures est tombé : dans le doute, l'écran est regardé.
    pub captures_inconnues: bool,
}

impl Signes {
    /// Quelqu'un voit peut-être cet écran.
    pub fn regarde(&self) -> bool {
        self.ecran_partage || self.captures_inconnues
    }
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
        assert!(f.taille().1 <= crate::barre::HAUTEUR_GOUTTE);
    }

    fn etats(points: &[&str]) -> Feuille {
        let rangee = |p: &&str| Rangee {
            point: Some((*p).into()),
            actes: ["place", "copie"]
                .map(|m| Acte::nouveau(m.into(), Demande::Restaurer((*p).into(), m, String::new())))
                .to_vec(),
            ..Rangee::default()
        };
        Feuille {
            titre: "these.odt".into(),
            rangees: points.iter().map(rangee).collect(),
            ..Feuille::default()
        }
    }

    #[test]
    fn fil_006_la_question_avant_d_effacer_part_toujours_du_premier_choix() {
        for rang in 0..10 {
            let mut f = etats(&["0", "1", "2", "3", "4", "5", "6", "7", "8", "9"]);
            (0..rang).for_each(|_| f.deplacer(true));
            let question = Feuille { titre: "these.odt".into(), question: true, ..feuille(3) };
            f.remplacer(question.clone());
            assert_eq!((f.choix, f.haut, f.acte), (0, 0, 0));
            f.deplacer(true);
            f.remplacer(question);
            assert_eq!(f.choix, 1, "la même question relue garde sa place");
        }
    }

    #[test]
    fn fil_003_une_relecture_garde_l_etat_et_le_geste_choisis() {
        let mut f = etats(&["b", "a"]);
        f.acte = 1;
        f.remplacer(etats(&["c", "b", "a"]));
        assert_eq!((f.choix, f.acte, f.partie), (1, 1, false));
        assert_eq!(f.choisie().unwrap().point.as_deref(), Some("b"));
        f.remplacer(etats(&["c", "a"]));
        assert!(f.partie, "« b » est parti : rien ne vaut pour « a »");
        f.deplacer(false);
        assert!(!f.partie);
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
