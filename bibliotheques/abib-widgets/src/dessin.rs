// SPDX-License-Identifier: MPL-2.0
//! Les gestes de dessin communs. Toute valeur visuelle vient des jetons.
use abib_jetons::{Couleur, Style};
use cosmic::iced::advanced::svg;
use cosmic::iced::font::{Family, Stretch, Weight};
use cosmic::iced::widget::canvas::{Frame, Path, Text};
use cosmic::iced::{Color, Font, Point, Rectangle, Size};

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
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    for octets in POLICES {
        moteur.load_font(octets.into());
    }
}

pub fn police(style: Style) -> Font {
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

pub fn corps(style: Style) -> f32 {
    f32::from(style.valeurs().taille_px)
}

pub fn teinte(couleur: Couleur, opacite: f32) -> Color {
    couleur.rvba(opacite).into()
}

#[allow(clippy::cast_possible_truncation, reason = "des pixels d'écran tiennent dans un f32")]
pub const fn px(valeur: f64) -> f32 {
    valeur as f32
}

/// `a` à `part` du chemin vers `b`.
pub fn fondre(a: Color, b: Color, part: f32) -> Color {
    let part = part.clamp(0.0, 1.0);
    let m = |a: f32, b: f32| a + (b - a) * part;
    Color { r: m(a.r, b.r), g: m(a.g, b.g), b: m(a.b, b.b), a: m(a.a, b.a) }
}

/// La part d'une ligne que le soufre recouvre en passant : son texte change de couleur avec lui.
pub fn couvert((a, b): (f64, f64), haut: f64, hauteur: f64) -> f32 {
    px(((b.min(haut + hauteur) - a.max(haut)) / hauteur.max(1.0)).clamp(0.0, 1.0))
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

pub fn centre(cadre: &mut Frame, texte: &str, milieu: Point, style: Style, couleur: Color) {
    let gauche = milieu.x - px(mesurer(texte, style)) / 2.0;
    ecrit(cadre, texte, Point::new(gauche, milieu.y), style, couleur);
}

pub fn arrondi(x: f32, y: f32, l: f32, h: f32, rayon: f32) -> Path {
    Path::rounded_rectangle(
        Point::new(x, y),
        Size::new(l.max(0.0), h.max(0.0)),
        rayon.min(l / 2.0).min(h / 2.0).max(0.0).into(),
    )
}

pub fn poser(cadre: &mut Frame, octets: &'static [u8], ou: Rectangle, couleur: Color) {
    let opaque = Color { a: 1.0, ..couleur };
    cadre.draw_svg(ou, svg::Svg::new(svg::Handle::from_memory(octets)).color(opaque).opacity(couleur.a));
}

/// Le texte, coupé par « … » s'il dépasse.
pub fn tenir(texte: &str, large: f64, style: Style) -> String {
    if mesurer(texte, style) <= large {
        return texte.to_owned();
    }
    let mut court: Vec<char> = texte.chars().collect();
    while court.len() > 1 {
        court.pop();
        let essai = format!("{}…", court.iter().collect::<String>().trim_end());
        if mesurer(&essai, style) <= large {
            return essai;
        }
    }
    String::from("…")
}

/// Les lignes d'un texte dans une largeur. Un mot trop long se coupe.
pub fn plier(texte: &str, large: f64, mesure: impl Fn(&str) -> f64) -> Vec<String> {
    let mut lignes = Vec::new();
    for paragraphe in texte.split('\n') {
        let mut ligne = String::new();
        // L'espace insécable reste dans le mot : « 12 Go » ne se sépare pas.
        for mot in paragraphe.split(' ') {
            let essai = if ligne.is_empty() { mot.to_owned() } else { format!("{ligne} {mot}") };
            if mesure(&essai) <= large {
                ligne = essai;
                continue;
            }
            if !ligne.is_empty() {
                lignes.push(std::mem::take(&mut ligne));
            }
            for lettre in mot.chars() {
                if !ligne.is_empty() && mesure(&format!("{ligne}{lettre}")) > large {
                    lignes.push(std::mem::take(&mut ligne));
                }
                ligne.push(lettre);
            }
        }
        lignes.push(ligne);
    }
    lignes
}

#[cfg(test)]
mod essais {
    use super::plier;

    #[test]
    fn un_texte_se_plie_sans_perdre_une_lettre() {
        let lettres = |t: &str| f64::from(u16::try_from(t.chars().count()).unwrap_or(0));
        let texte = "Le mot anticonstitutionnellement dépasse, 12\u{a0}Go reste entier";
        let lignes = plier(texte, 12.0, lettres);
        assert!(lignes.iter().all(|l| lettres(l) <= 12.0));
        assert_eq!(lignes.concat().replace(' ', ""), texte.replace(' ', ""));
        assert!(lignes.iter().any(|l| l.contains("12\u{a0}Go")));
        assert_eq!(plier("a\n\nb", 9.0, lettres), ["a", "", "b"]);
    }
}
