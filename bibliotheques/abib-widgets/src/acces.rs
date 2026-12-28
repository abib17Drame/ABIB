// SPDX-License-Identifier: MPL-2.0
//! La même description, en mots, pour un lecteur d'écran (ADR-017).
use accesskit::{
    Action, ActionData, ActionHandler, ActionRequest, ActivationHandler, DeactivationHandler, Live, Node,
    NodeId, Role, TextPosition, TextSelection, Toggled, TreeId, TreeInfo, TreeUpdate,
};
use accesskit_unix::Adapter;

use crate::fenetre::{Endroit, Fenetre, Vue};
use crate::page::{Forme, Piece};
use abib_jetons::Style;

const RACINE: NodeId = NodeId(1);
const ANNONCE: NodeId = NodeId(2);
const FERMER: NodeId = NodeId(3);
const MENU: NodeId = NodeId(4);
const PIECES: u64 = 1_000;
/// Le texte de chaque champ. Sans lui, un lecteur d'écran ne lit un champ que s'il a le clavier.
const FRAPPES: u64 = 500_000;
const OPTIONS: u64 = 1_000_000;

fn numero(base: u64, i: usize) -> NodeId {
    NodeId(base + u64::try_from(i).unwrap_or(0))
}

#[derive(Clone, Copy, Debug)]
pub enum DuLecteur {
    /// Un lecteur d'écran vient d'arriver : il lui faut l'arbre.
    Lire,
    Toucher(NodeId),
    Tenir(NodeId),
    Valeur(NodeId, u8),
}

pub(crate) fn endroit(pieces: usize, noeud: NodeId) -> Option<Endroit> {
    let apres = |base: u64| noeud.0.checked_sub(base).and_then(|i| usize::try_from(i).ok());
    if noeud == FERMER {
        return Some(Endroit::Fermer);
    }
    if let Some(i) = apres(OPTIONS) {
        return Some(Endroit::Menu(i));
    }
    apres(PIECES).filter(|i| *i < pieces).map(Endroit::Piece)
}

fn noeud<Q>(piece: &Piece<Q>, texte: NodeId, choisi: Option<(usize, usize)>) -> Option<(Node, Option<Node>)> {
    let role = match &piece.forme {
        Forme::Tete => Role::Heading,
        Forme::Texte { style: Style::Page | Style::Titre | Style::Section, .. } => Role::Heading,
        Forme::Texte { .. } => Role::Label,
        Forme::Hachures | Forme::Icone(_) => return None,
        Forme::Rubrique { .. } => Role::Tab,
        Forme::Bouton(_) => Role::Button,
        Forme::Choix { .. } => Role::ComboBox,
        Forme::Bascule { .. } => Role::Switch,
        Forme::Curseur(..) => Role::Slider,
        Forme::Champ { secret: true, .. } => Role::PasswordInput,
        Forme::Champ { .. } => Role::TextInput,
        Forme::Option { .. } => Role::RadioButton,
        Forme::Rangee { .. } => Role::ListItem,
        Forme::Damier(..) | Forme::Image(_) => Role::Image,
        Forme::Progres(_) => Role::ProgressIndicator,
    };
    let mut n = Node::new(role);
    let mut frappe = None;
    if role == Role::Label {
        n.set_value(piece.nom.clone());
    } else {
        n.set_label(piece.nom.clone());
    }
    let mut detail = piece.eteint.clone().unwrap_or_else(|| piece.detail.clone());
    match &piece.forme {
        Forme::Rubrique { ici, .. } => n.set_selected(*ici),
        Forme::Choix { valeur, .. } => {
            n.set_value(valeur.clone());
            // AT-SPI ne transmet pas la valeur d'une liste : elle se dit aussi dans la description.
            detail = [valeur.as_str(), detail.as_str()].join(" ").trim().to_owned();
        }
        Forme::Bascule { oui, .. } => n.set_toggled(Toggled::from(*oui)),
        Forme::Option { ici } => n.set_toggled(Toggled::from(*ici)),
        Forme::Curseur(part, mot) => {
            n.set_numeric_value(f64::from(*part));
            n.set_min_numeric_value(0.0);
            n.set_max_numeric_value(100.0);
            n.set_numeric_value_step(5.0);
            n.set_value(mot.clone());
            n.add_action(Action::SetValue);
        }
        Forme::Champ { valeur, secret, .. } => {
            let vu = if *secret { "•".repeat(valeur.chars().count()) } else { valeur.clone() };
            if let Some((depart, curseur)) = choisi {
                let bout = |rang| TextPosition { node: texte, character_index: rang };
                n.set_text_selection(TextSelection { anchor: bout(depart), focus: bout(curseur) });
            }
            n.set_children([texte]);
            let mut f = Node::new(Role::TextRun);
            f.set_character_lengths(
                vu.chars().map(|c| u8::try_from(c.len_utf8()).unwrap_or(4)).collect::<Vec<_>>(),
            );
            f.set_value(vu);
            frappe = Some(f);
        }
        Forme::Rangee { droite, ici } => {
            n.set_selected(*ici);
            detail = [detail.as_str(), droite.as_str()].join(" ").trim().to_owned();
        }
        Forme::Progres(Some(part)) => {
            n.set_numeric_value(f64::from(*part) * 100.0);
            n.set_max_numeric_value(100.0);
        }
        _ => {}
    }
    if !detail.is_empty() {
        n.set_description(detail);
    }
    if piece.eteint.is_some() {
        n.set_disabled();
    } else if piece.quoi.is_some() {
        n.add_action(Action::Click);
        n.add_action(Action::Focus);
    }
    Some((n, frappe))
}

pub(crate) fn arbre<F: Fenetre>(vue: &Vue<F>, annonce: &str) -> TreeUpdate {
    let mut noeuds = Vec::new();
    let mut enfants = Vec::new();
    let mut tenu = RACINE;
    for (i, piece) in vue.pieces.iter().enumerate() {
        let ici = piece.quoi.is_some() && piece.quoi == vue.tenue;
        let texte = numero(FRAPPES, i);
        let Some((n, frappe)) = noeud(piece, texte, ici.then(|| vue.bouts())) else { continue };
        let id = numero(PIECES, i);
        if ici {
            tenu = id;
        }
        if let Some(frappe) = frappe {
            noeuds.push((texte, frappe));
        }
        enfants.push(id);
        noeuds.push((id, n));
    }
    if let Some(menu) = &vue.menu {
        let mut liste = Node::new(Role::ListBox);
        liste.set_label(vue.nom.clone());
        let gardees = menu.gardees();
        let mut options = Vec::new();
        for (rang, i) in gardees.iter().enumerate() {
            let mut n = Node::new(Role::ListBoxOption);
            n.set_label(menu.options.get(*i).cloned().unwrap_or_default());
            n.set_selected(menu.ici == Some(*i));
            n.set_position_in_set(rang);
            n.set_size_of_set(gardees.len());
            n.add_action(Action::Click);
            options.push(numero(OPTIONS, rang));
            noeuds.push((numero(OPTIONS, rang), n));
        }
        if menu.choix < options.len() {
            tenu = numero(OPTIONS, menu.choix);
        }
        liste.set_children(options);
        enfants.push(MENU);
        noeuds.push((MENU, liste));
    }
    let mut voix = Node::new(Role::Status);
    voix.set_live(Live::Polite);
    voix.set_value(annonce);
    enfants.push(ANNONCE);
    noeuds.push((ANNONCE, voix));
    if !F::PLEINE {
        let mut fermer = Node::new(Role::Button);
        fermer.set_label(crate::textes().dire("fermer", &[]));
        fermer.add_action(Action::Click);
        enfants.push(FERMER);
        noeuds.push((FERMER, fermer));
    }
    let mut racine = Node::new(Role::Window);
    racine.set_label(vue.nom.clone());
    racine.set_children(enfants);
    noeuds.push((RACINE, racine));
    TreeUpdate { nodes: noeuds, tree: Some(TreeInfo::new(RACINE)), tree_id: TreeId::ROOT, focus: tenu }
}

struct Relais<F>(F);

impl<F: FnMut(DuLecteur)> ActivationHandler for Relais<F> {
    fn request_initial_tree(&mut self) -> Option<TreeUpdate> {
        (self.0)(DuLecteur::Lire);
        None
    }
}

impl<F: FnMut(DuLecteur)> ActionHandler for Relais<F> {
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "borné entre 0 et 100")]
    fn do_action(&mut self, demande: ActionRequest) {
        let n = demande.target_node;
        match (demande.action, demande.data) {
            (Action::Click, _) => (self.0)(DuLecteur::Toucher(n)),
            (Action::Focus, _) => (self.0)(DuLecteur::Tenir(n)),
            (Action::SetValue, Some(ActionData::NumericValue(v))) => {
                (self.0)(DuLecteur::Valeur(n, v.clamp(0.0, 100.0) as u8));
            }
            _ => {}
        }
    }
}

impl<F> DeactivationHandler for Relais<F> {
    fn deactivate_accessibility(&mut self) {}
}

pub(crate) fn brancher(dire: impl FnMut(DuLecteur) + Clone + Send + 'static) -> Adapter {
    Adapter::new(Relais(dire.clone()), Relais(dire), Relais(()))
}

#[cfg(test)]
mod essais {
    use super::*;
    use crate::page::Page;

    /// La phrase du disque se relit sans avoir le clavier dans son champ (C8, CHI-006).
    #[test]
    fn un_champ_sans_clavier_donne_son_texte() {
        let mut page = Page::nouvelle(440.0, |_, _| 10.0);
        page.champ("Phrase", "adresse vertu été", "", false, ());
        page.champ("Mot de passe", "abc", "", true, ());
        let lus: Vec<_> = page
            .pieces
            .iter()
            .enumerate()
            .filter_map(|(i, p)| noeud(p, numero(FRAPPES, i), None))
            .filter_map(|(n, frappe)| Some((n, frappe?)))
            .collect();
        let textes: Vec<_> = lus.iter().map(|(_, f)| f.value().unwrap_or_default()).collect();
        assert_eq!(textes, ["adresse vertu été", "•••"]);
        assert!(lus.iter().all(|(n, _)| n.children().len() == 1 && n.text_selection().is_none()));
    }
}
