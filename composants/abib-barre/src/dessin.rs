// SPDX-License-Identifier: GPL-3.0-or-later
//! La Barre peinte. Toute valeur visuelle vient des jetons.
use std::path::PathBuf;

use abib_jetons::{Ambiance, Contraste, Couleur, Palette, Rayon, Style, palette};
use cosmic::iced::advanced::svg;
use cosmic::iced::core::image;
use cosmic::iced::font::{Family, Stretch, Weight};
use cosmic::iced::widget::canvas::gradient::Linear;
use cosmic::iced::widget::canvas::{self, Action, Event, Frame, Geometry, Path, Text};
use cosmic::iced::{Color, Font, Point, Rectangle, Size, Vector, mouse};

use crate::affichage::Message;
use crate::barre::{Barre, CHAMP, ETATS, LIGNE, Mode, TUILE, Zone};
use crate::etats::{Etats, Reseau};
use crate::textes::TEXTES;
use crate::trouve::Trouve;
use crate::volets::tenir;

const POLICES: [&[u8]; 4] = [
    include_bytes!("../polices/MonaSans-Regular.ttf"),
    include_bytes!("../polices/MonaSans-SemiBold.ttf"),
    include_bytes!("../polices/MonaSansCondensed-Bold.ttf"),
    include_bytes!("../polices/MonaSansSemiCondensed-Medium.ttf"),
];
/// Avant toute surface : la tâche `font::load` se perd tant que le moteur n'existe pas.
pub fn charger_polices() {
    let mut moteur = cosmic::iced::advanced::graphics::text::font_system()
        .write()
        .expect("aucun fil n'a paniqué en l'écrivant");
    for octets in POLICES {
        moteur.load_font(octets.into());
    }
}

fn police(style: Style) -> Font {
    let valeurs = style.valeurs();
    Font {
        family: Family::Name(match valeurs.largeur_millieme {
            750 => "Mona Sans Condensed",
            875 => "Mona Sans SemiCondensed",
            _ => "Mona Sans",
        }),
        weight: match valeurs.graisse {
            500 => Weight::Medium,
            600 => Weight::Semibold,
            700 => Weight::Bold,
            _ => Weight::Normal,
        },
        stretch: match valeurs.largeur_millieme {
            750 => Stretch::Condensed,
            875 => Stretch::SemiCondensed,
            _ => Stretch::Normal,
        },
        style: cosmic::iced::font::Style::Normal,
    }
}

fn corps(style: Style) -> f32 {
    f32::from(style.valeurs().taille_px)
}

pub fn teinte(couleur: Couleur, opacite: f32) -> Color {
    couleur.rvba(opacite).into()
}

#[allow(clippy::cast_possible_truncation, reason = "des pixels d'écran tiennent dans un f32")]
pub const fn px(valeur: f64) -> f32 {
    valeur as f32
}

#[derive(Clone, Debug)]
pub enum Icone {
    Vecteur(svg::Handle),
    Image(image::Handle),
}

impl Icone {
    pub fn lire(chemin: PathBuf) -> Self {
        if chemin.extension().is_some_and(|e| e == "svg") {
            Self::Vecteur(svg::Handle::from_path(chemin))
        } else {
            Self::Image(image::Handle::from_path(chemin))
        }
    }
}

/// Largeur d'un texte, mesurée par le moteur qui le peindra.
pub fn mesurer(texte: &str, style: Style) -> f64 {
    use cosmic::iced::advanced::graphics::text::Paragraph;
    use cosmic::iced::advanced::text::{self, Paragraph as _};
    let texte = text::Text {
        content: texte,
        bounds: Size::INFINITE,
        size: corps(style).into(),
        line_height: text::LineHeight::default(),
        font: police(style),
        align_x: text::Alignment::Left,
        align_y: cosmic::iced::alignment::Vertical::Top,
        shaping: text::Shaping::Advanced,
        wrapping: text::Wrapping::None,
        ellipsize: text::Ellipsize::None,
    };
    f64::from(Paragraph::with_text(texte).min_width()).ceil()
}

pub fn largeur_nom(nom: &str) -> f64 {
    mesurer(nom, Style::Barre).min(220.0)
}

pub struct Peinture<'a> {
    pub barre: &'a Barre,
    pub icones: &'a [Option<Icone>],
    pub heure: &'a str,
    pub etats: &'a Etats,
}

pub fn ecrit(cadre: &mut Frame, texte: &str, position: Point, style: Style, couleur: Color) {
    cadre.fill_text(Text {
        content: texte.to_owned(),
        position,
        color: couleur,
        size: corps(style).into(),
        font: police(style),
        align_y: cosmic::iced::alignment::Vertical::Center,
        shaping: cosmic::iced::advanced::text::Shaping::Advanced,
        ..Text::default()
    });
}

pub fn arrondi(x: f32, y: f32, l: f32, h: f32, rayon: f32) -> Path {
    Path::rounded_rectangle(
        Point::new(x, y),
        Size::new(l.max(0.0), h.max(0.0)),
        rayon.min(l / 2.0).min(h / 2.0).max(0.0).into(),
    )
}

/// Le Cran : deux demi-cercles autour d'un trait, la pièce de droite descendue.
fn cran(cadre: &mut Frame, x: f32, y: f32, p: &Palette, opacite: f32) {
    let blanc = teinte(p.barre_texte, opacite);
    let u = 28.0 / 24.0;
    let demi = |cx: f32, cy: f32, gauche: bool| {
        Path::new(|b| {
            let (a, z) = if gauche { (90.0_f32, 270.0_f32) } else { (-90.0, 90.0) };
            b.arc(canvas::path::Arc {
                center: Point::new(x + cx * u, y + cy * u),
                radius: 7.0 * u,
                start_angle: a.to_radians().into(),
                end_angle: z.to_radians().into(),
            });
            b.close();
        })
    };
    cadre.fill(&demi(8.0, 8.0, true), blanc);
    cadre.fill_rectangle(Point::new(x + 10.0 * u, y + u), Size::new(4.0 * u, 22.0 * u), blanc);
    cadre.fill(&demi(16.0, 16.0, false), teinte(p.ici, opacite));
}

impl Peinture<'_> {
    fn icone(&self, cadre: &mut Frame, application: usize, centre: Point, cote: f32, opacite: f32) {
        let ou =
            Rectangle::new(Point::new(centre.x - cote / 2.0, centre.y - cote / 2.0), Size::new(cote, cote));
        match self.icones.get(application).and_then(Option::as_ref) {
            Some(Icone::Vecteur(v)) => cadre.draw_svg(ou, svg::Svg::new(v.clone()).opacity(opacite)),
            Some(Icone::Image(i)) => cadre.draw_image(ou, image::Image::new(i.clone()).opacity(opacite)),
            None => {
                let p = palette(Ambiance::Jour, Contraste::Normal);
                cadre.fill(
                    &arrondi(ou.x, ou.y, cote, cote, f32::from(Rayon::Controle.px())),
                    teinte(p.barre_texte, 0.16 * opacite),
                );
                let lettre: String = self.barre.applications[application].nom.chars().take(1).collect();
                ecrit(
                    cadre,
                    &lettre,
                    Point::new(ou.x + cote * 0.34, centre.y),
                    Style::TexteFort,
                    teinte(p.barre_texte, opacite),
                );
            }
        }
    }

    fn etats(&self, cadre: &mut Frame, a: Point, p: &Palette, opacite: f32) {
        let blanc = teinte(p.barre_texte, opacite);
        let reseau: &'static [u8] = match self.etats.reseau {
            Reseau::Fil => include_bytes!("../../../design/icones/cable.svg"),
            Reseau::Sans => include_bytes!("../../../design/icones/wifi.svg"),
            Reseau::Coupe => include_bytes!("../../../design/icones/wifi-coupe.svg"),
        };
        let ou = Rectangle::new(Point::new(a.x, a.y - 9.0), Size::new(18.0, 18.0));
        cadre.draw_svg(
            ou,
            svg::Svg::new(svg::Handle::from_memory(reseau))
                .color(teinte(p.barre_texte, 1.0))
                .opacity(opacite),
        );
        if let Some((pour_cent, charge)) = self.etats.batterie {
            let trait_ = canvas::Stroke::default().with_width(1.5).with_color(blanc);
            cadre.stroke(&arrondi(a.x + 30.0, a.y - 6.0, 23.0, 12.0, 3.5), trait_);
            cadre.fill(&arrondi(a.x + 54.5, a.y - 2.5, 2.0, 5.0, 1.0), blanc);
            let plein = 19.0 * f32::from(pour_cent.min(100)) / 100.0;
            cadre.fill(
                &arrondi(a.x + 32.0, a.y - 4.0, plein.max(2.0), 8.0, 2.0),
                if charge { teinte(p.ici, opacite) } else { blanc },
            );
        }
    }

    /// Rend les noms, rognés chacun dans sa place.
    fn applications(
        &self,
        cadre: &mut Frame,
        rendu: &cosmic::Renderer,
        coupe: Rectangle,
        p: &Palette,
        opacite: f32,
    ) -> Vec<Geometry> {
        let (l, h) = (coupe.width, coupe.height);
        let mut noms = Vec::new();
        let bas = h - 64.0;
        cran(cadre, 18.0, bas + 18.0, p, opacite);
        let (debut, fin) = self.barre.soufre.bords();
        if fin - debut > 1.0 {
            let (x, large) = (px(debut), px(fin - debut));
            cadre.fill(&arrondi(x, bas + 8.0, large, 48.0, 17.0), teinte(p.ici, opacite));
        }
        let mut x = Barre::DEBUT;
        for place in &self.barre.places {
            let large = place.largeur.valeur();
            let taille = px(TUILE * place.appui.valeur() / 100.0 * (large / 54.0).clamp(0.0, 1.0));
            let centre =
                Point::new(px(x) + 24.0 * px((large / 54.0).min(1.0)), bas + 32.0 - px(place.leve.valeur()));
            self.icone(cadre, place.application, centre, taille, opacite);
            if large > 70.0 {
                let nom = &self.barre.applications[place.application].nom;
                let place_nom = Rectangle::new(
                    Point::new(coupe.x + px(x) + 50.0, coupe.y + bas),
                    Size::new(px(large) - 60.0, 64.0),
                );
                let mut c = Frame::with_bounds(rendu, place_nom);
                ecrit(
                    &mut c,
                    nom,
                    Point::new(place_nom.x + 2.0, place_nom.y + 32.0),
                    Style::Barre,
                    teinte(p.sur_ici, opacite),
                );
                noms.push(c.into_geometry());
            } else if place.fenetres > 0 {
                cadre.fill(
                    &arrondi(centre.x - 3.0, bas + 57.0, 6.0, 3.0, 1.5),
                    teinte(p.barre_texte, 0.7 * opacite),
                );
            }
            x += large;
        }
        if self.barre.reste > 0 {
            let texte = format!("+{}", self.barre.reste);
            ecrit(
                cadre,
                &texte,
                Point::new(px(x) + 12.0, bas + 32.0),
                Style::Barre,
                teinte(p.barre_texte, opacite),
            );
        }
        let mut gauche = l - px(self.barre.etats()) + 8.0;
        for (mot, _, sort) in self.barre.marques() {
            let encre = if sort { p.barre_sort } else { p.barre_texte };
            ecrit(cadre, &mot, Point::new(gauche + 6.0, bas + 32.0), Style::Barre, teinte(encre, opacite));
            gauche += px(self.barre.largeur_marque(&mot));
        }
        self.annonce(cadre, l, p, opacite);
        self.etats(cadre, Point::new(l - px(ETATS) + 16.0, bas + 32.0), p, opacite);
        ecrit(
            cadre,
            self.heure,
            Point::new(l - 60.0, bas + 32.0),
            Style::Barre,
            teinte(p.barre_texte, opacite),
        );
        noms
    }

    fn recherche(&self, cadre: &mut Frame, l: f32, h: f32, p: &Palette, opacite: f32) {
        let lignes = px(LIGNE) * f32::from(u8::try_from(self.barre.lignes.len()).unwrap_or(u8::MAX));
        let (champ, base) =
            if self.barre.en_haut { (0.0, px(CHAMP)) } else { (h - px(CHAMP), h - px(CHAMP) - lignes) };
        if !self.barre.lignes.is_empty() {
            let (a, b) = self.barre.soufre_lignes.bords();
            cadre.fill(&arrondi(10.0, base + px(a), l - 20.0, px(b - a), 16.0), teinte(p.ici, opacite));
        }
        for (i, ligne) in self.barre.lignes.iter().enumerate() {
            let y = base + px(ligne.y.valeur() + LIGNE / 2.0);
            if y < 0.0 || y > h {
                continue;
            }
            let arrivee = 1.0 - px((ligne.y.valeur() - ligne.y.cible()).abs() / 46.0).min(1.0);
            let o = opacite * arrivee;
            let choisie = i == self.barre.choix;
            let web = ligne.quoi == Trouve::Web;
            let encre = if choisie {
                p.sur_ici
            } else if web {
                p.barre_sort
            } else {
                p.barre_texte
            };
            if let Trouve::Application(a) = ligne.quoi {
                self.icone(cadre, a, Point::new(46.0, y), px(TUILE), o);
            } else {
                let cote = px(TUILE);
                let fond = if choisie { teinte(p.barre, o) } else { teinte(p.barre_texte, 0.12 * o) };
                cadre.fill(&arrondi(46.0 - cote / 2.0, y - cote / 2.0, cote, cote, 13.0), fond);
                crate::volets::glyphe(
                    cadre,
                    self.barre,
                    ligne.quoi,
                    Point::new(46.0, y),
                    teinte(p.barre_texte, o),
                );
            }
            let nature = tenir(&self.barre.nature(ligne.quoi), 260.0, Style::Note);
            let droite = l - 28.0 - px(mesurer(&nature, Style::Note));
            ecrit(cadre, &nature, Point::new(droite, y), Style::Note, teinte(encre, 0.7 * o));
            let nom = tenir(&self.barre.nom(ligne.quoi), f64::from(droite) - 98.0, Style::Texte);
            ecrit(cadre, &nom, Point::new(82.0, y), Style::Texte, teinte(encre, o));
        }
        let y = champ + 36.0;
        let trait_ = canvas::Stroke::default()
            .with_width(3.0)
            .with_color(teinte(p.ici, opacite))
            .with_line_cap(canvas::LineCap::Round);
        cadre.stroke(&Path::circle(Point::new(37.0, y - 2.0), 8.0), trait_);
        cadre.stroke(&Path::line(Point::new(43.5, y + 4.5), Point::new(49.0, y + 10.0)), trait_);
        let vide = self.barre.requete.is_empty();
        let montre = if vide { TEXTES.question } else { &self.barre.requete };
        ecrit(
            cadre,
            montre,
            Point::new(if vide { 74.0 } else { 68.0 }, y),
            Style::Titre,
            teinte(p.barre_texte, opacite * if vide { 0.45 } else { 1.0 }),
        );
        if let Some(rien) = self.barre.rien() {
            let gauche = l - 28.0 - px(mesurer(&rien, Style::Note));
            ecrit(cadre, &rien, Point::new(gauche, y), Style::Note, teinte(p.barre_texte, 0.65 * opacite));
        }
        let fin = if vide { 0.0 } else { px(mesurer(&self.barre.requete, Style::Titre)) };
        cadre.fill(&arrondi(67.0 + fin, y - 16.0, 3.0, 32.0, 1.5), teinte(p.ici, opacite));
    }
}

impl canvas::Program<Message, cosmic::Theme, cosmic::Renderer> for Peinture<'_> {
    type State = ();

    fn update(
        &self,
        (): &mut (),
        evenement: &Event,
        bords: Rectangle,
        curseur: mouse::Cursor,
    ) -> Option<Action<Message>> {
        let zone = curseur.position_in(bords).and_then(|p| self.barre.zone(p.x.into(), p.y.into()));
        // Un curseur tenu continue hors de la Barre : la position compte même sans zone.
        let x = curseur.position().map_or(0.0, |p| f64::from(p.x - bords.x) - self.barre.cadre().0);
        let message = match evenement {
            Event::Mouse(mouse::Event::CursorMoved { .. }) => Message::Survol(zone, x),
            Event::Mouse(mouse::Event::CursorLeft) => Message::Survol(None, x),
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) => Message::Appui(zone?, x),
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) => Message::Clic(zone),
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Right)) => Message::Menu(zone),
            Event::Mouse(mouse::Event::WheelScrolled { delta }) if self.barre.mode == Mode::Tiroir => {
                let (mouse::ScrollDelta::Lines { y, .. } | mouse::ScrollDelta::Pixels { y, .. }) = delta;
                Message::Defiler(*y < 0.0)
            }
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
        let p = palette(Ambiance::Jour, Contraste::Normal);
        let mut cadre = Frame::new(rendu, bords.size());
        let (x, y, l, h) = self.barre.cadre();
        let (x, y, l, h) = (px(x), px(y), px(l), px(h));
        let rayon = f32::from(Rayon::Barre.px());
        // L'ombre : des anneaux, plus pâles en s'éloignant. Rien sous la Barre : empiler des aires pleines
        // repeignait douze fois la surface à chaque image.
        for i in 0..8_i16 {
            let e = f32::from(i) * 2.0 - 5.0;
            let opacite = 1.0 - (1.0 - 0.026_f32).powf((10.0 - e).min(11.0));
            let anneau = Path::new(|c| {
                for bord in [e + 1.0, e - 1.0] {
                    let (l, h) = (l + bord * 2.0, h + bord * 2.0);
                    c.rounded_rectangle(
                        Point::new(x - bord, y - bord + 5.0),
                        Size::new(l, h),
                        (rayon + bord).into(),
                    );
                }
            });
            let fond =
                canvas::Fill { style: teinte(p.sur_ici, opacite).into(), rule: canvas::fill::Rule::EvenOdd };
            cadre.fill(&anneau, fond);
        }
        let laque = Linear::new(Point::new(0.0, y), Point::new(0.0, y + h))
            .add_stop(0.0, teinte(p.barre_forme, 1.0))
            .add_stop(1.0, teinte(p.barre, 1.0));
        cadre.fill(&arrondi(x, y, l, h, rayon), canvas::Fill::from(laque));
        let reflet = canvas::Stroke::default().with_width(1.0).with_color(teinte(p.barre_texte, 0.1));
        cadre.stroke(&arrondi(x + 0.5, y + 0.5, l - 1.0, h - 1.0, rayon), reflet);
        let vues = self.barre.volets.each_ref().map(|v| px(v.valeur() / 100.0).clamp(0.0, 1.0));
        let volet = vues.into_iter().fold(0.0, f32::max);
        // Des couches séparées : une zone rognée collée dans un cadre passe sous ses formes.
        let mut couches = vec![cadre.into_geometry()];
        let coupe = Rectangle::new(Point::new(x, y), Size::new(l, h));
        let origine = Vector::new(x, y);
        if volet < 0.6 {
            let mut c = Frame::with_bounds(rendu, coupe);
            c.translate(origine);
            let noms = self.applications(&mut c, rendu, coupe, p, 1.0 - volet / 0.6);
            couches.push(c.into_geometry());
            couches.extend(noms);
        }
        for (mode, vue) in Mode::VOLETS.into_iter().zip(vues).filter(|(_, vue)| *vue > 0.4) {
            let mut c = Frame::with_bounds(rendu, coupe);
            c.translate(origine + Vector::new(0.0, (1.0 - vue) * 14.0));
            let opacite = (vue - 0.4) / 0.6;
            if mode == Mode::Recherche {
                self.recherche(&mut c, l, h, p, opacite);
            } else if mode == Mode::Tiroir {
                self.feuille(&mut c, coupe.size(), p, opacite);
            } else {
                self.volet(&mut c, coupe.size(), mode, opacite);
            }
            couches.push(c.into_geometry());
        }
        couches
    }

    fn mouse_interaction(&self, (): &(), bords: Rectangle, curseur: mouse::Cursor) -> mouse::Interaction {
        match curseur.position_in(bords).and_then(|p| self.barre.zone(p.x.into(), p.y.into())) {
            Some(Zone::Champ) if self.barre.mode == Mode::Recherche => mouse::Interaction::Text,
            _ => mouse::Interaction::default(),
        }
    }
}
