// SPDX-License-Identifier: MPL-2.0
//! La fenêtre peinte, d'après le prototype.
use abib_jetons::{Ambiance, Contraste, Hachures, Palette, Rayon, Style, palette};
use cosmic::iced::advanced::image::{Image, Renderer as _};
use cosmic::iced::advanced::widget::Tree;
use cosmic::iced::advanced::{Layout, Renderer as _, Widget, layout, renderer};
use cosmic::iced::border::Radius;
use cosmic::iced::widget::canvas::{self, Action, Event, Frame, Geometry, Path, Stroke};
use cosmic::iced::{Color, Length, Point, Rectangle, Size, Vector, mouse};

use crate::dessin::{arrondi, centre, couvert, ecrit, fondre, mesurer, plier, poser, px, teinte, tenir};
use crate::fenetre::{COTE, ENTREE, Endroit, Fenetre, Interne, PANNEAU, RANG_MENU, Vue, couper};
use crate::page::{BANDEAU, BASCULE, Bouton, Forme, GLISSIERE, MARGE, PASTILLE, Piece, Points, TETE, Ton};

/// L'ombre d'une surface posée plus haut. Chaque point est peint une seule fois, à sa teinte finale. Des couches pâles
/// empilées faisaient des marches, puis viraient au violet à force d'arrondis.
fn ombre(c: &mut Frame, force: Color, ou: Rectangle, rayon: f32, descente: f32, portee: u8) {
    let bord = |t: &mut canvas::path::Builder, d: f32, descente: f32| {
        let taille = Size::new((ou.width + 2.0 * d).max(0.0), (ou.height + 2.0 * d).max(0.0));
        let rayon = (rayon + d).min(taille.width / 2.0).min(taille.height / 2.0);
        t.rounded_rectangle(Point::new(ou.x - d, ou.y - d + descente), taille, rayon.into());
    };
    for i in 0..=portee {
        let d = f32::from(i);
        let anneau = Path::new(|t| {
            bord(t, d, descente);
            // Le premier anneau est la bande que la surface laisse voir sous elle.
            if i == 0 { bord(t, 0.0, 0.0) } else { bord(t, d - 1.0, descente) }
        });
        let reste = (1.0 - d / f32::from(portee.saturating_add(1))).powi(2);
        let style = Color { a: force.a * reste, ..force }.into();
        c.fill(&anneau, canvas::Fill { style, rule: canvas::fill::Rule::EvenOdd });
    }
}

/// Entre le décor et le bord de la page.
const BORD: f32 = 8.0;
/// Ce qui reste de l'écran derrière une question de confiance : on le devine, on ne s'y trompe pas.
const VOILE: f32 = 0.72;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Plan {
    Fond,
    Corps,
    Menu,
}

impl Plan {
    pub(crate) const TOUS: [Self; 3] = [Self::Fond, Self::Corps, Self::Menu];
}

pub(crate) struct Peinture<'a, F: Fenetre>(pub &'a Vue<F>, pub Plan);

fn chevron(cadre: &mut Frame, x: f32, y: f32, couleur: Color) {
    let trace = Path::new(|p| {
        p.move_to(Point::new(x - 3.5, y - 1.8));
        p.line_to(Point::new(x, y + 1.8));
        p.line_to(Point::new(x + 3.5, y - 1.8));
    });
    cadre.stroke(&trace, trait_rond(couleur, 2.0));
}

fn trait_rond(couleur: Color, large: f32) -> Stroke<'static> {
    Stroke::default()
        .with_width(large)
        .with_color(couleur)
        .with_line_cap(canvas::LineCap::Round)
        .with_line_join(canvas::LineJoin::Round)
}

/// Une couleur plus pâle, sur la même teinte.
fn pale(couleur: Color, opacite: f32) -> Color {
    Color { a: couleur.a * opacite, ..couleur }
}

impl<F: Fenetre> Peinture<'_, F> {
    /// Avancée de l'entrée d'une pièce : les lignes arrivent l'une après l'autre.
    fn entree(&self, rang: usize) -> f32 {
        if self.0.entree >= ENTREE {
            return 1.0;
        }
        let t = self.0.entree.saturating_sub(abib_mouvement::cascade(rang)).as_secs_f32() / 0.26;
        1.0 - (1.0 - t.clamp(0.0, 1.0)).powi(3)
    }

    /// La lumière du survol et l'enfoncement d'une pièce, de 0 à 1.
    fn vise(&self, i: usize) -> (f32, f32) {
        let ici = Some(Endroit::Piece(i));
        let enfonce = if self.0.appui == ici { px(self.0.enfonce.valeur() / 100.0) } else { 0.0 };
        (if self.0.menu.is_none() { self.0.lueur(Endroit::Piece(i)) } else { 0.0 }, enfonce)
    }

    fn anneau(&self, c: &mut Frame, (x, y, l, h): (f32, f32, f32, f32), rayon: f32, p: &Palette) {
        // Jaune doublé d'encre : visible sur le clair comme sur le sombre.
        let large = 3.0;
        c.stroke(
            &arrondi(x - 4.0, y - 4.0, l + 8.0, h + 8.0, rayon + 4.0),
            Stroke::default().with_width(large + 2.0).with_color(teinte(p.encre, 1.0)),
        );
        c.stroke(
            &arrondi(x - 4.0, y - 4.0, l + 8.0, h + 8.0, rayon + 4.0),
            Stroke::default().with_width(large).with_color(teinte(p.ici, 1.0)),
        );
    }

    /// Le fond gris d'un contrôle. En contraste élevé, un bord le délimite.
    fn fond(&self, c: &mut Frame, forme: &Path, encre: Color, survol: f32) {
        c.fill(forme, pale(encre, 0.09 + 0.08 * survol));
        if self.0.apparence.contraste == Contraste::Eleve {
            c.stroke(forme, Stroke::default().with_width(2.0).with_color(encre));
        }
    }

    #[allow(clippy::too_many_lines, reason = "une forme par branche")]
    fn piece(&self, c: &mut Frame, i: usize, piece: &Piece<F::Quoi>, p: &Palette, vue: f32) {
        let (x, y, l, h) = piece.cadre;
        let (x, y, l, h) = (px(x), px(y), px(l), px(h));
        let vue = if piece.eteint.is_some() { vue * 0.45 } else { vue };
        let encre = teinte(p.encre, vue);
        let discret = teinte(p.encre_2, vue);
        let (survol, enfonce) = self.vise(i);
        let milieu = y + h / 2.0;
        let tenue = piece.quoi.is_some() && piece.quoi == self.0.tenue;
        let mut rayon = f32::from(Rayon::Controle.px());
        // L'appui enfonce la pièce vers son centre.
        let recul = 1.0 - 0.04 * enfonce;
        let presse = !matches!(piece.forme, Forme::Curseur(..) | Forme::Champ { .. } | Forme::Texte { .. });
        if presse && enfonce > 0.0 {
            c.push_transform();
            c.translate(Vector::new((x + l / 2.0) * (1.0 - recul), milieu * (1.0 - recul)));
            c.scale(recul);
        }
        match &piece.forme {
            Forme::Texte { style, lignes, ton } => {
                let couleur = match ton {
                    Ton::Encre => encre,
                    Ton::Discret => discret,
                    Ton::Erreur => teinte(p.irreversible, vue),
                    Ton::Sort => teinte(p.sort, vue),
                };
                let pas = f32::from(style.valeurs().ligne_px);
                let mut haut = y + pas / 2.0;
                for ligne in lignes {
                    ecrit(c, ligne, Point::new(x, haut), *style, couleur);
                    haut += pas;
                }
            }
            Forme::Hachures => {
                c.fill(&arrondi(x, y, l, h, 14.0), pale(encre, 0.06));
                let signe = Hachures::SIGNE;
                let (bande, pas) = (f32::from(signe.bande_px), f32::from(signe.pas_px));
                let mut haut = y + 6.0;
                while haut + bande + 8.0 < y + h - 4.0 {
                    let trait_ = Path::new(|t| {
                        t.move_to(Point::new(x + 6.0, haut + 8.0));
                        t.line_to(Point::new(x + 14.0, haut));
                        t.line_to(Point::new(x + 14.0, haut + bande));
                        t.line_to(Point::new(x + 6.0, haut + 8.0 + bande));
                        t.close();
                    });
                    c.fill(&trait_, teinte(p.trait_, vue));
                    haut += pas;
                }
            }
            Forme::Tete => {}
            Forme::Rubrique { ici, icone } => {
                rayon = 12.0;
                if survol > 0.0 && !ici {
                    c.fill(&arrondi(x, y, l, h, rayon), pale(encre, 0.07 * survol));
                }
                let style = if *ici { Style::TexteFort } else { Style::Texte };
                let sous = self.0.soufre.map_or(0.0, |s| couvert(s.bords(), piece.cadre.1, piece.cadre.3));
                let couleur = fondre(encre, teinte(p.sur_ici, vue), sous);
                let signe = Rectangle::new(Point::new(x + 13.0, milieu - 8.0), Size::new(16.0, 16.0));
                poser(c, icone, signe, couleur);
                let nom = tenir(&piece.nom, f64::from(l) - 52.0, style);
                ecrit(c, &nom, Point::new(x + 40.0, milieu), style, couleur);
            }
            Forme::Bouton(genre) => {
                rayon = h / 2.0;
                let forme = arrondi(x, y, l, h, rayon);
                let couleur = match genre {
                    Bouton::Principal => {
                        c.fill(&forme, pale(encre, 1.0 - 0.14 * survol));
                        teinte(p.plan, vue)
                    }
                    Bouton::Simple => {
                        self.fond(c, &forme, encre, survol);
                        encre
                    }
                    Bouton::Lien => {
                        if survol > 0.0 {
                            c.fill(&forme, pale(encre, 0.09 * survol));
                        }
                        discret
                    }
                    Bouton::Irreversible => {
                        let rouge = teinte(p.irreversible, vue);
                        c.fill(&forme, pale(rouge, 0.08 + 0.08 * survol));
                        c.stroke(&forme, Stroke::default().with_width(2.0).with_color(rouge));
                        rouge
                    }
                };
                centre(c, &piece.nom, Point::new(x + l / 2.0, milieu), Style::TexteFort, couleur);
            }
            Forme::Choix { valeur, .. } => {
                rayon = h / 2.0;
                self.fond(c, &arrondi(x, y, l, h, rayon), encre, survol);
                let texte = tenir(valeur, f64::from(l) - 44.0, Style::TexteFort);
                ecrit(c, &texte, Point::new(x + 16.0, milieu), Style::TexteFort, encre);
                chevron(c, x + l - 18.0, milieu, encre);
            }
            Forme::Bascule { oui, mot } => {
                let gauche = x + l - px(BASCULE);
                let texte = px(mesurer(mot, Style::Texte));
                ecrit(c, mot, Point::new(gauche - 10.0 - texte, milieu), Style::Texte, discret);
                let mobile = self.0.bascules.iter().find(|(q, _)| Some(q) == piece.quoi.as_ref());
                let ou = mobile.map_or(if *oui { 20.0 } else { 0.0 }, |(_, m)| px(m.valeur()));
                let part = (ou / 20.0).clamp(0.0, 1.0);
                let haut = milieu - 16.0;
                rayon = 16.0;
                let fond = arrondi(gauche, haut, px(BASCULE), 32.0, 16.0);
                c.fill(&fond, pale(encre, 0.22 + 0.78 * part));
                if self.0.apparence.contraste == Contraste::Eleve {
                    c.stroke(&fond, Stroke::default().with_width(2.0).with_color(encre));
                }
                // La pastille s'étire un peu en courant.
                let vite = mobile.map_or(0.0, |(_, m)| px(m.vitesse().abs() / 60.0).min(6.0));
                let rond = arrondi(gauche + 4.0 + ou - vite / 2.0, haut + 4.0, 24.0 + vite, 24.0, 12.0);
                let ombre = arrondi(gauche + 4.0 + ou - vite / 2.0, haut + 5.5, 24.0 + vite, 24.0, 12.0);
                c.fill(&ombre, teinte(p.ombre, 0.22 * vue));
                c.fill(&rond, teinte(p.champ, vue));
                c.fill(&rond, teinte(p.ici, vue * part));
            }
            Forme::Curseur(part, mot) => {
                let large = px(GLISSIERE);
                let forme = arrondi(x, milieu - 16.0, large, 32.0, 12.0);
                c.fill(&forme, pale(encre, 0.14));
                let ou = f32::from(*part) / 100.0 * (large - 8.0);
                c.fill(&arrondi(x, milieu - 16.0, ou + 8.0, 32.0, 12.0), encre);
                let gros = 2.0 * survol;
                c.fill(
                    &arrondi(x + ou - gros / 2.0, milieu - 16.0, 8.0 + gros, 32.0, 4.0),
                    teinte(p.ici, vue),
                );
                let texte = px(mesurer(mot, Style::Mesure));
                ecrit(c, mot, Point::new(x + l - texte, milieu), Style::Mesure, encre);
            }
            Forme::Champ { valeur, secret, indice } => {
                self.champ(c, piece, (valeur, *secret, indice), encre, tenue)
            }
            Forme::Option { ici } => {
                rayon = 20.0;
                let forme = arrondi(x, y, l, h, rayon);
                if *ici {
                    c.fill(&forme, teinte(p.ici, vue));
                } else {
                    self.fond(c, &forme, encre, survol);
                }
                if piece.alerte {
                    let bord = Stroke::default().with_width(2.0).with_color(teinte(p.irreversible, vue));
                    c.stroke(&arrondi(x + 1.0, y + 1.0, l - 2.0, h - 2.0, rayon - 1.0), bord);
                }
                let (fort, faible) =
                    if *ici { (teinte(p.sur_ici, vue), teinte(p.sur_ici, vue)) } else { (encre, discret) };
                ecrit(c, &piece.nom, Point::new(x + 18.0, y + 21.0), Style::TexteFort, fort);
                let mut haut = y + 41.0;
                for ligne in plier(&piece.detail, f64::from(l) - 60.0, |t| mesurer(t, Style::Note)) {
                    ecrit(c, &ligne, Point::new(x + 18.0, haut), Style::Note, faible);
                    haut += 18.0;
                }
            }
            Forme::Rangee { ici, droite } => {
                rayon = 14.0;
                let forme = arrondi(x, y, l, h, rayon);
                let (encre, discret) = if *ici {
                    c.fill(&forme, teinte(p.ici, vue));
                    (teinte(p.sur_ici, vue), teinte(p.sur_ici, vue))
                } else {
                    if survol > 0.0 && piece.quoi.is_some() {
                        c.fill(&forme, pale(encre, 0.06 * survol));
                    }
                    (encre, discret)
                };
                let mesure = mesurer(droite, Style::Note);
                ecrit(c, droite, Point::new(x + l - 12.0 - px(mesure), milieu), Style::Note, discret);
                let place = f64::from(l) - mesure - 40.0;
                let decale = if piece.detail.is_empty() { 0.0 } else { 10.0 };
                let nom = tenir(&piece.nom, place, Style::TexteFort);
                ecrit(c, &nom, Point::new(x + 12.0, milieu - decale), Style::TexteFort, encre);
                let detail = tenir(&piece.detail, place, Style::Note);
                ecrit(c, &detail, Point::new(x + 12.0, milieu + 10.0), Style::Note, discret);
            }
            Forme::Progres(part) => {
                c.fill(&arrondi(x, y, l, h, h / 2.0), pale(encre, 0.12));
                let (debut, large) = match part {
                    Some(part) => (0.0, l * part.clamp(0.0, 1.0)),
                    None => {
                        let t = self.0.entree.as_secs_f32() * 0.7 % 1.0;
                        (l * 0.7 * (0.5 - 0.5 * (t * std::f32::consts::TAU).cos()), l * 0.3)
                    }
                };
                c.fill(&arrondi(x + debut, y, large.max(h), h, h / 2.0), encre);
            }
            Forme::Damier(cote, cases) => {
                // Toujours sombre sur clair, avec quatre cases de marge : la norme, et ce que lisent les téléphones.
                let jour = palette(Ambiance::Jour, Contraste::Normal);
                c.fill(&arrondi(x, y, l, h, rayon), teinte(jour.champ, vue));
                let case = l / px(f64::from(u32::try_from(cote + 8).unwrap_or(1)));
                let encre = teinte(jour.encre, vue);
                for (i, _) in cases.iter().enumerate().filter(|(_, noire)| **noire) {
                    let rang = |n: usize| px(f64::from(u32::try_from(n + 4).unwrap_or(0))) * case;
                    let coin = Point::new(x + rang(i % cote), y + rang(i / cote));
                    // Un soupçon de plus : sans lui, un filet clair sépare les cases.
                    c.fill_rectangle(coin, Size::new(case + 0.3, case + 0.3), encre);
                }
            }
            Forme::Image(image) => {
                let bord = px(self.0.bandeau() - self.0.sommet() + self.0.defil.valeur());
                if let Some((image, passe)) = sous(image, ((bord - y) / h).clamp(0.0, 1.0)) {
                    let ou = Rectangle::new(Point::new(x, y + h * passe), Size::new(l, h * (1.0 - passe)));
                    c.draw_image(ou, Image::new(image).opacity(vue));
                }
            }
            Forme::Icone(octets) => {
                poser(c, octets, Rectangle::new(Point::new(x, y), Size::new(l, h)), encre);
            }
        }
        if presse && enfonce > 0.0 {
            c.pop_transform();
        }
        if tenue && self.0.anneau && self.0.menu.is_none() {
            let ou = match piece.forme {
                Forme::Bascule { .. } => (x + l - px(BASCULE), milieu - 16.0, px(BASCULE), 32.0),
                Forme::Curseur(..) => (x, milieu - 16.0, px(GLISSIERE), 32.0),
                _ => (x, y, l, h),
            };
            self.anneau(c, ou, rayon, p);
        }
    }

    fn champ(
        &self,
        c: &mut Frame,
        piece: &Piece<F::Quoi>,
        (valeur, secret, indice): (&str, bool, &str),
        encre: Color,
        tenue: bool,
    ) {
        let (x, y, l, h) = piece.cadre;
        let (x, y, l, h) = (px(x), px(y), px(l), px(h));
        let milieu = y + h / 2.0;
        self.fond(c, &arrondi(x, y, l, h, 12.0), encre, 0.0);
        if tenue {
            let bord = Stroke::default().with_width(2.0).with_color(encre);
            c.stroke(&arrondi(x + 1.0, y + 1.0, l - 2.0, h - 2.0, 11.0), bord);
        }
        let place = f64::from(l) - 28.0;
        if valeur.is_empty() && !(tenue && secret) {
            let indice = tenir(indice, place, Style::Texte);
            ecrit(c, &indice, Point::new(x + 14.0, milieu), Style::Texte, pale(encre, 0.62));
        }
        let points = "•".repeat(valeur.chars().count());
        let vu = if secret { points.as_str() } else { valeur };
        // Le texte se décale pour garder le curseur visible.
        let mut debut = 0;
        let (avant, _) = couper(vu, self.0.curseur);
        if tenue {
            while mesurer(couper(avant, debut).1, Style::Texte) > place {
                debut += 1;
            }
        }
        let mut montre = couper(vu, debut).1.to_owned();
        while mesurer(&montre, Style::Texte) > place + 4.0 && montre.pop().is_some() {}
        if let Some((de, a)) = self.0.choisi().filter(|_| tenue) {
            // La largeur du texte montré avant ce rang.
            let ou = |rang: usize| px(mesurer(couper(&montre, rang.saturating_sub(debut)).0, Style::Texte));
            let (de, a) = (ou(de), ou(a));
            c.fill_rectangle(
                Point::new(x + 14.0 + de, milieu - 12.0),
                Size::new(a - de, 24.0),
                pale(encre, 0.2),
            );
        }
        ecrit(c, &montre, Point::new(x + 14.0, milieu), Style::Texte, encre);
        if tenue && self.0.active {
            let ou = x + 14.0 + px(mesurer(couper(avant, debut).1, Style::Texte));
            c.fill_rectangle(Point::new(ou, milieu - 10.0), Size::new(2.0, 20.0), encre);
        }
    }

    fn poignee(&self, c: &mut Frame, p: &Palette) {
        let part = if self.0.active { 1.0 } else { 0.6 };
        let sur_laque = self.0.n_cote > 0;
        let sur_decor = self.0.pieces.iter().any(|p| p.forme == Forme::Tete);
        let encre = teinte(p.encre, part);
        let nom = tenir(&self.0.nom, self.0.taille.0 - 160.0, Style::TexteFort);
        if sur_laque || !sur_decor || self.0.bandeau() > 110.0 {
            let couleur = if sur_laque { teinte(p.barre_texte, part) } else { encre };
            ecrit(c, &nom, Point::new(22.0, 26.0), Style::TexteFort, couleur);
        }
        for (quoi, (x, y, l, h)) in self.0.boutons_tete() {
            let (cx, cy) = (px(x + l / 2.0), px(y + h / 2.0));
            let survol = self.0.lueur(quoi);
            let presse = self.0.appui == Some(quoi);
            let r = px(l / 2.0) * if presse { 0.88 } else { 1.0 };
            let rouge = if quoi == Endroit::Fermer { survol } else { 0.0 };
            let fond =
                fondre(pale(encre, 0.09 + 0.11 * (survol - rouge)), teinte(p.irreversible, 1.0), rouge);
            if sur_decor {
                // Sur le décor, un disque plein : le signe se lit quelle que soit l'image.
                c.fill(&Path::circle(Point::new(cx, cy), r), teinte(p.plan, 1.0));
            }
            c.fill(&Path::circle(Point::new(cx, cy), r), fond);
            let couleur = fondre(encre, teinte(p.plan, 1.0), rouge);
            let signe = Path::new(|t| match quoi {
                Endroit::Fermer => {
                    for s in [-1.0, 1.0] {
                        t.move_to(Point::new(cx - 3.5, cy - 3.5 * s));
                        t.line_to(Point::new(cx + 3.5, cy + 3.5 * s));
                    }
                }
                Endroit::Agrandir => t.rectangle(Point::new(cx - 3.5, cy - 3.5), Size::new(7.0, 7.0)),
                _ => {
                    t.move_to(Point::new(cx - 3.5, cy + 3.0));
                    t.line_to(Point::new(cx + 3.5, cy + 3.0));
                }
            });
            c.stroke(&signe, trait_rond(couleur, 2.0));
        }
    }

    fn menu(&self, c: &mut Frame, p: &Palette) -> Option<()> {
        let menu = self.0.menu.as_ref()?;
        let vue = px(menu.ouverture.valeur() / 100.0).clamp(0.0, 1.05);
        let (x, y, l, h) = menu.cadre;
        let (x, y, l, h) = (px(x), px(y), px(l), px(h));
        // Il sort du contrôle : son coin haut droit ne bouge pas.
        let e = 0.9 + 0.1 * vue;
        c.translate(Vector::new((x + l) * (1.0 - e), y * (1.0 - e)));
        c.scale(e);
        let opaque = vue.min(1.0);
        ombre(c, teinte(p.ombre, 0.16 * opaque), Rectangle { x, y, width: l, height: h }, 18.0, 7.0, 16);
        c.fill(&arrondi(x, y, l, h, 18.0), teinte(p.champ, opaque));
        let bord = if self.0.apparence.contraste == Contraste::Eleve { 1.0 } else { 0.12 };
        let filet = Stroke::default().with_width(self.trait_fin()).with_color(teinte(p.encre, bord * opaque));
        c.stroke(&arrondi(x + 0.5, y + 0.5, l - 1.0, h - 1.0, 18.0), filet);
        let pas = px(RANG_MENU);
        let mut haut = y + 6.0 - px(menu.defil);
        let (a, b) = menu.soufre.bords();
        let (a, b) = ((haut + px(a)).max(y + 2.0), (haut + px(b)).min(y + h - 2.0));
        c.fill(&arrondi(x + 6.0, a, l - 12.0, b - a, 12.0), teinte(p.ici, opaque));
        for i in menu.gardees() {
            if haut >= y - 2.0 && haut + pas <= y + h + 2.0 {
                let sous = couvert((f64::from(a), f64::from(b)), f64::from(haut), RANG_MENU);
                let couleur = fondre(teinte(p.encre, opaque), teinte(p.sur_ici, opaque), sous);
                let ici = menu.ici == Some(i);
                let style = if ici { Style::TexteFort } else { Style::Texte };
                let nom = tenir(menu.options.get(i).map_or("", String::as_str), f64::from(l) - 56.0, style);
                ecrit(c, &nom, Point::new(x + 18.0, haut + pas / 2.0), style, couleur);
                if ici {
                    let (cx, cy) = (x + l - 24.0, haut + pas / 2.0);
                    let coche = Path::new(|t| {
                        t.move_to(Point::new(cx - 5.0, cy));
                        t.line_to(Point::new(cx - 1.0, cy + 4.0));
                        t.line_to(Point::new(cx + 5.0, cy - 4.0));
                    });
                    c.stroke(&coche, trait_rond(couleur, 2.2));
                }
            }
            haut += pas;
        }
        Some(())
    }

    fn ascenseur(&self, c: &mut Frame, p: &Palette) {
        let tete = self.0.bandeau();
        let vue = self.0.taille.1 - TETE;
        if self.0.haut_page <= vue + 1.0 {
            return;
        }
        let haut = (vue - 12.0) * vue / self.0.haut_page;
        let haut = haut.min(self.0.taille.1 - tete - 12.0);
        let y = tete
            + 6.0
            + (self.0.taille.1 - tete - 12.0 - haut) * self.0.defil.valeur() / (self.0.haut_page - vue);
        let forme = arrondi(px(self.0.taille.0) - 9.0, px(y), 5.0, px(haut), 2.5);
        c.fill(&forme, teinte(p.encre, 0.28));
    }

    /// JET-005 : en contraste élevé, un filet a deux pixels.
    fn trait_fin(&self) -> f32 {
        if self.0.apparence.contraste == Contraste::Eleve { 2.0 } else { 1.0 }
    }

    fn echelle(&self) -> f32 {
        f32::from(self.0.apparence.echelle) / 100.0
    }

    fn rayon(&self) -> f32 {
        if self.0.grande { 0.0 } else { f32::from(Rayon::Fenetre.px()) }
    }

    fn dessous(&self, c: &mut Frame, taille: Size) {
        let (vue, p, rayon) = (self.0, self.0.palette(), self.rayon());
        c.fill(&arrondi(0.0, 0.0, taille.width, taille.height, rayon), teinte(p.plan, 1.0));
        if vue.n_cote > 0 {
            let coins = Radius { top_left: rayon, bottom_left: rayon, ..Radius::default() };
            let large = px(vue.gauche()) * self.echelle();
            c.fill(
                &Path::rounded_rectangle(Point::ORIGIN, Size::new(large, taille.height), coins),
                teinte(p.barre, 1.0),
            );
        }
        if !F::PLEINE {
            let bord = if vue.apparence.contraste == Contraste::Eleve { 1.0 } else { 0.14 };
            let filet = Stroke::default().with_width(self.trait_fin()).with_color(teinte(p.encre, bord));
            c.stroke(&arrondi(0.5, 0.5, taille.width - 1.0, taille.height - 1.0, rayon), filet);
        }
    }

    /// Le décor, à `BORD` des bords de la page.
    fn panneau(&self) -> (f32, f32, f32, f32) {
        let gauche = px(self.0.gauche()) + BORD;
        (gauche, BORD, px(self.0.taille.0) - gauche - BORD, px(self.0.bandeau()) - BORD)
    }

    /// Les coins du décor, repeints par-dessus : aucun des deux moteurs de rendu ne sait arrondir une image coupée.
    fn coins(&self, c: &mut Frame, p: &Palette) {
        let (x, y, l, h) = self.panneau();
        let r = f32::from(Rayon::Fenetre.px()) - BORD + 2.0;
        // Un quart de cercle en une courbe de Bézier.
        let k = r * 0.4477;
        for (cx, sx) in [(x - 0.5, 1.0), (x + l + 0.5, -1.0)] {
            for (cy, sy) in [(y - 0.5, 1.0), (y + h + 0.5, -1.0)] {
                let coin = Path::new(|t| {
                    t.move_to(Point::new(cx, cy));
                    t.line_to(Point::new(cx + r * sx, cy));
                    t.bezier_curve_to(
                        Point::new(cx + k * sx, cy),
                        Point::new(cx, cy + k * sy),
                        Point::new(cx, cy + r * sy),
                    );
                    t.close();
                });
                c.fill(&coin, teinte(p.plan, 1.0));
            }
        }
    }

    /// Le panneau de l'accueil : la Barre, qui a pris la forme d'une question.
    fn laque(&self, c: &mut Frame, p: &Palette) {
        let (x, y) = (px(self.0.gauche()), px(self.0.sommet()));
        let (l, h) = (px(self.0.taille.0.min(PANNEAU)), px(self.0.panneau.valeur()));
        ombre(c, teinte(p.ombre, 0.26), Rectangle { x, y, width: l, height: h }, 26.0, 18.0, 40);
        c.fill(&arrondi(x, y, l, h, 26.0), teinte(p.plan, 1.0));
        // Une question de confiance porte le soufre d'ABIB tout autour.
        let bord = if self.0.apparence.contraste == Contraste::Eleve { 1.0 } else { 0.12 };
        let (large, filet) =
            if F::VOILE { (3.0, teinte(p.ici, 1.0)) } else { (self.trait_fin(), teinte(p.encre, bord)) };
        let trait_ = Stroke::default().with_width(large).with_color(filet);
        c.stroke(&arrondi(x + large / 2.0, y + large / 2.0, l - large, h - large, 26.0), trait_);
    }

    fn titre(&self, c: &mut Frame, p: &Palette) {
        let vue = self.0;
        let Some(tete) = vue.pieces.iter().find(|p| p.forme == Forme::Tete) else { return };
        let gauche = px(vue.gauche() + MARGE);
        let bas = px(vue.bandeau());
        let ouvert = ((bas - 110.0) / 40.0).clamp(0.0, 1.0);
        let place = vue.decor.mur(f64::from(self.panneau().2), BANDEAU - f64::from(BORD)) - MARGE + 8.0;
        self.coins(c, p);
        let avance = self.entree(0);
        let encre = teinte(p.encre, avance);
        if ouvert > 0.0 {
            let decale = (1.0 - avance) * 14.0;
            // Un titre long prend l'écriture étroite plutôt que d'être coupé.
            let large = crate::dessin::mesurer(&tete.nom, Style::Page) > place;
            let style = if large { Style::Titre } else { Style::Page };
            let nom = tenir(&tete.nom, place, style);
            ecrit(c, &nom, Point::new(gauche - decale, bas - 60.0), style, pale(encre, ouvert));
            let etat = tenir(&tete.detail, place, Style::TexteFort);
            ecrit(
                c,
                &etat,
                Point::new(gauche - decale * 2.0, bas - 28.0),
                Style::TexteFort,
                pale(encre, ouvert),
            );
        } else {
            ecrit(
                c,
                &tenir(&tete.nom, place, Style::TexteFort),
                Point::new(gauche, 26.0),
                Style::TexteFort,
                encre,
            );
        }
    }

    fn corps(&self, rendu: &cosmic::Renderer, taille: Size) -> Vec<Geometry> {
        let laquee = self.0.palette().sur_laque();
        let (vue, e) = (self.0, self.echelle());
        let p = if F::PLEINE { &laquee } else { vue.palette() };
        let (large, haut) = (taille.width, taille.height);
        let bande =
            Rectangle::with_size(Size::new(large, if F::PLEINE { haut } else { px(vue.bandeau()) * e }));
        let mut couches = vec![vue.toiles.tete.draw_with_bounds(rendu, bande, |c| {
            c.scale(e);
            if F::PLEINE {
                self.laque(c, p);
            }
            self.titre(c, p);
            if !F::PLEINE {
                self.poignee(c, p);
            }
        })];
        let bord = Rectangle::new(Point::new(large - 12.0 * e, 0.0), Size::new(12.0 * e, haut));
        couches.push(vue.toiles.ascenseur.draw_with_bounds(rendu, bord, |c| {
            c.scale(e);
            self.ascenseur(c, p);
        }));
        let tete = px(vue.sommet());
        let zone = |x: f32, y: f32, l: f32| {
            Rectangle::new(Point::new(x * e, y * e), Size::new(l * e, (haut - y * e - 4.0).max(0.0)))
        };
        if vue.n_cote > 0 {
            let place = zone(4.0, tete, px(COTE) - 4.0);
            couches.push(vue.toiles.colonne.draw_with_bounds(rendu, place, |c| {
                c.scale(e);
                c.translate(Vector::new(0.0, tete - px(vue.defil_cote)));
                self.colonne(c, &laquee);
            }));
        }
        let gauche = px(vue.gauche());
        let dedans = if F::PLEINE { px(vue.taille.0.min(PANNEAU)) } else { large / e - gauche - 12.0 };
        let place = zone(gauche, px(vue.bandeau()), dedans);
        couches.push(vue.toiles.page.draw_with_bounds(rendu, place, |c| {
            c.scale(e);
            c.translate(Vector::new(gauche, tete - px(vue.defil.valeur())));
            self.page(c, p);
        }));
        couches
    }

    fn colonne(&self, c: &mut Frame, p: &Palette) {
        let vue = self.0;
        if let Some(soufre) = &vue.soufre {
            let (a, b) = soufre.bords();
            c.fill(&arrondi(10.0, px(a), px(COTE) - 20.0, px(b - a), 12.0), teinte(p.ici, 1.0));
        }
        for (i, piece) in vue.pieces.iter().enumerate().take(vue.n_cote) {
            self.piece(c, i, piece, p, 1.0);
        }
    }

    fn page(&self, c: &mut Frame, p: &Palette) {
        let vue = self.0;
        let (mut rang, mut dernier) = (0, f64::MIN);
        let vu = vue.defil.valeur() - 60.0..vue.defil.valeur() + vue.taille.1 + 60.0;
        for (i, piece) in vue.pieces.iter().enumerate().skip(vue.n_cote) {
            // Un rang par hauteur : le nom et sa valeur entrent ensemble.
            if piece.cadre.1 > dernier + PASTILLE {
                rang += 1;
                dernier = piece.cadre.1;
            }
            if piece.cadre.1 > vu.end || piece.cadre.1 + piece.cadre.3 < vu.start {
                continue;
            }
            let avance = self.entree(rang);
            c.push_transform();
            c.translate(Vector::new(0.0, (1.0 - avance) * 16.0));
            self.piece(c, i, piece, p, avance);
            c.pop_transform();
        }
    }
}

/// Une image, sans les lignes passées sous le bandeau : aucun moteur ne coupe une image au bord d'une toile. Rend
/// aussi la part retirée.
fn sous(image: &Points, passe: f32) -> Option<(Points, f32)> {
    let Points::Rgba { width, height, pixels, .. } = image else { return Some((image.clone(), 0.0)) };
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "une part de 0 à 1")]
    let de = ((f64::from(passe) * f64::from(*height)) as u32).min(*height);
    if de == 0 || de == *height {
        return (de == 0).then(|| (image.clone(), 0.0));
    }
    let debut = usize::try_from(u64::from(de) * u64::from(*width) * 4).ok()?;
    let reste = (debut <= pixels.len()).then(|| pixels.slice(debut..))?;
    Some((Points::from_rgba(*width, height - de, reste), px(f64::from(de) / f64::from(*height))))
}

/// Le Cran en relief. En contraste élevé, un mur nu.
///
/// Une pièce à part : le rendu au processeur ne coupe une image qu'aux bords d'un plan, pas à ceux d'une toile.
pub(crate) struct Mur<'a, F: Fenetre>(pub &'a Vue<F>);

impl<F: Fenetre> Widget<Interne<F::Message>, cosmic::Theme, cosmic::Renderer> for Mur<'_, F> {
    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, Length::Fill)
    }

    fn layout(&mut self, _: &mut Tree, _: &cosmic::Renderer, limites: &layout::Limits) -> layout::Node {
        layout::Node::new(limites.max())
    }

    fn draw(
        &self,
        _: &Tree,
        rendu: &mut cosmic::Renderer,
        _: &cosmic::Theme,
        _: &renderer::Style,
        place: Layout<'_>,
        _: mouse::Cursor,
        _: &Rectangle,
    ) {
        let vue = self.0;
        if F::VOILE {
            let zone = renderer::Quad { bounds: place.bounds(), ..Default::default() };
            rendu.fill_quad(zone, teinte(vue.palette().ombre, VOILE));
            return;
        }
        let sans_tete = !vue.pieces.iter().any(|p| p.forme == Forme::Tete);
        if sans_tete && !F::PLEINE || vue.apparence.contraste == Contraste::Eleve {
            return;
        }
        let peinture = Peinture(vue, Plan::Fond);
        let e = peinture.echelle();
        let (x, y, l, h) = if F::PLEINE {
            (0.0, 0.0, place.bounds().width / e, place.bounds().height / e)
        } else {
            peinture.panneau()
        };
        let coin = place.bounds().position();
        let zone = Rectangle::new(Point::new(coin.x + x * e, coin.y + y * e), Size::new(l * e, h * e));
        let entier =
            if F::PLEINE { f64::from(zone.height) } else { (BANDEAU - f64::from(BORD)) * f64::from(e) };
        let large = f64::from(zone.width);
        let (dx, dy, dl, dh) =
            if F::PLEINE { vue.decor.plein(large, entier) } else { vue.decor.cadre(large, entier) };
        // Le mur ne se replie pas : le bandeau le découvre.
        let glisse = (zone.height - px(entier)) * 0.4;
        let ou =
            Rectangle::new(Point::new(zone.x + px(dx), zone.y + px(dy) + glisse), Size::new(px(dl), px(dh)));
        let (avant, apres) = vue.decor.lumieres();
        rendu.with_layer(zone, |rendu| {
            rendu.draw_image(Image::new(avant.clone()), ou, zone);
        });
        if let Some((apres, part)) = apres {
            rendu.with_layer(zone, |rendu| {
                rendu.draw_image(Image::new(apres.clone()).opacity(px(part)), ou, zone)
            });
        }
    }
}

impl<F: Fenetre> canvas::Program<Interne<F::Message>, cosmic::Theme, cosmic::Renderer> for Peinture<'_, F> {
    type State = ();

    fn update(
        &self,
        (): &mut (),
        evenement: &Event,
        bords: Rectangle,
        curseur: mouse::Cursor,
    ) -> Option<Action<Interne<F::Message>>> {
        if self.1 != Plan::Corps {
            return None;
        }
        let e = f64::from(self.0.apparence.echelle) / 100.0;
        let ou = curseur.position().map(|p| (f64::from(p.x - bords.x) / e, f64::from(p.y - bords.y) / e));
        let message = match evenement {
            Event::Mouse(mouse::Event::CursorMoved { .. }) => ou.map(|(x, y)| Interne::Survol(x, y))?,
            Event::Mouse(mouse::Event::CursorLeft) => Interne::Sortie,
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) => {
                ou.map(|(x, y)| Interne::Appui(x, y))?
            }
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) => {
                ou.map(|(x, y)| Interne::Lache(x, y))?
            }
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Right)) => {
                ou.map(|(x, y)| Interne::Second(x, y))?
            }
            Event::Mouse(mouse::Event::WheelScrolled { delta }) => Interne::Molette(match delta {
                mouse::ScrollDelta::Lines { y, .. } => f64::from(-y) * 60.0,
                mouse::ScrollDelta::Pixels { y, .. } => f64::from(-y),
            }),
            _ => return None,
        };
        Some(Action::publish(message))
    }

    fn draw(
        &self,
        (): &(),
        rendu: &cosmic::Renderer,
        _: &cosmic::Theme,
        bords: Rectangle,
        _: mouse::Cursor,
    ) -> Vec<Geometry> {
        match self.1 {
            Plan::Fond => {
                vec![self.0.toiles.fond.draw(rendu, bords.size(), |c| self.dessous(c, bords.size()))]
            }
            Plan::Corps => self.corps(rendu, bords.size()),
            Plan::Menu if self.0.menu.is_some() => {
                let mut c = Frame::new(rendu, bords.size());
                c.scale(self.echelle());
                let laquee = self.0.palette().sur_laque();
                self.menu(&mut c, if F::PLEINE { &laquee } else { self.0.palette() });
                vec![c.into_geometry()]
            }
            Plan::Menu => Vec::new(),
        }
    }

    fn mouse_interaction(&self, (): &(), _: Rectangle, _: mouse::Cursor) -> mouse::Interaction {
        if self.1 != Plan::Corps {
            return mouse::Interaction::default();
        }
        match self.0.survol {
            Some(Endroit::Piece(i)) => match self.0.pieces.get(i).map(|p| (&p.forme, &p.eteint)) {
                Some((_, Some(_))) => mouse::Interaction::NotAllowed,
                Some((Forme::Champ { .. }, _)) => mouse::Interaction::Text,
                Some(_) => mouse::Interaction::Pointer,
                None => mouse::Interaction::default(),
            },
            Some(Endroit::Tete) | None => mouse::Interaction::default(),
            Some(_) => mouse::Interaction::Pointer,
        }
    }
}
