// SPDX-License-Identifier: GPL-3.0-or-later
//! Réglages rapides, agenda et arrêt : ce qu'on y touche et ce qu'on y voit.
use abib_jetons::{Palette, Rayon, Style};
use cosmic::app::Task;
use cosmic::iced::advanced::svg;
use cosmic::iced::widget::canvas::{self, Frame, Path};
use cosmic::iced::{Point, Rectangle, Size};

use crate::affichage::{Bureau, Message};
use crate::barre::{Barre, Comprise, Mode, Zone};
use crate::clavier::Frappe;
pub use abib_widgets::dessin::{centre, tenir};

use crate::dessin::{DISCRET, Peinture, arrondi, ecrit, fondre, mesurer, mobile, px, teinte};
use crate::feuille::{Demande, Onglet};
use crate::systeme::{Bascule, Curseur, Fin, Ordre};
use crate::textes::TEXTES;
use crate::tiroir::{Cadre, MARGE};
use crate::trouve::{PAGES, Trouve};

/// Gauche, haut, largeur, hauteur, prêts à peindre.
type Place = (f32, f32, f32, f32);

impl Bureau {
    /// Le curseur tenu suit la souris, même sortie de la Barre.
    pub fn tirer(&mut self, x: f64) {
        let Some(quoi) = self.tenu else { return };
        let Some(ou) = self.cadre_de(Zone::Curseur(quoi)) else { return };
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "borné entre 0 et 100")]
        let valeur = ((x - ou.0) / ou.2 * 100.0).round().clamp(0.0, 100.0) as u8;
        self.regler(quoi, valeur);
    }

    fn regler(&mut self, quoi: Curseur, valeur: u8) {
        let valeur = valeur.max(if quoi == Curseur::Lumiere { 5 } else { 0 });
        if self.barre.tiroir.valeur(quoi) != Some(valeur) {
            self.barre.tiroir.tirer(quoi, valeur, self.barre.mouvements);
            self.commander(Ordre::Regler(quoi, valeur));
            self.reveiller();
        }
    }

    /// Au clavier et par le lecteur d'écran.
    pub fn d_un_cran(&mut self, quoi: Curseur, plus: bool) {
        let valeur = self.barre.tiroir.valeur(quoi).unwrap_or(0);
        self.regler(quoi, if plus { valeur.saturating_add(5).min(100) } else { valeur.saturating_sub(5) });
    }

    fn cadre_de(&self, zone: Zone) -> Option<Cadre> {
        self.barre.tiroir.disposition(self.barre.mode).into_iter().find(|(z, _)| *z == zone).map(|(_, c)| c)
    }

    /// Entrée sur un résultat. Rien d'irréversible ne part d'ici : « éteindre » ouvre le choix (REC-008).
    pub fn faire(&mut self, quoi: Trouve) -> Task<Message> {
        match quoi {
            Trouve::Application(i) => {
                self.barre.refermer();
                return Task::batch([self.accorder(), self.toucher_ou_ouvrir(i)]);
            }
            Trouve::Fenetre(i) => {
                self.montrer_fenetre(i);
                self.barre.refermer();
            }
            Trouve::Fichier(i) => {
                if let Some(chemin) = self.barre.index.chemin(i) {
                    self.commander(Ordre::Ouvrir(chemin));
                }
                self.barre.refermer();
            }
            Trouve::Page(i) => {
                if let Some((mots, ..)) = PAGES.get(i) {
                    self.commander(Ordre::Reglages(mots.iter().map(|m| (*m).to_owned()).collect()));
                }
                self.barre.refermer();
            }
            Trouve::Proposition => {
                if let Comprise::Sue(numero, ..) = self.barre.comprise {
                    self.demander(Demande::Faire(numero));
                }
                self.barre.refermer();
            }
            Trouve::Web => {
                self.commander(Ordre::Web(self.barre.requete.clone()));
                self.barre.refermer();
            }
            Trouve::Calcul => {
                let resultat = self.barre.resultat.clone().unwrap_or_default();
                self.barre.requete.clear();
                self.barre.taper(&resultat);
            }
            Trouve::Curseur(quoi, Some(valeur)) => {
                self.barre.refermer();
                self.regler(quoi, valeur);
            }
            Trouve::Curseur(_, None) => self.barre.aller(Mode::Reglages),
            Trouve::Bascule(quoi) => {
                self.barre.aller(Mode::Reglages);
                self.commander(Ordre::Basculer(quoi));
            }
            Trouve::Volet(mode) => self.barre.aller(mode),
            Trouve::Verrou => {
                self.barre.refermer();
                self.commander(Ordre::Finir(Fin::Verrou));
            }
        }
        self.accorder()
    }

    pub fn toucher_volet(&mut self, zone: Zone) -> Task<Message> {
        match zone {
            Zone::Etats => self.barre.aller(Mode::Reglages),
            Zone::Heure => self.barre.aller(Mode::Agenda),
            // Déjà demandé : le choix vient tout de suite, sans attendre la fin du délai.
            Zone::Arret if self.arret.quoi().is_some() => {
                let suite = self.arret.presser();
                return self.suivre_l_arret(suite);
            }
            Zone::Arret => self.barre.aller(Mode::Arret),
            Zone::Bascule(quoi) => self.commander(Ordre::Basculer(quoi)),
            Zone::Menu(i) => return self.choisir_menu(i),
            Zone::Rangee(_) | Zone::Acte(_) | Zone::Onglet(_) | Zone::Annonce | Zone::FermerAnnonce => {
                return self.toucher_feuille(zone);
            }
            Zone::Fermer => return self.fermer_le_volet(),
            Zone::Film => return self.arreter_le_film(),
            Zone::Mois(sens) => self.barre.tiroir.decalage += sens,
            Zone::TousLesReglages => {
                self.barre.refermer();
                return Task::batch([self.accorder(), self.ouvrir_reglages()]);
            }
            Zone::Fin(quoi) => return self.finir(quoi, false),
            _ => {}
        }
        self.accorder()
    }

    /// La croix d'un volet. Un menu rend d'abord ce qu'il couvrait, comme `Échap` (INT-004).
    pub fn fermer_le_volet(&mut self) -> Task<Message> {
        match self.barre.mode {
            Mode::Menu => self.barre.quitter_le_menu(),
            Mode::Tiroir => {
                self.barre.refermer();
                self.demander(Demande::Fermer);
            }
            _ => self.barre.refermer(),
        }
        self.reveiller();
        self.accorder()
    }

    pub fn frapper_volet(&mut self, frappe: &Frappe) -> Task<Message> {
        let tout = self.barre.tiroir.disposition(self.barre.mode);
        let vise = self.barre.tiroir.vise;
        let zone = vise.and_then(|i| tout.get(i)).map(|(z, _)| *z);
        let avance = |pas: usize| Some(vise.map_or(0, |i| (i + pas) % tout.len().max(1)));
        let recule = tout.len().saturating_sub(1);
        match (frappe, zone) {
            (Frappe::Echap, _) if self.barre.mode == Mode::Arret => self.barre.aller(Mode::Reglages),
            (Frappe::Echap, _) if self.barre.mode == Mode::Menu => self.barre.quitter_le_menu(),
            (Frappe::Echap, _) => self.barre.refermer(),
            (Frappe::Gauche | Frappe::Droite, Some(Zone::Curseur(quoi))) => {
                self.d_un_cran(quoi, *frappe == Frappe::Droite);
            }
            (Frappe::Gauche | Frappe::Droite, _) if self.barre.mode == Mode::Agenda => {
                self.barre.tiroir.decalage += if *frappe == Frappe::Droite { 1 } else { -1 };
            }
            (Frappe::Droite | Frappe::Bas | Frappe::Suivant, _) => self.barre.tiroir.vise = avance(1),
            (Frappe::Gauche | Frappe::Haut | Frappe::Precedent, _) => self.barre.tiroir.vise = avance(recule),
            (Frappe::Moment, zone) => return self.ouvrir_menu(zone),
            (Frappe::Valider, Some(zone)) => return self.toucher_volet(zone),
            (Frappe::Texte(texte), Some(zone)) if texte == " " => return self.toucher_volet(zone),
            _ => {}
        }
        self.reveiller();
        self.accorder()
    }
}

/// La moitié du dessin de la croix.
pub const CROIX: f32 = 7.0;

/// Ce que porte un élément : son dessin, puis ses mots.
pub fn nom(zone: Zone) -> &'static str {
    let t = &*TEXTES;
    match zone {
        Zone::Curseur(Curseur::Lumiere) => t.lumiere,
        Zone::Curseur(Curseur::Son) => t.son,
        Zone::TousLesReglages => t.reglages,
        Zone::Fin(Fin::Verrou) => t.verrouiller,
        Zone::Fin(Fin::Veille) => t.veille,
        Zone::Fin(Fin::Redemarrer) => t.redemarrer,
        Zone::Arret | Zone::Fin(Fin::Eteindre) => t.eteindre,
        Zone::Mois(sens) if sens < 0 => t.mois_avant,
        Zone::Mois(_) => t.mois_apres,
        Zone::Fermer | Zone::FermerAnnonce => t.fermer,
        _ => "",
    }
}

pub fn dessin(zone: Zone, allumee: bool) -> Option<&'static [u8]> {
    macro_rules! icone {
        ($nom:literal) => {
            Some(include_bytes!(concat!("../../../design/icones/", $nom, ".svg")).as_slice())
        };
    }
    match zone {
        Zone::Curseur(Curseur::Lumiere) => icone!("lumiere"),
        Zone::Curseur(Curseur::Son) if allumee => icone!("son"),
        Zone::Curseur(Curseur::Son) => icone!("son-coupe"),
        Zone::Bascule(Bascule::Wifi) if allumee => icone!("wifi"),
        Zone::Bascule(Bascule::Wifi) => icone!("wifi-coupe"),
        Zone::Bascule(Bascule::Bluetooth) => icone!("casque"),
        Zone::Bascule(Bascule::Silence) => icone!("avis-coupe"),
        Zone::Bascule(Bascule::Nuit) => icone!("nuit"),
        Zone::Bascule(Bascule::Energie) => icone!("batterie"),
        Zone::Bascule(Bascule::Calme) => icone!("lecture"),
        Zone::Onglet(Onglet::Fil) => icone!("fil"),
        Zone::Onglet(Onglet::Echeances) => icone!("echeance"),
        Zone::Onglet(Onglet::Sort) => icone!("temoin"),
        Zone::Onglet(Onglet::Avis) => icone!("avis"),
        Zone::Fermer | Zone::FermerAnnonce => icone!("fermer"),
        Zone::Heure => icone!("calendrier"),
        Zone::Suite => icone!("applications"),
        Zone::Champ => icone!("document"),
        Zone::Cran => icone!("dossier"),
        Zone::Vide => icone!("reseau"),
        Zone::TousLesReglages => icone!("reglages"),
        Zone::Fin(Fin::Verrou) => icone!("verrou"),
        Zone::Fin(Fin::Veille) => icone!("veille"),
        Zone::Fin(Fin::Redemarrer) => icone!("redemarrer"),
        Zone::Arret | Zone::Fin(Fin::Eteindre) => icone!("eteindre"),
        _ => None,
    }
}

/// Le dessin d'un résultat qui n'est pas une application.
pub fn glyphe(cadre: &mut Frame, barre: &Barre, quoi: Trouve, milieu: Point, couleur: cosmic::iced::Color) {
    let zone = match quoi {
        Trouve::Curseur(quoi, _) => Zone::Curseur(quoi),
        Trouve::Bascule(quoi) => Zone::Bascule(quoi),
        Trouve::Verrou => Zone::Fin(Fin::Verrou),
        Trouve::Volet(Mode::Arret) => Zone::Arret,
        Trouve::Volet(Mode::Agenda) => Zone::Heure,
        Trouve::Volet(_) | Trouve::Page(_) => Zone::TousLesReglages,
        Trouve::Fenetre(_) => Zone::Suite,
        Trouve::Fichier(i) if barre.index.fichiers.get(i).is_some_and(|f| f.dossier) => Zone::Cran,
        Trouve::Fichier(_) => Zone::Champ,
        Trouve::Web => Zone::Vide,
        Trouve::Proposition => return centre(cadre, "?", milieu, Style::Titre, couleur),
        Trouve::Calcul | Trouve::Application(_) => return centre(cadre, "=", milieu, Style::Titre, couleur),
    };
    let ou = Rectangle::new(Point::new(milieu.x - 10.0, milieu.y - 10.0), Size::new(20.0, 20.0));
    poser(cadre, dessin(zone, true), ou, couleur);
}

pub fn poser(cadre: &mut Frame, quoi: Option<&'static [u8]>, ou: Rectangle, couleur: cosmic::iced::Color) {
    if let Some(octets) = quoi {
        let opaque = cosmic::iced::Color { a: 1.0, ..couleur };
        let image = svg::Svg::new(svg::Handle::from_memory(octets)).color(opaque).opacity(couleur.a);
        cadre.draw_svg(ou, image);
    }
}

impl Peinture<'_> {
    /// `dans` : la taille de la Barre pendant qu'elle se transforme. Le volet reste centré dedans.
    pub fn volet(&self, cadre: &mut Frame, dans: Size, mode: Mode, opacite: f32) {
        let p = &self.barre.palette();
        let tiroir = &self.barre.tiroir;
        let (large, haut) = tiroir.taille(mode);
        let glisse = (dans.width - px(large)) / 2.0;
        let monte = if self.barre.en_haut { 0.0 } else { dans.height - px(haut) };
        cadre.translate(cosmic::iced::Vector::new(glisse, monte));
        for (i, (zone, ou)) in tiroir.disposition(mode).into_iter().enumerate() {
            let (x, y, l, h) = (px(ou.0), px(ou.1), px(ou.2), px(ou.3));
            let blanc = teinte(p.barre_texte, opacite);
            match zone {
                Zone::Curseur(quoi) => self.curseur(cadre, (x, y, l, h), quoi, p, opacite),
                Zone::Bascule(quoi) => self.bascule(cadre, (x, y, l, h), quoi, p, opacite),
                Zone::Fin(_) if mode == Mode::Arret => {
                    cadre.fill(&arrondi(x, y, l, h, 24.0), teinte(p.barre_texte, 0.08 * opacite));
                    let ou = Rectangle::new(Point::new(x + l / 2.0 - 14.0, y + 22.0), Size::new(28.0, 28.0));
                    poser(cadre, dessin(zone, true), ou, blanc);
                    centre(cadre, nom(zone), Point::new(x + l / 2.0, y + 78.0), Style::Note, blanc);
                }
                Zone::Menu(i) => {
                    let vise = tiroir.vise == Some(i) || self.barre.survol == Some(zone);
                    if vise {
                        mobile(cadre, [x, y, l, h], 14.0, teinte(p.ici, opacite));
                    }
                    let encre = teinte(if vise { p.sur_ici } else { p.barre_texte }, opacite);
                    let texte = tenir(&tiroir.menu[i].1, f64::from(l) - 36.0, Style::Texte);
                    ecrit(cadre, &texte, Point::new(x + 18.0, y + h / 2.0), Style::Texte, encre);
                    continue;
                }
                Zone::Mois(sens) => {
                    let fleche = if sens < 0 { "‹" } else { "›" };
                    centre(cadre, fleche, Point::new(x + l / 2.0, y + h / 2.0), Style::Titre, blanc);
                }
                _ => {
                    cadre.fill(
                        &Path::circle(Point::new(x + l / 2.0, y + h / 2.0), l / 2.0),
                        teinte(p.barre_texte, 0.08 * opacite),
                    );
                    // La croix est pleine et droite : à la taille des autres signes, elle pèserait plus qu'eux.
                    let moitie = if zone == Zone::Fermer { CROIX } else { 10.0 };
                    let ou = Rectangle::new(
                        Point::new(x + l / 2.0 - moitie, y + h / 2.0 - moitie),
                        Size::new(2.0 * moitie, 2.0 * moitie),
                    );
                    poser(cadre, dessin(zone, true), ou, blanc);
                }
            }
            if tiroir.vise == Some(i) {
                let rayon = if matches!(zone, Zone::Curseur(_) | Zone::Bascule(_)) { 22.0 } else { h / 2.0 };
                // Doublé d'encre : le soufre seul ne se voit pas sur le clair.
                for (large, couleur) in [(5.0, p.barre_texte), (3.0, p.ici)] {
                    let anneau =
                        canvas::Stroke::default().with_width(large).with_color(teinte(couleur, opacite));
                    let forme = arrondi(x + 2.5, y + 2.5, l - 5.0, h - 5.0, rayon.min(24.0) - 2.5);
                    cadre.stroke(&forme, anneau);
                }
            }
        }
        let discret = teinte(p.barre_texte, self.barre.pale(DISCRET) * opacite);
        match mode {
            Mode::Reglages => {
                let texte = self.energie_en_mots();
                ecrit(cadre, &texte, Point::new(px(MARGE) + 8.0, px(haut) - 34.0), Style::Note, discret);
            }
            Mode::Arret => {
                centre(
                    cadre,
                    TEXTES.enregistre,
                    Point::new(px(large) / 2.0, px(haut) - 28.0),
                    Style::Note,
                    discret,
                );
            }
            Mode::Agenda => self.agenda(cadre, p, opacite),
            Mode::Menu => {
                let nom = tenir(&tiroir.menu_nom, large - 92.0, Style::TexteFort);
                ecrit(cadre, &nom, Point::new(26.0, px(MARGE) + 18.0), Style::TexteFort, discret);
            }
            Mode::Applications | Mode::Recherche | Mode::Tiroir => {}
        }
    }

    pub fn energie_en_mots(&self) -> String {
        let t = &*TEXTES;
        match self.etats.batterie {
            None => t.secteur.to_owned(),
            Some((n, charge)) => {
                let suite = if charge { format!(", {}", t.charge) } else { String::new() };
                format!("{} {n}\u{a0}%{suite}", t.batterie)
            }
        }
    }

    fn curseur(&self, cadre: &mut Frame, (x, y, l, h): Place, quoi: Curseur, p: &Palette, opacite: f32) {
        let tiroir = &self.barre.tiroir;
        let part = px(tiroir.curseurs[usize::from(quoi == Curseur::Son)].valeur() / 100.0).clamp(0.0, 1.0);
        cadre.fill(&arrondi(x, y, l, h, 22.0), teinte(p.barre_texte, 0.08 * opacite));
        let plein = l * part;
        if plein > 1.0 {
            cadre.fill(&arrondi(x, y, plein, h, 22.0), teinte(p.barre_texte, opacite));
        }
        // Chaque mot prend l'encre qui se lit là où il se trouve.
        let encre = |milieu: f32| teinte(if milieu < plein { p.barre } else { p.barre_texte }, opacite);
        let valeur = tiroir.valeur(quoi).unwrap_or(0);
        let muet = quoi == Curseur::Son && valeur == 0;
        let mots = if muet { TEXTES.muet.to_owned() } else { format!("{valeur}\u{a0}%") };
        let zone = Zone::Curseur(quoi);
        let milieu = y + h / 2.0;
        let ou = Rectangle::new(Point::new(x + 20.0, milieu - 11.0), Size::new(22.0, 22.0));
        poser(cadre, dessin(zone, !muet), ou, encre(31.0));
        let large = px(mesurer(nom(zone), Style::TexteFort));
        ecrit(cadre, nom(zone), Point::new(x + 56.0, milieu), Style::TexteFort, encre(56.0 + large / 2.0));
        let large = px(mesurer(&mots, Style::TexteFort));
        let gauche = l - 22.0 - large;
        ecrit(cadre, &mots, Point::new(x + gauche, milieu), Style::TexteFort, encre(gauche + large / 2.0));
    }

    fn bascule(&self, cadre: &mut Frame, (x, y, l, h): Place, quoi: Bascule, p: &Palette, opacite: f32) {
        let tiroir = &self.barre.tiroir;
        let part = px(tiroir.allumees[quoi as usize].valeur() / 100.0).clamp(0.0, 1.0);
        cadre.fill(&arrondi(x, y, l, h, 22.0), teinte(p.barre_texte, (0.08 + 0.92 * part) * opacite));
        let encre = fondre(teinte(p.barre_texte, opacite), teinte(p.barre, opacite), part);
        let zone = Zone::Bascule(quoi);
        let ou = Rectangle::new(Point::new(x + 15.0, y + 13.0), Size::new(22.0, 22.0));
        poser(cadre, dessin(zone, tiroir.allumee(quoi)), ou, encre);
        let (nom, etat) = tiroir.mots(quoi);
        ecrit(
            cadre,
            &tenir(&nom, f64::from(l) - 26.0, Style::Barre),
            Point::new(x + 15.0, y + 54.0),
            Style::Barre,
            encre,
        );
        ecrit(
            cadre,
            etat,
            Point::new(x + 15.0, y + 73.0),
            Style::Note,
            cosmic::iced::Color { a: encre.a * self.barre.pale(0.75), ..encre },
        );
    }

    fn agenda(&self, cadre: &mut Frame, p: &Palette, opacite: f32) {
        use chrono::Datelike;
        let tiroir = &self.barre.tiroir;
        let mois = tiroir.mois();
        let nom = TEXTES.mois[usize::try_from(mois.month0()).unwrap_or(0)];
        let blanc = teinte(p.barre_texte, opacite);
        ecrit(
            cadre,
            &format!("{nom} {}", mois.year()),
            Point::new(px(MARGE) + 8.0, 34.0),
            Style::TexteFort,
            blanc,
        );
        let jours = tiroir.jours();
        let Some((_, (_, haut, cote, _))) = jours.first() else { return };
        let (cote, haut) = (px(*cote), px(*haut));
        for (i, lettre) in (0_i16..).zip(TEXTES.jours) {
            let milieu = Point::new(px(MARGE) + (f32::from(i) + 0.5) * cote, haut - cote / 2.0);
            centre(
                cadre,
                lettre,
                milieu,
                Style::Note,
                teinte(p.barre_texte, self.barre.pale(DISCRET) * opacite),
            );
        }
        for (jour, (x, y, l, h)) in &jours {
            let (x, y, l, h) = (px(*x), px(*y), px(*l), px(*h));
            let ici = tiroir.decalage == 0 && *jour == tiroir.aujourdhui.day();
            if ici {
                cadre.fill(
                    &arrondi(x + 2.0, y + 2.0, l - 4.0, h - 4.0, f32::from(Rayon::Controle.px()) + 4.0),
                    teinte(p.ici, opacite),
                );
            }
            let encre = if ici { teinte(p.sur_ici, opacite) } else { blanc };
            centre(
                cadre,
                &jour.to_string(),
                Point::new(x + l / 2.0, y + h / 2.0),
                if ici { Style::TexteFort } else { Style::Texte },
                encre,
            );
        }
    }
}
