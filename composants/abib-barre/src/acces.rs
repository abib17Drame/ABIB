// SPDX-License-Identifier: GPL-3.0-or-later
//! Ce que la Barre dit à un lecteur d'écran.
//!
//! libcosmic ouvre une liaison AT-SPI mais n'y envoie jamais le contenu des écrans (constat F3).
//! La Barre parle donc elle-même à AccessKit, et sa fonction `a11y` reste éteinte dans libcosmic.
use accesskit::{
    Action, ActionHandler, ActionRequest, ActivationHandler, DeactivationHandler, Live, Node, NodeId, Role,
    TextPosition, TextSelection, TreeId, TreeInfo, TreeUpdate,
};
use accesskit_unix::Adapter;

use abib_textes::FluentValue;
use chrono::Datelike;

use crate::barre::{Barre, Mode, Zone};
use crate::dessin::INVITE;
use crate::systeme::Bascule;
use crate::textes::TEXTES;
use crate::volets;

const RACINE: NodeId = NodeId(1);
const CRAN: NodeId = NodeId(2);
const CHAMP: NodeId = NodeId(3);
const FRAPPE: NodeId = NodeId(4);
const LISTE: NodeId = NodeId(5);
const ANNONCE: NodeId = NodeId(6);
const SUITE: NodeId = NodeId(7);
const ETAT: NodeId = NodeId(8);
const FERMER: NodeId = NodeId(9);
const HEURE: NodeId = NodeId(10);
/// Film, micro, caméra, envois, échéances : ce que la Barre montre à gauche du réseau.
const MARQUES: u64 = 500;
/// Sous les places : un volet a une dizaine d'éléments.
const VOLET: u64 = 100;
const PLACES: u64 = 1_000;
const LIGNES: u64 = 1_000_000;

fn dire(cle: &str, valeurs: &[(&str, FluentValue<'_>)]) -> String {
    crate::services::textes().dire(cle, valeurs)
}

fn numero(base: u64, application: usize) -> NodeId {
    NodeId(base + u64::try_from(application).unwrap_or(0))
}

fn bouton(nom: &str) -> Node {
    let mut noeud = Node::new(Role::Button);
    noeud.set_label(nom);
    noeud.add_action(Action::Click);
    noeud
}

fn champ(requete: &str) -> [(NodeId, Node); 2] {
    let longueurs: Vec<u8> = requete.chars().map(|c| u8::try_from(c.len_utf8()).unwrap_or(4)).collect();
    let fin = TextPosition { node: FRAPPE, character_index: longueurs.len() };
    let mut champ = Node::new(Role::SearchInput);
    champ.set_label(dire("voix-recherche", &[]));
    champ.set_placeholder(TEXTES.question);
    champ.set_text_selection(TextSelection { anchor: fin, focus: fin });
    champ.set_children([FRAPPE]);
    champ.set_controls([LISTE]);
    let mut frappe = Node::new(Role::TextRun);
    frappe.set_value(requete);
    frappe.set_character_lengths(longueurs);
    [(CHAMP, champ), (FRAPPE, frappe)]
}

/// `etat` : heure, réseau et batterie, tels que la Barre les montre.
/// `parcouru` : la personne a bougé dans la liste, le choix se lit à la place du champ.
pub fn arbre(barre: &Barre, etat: &str, parcouru: bool) -> TreeUpdate {
    let nom = |i: usize| barre.applications[i].nom.as_str();
    let mut noeuds = Vec::new();
    let mut racine = Node::new(Role::Window);
    let focus = match barre.mode {
        Mode::Applications => {
            racine.set_label(if *INVITE { dire("voix-invite", &[]) } else { TEXTES.barre.to_owned() });
            let mut enfants = vec![CRAN];
            noeuds.push((CRAN, bouton(&dire("voix-ouvrir-recherche", &[]))));
            for place in &barre.places {
                let mut noeud = bouton(nom(place.application));
                let fenetres = dire("voix-fenetres", &[("n", place.fenetres.into())]);
                noeud.set_description(if barre.active == Some(place.application) {
                    dire("voix-devant", &[("etat", fenetres.into())])
                } else {
                    fenetres
                });
                enfants.push(numero(PLACES, place.application));
                noeuds.push((numero(PLACES, place.application), noeud));
            }
            if barre.reste > 0 {
                enfants.push(SUITE);
                noeuds.push((SUITE, bouton(&dire("voix-suite", &[("n", barre.reste.into())]))));
            }
            for (i, (mot, ..)) in barre.marques().iter().enumerate() {
                enfants.push(numero(MARQUES, i));
                noeuds.push((numero(MARQUES, i), bouton(mot)));
            }
            if let Some(a) = &barre.annonce {
                let nom = barre.applications.iter().find(|p| p.id.eq_ignore_ascii_case(&a.application));
                let auteur = nom.map_or(a.application.as_str(), |p| &p.nom);
                let dit = [auteur, &a.titre, &a.corps].into_iter().filter(|m| !m.is_empty());
                let mut noeud = bouton(&dit.collect::<Vec<_>>().join(". "));
                noeud.set_role(Role::Status);
                noeud.set_live(if a.importante { Live::Assertive } else { Live::Polite });
                enfants.push(ANNONCE);
                noeuds.push((ANNONCE, noeud));
                enfants.push(FERMER);
                noeuds.push((FERMER, bouton(volets::nom(Zone::FermerAnnonce))));
            }
            let mut noeud = bouton(etat);
            noeud.set_description(TEXTES.rapides);
            enfants.push(ETAT);
            noeuds.push((ETAT, noeud));
            enfants.push(HEURE);
            noeuds.push((HEURE, bouton(TEXTES.agenda)));
            racine.set_children(enfants);
            RACINE
        }
        Mode::Reglages | Mode::Agenda | Mode::Arret | Mode::Menu | Mode::Tiroir => {
            volet(barre, &mut racine, &mut noeuds)
        }
        Mode::Recherche => {
            racine.set_label(dire("voix-recherche", &[]));
            racine.set_children([CHAMP, LISTE, ANNONCE, FERMER]);
            noeuds.push((FERMER, bouton(volets::nom(Zone::Fermer))));
            noeuds.extend(champ(&barre.requete));
            let mut liste = Node::new(Role::ListBox);
            liste.set_label(dire("voix-resultats", &[]));
            liste.set_size_of_set(barre.lignes.len());
            liste.set_children(
                barre.lignes.iter().map(|l| numero(LIGNES, l.quoi.numero())).collect::<Vec<_>>(),
            );
            noeuds.push((LISTE, liste));
            for (rang, ligne) in barre.lignes.iter().enumerate() {
                let mut noeud = Node::new(Role::ListBoxOption);
                noeud.set_label(barre.nom(ligne.quoi));
                noeud.set_description(barre.nature(ligne.quoi));
                noeud.set_selected(rang == barre.choix);
                noeud.set_position_in_set(rang);
                noeud.add_action(Action::Click);
                noeuds.push((numero(LIGNES, ligne.quoi.numero()), noeud));
            }
            let mut annonce = Node::new(Role::Status);
            annonce.set_live(Live::Polite);
            annonce.set_label(match barre.lignes.first() {
                None => dire("voix-aucun", &[]),
                Some(premier) => dire(
                    "voix-compte",
                    &[("n", barre.lignes.len().into()), ("premier", barre.nom(premier.quoi).into())],
                ),
            });
            noeuds.push((ANNONCE, annonce));
            barre.choisie().filter(|_| parcouru).map_or(CHAMP, |q| numero(LIGNES, q.numero()))
        }
    };
    noeuds.push((RACINE, racine));
    TreeUpdate { nodes: noeuds, tree: Some(TreeInfo::new(RACINE)), tree_id: TreeId::ROOT, focus }
}

/// Les volets : un élément par zone, dans l'ordre du clavier. Rend celui qui est tenu.
fn volet(barre: &Barre, racine: &mut Node, noeuds: &mut Vec<(NodeId, Node)>) -> NodeId {
    let tiroir = &barre.tiroir;
    racine.set_label(match barre.mode {
        Mode::Agenda => {
            let mois = |d: chrono::NaiveDate| TEXTES.mois[usize::try_from(d.month0()).unwrap_or(0)];
            // Le jour en couleur est la seule chose que cette grille montre de plus qu'un calendrier de papier.
            let jour = tiroir.aujourdhui;
            let ici =
                [("jour", jour.day().into()), ("mois", mois(jour).into()), ("annee", jour.year().into())];
            let montre = tiroir.mois();
            format!(
                "{}, {} {}. {}",
                TEXTES.agenda,
                mois(montre),
                montre.year(),
                dire("voix-aujourdhui", &ici)
            )
        }
        Mode::Menu => tiroir.menu_nom.clone(),
        Mode::Tiroir => {
            let f = &tiroir.feuille;
            format!("{}. {}", f.titre, f.phrase.as_ref().unwrap_or(&f.sous))
        }
        Mode::Arret => format!("{}. {}", TEXTES.arret, TEXTES.enregistre),
        _ => TEXTES.rapides.to_owned(),
    });
    let mut enfants = Vec::new();
    for (i, (zone, _)) in tiroir.disposition(barre.mode).into_iter().enumerate() {
        let noeud = match zone {
            Zone::Curseur(quoi) => {
                let mut noeud = Node::new(Role::Slider);
                noeud.set_label(volets::nom(zone));
                noeud.set_numeric_value(f64::from(tiroir.valeur(quoi).unwrap_or(0)));
                noeud.set_min_numeric_value(0.0);
                noeud.set_max_numeric_value(100.0);
                noeud.set_numeric_value_step(5.0);
                noeud.add_action(Action::Increment);
                noeud.add_action(Action::Decrement);
                noeud
            }
            Zone::Bascule(quoi) => {
                let (nom, etat) = tiroir.mots(quoi);
                let mut noeud = bouton(&nom);
                noeud.set_description(etat);
                if quoi != Bascule::Energie {
                    noeud.set_toggled(tiroir.allumee(quoi).into());
                }
                noeud
            }
            Zone::Menu(i) => bouton(&tiroir.menu[i].1),
            Zone::Rangee(i) => {
                let r = &tiroir.feuille.rangees[i];
                let mut noeud = Node::new(Role::ListBoxOption);
                noeud.set_label(format!("{} {}", r.gauche, r.milieu));
                // Entrée fait la première action : elle se dit avec la ligne.
                let acte = r.actes.first().map_or("", |a| &a.mot);
                noeud.set_description([&*r.droite, acte].join(" ").trim().to_owned());
                noeud.set_selected(i == tiroir.feuille.choix);
                noeud.set_position_in_set(i);
                noeud.set_size_of_set(tiroir.feuille.rangees.len());
                noeud.add_action(Action::Click);
                noeud
            }
            Zone::Acte(i) => {
                bouton(tiroir.feuille.choisie().and_then(|r| r.actes.get(i)).map_or("", |a| &a.mot))
            }
            Zone::Onglet(o) => bouton(&crate::pages::nom_onglet(o)),
            _ => bouton(volets::nom(zone)),
        };
        enfants.push(numero(VOLET, i));
        noeuds.push((numero(VOLET, i), noeud));
    }
    if barre.mode == Mode::Tiroir && !tiroir.feuille.rangees.is_empty() {
        // Allé au bouton d'à côté avec les flèches : c'est lui qu'Entrée touchera.
        let zones = tiroir.disposition(barre.mode);
        let bouton = zones.iter().position(|(z, _)| *z == Zone::Acte(tiroir.feuille.acte));
        let tenu = match bouton.filter(|_| tiroir.feuille.acte > 0).and_then(|i| enfants.get(i)) {
            Some(bouton) => *bouton,
            None => enfants[tiroir.feuille.choix - tiroir.feuille.haut],
        };
        racine.set_children(enfants);
        return tenu;
    }
    let tenu = tiroir.vise.filter(|i| *i < enfants.len()).map_or(RACINE, |i| enfants[i]);
    racine.set_children(enfants);
    tenu
}

/// La zone visée par une action du lecteur d'écran.
pub fn zone(barre: &Barre, cible: NodeId) -> Option<Zone> {
    if cible == CRAN {
        return Some(Zone::Cran);
    }
    if cible == SUITE {
        return Some(Zone::Suite);
    }
    if cible == ETAT {
        return Some(Zone::Etats);
    }
    if cible == HEURE {
        return Some(Zone::Heure);
    }
    if barre.mode == Mode::Applications && barre.annonce.is_some() {
        if cible == ANNONCE {
            return Some(Zone::Annonce);
        }
        if cible == FERMER {
            return Some(Zone::FermerAnnonce);
        }
    }
    if barre.mode == Mode::Recherche && cible == FERMER {
        return Some(Zone::Fermer);
    }
    let marques = barre.marques();
    if let Some((_, (_, zone, _))) = marques.iter().enumerate().find(|(i, _)| numero(MARQUES, *i) == cible) {
        return Some(*zone);
    }
    let volet = barre.tiroir.disposition(barre.mode);
    if let Some(i) = (0..volet.len()).find(|i| numero(VOLET, *i) == cible) {
        return Some(volet[i].0);
    }
    barre.places.iter().position(|p| numero(PLACES, p.application) == cible).map(Zone::Place).or_else(|| {
        barre.lignes.iter().position(|l| numero(LIGNES, l.quoi.numero()) == cible).map(Zone::Ligne)
    })
}

#[derive(Clone, Copy, Debug)]
pub enum DuLecteur {
    /// Un lecteur d'écran vient d'arriver : il faut lui envoyer l'arbre.
    Lire,
    Toucher(NodeId),
    /// Un curseur, un cran plus haut si vrai.
    Regler(NodeId, bool),
}

struct Relais<F>(F);

impl<F: FnMut(DuLecteur)> ActivationHandler for Relais<F> {
    fn request_initial_tree(&mut self) -> Option<TreeUpdate> {
        (self.0)(DuLecteur::Lire);
        None
    }
}

impl<F: FnMut(DuLecteur)> ActionHandler for Relais<F> {
    fn do_action(&mut self, demande: ActionRequest) {
        let cible = demande.target_node;
        match demande.action {
            Action::Click => (self.0)(DuLecteur::Toucher(cible)),
            Action::Increment => (self.0)(DuLecteur::Regler(cible, true)),
            Action::Decrement => (self.0)(DuLecteur::Regler(cible, false)),
            _ => {}
        }
    }
}

impl<F> DeactivationHandler for Relais<F> {
    fn deactivate_accessibility(&mut self) {}
}

pub fn brancher(dire: impl FnMut(DuLecteur) + Clone + Send + 'static) -> Adapter {
    Adapter::new(Relais(dire.clone()), Relais(dire), Relais(()))
}

#[cfg(test)]
mod essais {
    use super::*;
    use crate::barre::{Application, plier};

    fn barre() -> Barre {
        let applications = ["Fichiers", "Réglages", "Terminal"]
            .map(|n| Application { id: n.into(), nom: n.into(), cherche: plier(n) })
            .to_vec();
        Barre::nouvelle(applications, &[0, 1], |_| 60.0)
    }

    fn trouver(arbre: &TreeUpdate, id: NodeId) -> &Node {
        &arbre.nodes.iter().find(|(n, _)| *n == id).expect("nœud présent").1
    }

    /// A11-001 : l'heure ouvre l'agenda, et un curseur se règle, sans la souris.
    #[test]
    fn a11_001_l_agenda_et_les_curseurs_sont_au_lecteur_aussi() {
        let mut b = barre();
        let a = arbre(&b, "14:02", false);
        let ouvre = |nom: &str| {
            let (id, _) = a.nodes.iter().find(|(_, n)| n.label() == Some(nom)).expect("un bouton");
            zone(&b, *id)
        };
        assert_eq!(ouvre(TEXTES.agenda), Some(Zone::Heure));
        b.tiroir.systeme.son = Some((40, false));
        b.mode = Mode::Reglages;
        let a = arbre(&b, "14:02", false);
        let curseurs: Vec<_> = a.nodes.iter().filter(|(_, n)| n.role() == Role::Slider).collect();
        assert!(!curseurs.is_empty());
        for (_, n) in curseurs {
            assert!(n.supports_action(Action::Increment) && n.supports_action(Action::Decrement));
        }
    }

    #[test]
    fn chaque_enfant_annonce_existe_et_porte_un_nom() {
        let mut b = barre();
        for _ in 0..2 {
            let a = arbre(&b, "14:02", false);
            for (_, noeud) in &a.nodes {
                for enfant in noeud.children() {
                    trouver(&a, *enfant);
                }
                assert!(noeud.role() == Role::TextRun || noeud.label().is_some_and(|l| !l.is_empty()));
            }
            trouver(&a, a.focus);
            b.basculer();
        }
    }

    /// A11-002 : le jour est montré par une couleur, et un nombre d'avis par un point. Les deux se disent en mots.
    #[test]
    fn a11_002_le_jour_et_le_nombre_d_avis_se_disent() {
        let mut b = barre();
        b.signes.avis = 1;
        let marques = b.marques();
        assert!(
            marques.iter().any(|(mot, ..)| *mot == format!("● {}", dire("marque-avis", &[("n", 1.into())])))
        );
        b.mode = Mode::Agenda;
        let a = arbre(&b, "14:02", false);
        let dit = trouver(&a, RACINE).label().unwrap_or_default().to_owned();
        let jour = b.tiroir.aujourdhui.day().to_string();
        assert!(dit.split_once(". ").is_some_and(|(_, ici)| ici.contains(&jour)), "{dit}");
    }

    /// A11-002 : une fin demandée, un film en cours et la croix qui annule existent pour qui n'y voit pas.
    #[test]
    fn a11_002_une_annonce_et_une_marque_se_lisent() {
        let mut b = barre();
        b.film = true;
        b.annoncer(Some(crate::feuille::Annonce {
            id: 1,
            application: String::new(),
            titre: "La machine attend".into(),
            corps: "La croix annule.".into(),
            importante: true,
        }));
        let a = arbre(&b, "14:02", false);
        let dite = trouver(&a, ANNONCE);
        assert_eq!(dite.label(), Some("La machine attend. La croix annule."));
        assert_eq!(dite.live(), Some(Live::Assertive));
        assert!(trouver(&a, FERMER).label().is_some_and(|l| !l.is_empty()));
        assert_eq!(zone(&b, FERMER), Some(Zone::FermerAnnonce));
        assert_eq!(zone(&b, numero(MARQUES, 0)), Some(Zone::Film));
        b.annoncer(None);
        assert_eq!(zone(&b, FERMER), None);
    }

    #[test]
    fn ses_007_l_arret_garde_sa_croix_malgre_un_avis_et_un_partage() {
        let mut b = barre();
        let annonce = |id| crate::feuille::Annonce {
            id,
            application: String::new(),
            titre: "x".into(),
            corps: String::new(),
            importante: id == crate::fin::ANNONCE,
        };
        b.annoncer(Some(annonce(crate::fin::ANNONCE)));
        b.annoncer(Some(annonce(3)));
        assert!(b.arret_annonce(), "un avis ordinaire");
        b.signaler(crate::feuille::Signes { ecran_partage: true, ..b.signes.clone() });
        assert!(b.arret_annonce(), "un partage");
        b.annoncer(None);
        assert_eq!(zone(&b, FERMER), Some(Zone::FermerAnnonce), "la fin du délai d'un avis");
        b.retirer_l_arret();
        assert_eq!(zone(&b, FERMER), None);
    }

    /// Les flèches vont d'un bouton à l'autre : le lecteur d'écran dit celui qu'Entrée va toucher.
    #[test]
    fn a11_001_l_action_tenue_se_dit_avant_entree() {
        use crate::feuille::{Acte, Demande, Rangee};
        let mut b = barre();
        b.mode = Mode::Tiroir;
        let actes =
            || ["Remplacer", "Copier", "Oublier"].map(|m| Acte::nouveau(m.into(), Demande::Fermer)).to_vec();
        b.tiroir.feuille.rangees =
            vec![Rangee { gauche: "hier".into(), actes: actes(), ..Rangee::default() }; 2];
        let dit = |b: &Barre| {
            let a = arbre(b, "14:02", false);
            let n = trouver(&a, a.focus);
            (
                n.role(),
                n.label().unwrap_or_default().to_owned(),
                n.description().unwrap_or_default().to_owned(),
            )
        };
        let (role, _, detail) = dit(&b);
        assert!(role == Role::ListBoxOption && detail.contains("Remplacer"), "{detail}");
        b.tiroir.feuille.acte = 2;
        assert_eq!((dit(&b).0, dit(&b).1), (Role::Button, "Oublier".into()));
        b.tiroir.feuille.deplacer(true);
        assert_eq!(dit(&b).0, Role::ListBoxOption);
    }

    #[test]
    fn la_frappe_se_lit_puis_le_choix_au_clavier() {
        let mut b = barre();
        b.basculer();
        b.taper("ré");
        let a = arbre(&b, "14:02", false);
        assert_eq!(a.focus, CHAMP);
        assert_eq!(trouver(&a, FRAPPE).value(), Some("ré"));
        assert_eq!(trouver(&a, FRAPPE).character_lengths(), &[1, 2]);
        assert!(trouver(&a, ANNONCE).label().is_some_and(|l| l.contains("Réglages")));
        assert_eq!(zone(&b, arbre(&b, "14:02", true).focus), Some(Zone::Ligne(0)));
        b.requete.clear();
        b.taper("2+3");
        let dit = arbre(&b, "14:02", false);
        assert!(
            trouver(&dit, ANNONCE)
                .label()
                .is_some_and(|l| l.ends_with("result, = 5") || l == "Un résultat, = 5")
        );
    }
}
