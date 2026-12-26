// SPDX-License-Identifier: GPL-3.0-or-later
//! Choisir une zone de l'écran, au clavier ou à la souris (AUD-007).
use abib_jetons::{Palette, Rayon, Style};
use cosmic::iced::widget::canvas::{self, Action, Frame, Geometry};
use cosmic::iced::{Event, Point, Rectangle, Size, mouse};

use crate::affichage::Message;
use crate::clavier::Frappe;
use crate::dessin::{arrondi, mesurer, px, teinte};
use crate::services::textes;
use crate::volets::centre;

const PAS: f64 = 8.0;
/// En dessous, un clic de souris n'a rien dessiné.
const MINIMUM: f64 = 16.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum GesteZone {
    Appui(f64, f64),
    Glisse(f64, f64),
    Lache,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fin {
    Prendre,
    Annuler,
}

/// Une zone, dans les unités de l'écran du bureau.
#[derive(Clone, Debug, PartialEq)]
pub struct Zoneur {
    ecran: (f64, f64),
    /// Gauche, haut, largeur, hauteur.
    pub cadre: (f64, f64, f64, f64),
    /// Les flèches changent la taille au lieu de la place.
    pub taille: bool,
    depart: Option<(f64, f64)>,
}

impl Zoneur {
    /// Le milieu de l'écran : visible, et à égale distance de tout.
    pub fn nouveau(ecran: (f64, f64)) -> Self {
        let (l, h) = ecran;
        Self { ecran, cadre: (l / 4.0, h / 4.0, l / 2.0, h / 2.0), taille: false, depart: None }
    }

    fn bouger(&mut self, (dx, dy): (f64, f64)) {
        let (x, y, l, h) = self.cadre;
        let (large, haut) = self.ecran;
        self.cadre = if self.taille {
            (x, y, (l + dx).clamp(MINIMUM, large - x), (h + dy).clamp(MINIMUM, haut - y))
        } else {
            ((x + dx).clamp(0.0, large - l), (y + dy).clamp(0.0, haut - h), l, h)
        };
    }

    pub fn frapper(&mut self, frappe: &Frappe) -> Option<Fin> {
        match frappe {
            Frappe::Gauche => self.bouger((-PAS, 0.0)),
            Frappe::Droite => self.bouger((PAS, 0.0)),
            Frappe::Haut => self.bouger((0.0, -PAS)),
            Frappe::Bas => self.bouger((0.0, PAS)),
            Frappe::Suivant | Frappe::Precedent => self.taille = !self.taille,
            Frappe::Valider | Frappe::Moment => return Some(Fin::Prendre),
            Frappe::Echap => return Some(Fin::Annuler),
            Frappe::Effacer | Frappe::Texte(_) => {}
        }
        None
    }

    /// À la souris, on dessine la zone. La lâcher la prend.
    pub fn pointer(&mut self, geste: GesteZone) -> Option<Fin> {
        match geste {
            GesteZone::Appui(x, y) => self.depart = Some((x, y)),
            GesteZone::Glisse(x, y) => {
                let (a, b) = self.depart?;
                let (x, y) = (x.clamp(0.0, self.ecran.0), y.clamp(0.0, self.ecran.1));
                if (x - a).abs() >= MINIMUM && (y - b).abs() >= MINIMUM {
                    self.cadre = (a.min(x), b.min(y), (x - a).abs(), (y - b).abs());
                }
            }
            GesteZone::Lache => {
                let (a, b) = self.depart.take()?;
                let (x, y, l, h) = self.cadre;
                // Un simple clic n'a pas dessiné : la zone d'avant reste, rien n'est pris.
                let touche = |v: f64, d: f64, t: f64| (v - d).abs() < 1.0 || (v + t - d).abs() < 1.0;
                return (touche(x, a, l) && touche(y, b, h)).then_some(Fin::Prendre);
            }
        }
        None
    }

    /// Ce qu'il faut rogner de l'image, à gauche, à droite, en haut, en bas.
    #[allow(clippy::cast_possible_truncation, reason = "des pixels d'écran, bornés par sa taille")]
    pub fn marges(&self, (large, haut): (i32, i32)) -> [i32; 4] {
        let (x, y, l, h) = self.cadre;
        let (en_x, en_y) = (f64::from(large) / self.ecran.0, f64::from(haut) / self.ecran.1);
        let pixels = |v: f64| v.round() as i32;
        [
            pixels(x * en_x).max(0),
            (large - pixels((x + l) * en_x)).max(0),
            pixels(y * en_y).max(0),
            (haut - pixels((y + h) * en_y)).max(0),
        ]
    }
}

/// La surface qui couvre l'écran pendant le choix.
pub struct Voile<'a> {
    pub zoneur: &'a Zoneur,
    pub palette: Palette,
}

impl canvas::Program<Message, cosmic::Theme, cosmic::Renderer> for Voile<'_> {
    type State = ();

    fn update(
        &self,
        (): &mut (),
        evenement: &Event,
        _: Rectangle,
        curseur: mouse::Cursor,
    ) -> Option<Action<Message>> {
        let ici = curseur.position().map(|p| (f64::from(p.x), f64::from(p.y)));
        let geste = match evenement {
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) => {
                ici.map(|(x, y)| GesteZone::Appui(x, y))
            }
            Event::Mouse(mouse::Event::CursorMoved { .. }) => ici.map(|(x, y)| GesteZone::Glisse(x, y)),
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) => Some(GesteZone::Lache),
            _ => None,
        };
        geste.map(|g| Action::publish(Message::Zone(g)))
    }

    fn draw(
        &self,
        (): &(),
        rendu: &cosmic::Renderer,
        _: &cosmic::Theme,
        bords: Rectangle,
        _: mouse::Cursor,
    ) -> Vec<Geometry> {
        let p = &self.palette;
        let (x, y, l, h) = self.zoneur.cadre;
        let (x, y, l, h) = (px(x), px(y), px(l), px(h));
        let (large, haut) = (bords.width, bords.height);
        let mut cadre = Frame::new(rendu, bords.size());
        let voile = teinte(p.ombre, 0.5);
        for (a, b, c, d) in [
            (0.0, 0.0, large, y),
            (0.0, y + h, large, haut - y - h),
            (0.0, y, x, h),
            (x + l, y, large - x - l, h),
        ] {
            cadre.fill_rectangle(Point::new(a, b), Size::new(c.max(0.0), d.max(0.0)), voile);
        }
        // Le trait est autour de la zone, et double : il se voit sur du clair comme sur du sombre.
        for (e, couleur) in [(1.0, p.barre), (3.0, p.ici)] {
            let trait_ = canvas::Stroke::default().with_width(2.0).with_color(teinte(couleur, 1.0));
            let ou = (Point::new(x - e, y - e), Size::new(l + 2.0 * e, h + 2.0 * e));
            cadre.stroke(&canvas::Path::rectangle(ou.0, ou.1), trait_);
        }
        let cle = if self.zoneur.taille { "prise-zone-taille" } else { "prise-zone-place" };
        let dit = textes().dire(cle, &[]);
        let place = px(mesurer(&dit, Style::TexteFort)) + 40.0;
        // Dessous si la place y est, sinon au-dessus, sinon dedans.
        let milieu = if y + h + 60.0 < haut {
            y + h + 34.0
        } else if y > 60.0 {
            y - 34.0
        } else {
            haut / 2.0
        };
        let gauche = (x + l / 2.0 - place / 2.0).clamp(8.0, (large - place - 8.0).max(8.0));
        let mut dessus = Frame::new(rendu, bords.size());
        let fond = arrondi(gauche, milieu - 22.0, place, 44.0, f32::from(Rayon::Controle.px()));
        dessus.fill(&fond, teinte(p.barre, 1.0));
        let encre = teinte(p.barre_texte, 1.0);
        centre(&mut dessus, &dit, Point::new(gauche + place / 2.0, milieu), Style::TexteFort, encre);
        vec![cadre.into_geometry(), dessus.into_geometry()]
    }

    fn mouse_interaction(&self, (): &(), _: Rectangle, _: mouse::Cursor) -> mouse::Interaction {
        mouse::Interaction::Crosshair
    }
}

#[cfg(test)]
mod essais {
    use super::*;

    #[test]
    fn aud_s3_la_zone_se_regle_au_clavier_sans_sortir_de_l_ecran() {
        let mut z = Zoneur::nouveau((1366.0, 768.0));
        for _ in 0..400 {
            assert_eq!(z.frapper(&Frappe::Gauche), None);
            z.frapper(&Frappe::Haut);
        }
        assert_eq!((z.cadre.0, z.cadre.1), (0.0, 0.0));
        z.frapper(&Frappe::Suivant);
        for _ in 0..400 {
            z.frapper(&Frappe::Droite);
            z.frapper(&Frappe::Bas);
        }
        assert_eq!(z.cadre, (0.0, 0.0, 1366.0, 768.0));
        assert_eq!(z.frapper(&Frappe::Valider), Some(Fin::Prendre));
        assert_eq!(z.frapper(&Frappe::Echap), Some(Fin::Annuler));
    }

    #[test]
    fn la_souris_dessine_dans_tous_les_sens_et_un_clic_ne_prend_rien() {
        let mut z = Zoneur::nouveau((1000.0, 500.0));
        z.pointer(GesteZone::Appui(500.0, 400.0));
        assert_eq!(z.pointer(GesteZone::Lache), None);
        z.pointer(GesteZone::Appui(300.0, 200.0));
        z.pointer(GesteZone::Glisse(100.0, 50.0));
        assert_eq!(z.cadre, (100.0, 50.0, 200.0, 150.0));
        assert_eq!(z.pointer(GesteZone::Lache), Some(Fin::Prendre));
    }

    #[test]
    fn les_marges_suivent_l_echelle_de_l_ecran() {
        let mut z = Zoneur::nouveau((960.0, 540.0));
        z.cadre = (0.0, 40.0, 480.0, 100.0);
        assert_eq!(z.marges((1920, 1080)), [0, 960, 80, 800]);
    }
}
