// SPDX-License-Identifier: GPL-3.0-or-later
//! La matière de la Barre : une bande au bord de l'écran, et une goutte qui en sort (ADR-081). La bibliothèque
//! `abib-matiere` la peint en deux images qui ne se recouvrent pas. Rien ne se peint tant que rien ne bouge (GOU-005).
use std::cell::RefCell;
use std::path::PathBuf;
use std::sync::Arc;

use abib_jetons::Rayon;
use abib_matiere::{Fond, Goutte, Habit, Lumiere, OMBRE, Scene, Zone, peindre};
use cosmic::iced::core::image;
use cosmic::iced::widget::canvas::{self, Frame, Geometry};
use cosmic::iced::{Point, Rectangle, Size, mouse};

use crate::affichage::Message;
use crate::barre::{BANDE, Barre, ELAN, HAUTEUR_SURFACE};
use crate::dessin::px;

/// L'image derrière la surface, et ce qui l'a fait naître : la relire coûte, donc on ne le fait qu'au changement.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Derriere {
    pub source: PathBuf,
    /// L'écran, en vrais pixels, et le côté de la Barre.
    pub ecran: (u32, u32),
    pub hauteur: u32,
    pub en_haut: bool,
}

/// L'image montrée par le fond d'écran, lue et rognée derrière la surface.
#[derive(Clone, Debug)]
pub struct Image(pub Derriere, pub Arc<Fond>);

impl Derriere {
    /// Comme le fond d'écran : l'image couvre l'écran, centrée, sans se déformer.
    pub fn lire(self) -> Option<Image> {
        let brute =
            ::image::ImageReader::open(&self.source).ok()?.with_guessed_format().ok()?.decode().ok()?;
        let (l, h) = self.ecran;
        if l == 0 || h == 0 {
            return None;
        }
        let y = if self.en_haut { 0 } else { h.saturating_sub(self.hauteur) };
        let toute = brute.resize_to_fill(l, h, ::image::imageops::FilterType::Triangle);
        let morceau = toute.crop_imm(0, y, l, self.hauteur.min(h)).into_rgb8();
        let taille = |n: u32| usize::try_from(n).unwrap_or(0);
        let (l, h) = morceau.dimensions();
        Some(Image(self, Arc::new(Fond { l: taille(l), h: taille(h), rvb: morceau.into_raw() })))
    }
}

/// Le fichier nommé par le réglage du fond d'écran. Une couleur unie n'en a pas.
pub fn source(reglage: &str) -> Option<PathBuf> {
    let apres = reglage.split_once("Path(\"")?.1;
    Some(PathBuf::from(apres.split_once('"')?.0))
}

/// Ce qui décide des pixels d'un morceau. Tant que rien n'y change, la même image sert.
#[derive(Clone, Debug, PartialEq)]
struct Cle {
    scene: Scene,
    habit: Habit,
    echelle: f32,
    zone: Zone,
    fond: Option<usize>,
}

#[derive(Debug, Default)]
struct Gardes {
    carreaux: Vec<(Cle, Arc<Vec<u8>>)>,
    bande: Option<(Zone, image::Handle)>,
    goutte: Option<(Cle, image::Handle)>,
}

#[derive(Debug, Default)]
pub struct Toile(RefCell<Gardes>);

/// Les carreaux côte à côte, en une seule image : posés un par un, un trait paraissait entre deux au processeur.
fn coudre(carreaux: &[(Cle, Arc<Vec<u8>>)], zone: Zone) -> Vec<u8> {
    let mut pixels = Vec::with_capacity(zone.l * zone.h * 4);
    for ligne in 0..zone.h {
        for (cle, carreau) in carreaux {
            let large = cle.zone.l * 4;
            pixels.extend_from_slice(&carreau[ligne * large..(ligne + 1) * large]);
        }
    }
    pixels
}

fn en_image(zone: Zone, pixels: Vec<u8>) -> image::Handle {
    let taille = |n: usize| u32::try_from(n).unwrap_or(0);
    image::Handle::from_rgba(taille(zone.l), taille(zone.h), pixels)
}

/// La largeur d'un morceau de bande, en vrais pixels.
const CARREAU: usize = 160;
/// Jusqu'où une goutte change la forme et l'ombre de la bande, et jusqu'où porte une vague.
const PORTEE: (f32, f32) = (72.0, 330.0);

pub struct Matiere<'a> {
    pub barre: &'a Barre,
    pub toile: &'a Toile,
    pub fond: Option<&'a Arc<Fond>>,
    /// Vrais pixels par pixel de la surface.
    pub facteur: f32,
}

pub fn scene(barre: &Barre) -> Scene {
    let goutte = barre.goutte_visible().then(|| {
        let (x, y, l, h) = barre.cadre();
        let levee = px(barre.levee.valeur() / 100.0);
        Goutte {
            x: px(x),
            y: px(y),
            l: px(l),
            h: px(h),
            rayon: barre.rayon(),
            levee,
            pleine: barre.derriere(true),
        }
    });
    Scene {
        largeur: px(barre.ecran),
        hauteur: HAUTEUR_SURFACE,
        en_haut: barre.en_haut,
        bande: px(BANDE) * barre.niveau(),
        vague: (px(barre.vague.0.valeur()), px(barre.vague.1.valeur())),
        goutte,
    }
}

#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss,
    reason = "des pixels d'écran, jamais négatifs"
)]
impl Matiere<'_> {
    /// La bande et son élan, en carreaux, puis la goutte, marquée. Les images se touchent sans se recouvrir.
    fn zones(scene: &Scene, e: f32, (l, h): (usize, usize)) -> Vec<(Scene, Zone, bool)> {
        let epaisseur = (((px(BANDE) + px(ELAN) + OMBRE) * e).ceil() as usize).min(h);
        let (haut, coupe) = if scene.en_haut { (0, epaisseur) } else { (h - epaisseur, h - epaisseur) };
        // Loin de ce qui bouge, un carreau se peint comme au repos : son image d'avant sert encore.
        let calme = Scene { goutte: None, vague: (0.0, 0.0), ..*scene };
        let touche = |x: usize, l: usize| {
            let (a, b) = (x as f32 / e, (x + l) as f32 / e);
            let pres = |debut: f32, fin: f32, portee: f32| a < fin + portee && b > debut - portee;
            scene.goutte.is_some_and(|g| pres(g.x, g.x + g.l, PORTEE.0))
                || (scene.vague.1.abs() > 0.05 && pres(scene.vague.0, scene.vague.0, PORTEE.1))
        };
        let mut tout: Vec<_> = (0..l)
            .step_by(CARREAU)
            .map(|x| {
                let large = CARREAU.min(l - x);
                let zone = Zone { x, y: haut, l: large, h: epaisseur };
                (if touche(x, large) { *scene } else { calme }, zone, false)
            })
            .collect();
        if let Some(g) = scene.goutte {
            let borne = |v: f32, max: usize| ((v * e).max(0.0) as usize).min(max);
            let (x0, x1) = (borne(g.x - OMBRE, l), borne(g.x + g.l + OMBRE, l));
            let (y0, y1) = (borne(g.y - OMBRE, h), borne(g.y + g.h + OMBRE, h));
            let (y0, y1) = if scene.en_haut { (y0.max(coupe), y1) } else { (y0, y1.min(coupe)) };
            if x1 > x0 && y1 > y0 {
                tout.push((*scene, Zone { x: x0, y: y0, l: x1 - x0, h: y1 - y0 }, true));
            }
        }
        tout
    }

    fn peintes(&self, bords: Size) -> Vec<(Zone, image::Handle)> {
        let echelle = px(self.barre.echelle()) * self.facteur;
        let vrais = |n: f32| (n * self.facteur).round() as usize;
        let habit = Habit {
            palette: self.barre.palette(),
            contraste: self.barre.contraste,
            matiere: self.barre.matiere,
            lumiere: Lumiere::a(self.barre.minutes),
            reflets: self.barre.allure.reflets(),
        };
        // Une fenêtre derrière : le bord reste plein (GOU-021).
        let fond = self.fond.filter(|_| !self.barre.derriere(false)).map(Arc::as_ref);
        let mut gardes = self.toile.0.borrow_mut();
        let cle = |scene: Scene, zone: Zone, fond: Option<&Fond>| {
            let fond = fond.map(|f| std::ptr::from_ref(f).addr());
            Cle { scene, habit, echelle, zone, fond }
        };
        let (sorties, carreaux): (Vec<_>, Vec<_>) =
            Self::zones(&scene(self.barre), echelle, (vrais(bords.width), vrais(bords.height)))
                .into_iter()
                .partition(|z| z.2);
        let mut change = carreaux.len() != gardes.carreaux.len();
        let mut cousus = Vec::with_capacity(carreaux.len());
        for (scene, zone, _) in carreaux {
            let voulue = cle(scene, zone, fond);
            let gardee = gardes.carreaux.iter().find(|(k, _)| *k == voulue).map(|(_, p)| Arc::clone(p));
            change |= gardee.is_none();
            let pixels = gardee.unwrap_or_else(|| Arc::new(peindre(&scene, &habit, fond, zone, echelle)));
            cousus.push((voulue, pixels));
        }
        if change && let Some((premier, _)) = cousus.first() {
            let toute = Zone { l: cousus.iter().map(|(k, _)| k.zone.l).sum(), ..premier.zone };
            gardes.bande = Some((toute, en_image(toute, coudre(&cousus, toute))));
        }
        gardes.carreaux = cousus;
        gardes.goutte = sorties.into_iter().next().map(|(scene, zone, _)| {
            let voulue = cle(scene, zone, fond);
            match gardes.goutte.take().filter(|(k, _)| *k == voulue) {
                Some(gardee) => gardee,
                None => (voulue, en_image(zone, peindre(&scene, &habit, fond, zone, echelle))),
            }
        });
        let sortie = gardes.goutte.as_ref().map(|(k, image)| (k.zone, image.clone()));
        gardes.bande.clone().into_iter().chain(sortie).collect()
    }
}

impl canvas::Program<Message, cosmic::Theme, cosmic::Renderer> for Matiere<'_> {
    type State = ();

    #[allow(clippy::cast_precision_loss, reason = "des pixels d'écran")]
    fn draw(
        &self,
        (): &(),
        rendu: &cosmic::Renderer,
        _: &cosmic::Theme,
        bords: Rectangle,
        _: mouse::Cursor,
    ) -> Vec<Geometry> {
        if self.barre.cachee {
            return Vec::new();
        }
        let mut cadre = Frame::new(rendu, bords.size());
        let unite = |n: usize| n as f32 / self.facteur;
        for (zone, image) in self.peintes(bords.size()) {
            let ou = Rectangle::new(
                Point::new(unite(zone.x), unite(zone.y)),
                Size::new(unite(zone.l), unite(zone.h)),
            );
            cadre.draw_image(ou, image::Image::new(image));
        }
        vec![cadre.into_geometry()]
    }
}

/// Les coins de chaque goutte (moteur, § 1).
pub fn rayon(recherche: bool, avis: bool) -> f32 {
    f32::from(if recherche {
        Rayon::Recherche.px()
    } else if avis {
        Rayon::Avis.px()
    } else {
        Rayon::Volet.px()
    })
}

#[cfg(test)]
mod essais {
    use super::*;

    #[test]
    fn les_carreaux_cousus_valent_une_seule_peinture() {
        let mut barre = Barre::nouvelle(Vec::new(), &[], |_| 0.0);
        barre.mesurer_ecran(500.0);
        let habit = Habit {
            palette: barre.palette(),
            contraste: barre.contraste,
            matiere: barre.matiere,
            lumiere: Lumiere::a(600),
            reflets: true,
        };
        let scene = scene(&barre);
        let carreaux: Vec<_> = Matiere::zones(&scene, 1.0, (500, 480))
            .into_iter()
            .map(|(scene, zone, _)| {
                let pixels = Arc::new(peindre(&scene, &habit, None, zone, 1.0));
                (Cle { scene, habit, echelle: 1.0, zone, fond: None }, pixels)
            })
            .collect();
        let toute = Zone { l: 500, ..carreaux[0].0.zone };
        assert!(carreaux.len() > 3);
        assert_eq!(coudre(&carreaux, toute), peindre(&scene, &habit, None, toute, 1.0));
    }

    /// Un carreau peint « au repos » doit valoir, pixel pour pixel, celui de la scène entière : sinon une couture se voit.
    #[test]
    fn un_carreau_au_repos_ne_montre_aucune_couture() {
        let mut barre = Barre::nouvelle(Vec::new(), &[], |_| 0.0);
        barre.mesurer_ecran(1366.0);
        barre.mesurer_hauteur(768.0);
        let habit = Habit {
            palette: barre.palette(),
            contraste: barre.contraste,
            matiere: barre.matiere,
            lumiere: Lumiere::a(600),
            reflets: true,
        };
        let goutte =
            Goutte { x: 300.0, y: 300.0, l: 400.0, h: 120.0, rayon: 26.0, levee: 0.4, pleine: false };
        for scene in
            [Scene { goutte: Some(goutte), ..scene(&barre) }, Scene { vague: (700.0, 7.0), ..scene(&barre) }]
        {
            for (peinte, zone, _) in Matiere::zones(&scene, 1.0, (1366, 480)) {
                let vraie = peindre(&scene, &habit, None, zone, 1.0);
                let autre = peindre(&peinte, &habit, None, zone, 1.0);
                let ecart = vraie.iter().zip(&autre).map(|(a, b)| a.abs_diff(*b)).max();
                assert!(ecart <= Some(2), "{zone:?} : {ecart:?}");
            }
        }
    }
}
