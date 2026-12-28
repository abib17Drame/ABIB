// SPDX-License-Identifier: MPL-2.0
//! La description d'une fenêtre : des pièces posées de haut en bas. Sans affichage.
use abib_jetons::Style;
/// Une image gardée d'un dessin à l'autre : `Points::from_rgba`.
pub use cosmic::iced::advanced::image::Handle as Points;

use crate::dessin::plier;

pub type Cadre = (f64, f64, f64, f64);
pub type Mesure = fn(&str, Style) -> f64;

pub const MARGE: f64 = 30.0;
/// La poignée de la fenêtre, toujours visible.
pub const TETE: f64 = 52.0;
/// Le décor, avant qu'on fasse défiler.
pub const BANDEAU: f64 = 172.0;
/// En dessous, les contrôles passent sous le nom : fenêtre étroite ou texte à 200 %.
const ETROITE: f64 = 440.0;
/// Une ligne de plus de 90 signes ne se lit plus.
const LECTURE: f64 = 640.0;
pub const RANG: f64 = 58.0;
pub const PASTILLE: f64 = 34.0;
pub const BASCULE: f64 = 52.0;
pub const GLISSIERE: f64 = 190.0;
pub const RUBRIQUE: f64 = 36.0;

#[derive(Clone, Debug, PartialEq)]
pub enum Forme {
    /// Un texte plié en lignes.
    Texte {
        style: Style,
        lignes: Vec<String>,
        ton: Ton,
    },
    /// Le fond d'une ligne provisoire, hachuré en marge.
    Hachures,
    /// Le titre et l'état de la page, peints sur le décor.
    Tete,
    Rubrique {
        ici: bool,
        icone: &'static [u8],
    },
    Bouton(Bouton),
    Choix {
        valeur: String,
        options: Vec<String>,
        ici: Option<usize>,
    },
    Bascule {
        oui: bool,
        mot: String,
    },
    /// La part, et la valeur en toutes lettres.
    Curseur(u8, String),
    Champ {
        valeur: String,
        secret: bool,
        indice: String,
    },
    Option {
        ici: bool,
    },
    Rangee {
        ici: bool,
        droite: String,
    },
    /// De 0 à 1. Sans valeur : ça avance, sans qu'on sache de combien.
    Progres(Option<f32>),
    Icone(&'static [u8]),
    /// Une photo ou un aperçu, déjà décodé.
    Image(Points),
    /// Un carré à lire avec un téléphone : le côté, puis chaque case.
    Damier(usize, Vec<bool>),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ton {
    Encre,
    Discret,
    Erreur,
    /// Des données quittent la machine.
    Sort,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bouton {
    /// Un seul par page.
    Principal,
    Simple,
    Lien,
    /// Nomme ce qui est perdu. Jamais tenu d'office.
    Irreversible,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Piece<Q> {
    pub forme: Forme,
    pub nom: String,
    /// Dit au lecteur d'écran, et montré sous le nom quand il y a la place.
    pub detail: String,
    pub cadre: Cadre,
    pub quoi: Option<Q>,
    /// Pourquoi on ne peut pas y toucher (CMO-002).
    pub eteint: Option<String>,
    /// Sans retour : un contour le dit avant qu'on y touche.
    pub alerte: bool,
}

#[derive(Clone, Debug)]
pub struct Rubrique<Q> {
    pub nom: String,
    pub icone: &'static [u8],
    pub quoi: Q,
    pub ici: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Controle {
    Choix(Vec<String>, Option<usize>),
    /// L'état, et le mot qui le dit.
    Bascule(bool, String),
    Curseur(u8, String),
    /// Se lit, ne se change pas.
    Valeur(String),
}

/// Un réglage : son nom, sa valeur, ce qui la rendra provisoire ou différente de l'origine.
#[derive(Clone, Debug)]
pub struct Ligne<Q> {
    pub nom: String,
    pub detail: String,
    pub controle: Controle,
    pub quoi: Q,
    /// À gauche du contrôle : « Rétablir ».
    pub liens: Vec<(String, Q)>,
    pub provisoire: bool,
    pub eteint: Option<String>,
}

impl<Q> Ligne<Q> {
    pub fn nouvelle(nom: impl Into<String>, controle: Controle, quoi: Q) -> Self {
        Self {
            nom: nom.into(),
            detail: String::new(),
            controle,
            quoi,
            liens: Vec::new(),
            provisoire: false,
            eteint: None,
        }
    }
}

#[allow(missing_debug_implementations, reason = "une fonction de mesure n'a rien à montrer")]
pub struct Page<Q> {
    pub pieces: Vec<Piece<Q>>,
    pub large: f64,
    pub haut: f64,
    pub(crate) mesure: Mesure,
}

fn nombre(n: usize) -> f64 {
    f64::from(u32::try_from(n).unwrap_or(u32::MAX))
}

impl<Q> Page<Q> {
    #[must_use]
    pub const fn nouvelle(large: f64, mesure: Mesure) -> Self {
        Self { pieces: Vec::new(), large, haut: 8.0, mesure }
    }

    /// Laisse une page qui a ses propres mots poser ses pièces dans celle-ci.
    pub fn dans<R>(&mut self, en: impl Fn(R) -> Q, poser: impl FnOnce(&mut Page<R>)) {
        let mut dedans = Page { pieces: Vec::new(), large: self.large, haut: self.haut, mesure: self.mesure };
        poser(&mut dedans);
        self.haut = dedans.haut;
        self.pieces.extend(dedans.pieces.into_iter().map(|p| Piece {
            forme: p.forme,
            nom: p.nom,
            detail: p.detail,
            cadre: p.cadre,
            quoi: p.quoi.map(&en),
            eteint: p.eteint,
            alerte: p.alerte,
        }));
    }

    fn piece(&mut self, forme: Forme, nom: String, cadre: Cadre, quoi: Option<Q>) -> &mut Piece<Q> {
        self.pieces.push_mut(Piece {
            forme,
            nom,
            detail: String::new(),
            cadre,
            quoi,
            eteint: None,
            alerte: false,
        })
    }

    /// Pose un texte plié et rend sa hauteur.
    fn poser_texte(&mut self, texte: &str, style: Style, ton: Ton, x: f64, y: f64, large: f64) -> f64 {
        let mesure = self.mesure;
        let lignes = plier(texte, large, |t| mesure(t, style));
        let h = nombre(lignes.len()) * f64::from(style.valeurs().ligne_px);
        self.piece(Forme::Texte { style, lignes, ton }, texte.to_owned(), (x, y, large, h), None);
        h
    }

    fn couler(&mut self, texte: &str, style: Style, ton: Ton, apres: f64) {
        if !texte.is_empty() {
            let large = (self.large - 2.0 * MARGE).min(LECTURE);
            self.haut += self.poser_texte(texte, style, ton, MARGE, self.haut, large) + apres;
        }
    }

    pub fn titre(&mut self, texte: &str) {
        self.couler(texte, Style::Page, Ton::Encre, 12.0);
    }

    /// Le titre sur le décor, et ce qui est vrai maintenant : « Connecté à UCAD ».
    pub fn tete(&mut self, titre: &str, etat: &str) {
        let cadre = (0.0, -TETE, self.large, BANDEAU);
        self.piece(Forme::Tete, titre.to_owned(), cadre, None).detail = etat.to_owned();
        self.haut = self.haut.max(BANDEAU - TETE + 12.0);
    }

    pub fn section(&mut self, texte: &str) {
        self.haut += 18.0;
        self.couler(texte, Style::Section, Ton::Encre, 8.0);
    }

    pub fn texte(&mut self, texte: &str) {
        self.couler(texte, Style::Texte, Ton::Encre, 12.0);
    }

    pub fn note(&mut self, texte: &str) {
        self.couler(texte, Style::Note, Ton::Discret, 10.0);
    }

    pub fn erreur(&mut self, texte: &str) {
        self.couler(texte, Style::TexteFort, Ton::Erreur, 12.0);
    }

    pub const fn espace(&mut self, n: f64) {
        self.haut += n;
    }

    pub fn progres(&mut self, part: Option<f32>, nom: &str) {
        let cadre = (MARGE, self.haut, (self.large - 2.0 * MARGE).min(LECTURE), 14.0);
        self.piece(Forme::Progres(part), nom.to_owned(), cadre, None);
        self.haut += 30.0;
    }

    /// Un réglage : le nom à gauche, sa valeur à droite, tout sur la même ligne.
    pub fn ligne(&mut self, ligne: Ligne<Q>) {
        let mesure = self.mesure;
        let (depart, etroite) = (self.haut, self.large < ETROITE);
        let fort = |t: &str| mesure(t, Style::TexteFort);
        let gauche = MARGE + if ligne.provisoire { 16.0 } else { 0.0 };
        let detail = ligne.eteint.as_ref().map_or(ligne.detail.as_str(), String::as_str);
        let (forme, large, haut_controle) = match ligne.controle {
            Controle::Choix(options, ici) => {
                let valeur = ici.and_then(|i| options.get(i)).cloned().unwrap_or_else(|| String::from("…"));
                let l = (fort(&valeur) + 48.0).min(260.0);
                (Forme::Choix { valeur, options, ici }, l, PASTILLE)
            }
            Controle::Bascule(oui, mot) => {
                let l = BASCULE + 10.0 + mesure(&mot, Style::Texte);
                (Forme::Bascule { oui, mot }, l, PASTILLE)
            }
            Controle::Curseur(part, mot) => (Forme::Curseur(part, mot), GLISSIERE + 64.0, PASTILLE),
            Controle::Valeur(texte) => {
                let place =
                    if etroite { self.large - 2.0 * MARGE } else { (self.large - 2.0 * MARGE) * 0.55 };
                let lignes = plier(&texte, place, |t| mesure(t, Style::Texte));
                let l = lignes.iter().map(|t| mesure(t, Style::Texte)).fold(0.0, f64::max);
                let h = nombre(lignes.len()) * 22.0;
                (Forme::Texte { style: Style::Texte, lignes, ton: Ton::Encre }, l, h)
            }
        };
        let liens: f64 = ligne.liens.iter().map(|(mot, _)| fort(mot) + 28.0).sum();
        let dessous = etroite || self.large - gauche - MARGE - large - liens < 150.0;
        let place = if dessous {
            self.large - gauche - MARGE
        } else {
            self.large - gauche - MARGE - large - liens - 12.0
        };
        let hauteur = |t: &str, s: Style| {
            if t.is_empty() {
                0.0
            } else {
                nombre(plier(t, place, |t| mesure(t, s)).len()) * f64::from(s.valeurs().ligne_px)
            }
        };
        let textes = hauteur(&ligne.nom, Style::TexteFort) + hauteur(detail, Style::Note);
        let h =
            if dessous { textes + haut_controle + 26.0 } else { RANG.max(textes.max(haut_controle) + 16.0) };
        if ligne.provisoire {
            self.piece(
                Forme::Hachures,
                String::new(),
                (MARGE - 12.0, depart, self.large - 2.0 * MARGE + 24.0, h),
                None,
            );
        }
        let mut y = if dessous { depart + 8.0 } else { depart + (h - textes) / 2.0 };
        y += self.poser_texte(&ligne.nom, Style::TexteFort, Ton::Encre, gauche, y, place);
        if !detail.is_empty() {
            self.poser_texte(detail, Style::Note, Ton::Discret, gauche, y, place);
        }
        let mut droite = if dessous { gauche + large } else { self.large - MARGE };
        let y = if dessous { depart + h - haut_controle - 8.0 } else { depart + (h - haut_controle) / 2.0 };
        let lue = matches!(forme, Forme::Texte { .. });
        let nom = if let Forme::Texte { lignes, .. } = &forme { lignes.join(" ") } else { ligne.nom.clone() };
        let detail = detail.to_owned();
        let piece =
            self.piece(forme, nom, (droite - large, y, large, haut_controle), (!lue).then_some(ligne.quoi));
        piece.detail = detail;
        piece.eteint = ligne.eteint;
        droite -= large;
        if dessous {
            droite += large + liens;
        }
        for (mot, quoi) in ligne.liens.into_iter().rev() {
            let l = fort(&mot) + 28.0;
            let y = y + (haut_controle - PASTILLE) / 2.0;
            let nom = format!("{mot}, {}", ligne.nom);
            let piece =
                self.piece(Forme::Bouton(Bouton::Lien), mot, (droite - l, y, l, PASTILLE), Some(quoi));
            piece.detail = nom;
            droite -= l;
        }
        self.haut = depart + h + if ligne.provisoire { 4.0 } else { 0.0 };
    }

    /// Des boutons côte à côte, qui passent à la ligne.
    pub fn boutons(&mut self, boutons: impl IntoIterator<Item = (String, Bouton, Q)>) {
        let mut x = MARGE;
        self.haut += 6.0;
        for (mot, genre, quoi) in boutons {
            let l = (self.mesure)(&mot, Style::TexteFort) + 44.0;
            if x > MARGE && x + l > self.large - MARGE {
                x = MARGE;
                self.haut += 48.0;
            }
            self.piece(Forme::Bouton(genre), mot, (x, self.haut, l, 44.0), Some(quoi));
            x += l + 10.0;
        }
        self.haut += 58.0;
    }

    /// Un choix sur toute la largeur, avec ce qu'il implique.
    pub fn option(&mut self, nom: &str, detail: &str, ici: bool, quoi: Q) {
        let large = (self.large - 2.0 * MARGE).min(LECTURE);
        let mesure = self.mesure;
        let h = if detail.is_empty() {
            0.0
        } else {
            nombre(plier(detail, large - 60.0, |t| mesure(t, Style::Note)).len()) * 18.0
        };
        let cadre = (MARGE, self.haut, large, 22.0 + h + 20.0);
        self.piece(Forme::Option { ici }, nom.to_owned(), cadre, Some(quoi)).detail = detail.to_owned();
        self.haut += cadre.3 + 8.0;
    }

    /// Une ligne de liste.
    pub fn rangee(&mut self, nom: &str, detail: &str, droite: &str, ici: bool, quoi: Option<Q>) {
        let h = if detail.is_empty() { 44.0 } else { RANG };
        let cadre = (MARGE - 12.0, self.haut, self.large - 2.0 * MARGE + 24.0, h);
        let forme = Forme::Rangee { ici, droite: droite.to_owned() };
        self.piece(forme, nom.to_owned(), cadre, quoi).detail = detail.to_owned();
        self.haut += h;
    }

    pub fn champ(&mut self, nom: &str, valeur: &str, indice: &str, secret: bool, quoi: Q) {
        let large = (self.large - 2.0 * MARGE).min(440.0);
        self.haut += self.poser_texte(nom, Style::TexteFort, Ton::Encre, MARGE, self.haut, large) + 4.0;
        let forme = Forme::Champ { valeur: valeur.to_owned(), secret, indice: indice.to_owned() };
        self.piece(forme, nom.to_owned(), (MARGE, self.haut, large, 44.0), Some(quoi)).detail =
            indice.to_owned();
        self.haut += 58.0;
    }

    /// Éteint la dernière pièce, avec la raison.
    /// Le dernier choix posé est sans retour.
    pub fn alerter(&mut self) {
        if let Some(piece) = self.pieces.iter_mut().rev().find(|p| p.quoi.is_some()) {
            piece.alerte = true;
        }
    }

    pub fn eteindre(&mut self, raison: &str) {
        if let Some(piece) = self.pieces.iter_mut().rev().find(|p| p.quoi.is_some()) {
            piece.eteint = Some(raison.to_owned());
        }
        self.dire_pourquoi(raison);
    }

    /// CMO-002 : la raison se lit aussi à l'écran, sous la pièce éteinte, une seule fois.
    fn dire_pourquoi(&mut self, raison: &str) {
        let deja = |p: &Piece<Q>| p.quoi.is_none() && p.nom == raison;
        if !self.pieces.iter().any(deja) {
            self.note(raison);
        }
    }

    /// Éteint une pièce précise, avec la raison.
    pub fn eteindre_quoi(&mut self, quoi: &Q, raison: &str)
    where
        Q: PartialEq,
    {
        if let Some(piece) = self.pieces.iter_mut().find(|p| p.quoi.as_ref() == Some(quoi)) {
            piece.eteint = Some(raison.to_owned());
        }
        self.dire_pourquoi(raison);
    }

    /// `nom` dit au lecteur d'écran ce que le carré contient.
    pub fn damier(&mut self, cote: usize, cases: Vec<bool>, nom: &str) {
        const TAILLE: f64 = 208.0;
        let cadre = (MARGE, self.haut, TAILLE, TAILLE);
        self.piece(Forme::Damier(cote, cases), nom.to_owned(), cadre, None);
        self.haut += TAILLE + 14.0;
    }

    /// Des points rouge, vert, bleu, opacité, tels qu'un bac isolé les a rendus. `nom` dit ce que l'on voit.
    pub fn image(&mut self, plus_haut: f64, (large, haut): (u32, u32), points: &Points, nom: &str) {
        let part = f64::from(large) / f64::from(haut.max(1));
        let l = (plus_haut * part).min(self.large - 2.0 * MARGE).max(1.0);
        let cadre = (MARGE, self.haut, l, l / part.max(0.001));
        self.piece(Forme::Image(points.clone()), nom.to_owned(), cadre, None);
        self.haut += cadre.3 + 14.0;
    }

    pub fn icone(&mut self, octets: &'static [u8], taille: f64) {
        self.piece(Forme::Icone(octets), String::new(), (MARGE, self.haut, taille, taille), None);
        self.haut += taille + 14.0;
    }
}

#[cfg(test)]
mod essais {
    use super::*;

    fn mesure(texte: &str, _: Style) -> f64 {
        nombre(texte.chars().count()) * 8.0
    }

    /// VUE-002 : à 200 %, la fenêtre n'a plus que la moitié de sa largeur pour les mêmes textes.
    #[test]
    fn rien_ne_sort_de_la_page_ni_ne_se_recouvre() {
        for large in [320.0, 420.0, 560.0, 780.0, 1400.0] {
            let mut page = Page::nouvelle(large, mesure);
            page.titre("Avis");
            for provisoire in [false, true] {
                let options = vec!["oui".into(), "non".into()];
                let mut l = Ligne::nouvelle(
                    "Pendant une présentation projetée",
                    Controle::Choix(options, Some(0)),
                    1,
                );
                l.detail = "tant que je suis sur le réseau « UCAD-Bibliothèque-2e-étage », puis oui".into();
                l.liens = vec![("Rétablir".into(), 2)];
                l.provisoire = provisoire;
                page.ligne(l);
                page.ligne(Ligne::nouvelle(
                    "Version",
                    Controle::Valeur("2026.12.1, vérifiée hier à 9:40".into()),
                    0,
                ));
            }
            page.option(
                "Effacer le disque",
                "Les 312 fichiers de Windows seront perdus pour toujours.",
                true,
                3,
            );
            page.champ("Mot de passe", "", "", true, 4);
            page.boutons([
                ("Installer la version".into(), Bouton::Principal, 5),
                ("Plus tard".into(), Bouton::Simple, 6),
            ]);
            let vus: Vec<_> = page.pieces.iter().filter(|p| p.quoi.is_some()).collect();
            assert_eq!(vus.len(), 8);
            for (i, a) in vus.iter().enumerate() {
                assert!(a.cadre.0 >= 0.0 && a.cadre.0 + a.cadre.2 <= large + 0.5, "{large} : {a:?}");
                for b in vus.iter().skip(i + 1) {
                    let a_cote = a.cadre.0 + a.cadre.2 <= b.cadre.0 || b.cadre.0 + b.cadre.2 <= a.cadre.0;
                    let dessous = a.cadre.1 + a.cadre.3 <= b.cadre.1 || b.cadre.1 + b.cadre.3 <= a.cadre.1;
                    assert!(a_cote || dessous, "{large} : {a:?} {b:?}");
                }
            }
        }
    }
}
