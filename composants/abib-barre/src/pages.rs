// SPDX-License-Identifier: GPL-3.0-or-later
//! Le Tiroir et les annonces : ce qu'on y touche, ce qu'on y voit.
use std::time::Duration;

use abib_jetons::{Palette, Style};
use cosmic::app::Task;
use cosmic::iced::widget::canvas::{Frame, Path, Stroke};
use cosmic::iced::{Color, Point, Rectangle, Size, Vector};

use crate::affichage::{Bureau, Message};
use crate::barre::{Mode, Zone, plier};
use crate::clavier::Frappe;
use crate::dessin::{DISCRET, Peinture, arrondi, ecrit, mesurer, px, teinte};
use crate::feuille::{Demande, Feuille, Onglet, RANGEE, Rangee, Signes, TOUCHE};
use crate::menu::Geste;
use crate::services::{Recu, textes};
use crate::systeme::{Bascule, Curseur, Fin, Ordre};
use crate::tiroir::MARGE;
use crate::volets::{centre, dessin, poser, tenir};

const MONTREE: Duration = Duration::from_secs(6);
/// Clé du texte, puis condition du contrat.
pub const MOMENTS: [(&str, &str); 4] = [
    ("ech-15", "duree:900"),
    ("ech-60", "duree:3600"),
    ("ech-180", "duree:10800"),
    ("ech-soir", "heure:07:00"),
];

/// Le réglage touché, dans les mots du contrat, et la valeur à lui donner pour un moment.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Provisoire {
    pub reglage: &'static str,
    quoi: Quoi,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Quoi {
    Inverser(Bascule),
    Pleine,
    Muet,
}

pub fn provisoire(zone: Zone) -> Option<Provisoire> {
    let (reglage, quoi) = match zone {
        Zone::Curseur(Curseur::Lumiere) => ("lumiere", Quoi::Pleine),
        Zone::Curseur(Curseur::Son) => ("muet", Quoi::Muet),
        Zone::Bascule(b) => {
            let nom = match b {
                Bascule::Wifi => "wifi",
                Bascule::Bluetooth => "bluetooth",
                Bascule::Silence => "silence",
                Bascule::Nuit => "nuit",
                Bascule::Energie => "energie",
                Bascule::Calme => "calme",
            };
            (nom, Quoi::Inverser(b))
        }
        _ => return None,
    };
    Some(Provisoire { reglage, quoi })
}

pub fn nom_onglet(onglet: Onglet) -> String {
    let cle = match onglet {
        Onglet::Fil => "fil-titre",
        Onglet::Echeances => "ech-titre",
        Onglet::Sort => "sort-titre",
        Onglet::Avis => "avis-titre",
        Onglet::Raccourcis => "raccourcis-titre",
        Onglet::Copies => "copies-titre",
        Onglet::Carte => "carte-titre",
    };
    textes().dire(cle, &[])
}

impl Bureau {
    pub fn demander(&self, quoi: Demande) {
        if let Some(feuille) = quoi.feuille() {
            self.attendue.replace(feuille);
        }
        if let Some(voie) = &self.services {
            #[expect(clippy::let_underscore_must_use, reason = "la voie est fermée : personne n'attend plus")]
            let _ = voie.send(quoi);
        }
    }

    pub fn demander_apercu(&self) {
        if let Some(r) = self.barre.tiroir.feuille.choisie()
            && let Some(point) = r.point.as_ref().filter(|_| r.milieu.is_empty())
        {
            self.demander(Demande::Apercu(point.clone()));
        }
    }

    /// Le document sous les yeux, si le titre de sa fenêtre le nomme.
    fn document(&self) -> Option<std::path::PathBuf> {
        let active = self.fenetres.iter().find(|f| f.active)?;
        self.barre.index.du_titre(&active.titre)
    }

    fn ouvrir_feuille(&mut self, onglet: Onglet, quoi: Demande) -> Task<Message> {
        let deja = self.barre.mode == Mode::Tiroir && self.barre.tiroir.feuille.onglet == onglet;
        if deja {
            self.barre.refermer();
            self.demander(Demande::Fermer);
            return self.accorder();
        }
        // Un historique gardé d'avant ne se remontre jamais : il se relit.
        if self.barre.tiroir.feuille.onglet != onglet || onglet == Onglet::Copies {
            self.barre.tiroir.feuille = Feuille { onglet, titre: nom_onglet(onglet), ..Feuille::default() };
        }
        self.barre.tiroir.feuille.phrase = None;
        self.barre.annoncer(None);
        self.barre.mode = Mode::Applications;
        self.barre.aller(Mode::Tiroir);
        if let (Onglet::Carte, Some(carte)) = (onglet, self.carte.clone()) {
            self.barre.feuille(carte.feuille());
        }
        self.demander(quoi);
        self.accorder()
    }

    pub fn ordonner(&mut self, ordre: &str) -> Task<Message> {
        match ordre {
            "fil" => {
                let document = self.document();
                self.ouvrir_feuille(Onglet::Fil, Demande::MontrerFil(document))
            }
            "fil-systeme" => self.ouvrir_feuille(Onglet::Fil, Demande::MontrerFil(None)),
            "echeances" => self.ouvrir_feuille(Onglet::Echeances, Demande::Montrer(Onglet::Echeances)),
            "avis" => self.ouvrir_feuille(Onglet::Avis, Demande::Montrer(Onglet::Avis)),
            "sort" => self.ouvrir_feuille(Onglet::Sort, Demande::Montrer(Onglet::Sort)),
            "raccourcis" => self.ouvrir_feuille(Onglet::Carte, Demande::Montrer(Onglet::Carte)),
            "copies" => self.ouvrir_feuille(Onglet::Copies, Demande::Montrer(Onglet::Copies)),
            "copies-relire" => {
                self.demander(Demande::RelireCopies);
                Task::none()
            }
            "capture" => self.capturer(),
            "apparence" => self.apparaitre(),
            // La batterie est vide : « Échéances » prévient, la Barre ferme les fenêtres.
            "batterie-vide" => self.finir(Fin::Eteindre, true),
            // Le secteur est revenu à temps.
            "batterie-revenue" => self.renoncer(),
            "couper-tout" => {
                self.demander(Demande::ToutCouper);
                Task::none()
            }
            // L'assistant a trouvé la gourmande et la personne a dit oui : comme la croix, sans rien forcer.
            autre if autre.starts_with("fermer ") => {
                self.prier_de_fermer(autre.trim_start_matches("fermer ").trim());
                Task::none()
            }
            autre => {
                let rang = autre.strip_prefix("rang-").and_then(|n| n.parse::<usize>().ok());
                match rang.and_then(|n| self.barre.places.get(n.checked_sub(1)?)) {
                    Some(place) => self.toucher_ou_ouvrir(place.application),
                    None => Task::none(),
                }
            }
        }
    }

    fn oublier_les_copies(&mut self) {
        if self.barre.tiroir.feuille.onglet == Onglet::Copies {
            let titre = nom_onglet(Onglet::Copies);
            self.barre.feuille(Feuille { onglet: Onglet::Copies, titre, ..Feuille::default() });
        }
    }

    fn prier_de_fermer(&self, application: &str) {
        let (Some(gestes), voulue) = (&self.gestes, self.trouver(application)) else { return };
        let sienne = |f: &&crate::fenetres::Fenetre| {
            f.application.eq_ignore_ascii_case(application)
                || (voulue.is_some() && self.trouver(&f.application) == voulue)
        };
        self.fenetres.iter().filter(sienne).for_each(|f| gestes.fermer(f));
    }

    pub fn recevoir(&mut self, recu: Recu) -> Task<Message> {
        let feuille = &mut self.barre.tiroir.feuille;
        match recu {
            Recu::Feuille(pour, _) if self.attendue.borrow().as_ref() != Some(&pour) => {}
            Recu::Feuille(_, mut neuve) => {
                // Un partage arrive avec l'identifiant de son application.
                for r in neuve.rangees.iter_mut().filter(|r| neuve.onglet == Onglet::Sort && r.sort) {
                    if let Some(a) =
                        self.barre.applications.iter().find(|a| a.id.eq_ignore_ascii_case(&r.gauche))
                    {
                        r.gauche.clone_from(&a.nom);
                    }
                }
                self.barre.feuille(*neuve);
                self.demander_apercu();
            }
            Recu::Apercu(point, texte) => {
                if let Some(r) = feuille.rangees.iter_mut().find(|r| r.point.as_ref() == Some(&point)) {
                    r.milieu = texte;
                }
            }
            Recu::Phrase(texte) if self.barre.mode == Mode::Tiroir => {
                feuille.phrase = Some(texte);
                // Le document vient peut-être de changer : les aperçus d'avant ne valent plus.
                feuille.rangees.iter_mut().filter(|r| r.point.is_some()).for_each(|r| r.milieu.clear());
            }
            Recu::Phrase(texte) => {
                let annonce = crate::feuille::Annonce {
                    id: 0,
                    application: String::new(),
                    titre: texte,
                    corps: String::new(),
                    importante: false,
                };
                return self.annoncer(annonce);
            }
            Recu::Annonce(annonce) => return self.annoncer(annonce),
            Recu::Explication(idee) => {
                if let Some(tache) = self.expliquer(idee, String::new()) {
                    return tache;
                }
            }
            // Le verrou se ferme : ni les yeux, ni le lecteur d'écran ne retrouvent une copie derrière lui.
            Recu::Purge => self.oublier_les_copies(),
            Recu::Rembobine => self.barre.refluer(),
            Recu::Verrou(true) => self.barre.vider(),
            Recu::Verrou(false) => self.barre.remplir(),
            // Les captures ont leur propre voie : les services, eux, peuvent avoir du retard.
            Recu::Captures(captures, ecran_partage, captures_inconnues) => {
                let avant = self.barre.signes.regarde();
                let signes =
                    Signes { captures, ecran_partage, captures_inconnues, ..self.barre.signes.clone() };
                if signes.regarde() != avant {
                    crate::captures::prevenir(signes.regarde());
                }
                self.barre.signaler(signes);
            }
            Recu::Signes(signes) => {
                let ici = self.barre.signes.clone();
                self.barre.signaler(Signes {
                    captures: ici.captures,
                    ecran_partage: ici.ecran_partage,
                    captures_inconnues: ici.captures_inconnues,
                    ..signes
                });
                if let Some((idee, application)) = crate::expliquer::selon(&self.barre.signes)
                    && let Some(tache) = self.expliquer(idee, application)
                {
                    return tache;
                }
            }
            Recu::Comprise(texte, sue) => self.barre.comprendre(&texte, sue),
            Recu::Ouvrir(genre, cible) => return self.ouvrir_proposition(&genre, &cible),
        }
        self.reveiller();
        self.accorder()
    }

    /// Ce qu'une proposition acceptée ouvre. La liste est celle du contrat, un genre inconnu ne fait rien.
    fn ouvrir_proposition(&mut self, genre: &str, cible: &str) -> Task<Message> {
        match genre {
            "application" => {
                if let Some(i) = self.trouver(cible) {
                    return self.toucher_ou_ouvrir(i);
                }
            }
            "page" => self.commander(Ordre::Reglages(vec![cible.to_owned()])),
            "aide" => self.commander(Ordre::Reglages(vec!["aide".to_owned(), cible.to_owned()])),
            "chercher" => {
                if self.barre.mode != Mode::Recherche {
                    self.barre.basculer();
                }
                self.barre.requete.clear();
                self.barre.taper(cible);
            }
            "fil" => {
                let mots: Vec<String> = plier(cible).split_whitespace().map(String::from).collect();
                let meilleur = self.barre.index.chercher(&mots, 1).first().map(|(_, i)| *i);
                let document = meilleur.and_then(|i| self.barre.index.chemin(i));
                return self.ouvrir_feuille(Onglet::Fil, Demande::MontrerFil(document));
            }
            _ => {}
        }
        self.accorder()
    }

    /// Une idée ne se dit qu'une fois : elle attend que la Barre soit libre pour la montrer (ACC-006).
    fn expliquer(&mut self, idee: crate::expliquer::Idee, application: String) -> Option<Task<Message>> {
        let libre = self.barre.mode == Mode::Applications
            && self.barre.annonce.is_none()
            && !self.barre.signes.regarde();
        let annonce = if libre { crate::expliquer::dire(idee, application) } else { None };
        annonce.map(|a| self.annoncer(a))
    }

    pub fn annoncer(&mut self, annonce: crate::feuille::Annonce) -> Task<Message> {
        // Une surface ouverte est sous les doigts : l'avis attend dans la liste (AVI-001).
        if self.barre.mode != Mode::Applications {
            return Task::none();
        }
        // Un avis ordinaire attend aussi derrière un arrêt : il est déjà dans la liste.
        if self.barre.arret_annonce() && annonce.id != crate::fin::ANNONCE {
            return Task::none();
        }
        self.annonces = self.annonces.wrapping_add(1);
        let (rang, reste) = (self.annonces, annonce.importante);
        self.barre.annoncer(Some(annonce));
        let forme = self.accorder();
        if reste {
            return forme;
        }
        let fin = Task::perform(tokio::time::sleep(MONTREE), move |()| {
            cosmic::Action::App(Message::FinAnnonce(rang))
        });
        Task::batch([forme, fin])
    }

    fn accomplir(&mut self) -> Task<Message> {
        if std::mem::take(&mut self.barre.tiroir.feuille.partie) {
            self.barre.tiroir.feuille.phrase = Some(textes().dire("fil-etat-parti", &[]));
            return self.accorder();
        }
        let feuille = &self.barre.tiroir.feuille;
        let Some(acte) = feuille.choisie().and_then(|r| r.actes.get(feuille.acte)) else {
            return Task::none();
        };
        let quoi = acte.quoi.clone();
        // Du clavier à ses raccourcis, et retour : la surface reste ouverte.
        if let Demande::Montrer(onglet @ (Onglet::Carte | Onglet::Raccourcis)) = quoi {
            return self.ouvrir_feuille(onglet, quoi);
        }
        self.demander(quoi);
        self.barre.tiroir.feuille.phrase = None;
        self.accorder()
    }

    pub fn toucher_feuille(&mut self, zone: Zone) -> Task<Message> {
        match zone {
            Zone::Rangee(i) => {
                let feuille = &mut self.barre.tiroir.feuille;
                (feuille.choix, feuille.acte, feuille.partie) = (i, 0, false);
                self.demander_apercu();
            }
            Zone::Acte(i) => {
                self.barre.tiroir.feuille.acte = i;
                return self.accomplir();
            }
            Zone::Onglet(onglet)
                if self.barre.mode == Mode::Tiroir && onglet == self.barre.tiroir.feuille.onglet => {}
            Zone::Onglet(Onglet::Fil) => return self.ordonner("fil"),
            Zone::Onglet(onglet) => return self.ouvrir_feuille(onglet, Demande::Montrer(onglet)),
            Zone::Annonce if self.barre.arret_annonce() => {
                return self.toucher_volet(Zone::Arret);
            }
            Zone::Annonce if self.barre.annonce.as_ref().is_some_and(|a| a.id == crate::prise::RANGEE) => {
                self.montrer_la_prise();
                self.barre.annoncer(None);
            }
            Zone::Annonce => {
                let id = self.barre.annonce.take().map_or(0, |a| a.id);
                if id != 0 {
                    self.demander(Demande::Repondre(id, "default".into()));
                }
                self.barre.annoncer(None);
            }
            Zone::FermerAnnonce if self.barre.arret_annonce() => {
                return self.renoncer();
            }
            Zone::FermerAnnonce => self.barre.annoncer(None),
            _ => {}
        }
        self.reveiller();
        self.accorder()
    }

    pub fn frapper_feuille(&mut self, frappe: &Frappe) -> Task<Message> {
        let feuille = &mut self.barre.tiroir.feuille;
        let actes = feuille.choisie().map_or(0, |r| r.actes.len());
        // Une lettre va droit à son bouton, sans changer ce qu'Entrée fera ensuite.
        let direct = |f: &Feuille, voulu: fn(&Demande) -> bool| {
            f.choisie().and_then(|r| r.actes.iter().position(|a| voulu(&a.quoi)))
        };
        match frappe {
            Frappe::Echap => {
                self.barre.refermer();
                self.demander(Demande::Fermer);
            }
            Frappe::Haut | Frappe::Bas | Frappe::Gauche | Frappe::Droite if feuille.carte.is_some() => {
                feuille.grille(match frappe {
                    Frappe::Haut => -3,
                    Frappe::Bas => 3,
                    Frappe::Gauche => -1,
                    _ => 1,
                });
            }
            Frappe::Haut | Frappe::Bas => {
                feuille.deplacer(*frappe == Frappe::Bas);
                self.demander_apercu();
            }
            Frappe::Droite => feuille.acte = (feuille.acte + 1).min(actes.saturating_sub(1)),
            Frappe::Gauche => feuille.acte = feuille.acte.saturating_sub(1),
            Frappe::Suivant | Frappe::Precedent => {
                let ici = Onglet::TOUS.iter().position(|o| *o == feuille.onglet).unwrap_or(0);
                let pas = if *frappe == Frappe::Suivant { 1 } else { Onglet::TOUS.len() - 1 };
                return self.toucher_feuille(Zone::Onglet(Onglet::TOUS[(ici + pas) % Onglet::TOUS.len()]));
            }
            Frappe::Valider => return self.accomplir(),
            Frappe::Texte(t) if t == " " => return self.accomplir(),
            Frappe::Texte(t) if t.eq_ignore_ascii_case("c") => {
                if let Some(i) = direct(feuille, |d| matches!(d, Demande::Restaurer(_, "copie", _))) {
                    return self.toucher_feuille(Zone::Acte(i));
                }
            }
            Frappe::Effacer => {
                let retire = |d: &Demande| matches!(d, Demande::Oublier(_) | Demande::RetirerAvis(_));
                if let Some(i) = direct(feuille, retire) {
                    return self.toucher_feuille(Zone::Acte(i));
                }
            }
            Frappe::Texte(_) | Frappe::Moment => {}
        }
        self.reveiller();
        self.accorder()
    }

    /// Le clic secondaire sur un réglage : le même, mais pour un moment (ECH-001).
    pub fn menu_moment(&mut self, quoi: Provisoire) -> Task<Message> {
        let t = textes();
        let nom = t.dire(&format!("reglage-{}", quoi.reglage), &[]);
        let suite = match quoi.quoi {
            Quoi::Pleine => ", 100\u{a0}%".to_owned(),
            Quoi::Muet => String::new(),
            Quoi::Inverser(Bascule::Energie) => {
                format!(", {}", crate::textes::TEXTES.energie[self.autre_energie()])
            }
            Quoi::Inverser(b) => {
                format!(", {}", t.dire(if self.barre.tiroir.allumee(b) { "non" } else { "oui" }, &[]))
            }
        };
        let menu =
            MOMENTS.iter().enumerate().map(|(i, (cle, _))| (Geste::Moment(i), t.dire(cle, &[]))).collect();
        self.moment = Some(quoi);
        self.barre.ouvrir_le_menu(menu, format!("{nom}{suite}"));
        self.accorder()
    }

    fn autre_energie(&self) -> usize {
        // Pour un moment, on veut la puissance. Sauf si elle est déjà là.
        if self.barre.tiroir.systeme.energie == Some(2) { 1 } else { 2 }
    }

    pub fn choisir_moment(&mut self, rang: usize) -> Task<Message> {
        if let Some(quoi) = self.moment.take() {
            let valeur = match quoi.quoi {
                Quoi::Pleine => "100",
                Quoi::Muet => "true",
                Quoi::Inverser(Bascule::Energie) => {
                    ["power-saver", "balanced", "performance"][self.autre_energie()]
                }
                Quoi::Inverser(b) if self.barre.tiroir.allumee(b) => "false",
                Quoi::Inverser(_) => "true",
            };
            self.demander(Demande::Appliquer(quoi.reglage.into(), valeur.into(), MOMENTS[rang].1.into()));
        }
        self.barre.refermer();
        self.accorder()
    }
}

/// Quatre traits en biais dans la marge : c'est provisoire.
pub fn hachures(cadre: &mut Frame, ou: Rectangle, encre: Color) {
    let trait_ = Stroke::default().with_width(2.0).with_color(encre);
    let mut y = ou.y + 6.0;
    while y + 8.0 < ou.y + ou.height {
        cadre.stroke(&Path::line(Point::new(ou.x, y + 8.0), Point::new(ou.x + 8.0, y)), trait_);
        y += 7.0;
    }
}

impl Peinture<'_> {
    pub fn feuille(&self, cadre: &mut Frame, dans: Size, p: &Palette, opacite: f32) {
        let tiroir = &self.barre.tiroir;
        let f = &tiroir.feuille;
        let (large, haut) = f.taille();
        let monte = if self.barre.en_haut { 0.0 } else { dans.height - px(haut) };
        cadre.translate(Vector::new((dans.width - px(large)) / 2.0, monte));
        let (blanc, discret) =
            (teinte(p.barre_texte, opacite), teinte(p.barre_texte, self.barre.pale(DISCRET) * opacite));
        ecrit(
            cadre,
            &tenir(&f.titre, 376.0, Style::TexteFort),
            Point::new(24.0, 24.0),
            Style::TexteFort,
            blanc,
        );
        let (sous, encre) = f.phrase.as_ref().map_or((&f.sous, discret), |phrase| (phrase, blanc));
        ecrit(cadre, &tenir(sous, 376.0, Style::Note), Point::new(24.0, 45.0), Style::Note, encre);
        if f.rangees.is_empty() {
            let vide = tenir(&f.vide, large - 48.0, Style::Note);
            ecrit(cadre, &vide, Point::new(24.0, 64.0 + px(RANGEE) / 2.0), Style::Note, discret);
        }
        self.clavier(cadre, p, opacite);
        for (zone, ou) in f.disposition(tiroir.mesure) {
            let ou = Rectangle::new(Point::new(px(ou.0), px(ou.1)), Size::new(px(ou.2), px(ou.3)));
            let (cx, cy) = (ou.x + ou.width / 2.0, ou.y + ou.height / 2.0);
            match zone {
                Zone::Rangee(i) => self.rangee(cadre, i, ou, p, opacite),
                Zone::Acte(i) => {
                    let tenu = i == f.acte;
                    let fond = teinte(p.barre_texte, if tenu { opacite } else { 0.1 * opacite });
                    cadre.fill(&arrondi(ou.x, ou.y, ou.width, ou.height, 20.0), fond);
                    let mot = f.choisie().and_then(|r| r.actes.get(i)).map_or("", |a| &a.mot);
                    let encre = if tenu { p.barre } else { p.barre_texte };
                    centre(
                        cadre,
                        &tenir(mot, 220.0, Style::Barre),
                        Point::new(cx, cy),
                        Style::Barre,
                        teinte(encre, opacite),
                    );
                }
                Zone::Onglet(o) => {
                    let ici = o == f.onglet;
                    let vu = ici || self.barre.survol == Some(zone);
                    let fond = if ici {
                        teinte(p.barre_texte, opacite)
                    } else {
                        teinte(p.barre_texte, 0.1 * opacite)
                    };
                    if vu {
                        cadre.fill(&Path::circle(Point::new(cx, cy), ou.width / 2.0), fond);
                    }
                    let encre = if ici { p.barre } else { p.barre_texte };
                    let dedans = Rectangle::new(Point::new(cx - 10.0, cy - 10.0), Size::new(20.0, 20.0));
                    poser(cadre, dessin(zone, true), dedans, teinte(encre, opacite));
                }
                Zone::Fermer => {
                    if self.barre.survol == Some(zone) {
                        let fond = teinte(p.barre_texte, 0.1 * opacite);
                        cadre.fill(&Path::circle(Point::new(cx, cy), ou.width / 2.0), fond);
                    }
                    let dedans = Rectangle::new(
                        Point::new(cx - crate::volets::CROIX, cy - crate::volets::CROIX),
                        Size::new(2.0 * crate::volets::CROIX, 2.0 * crate::volets::CROIX),
                    );
                    poser(cadre, dessin(zone, true), dedans, blanc);
                }
                _ => {}
            }
        }
    }

    fn rangee(&self, cadre: &mut Frame, i: usize, ou: Rectangle, p: &Palette, opacite: f32) {
        let f = &self.barre.tiroir.feuille;
        let Some(r) = f.rangees.get(i) else { return };
        let choisie = i == f.choix && f.onglet != Onglet::Raccourcis;
        if f.carte.is_some() {
            return self.signe(cadre, r, choisie, ou, p, opacite);
        }
        if choisie {
            cadre.fill(&arrondi(ou.x, ou.y, ou.width, ou.height, 14.0), teinte(p.ici, opacite));
        }
        let encre = match (choisie, r.sort) {
            (true, _) => p.sur_ici,
            (false, true) => p.barre_sort,
            _ => p.barre_texte,
        };
        let y = ou.y + ou.height / 2.0;
        if r.provisoire {
            let marge = Rectangle::new(Point::new(ou.x + 6.0, ou.y), Size::new(8.0, ou.height));
            hachures(cadre, marge, teinte(encre, 0.7 * opacite));
        }
        let droite = tenir(&r.droite, 200.0, Style::Note);
        let bord = ou.x + ou.width - 16.0 - px(mesurer(&droite, Style::Note));
        ecrit(
            cadre,
            &droite,
            Point::new(bord, y),
            Style::Note,
            teinte(encre, self.barre.pale(0.75) * opacite),
        );
        let gauche = tenir(self.application(&r.gauche), 150.0, Style::TexteFort);
        ecrit(
            cadre,
            &gauche,
            Point::new(if r.provisoire { 32.0 } else { 24.0 }, y),
            Style::TexteFort,
            teinte(encre, opacite),
        );
        let debut = if r.gauche.is_empty() { 24.0 } else { 186.0 };
        let milieu = tenir(&r.milieu, f64::from(bord - debut) - 12.0, Style::Note);
        ecrit(cadre, &milieu, Point::new(debut, y), Style::Note, teinte(encre, opacite));
    }

    fn signe(&self, cadre: &mut Frame, r: &Rangee, choisi: bool, ou: Rectangle, p: &Palette, opacite: f32) {
        if choisi {
            cadre.fill(&arrondi(ou.x, ou.y, ou.width, ou.height, 11.0), teinte(p.ici, opacite));
        }
        let encre = teinte(if choisi { p.sur_ici } else { p.barre_texte }, opacite);
        let y = ou.y + ou.height / 2.0;
        ecrit(cadre, &r.gauche, Point::new(ou.x + 16.0, y), Style::TexteFort, encre);
        let milieu = tenir(&r.milieu, f64::from(ou.width) - 52.0, Style::Note);
        ecrit(cadre, &milieu, Point::new(ou.x + 44.0, y), Style::Note, encre);
    }

    /// Le clavier. Les touches du signe choisi sont en soufre.
    fn clavier(&self, cadre: &mut Frame, p: &Palette, opacite: f32) {
        let f = &self.barre.tiroir.feuille;
        let Some(carte) = &f.carte else { return };
        let gestes = carte.signes.get(f.choix).map_or(&[][..], |(_, g)| g.as_slice());
        let (large, haut) = (px(TOUCHE.0), px(TOUCHE.1));
        for (i, touche) in carte.touches.iter().enumerate() {
            let x = px(MARGE) + px(touche.place) * large;
            let y = 64.0 + f32::from(touche.rangee) * haut;
            let vise = gestes.iter().any(|g| g.touche == i);
            let fond = if vise { teinte(p.ici, opacite) } else { teinte(p.barre_texte, 0.1 * opacite) };
            cadre.fill(&arrondi(x, y, large - 4.0, haut - 4.0, 9.0), fond);
            let encre = teinte(if vise { p.sur_ici } else { p.barre_texte }, opacite);
            let milieu = Point::new(x + (large - 4.0) / 2.0, y + (haut - 4.0) / 2.0);
            centre(cadre, &touche.ecrit, milieu, Style::Barre, encre);
        }
    }

    /// L'avis qui vient d'arriver, au-dessus des applications.
    pub fn annonce(&self, cadre: &mut Frame, l: f32, p: &Palette, opacite: f32) {
        let Some(a) = &self.barre.annonce else { return };
        let vue = px(self.barre.vue_annonce.valeur() / 100.0).clamp(0.0, 1.0) * opacite;
        let blanc = teinte(p.barre_texte, vue);
        let large = f64::from(l) - 100.0;
        if a.importante {
            cadre.fill(&arrondi(10.0, 14.0, 4.0, 48.0, 2.0), blanc);
        }
        let titre = if a.application.is_empty() {
            a.titre.clone()
        } else {
            format!("{}\u{a0}: {}", self.application(&a.application), a.titre)
        };
        let y = if a.corps.is_empty() { 40.0 } else { 27.0 };
        ecrit(cadre, &tenir(&titre, large, Style::TexteFort), Point::new(24.0, y), Style::TexteFort, blanc);
        let corps = tenir(&a.corps, large, Style::Note);
        ecrit(
            cadre,
            &corps,
            Point::new(24.0, 51.0),
            Style::Note,
            teinte(p.barre_texte, self.barre.pale(0.75) * vue),
        );
        let croix = Rectangle::new(Point::new(l - 44.0, 28.0), Size::new(20.0, 20.0));
        poser(cadre, dessin(Zone::FermerAnnonce, true), croix, blanc);
    }

    /// Le nom d'usage d'une application, d'après son identifiant.
    fn application<'b>(&'b self, id: &'b str) -> &'b str {
        self.barre.applications.iter().find(|a| a.id.eq_ignore_ascii_case(id)).map_or(id, |a| &a.nom)
    }
}
