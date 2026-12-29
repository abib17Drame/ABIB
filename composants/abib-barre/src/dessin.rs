// SPDX-License-Identifier: GPL-3.0-or-later
//! La Barre peinte. Toute valeur visuelle vient des jetons.
use std::path::PathBuf;
use std::sync::LazyLock;

use abib_jetons::{Palette, Rayon, Style};
use cosmic::iced::advanced::svg;
use cosmic::iced::core::image;
use cosmic::iced::widget::canvas::{self, Action, Event, Frame, Geometry, Path};
use cosmic::iced::{Point, Rectangle, Size, Vector, mouse, touch};

use crate::affichage::Message;
use crate::barre::{BANDE, Barre, CHAMP, ETATS, LIGNE, Mode, TUILE, Zone};
use crate::etats::{Etats, Reseau};
use crate::pages::hachures;
use crate::textes::TEXTES;
use crate::trouve::Trouve;
use crate::volets::tenir;

/// La session prêtée : son dossier vit en mémoire et part avec elle.
pub static INVITE: LazyLock<bool> =
    LazyLock::new(|| std::env::var_os("HOME").is_some_and(|m| m == "/run/abib-invite"));

pub use abib_widgets::dessin::{arrondi, charger_polices, couvert, ecrit, fondre, mesurer, px, teinte};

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

pub fn largeur_nom(nom: &str) -> f64 {
    mesurer(nom, Style::Barre).min(220.0)
}

/// L'opacité des textes secondaires. `les_textes_pales_restent_lisibles` la mesure (JET-003, A11-004).
pub const DISCRET: f32 = 0.65;

pub struct Peinture<'a> {
    pub barre: &'a Barre,
    pub icones: &'a [Option<Icone>],
    pub heure: &'a str,
    pub etats: &'a Etats,
}

/// Une forme qui bouge. Le dessin sans carte graphique efface juste ce qu'elle couvrait : son bord adouci tombe une fois
/// sur deux dehors et laissait un trait. Le tour transparent agrandit ce qui s'efface.
pub fn mobile(cadre: &mut Frame, [x, y, l, h]: [f32; 4], rayon: f32, couleur: cosmic::iced::Color) {
    cadre.fill_rectangle(
        Point::new(x - 2.0, y - 2.0),
        Size::new(l + 4.0, h + 4.0),
        cosmic::iced::Color { a: 0.0, ..couleur },
    );
    cadre.fill(&arrondi(x, y, l, h, rayon), couleur);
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
    fn echelle(&self) -> f32 {
        px(self.barre.echelle())
    }

    /// Une couche rognée. Elle se compte, comme tout le reste, à la taille d'origine du texte.
    fn cadre(&self, rendu: &cosmic::Renderer, ou: Rectangle) -> Frame {
        let mut cadre = Frame::with_bounds(rendu, ou * self.echelle());
        cadre.scale(self.echelle());
        cadre
    }

    fn sous(&self, bords: Rectangle, curseur: mouse::Cursor) -> Option<Zone> {
        let e = self.barre.echelle();
        let p = curseur.position_in(bords)?;
        self.barre.zone(f64::from(p.x) / e, f64::from(p.y) / e)
    }

    fn icone(
        &self,
        cadre: &mut Frame,
        application: usize,
        centre: Point,
        cote: f32,
        p: &Palette,
        opacite: f32,
    ) {
        let ou =
            Rectangle::new(Point::new(centre.x - cote / 2.0, centre.y - cote / 2.0), Size::new(cote, cote));
        match self.icones.get(application).and_then(Option::as_ref) {
            Some(Icone::Vecteur(v)) => cadre.draw_svg(ou, svg::Svg::new(v.clone()).opacity(opacite)),
            Some(Icone::Image(i)) => cadre.draw_image(ou, image::Image::new(i.clone()).opacity(opacite)),
            None => {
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
        let milieu = h / 2.0;
        let mut noms = Vec::new();
        cran(cadre, 18.0, milieu - 14.0, p, opacite);
        // Le soufre se compte depuis la première place, et les places sont au milieu de l'écran.
        let decalage = self.barre.debut() - Barre::DEBUT;
        let (debut, fin) = self.barre.soufre.bords();
        let (debut, fin) = (debut + decalage, fin + decalage);
        if fin - debut > 1.0 {
            let (x, large) = (px(debut), px(fin - debut));
            mobile(cadre, [x, milieu - 22.0, large, 44.0], 15.0, teinte(p.ici, opacite));
        }
        let mut x = self.barre.debut();
        for place in &self.barre.places {
            let large = place.largeur.valeur();
            let taille = px(TUILE * place.appui.valeur() / 100.0 * (large / 54.0).clamp(0.0, 1.0));
            let centre =
                Point::new(px(x) + 24.0 * px((large / 54.0).min(1.0)), milieu - px(place.leve.valeur()));
            self.icone(cadre, place.application, centre, taille, p, opacite);
            if large > 70.0 {
                let nom = &self.barre.applications[place.application].nom;
                let place_nom = Rectangle::new(
                    Point::new(coupe.x + px(x) + 50.0, coupe.y),
                    Size::new(px(large) - 60.0, h),
                );
                let sous = couvert((debut, fin), x, large);
                let mut c = self.cadre(rendu, place_nom);
                ecrit(
                    &mut c,
                    nom,
                    Point::new(place_nom.x + 2.0, place_nom.y + milieu),
                    Style::Barre,
                    fondre(teinte(p.barre_texte, opacite), teinte(p.sur_ici, opacite), sous),
                );
                noms.push(c.into_geometry());
            } else if place.fenetres > 0 {
                cadre.fill(
                    &arrondi(centre.x - 3.0, h - 7.0, 6.0, 3.0, 1.5),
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
                Point::new(px(x) + 12.0, milieu),
                Style::Barre,
                teinte(p.barre_texte, opacite),
            );
        }
        let mut gauche = l - px(self.barre.etats()) + 8.0;
        for (mot, _, sort) in self.barre.marques() {
            let encre = if sort { p.barre_sort } else { p.barre_texte };
            ecrit(cadre, &mot, Point::new(gauche + 6.0, milieu), Style::Barre, teinte(encre, opacite));
            gauche += px(self.barre.largeur_marque(&mot));
        }
        self.etats(cadre, Point::new(l - px(ETATS) + 16.0, milieu), p, opacite);
        ecrit(cadre, self.heure, Point::new(l - 60.0, milieu), Style::Barre, teinte(p.barre_texte, opacite));
        noms
    }

    fn recherche(&self, cadre: &mut Frame, l: f32, h: f32, p: &Palette, opacite: f32) {
        let lignes = px(LIGNE) * f32::from(u8::try_from(self.barre.lignes.len()).unwrap_or(u8::MAX));
        let (champ, base) =
            if self.barre.en_haut { (0.0, px(CHAMP)) } else { (h - px(CHAMP), h - px(CHAMP) - lignes) };
        if !self.barre.lignes.is_empty() {
            let (a, b) = self.barre.soufre_lignes.bords();
            mobile(cadre, [10.0, base + px(a), l - 20.0, px(b - a)], 16.0, teinte(p.ici, opacite));
        }
        for ligne in &self.barre.lignes {
            let y = base + px(ligne.y.valeur() + LIGNE / 2.0);
            if y < 0.0 || y > h {
                continue;
            }
            let arrivee = 1.0 - px((ligne.y.valeur() - ligne.y.cible()).abs() / 46.0).min(1.0);
            let o = opacite * arrivee;
            let sous = couvert(self.barre.soufre_lignes.bords(), ligne.y.valeur(), LIGNE);
            let web = ligne.quoi == Trouve::Web;
            let repos = teinte(if web { p.barre_sort } else { p.barre_texte }, 1.0);
            let encre = fondre(repos, teinte(p.sur_ici, 1.0), sous);
            let pale = |part: f32| cosmic::iced::Color { a: part, ..encre };
            if let Trouve::Application(a) = ligne.quoi {
                self.icone(cadre, a, Point::new(46.0, y), px(TUILE), p, o);
            } else {
                let cote = px(TUILE);
                let fond = pale(0.12 * o);
                cadre.fill(&arrondi(46.0 - cote / 2.0, y - cote / 2.0, cote, cote, 13.0), fond);
                crate::volets::glyphe(cadre, self.barre, ligne.quoi, Point::new(46.0, y), pale(o));
            }
            let nature = tenir(&self.barre.nature(ligne.quoi), 260.0, Style::Note);
            let droite = l - 28.0 - px(mesurer(&nature, Style::Note));
            ecrit(cadre, &nature, Point::new(droite, y), Style::Note, pale(self.barre.note(ligne.quoi) * o));
            let nom = tenir(&self.barre.nom(ligne.quoi), f64::from(droite) - 98.0, Style::Texte);
            ecrit(cadre, &nom, Point::new(82.0, y), Style::Texte, pale(o));
        }
        let y = champ + 36.0;
        let croix = Rectangle::new(Point::new(l - 37.0, y - 7.0), Size::new(14.0, 14.0));
        if self.barre.survol == Some(Zone::Fermer) {
            cadre.fill(&Path::circle(croix.center(), 18.0), teinte(p.barre_texte, 0.1 * opacite));
        }
        crate::volets::poser(
            cadre,
            crate::volets::dessin(Zone::Fermer, true),
            croix,
            teinte(p.barre_texte, opacite),
        );
        let trait_ = canvas::Stroke::default()
            .with_width(3.0)
            .with_color(teinte(p.barre_texte, DISCRET * opacite))
            .with_line_cap(canvas::LineCap::Round);
        cadre.stroke(&Path::circle(Point::new(37.0, y - 2.0), 8.0), trait_);
        cadre.stroke(&Path::line(Point::new(43.5, y + 4.5), Point::new(49.0, y + 10.0)), trait_);
        let vide = self.barre.requete.is_empty();
        let montre = if vide { TEXTES.question } else { &self.barre.requete };
        ecrit(
            cadre,
            montre,
            Point::new(if vide { 74.0 } else { 68.0 }, y),
            Style::Recherche,
            teinte(p.barre_texte, opacite * if vide { self.barre.pale(DISCRET) } else { 1.0 }),
        );
        if let Some(rien) = self.barre.rien() {
            let gauche = l - 64.0 - px(mesurer(&rien, Style::Note));
            ecrit(
                cadre,
                &rien,
                Point::new(gauche, y),
                Style::Note,
                teinte(p.barre_texte, self.barre.pale(DISCRET) * opacite),
            );
        }
        let fin = if vide { 0.0 } else { px(mesurer(&self.barre.requete, Style::Recherche)) };
        cadre.fill(&arrondi(67.0 + fin, y - 13.0, 2.0, 26.0, 1.0), teinte(p.barre_texte, opacite));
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
        let zone = self.sous(bords, curseur);
        // Un curseur tenu continue hors de la Barre : la position compte même sans zone.
        let e = self.barre.echelle();
        let gauche = self.barre.cadre().0;
        let x = curseur.position().map_or(0.0, |p| f64::from(p.x - bords.x) / e - gauche);
        let bande = || {
            let p = curseur.position_in(bords)?;
            let dans = f64::from(p.y) / e - self.barre.bande();
            (0.0..=BANDE).contains(&dans).then_some(f64::from(p.x) / e)
        };
        let message = match evenement {
            Event::Mouse(mouse::Event::CursorMoved { .. }) => Message::Survol(zone, x, bande()),
            Event::Mouse(mouse::Event::CursorLeft) => Message::Sortie,
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) => Message::Appui(zone?, x),
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) => Message::Clic(zone),
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Right)) => Message::Menu(zone),
            Event::Touch(touch::Event::FingerPressed { position, .. }) => {
                let doigt = mouse::Cursor::Available(*position);
                let x = f64::from(position.x - bords.x) / e - gauche;
                Message::Appui(self.sous(bords, doigt)?, x)
            }
            Event::Touch(touch::Event::FingerLifted { position, .. }) => {
                Message::Clic(self.sous(bords, mouse::Cursor::Available(*position)))
            }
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
        _: Rectangle,
        _: mouse::Cursor,
    ) -> Vec<Geometry> {
        let p = &self.barre.palette();
        if self.barre.cachee {
            return Vec::new();
        }
        let vues = self.barre.volets.each_ref().map(|v| px(v.valeur() / 100.0).clamp(0.0, 1.0));
        // La matière est peinte dessous, par `matiere`. Ici, ce qui s'écrit dessus.
        let bande = Rectangle::new(
            Point::new(0.0, px(self.barre.bande())),
            Size::new(px(self.barre.ecran), px(BANDE)),
        );
        let mut c = self.cadre(rendu, bande);
        c.translate(Vector::new(0.0, bande.y));
        // Au déverrouillage, tout monte avec la matière.
        let niveau = self.barre.niveau().min(1.0);
        let cache = if self.barre.en_haut { 0.0 } else { (1.0 - niveau) * bande.height };
        c.translate(Vector::new(0.0, cache));
        let montee = Rectangle { y: bande.y + cache, ..bande };
        let noms = self.applications(&mut c, rendu, montee, p, niveau);
        // Dans la marge, sous rien d'écrit : chez l'Invité, tout est provisoire (CPT-006).
        if *INVITE {
            let marge = Rectangle::new(Point::new(5.0, 4.0), Size::new(8.0, bande.height - 8.0));
            hachures(&mut c, marge, teinte(p.barre_texte, 0.7));
        }
        let mut couches = vec![c.into_geometry()];
        couches.extend(noms);
        if !self.barre.goutte_visible() {
            return couches;
        }
        let (x, y, l, h) = self.barre.cadre();
        let (x, y, l, h) = (px(x), px(y), px(l), px(h));
        // Tant que la goutte tient à la bande, elle n'écrit rien par-dessus.
        let (haut, bas) =
            if self.barre.en_haut { (y.max(px(BANDE)), y + h) } else { (y, (y + h).min(bande.y)) };
        let coupe = Rectangle::new(Point::new(x, haut), Size::new(l, (bas - haut).max(1.0)));
        let sortie = self.barre.sortie();
        let taille = Size::new(l, h);
        let origine = Vector::new(x, y);
        if self.barre.annonce.is_some() {
            let mut c = self.cadre(rendu, coupe);
            c.translate(origine);
            self.annonce(&mut c, l, p, sortie);
            couches.push(c.into_geometry());
        }
        for (mode, vue) in Mode::VOLETS.into_iter().zip(vues).filter(|(_, vue)| *vue > 0.4) {
            let mut c = self.cadre(rendu, coupe);
            c.translate(origine + Vector::new(0.0, (1.0 - vue) * 14.0));
            let opacite = (vue - 0.4) / 0.6 * sortie;
            if mode == Mode::Recherche {
                self.recherche(&mut c, l, h, p, opacite);
            } else if mode == Mode::Tiroir {
                self.feuille(&mut c, taille, p, opacite);
            } else {
                self.volet(&mut c, taille, mode, opacite);
            }
            couches.push(c.into_geometry());
        }
        couches
    }

    fn mouse_interaction(&self, (): &(), bords: Rectangle, curseur: mouse::Cursor) -> mouse::Interaction {
        match self.sous(bords, curseur) {
            Some(Zone::Champ) if self.barre.mode == Mode::Recherche => mouse::Interaction::Text,
            _ => mouse::Interaction::default(),
        }
    }
}
