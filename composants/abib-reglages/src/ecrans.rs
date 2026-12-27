// SPDX-License-Identifier: GPL-3.0-or-later
//! Plusieurs écrans : étendre, dupliquer, un seul. L'essai et son retour vivent dans `epreuve` (AFF-003, AFF-004).
//! Et le soir, plus sombre pour un moment (AFF-007, ADR-055).
use std::time::Duration;

use abib_machine::Reglage;
use abib_widgets::page::{Bouton, Controle, Ligne};
use abib_widgets::{Dire, Geste, Page, Suite};
use serde::{Deserialize, Serialize};

use crate::ecran::randr;
use crate::epreuve::Acte;
use crate::reglages::Message;
use crate::services::Services;

abib_textes::textes!("ecrans");

/// Assez bas pour une pièce sombre, assez haut pour lire.
const LUMIERE_DU_SOIR: u8 = 40;
const MATIN: &str = "heure:07:00";
const ECHELLES: [u32; 5] = [100, 125, 150, 175, 200];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Disposition {
    Etendre,
    Dupliquer,
    ExterneSeul,
    InterneSeul,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Quoi {
    Disposer(Disposition),
    Echelle(String),
    Assombrir,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
pub(crate) struct Sortie {
    nom: String,
    modele: String,
    allumee: bool,
    /// Largeur, hauteur, millièmes de hertz. À défaut du mode en cours, celui que l'écran préfère.
    mode: Option<(u32, u32, u32)>,
    place: (i32, i32),
    echelle: u32,
    copie: Option<String>,
}

impl Sortie {
    fn interne(&self) -> bool {
        crate::ecran::interne(&self.nom)
    }

    /// Un nom d'écran sert d'argument : jamais une option.
    fn sure(&self) -> bool {
        !self.nom.starts_with('-') && self.nom.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
    }

    fn ordre(&self, place: (i32, i32)) -> Option<Vec<String>> {
        let (large, haut, frequence) = self.mode?;
        let (hz, millis) = (frequence / 1000, frequence % 1000);
        let mut mots: Vec<String> = vec!["mode".into(), "--refresh".into(), format!("{hz}.{millis:03}")];
        mots.extend(["--scale".into(), format!("{}.{:02}", self.echelle / 100, self.echelle % 100)]);
        mots.extend([format!("--pos-x={}", place.0), format!("--pos-y={}", place.1)]);
        mots.extend([self.nom.clone(), large.to_string(), haut.to_string()]);
        Some(mots)
    }

    /// La largeur que l'écran occupe dans la disposition, une fois l'échelle comptée.
    fn occupe(&self) -> i32 {
        let large = self.mode.map_or(0, |(l, ..)| l * 100 / self.echelle.max(1));
        i32::try_from(large).unwrap_or(0)
    }
}

#[derive(Clone, Debug)]
pub(crate) enum Reponse {
    Lu(Vec<Sortie>),
    Assombri(bool),
}

#[derive(Debug, Default)]
pub(crate) struct Ecrans {
    sorties: Vec<Sortie>,
    /// Vrai si le soir est posé, faux s'il a été refusé.
    soir: Option<bool>,
}

fn dire(cle: &str) -> String {
    textes().dire(cle, &[])
}

/// La sortie de `cosmic-randr list --kdl`.
fn lire(kdl: &str) -> Vec<Sortie> {
    let mut toutes: Vec<Sortie> = Vec::new();
    for ligne in kdl.lines().map(str::trim) {
        let mots: Vec<&str> = ligne.split_whitespace().collect();
        if let ["output", nom, reste @ ..] = mots.as_slice() {
            let allumee = reste.iter().any(|m| m.contains("enabled=") && m.contains("true"));
            let nom = nom.trim_matches('"').to_owned();
            toutes.push(Sortie { nom, allumee, echelle: 100, ..Sortie::default() });
            continue;
        }
        let Some(s) = toutes.last_mut() else { continue };
        match mots.as_slice() {
            ["description", ..] => {
                let champ = |nom: &str| ligne.split_once(nom).and_then(|(_, r)| r.split('"').nth(1));
                s.modele =
                    [champ("make="), champ("model=")].into_iter().flatten().collect::<Vec<_>>().join(" ");
            }
            ["position", x, y, ..] => s.place = (x.parse().unwrap_or(0), y.parse().unwrap_or(0)),
            ["scale", v, ..] => {
                #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "borné")]
                let part = v.parse::<f64>().map_or(100, |v| (v * 100.0).round().clamp(50.0, 400.0) as u32);
                s.echelle = part;
            }
            ["mirroring", nom, ..] => s.copie = Some(nom.trim_matches('"').to_owned()),
            ["mode", l, h, f, reste @ ..] => {
                let (Ok(l), Ok(h), Ok(f)) = (l.parse(), h.parse(), f.parse()) else { continue };
                let a = |quoi: &str| reste.iter().any(|m| m.contains(quoi) && m.contains("true"));
                if a("current=") || (s.mode.is_none() || a("preferred=")) && !s.allumee {
                    s.mode = Some((l, h, f));
                }
            }
            _ => {}
        }
    }
    toutes.retain(Sortie::sure);
    // L'écran du portable d'abord : c'est lui que les autres étendent.
    toutes.sort_by_key(|s| !s.interne());
    toutes
}

/// `None` : le compositeur n'a pas répondu. Ce n'est pas « aucun écran ».
fn relever() -> Option<Vec<Sortie>> {
    let issue = randr().args(["list", "--kdl"]).output().ok()?;
    issue.status.success().then(|| lire(&String::from_utf8_lossy(&issue.stdout)))
}

/// Les ordres pour une disposition. On allume toujours avant d'éteindre, et `suivre` vérifie entre les deux.
fn ordres(sorties: &[Sortie], voulue: Disposition) -> Vec<Vec<String>> {
    let Some((premiere, autres)) = sorties.split_first() else { return Vec::new() };
    let mot = |verbe: &str, s: &Sortie| vec![verbe.to_owned(), s.nom.clone()];
    let mut suite = Vec::new();
    let allumer = |s: &Sortie, x: i32| {
        let mut deux = vec![mot("enable", s)];
        deux.extend(s.ordre((x, 0)));
        deux
    };
    match voulue {
        Disposition::Etendre => {
            suite.extend(allumer(premiere, 0));
            let mut x = premiere.occupe();
            for s in autres {
                suite.extend(allumer(s, x));
                x += s.occupe();
            }
        }
        Disposition::Dupliquer => {
            suite.extend(allumer(premiere, 0));
            suite.extend(autres.iter().map(|s| vec!["mirror".into(), s.nom.clone(), premiere.nom.clone()]));
        }
        Disposition::ExterneSeul => {
            let mut x = 0;
            for s in autres {
                suite.extend(allumer(s, x));
                x += s.occupe();
            }
            suite.push(mot("disable", premiere));
        }
        Disposition::InterneSeul => {
            suite.extend(allumer(premiere, 0));
            suite.extend(autres.iter().map(|s| mot("disable", s)));
        }
    }
    suite
}

/// Remet chaque écran comme il était.
fn retour(avant: &[Sortie]) -> Vec<Vec<String>> {
    let mut suite = Vec::new();
    for s in avant.iter().filter(|s| s.allumee) {
        suite.push(vec!["enable".into(), s.nom.clone()]);
        match &s.copie {
            Some(autre) => suite.push(vec!["mirror".into(), s.nom.clone(), autre.clone()]),
            None => suite.extend(s.ordre(s.place)),
        }
    }
    suite.extend(avant.iter().filter(|s| !s.allumee).map(|s| vec!["disable".into(), s.nom.clone()]));
    suite
}

fn commander(ordre: &[String]) -> bool {
    match randr().args(ordre).output() {
        Ok(i) if i.status.success() => true,
        autre => {
            eprintln!("écrans, {ordre:?} : {autre:?}");
            false
        }
    }
}

/// Un autre écran que `nom` montre-t-il vraiment quelque chose ? Dans le doute, non.
fn un_autre_montre(lus: Option<&[Sortie]>, nom: Option<&String>) -> bool {
    let sien = |s: &Sortie| Some(&s.nom) == nom || s.copie.is_some() && s.copie.as_ref() == nom;
    lus.is_some_and(|lus| lus.iter().any(|s| s.allumee && !sien(s)))
}

type Relever<'a> = dyn FnMut() -> Option<Vec<Sortie>> + 'a;
type Commander<'a> = dyn FnMut(&[String]) -> bool + 'a;

/// S'arrête au premier refus, et n'éteint qu'après avoir relu un autre écran allumé : jamais zéro écran (AFF-004).
fn suivre(
    ordres: &[Vec<String>],
    commander: &mut Commander<'_>,
    relever: &mut Relever<'_>,
    continuer: &mut dyn FnMut() -> bool,
) -> bool {
    ordres.iter().all(|ordre| {
        let eteint = ordre.first().is_some_and(|verbe| verbe == "disable");
        continuer() && (!eteint || un_autre_montre(relever().as_deref(), ordre.get(1))) && commander(ordre)
    })
}

pub(crate) fn ranger(ordres: &[Vec<String>], continuer: &mut dyn FnMut() -> bool) -> bool {
    suivre(ordres, &mut commander, &mut relever, continuer)
}

pub(crate) fn remettre(avant: &[Sortie]) -> bool {
    remettre_par(avant, &mut commander, &mut relever)
}

/// Un refus n'arrête pas un retour : chaque écran qui peut revenir revient. La relecture seule dit s'il a réussi.
fn remettre_par(avant: &[Sortie], commander: &mut Commander<'_>, relever: &mut Relever<'_>) -> bool {
    let Some(lus) = relever() else { return false };
    // Un écran débranché pendant l'essai ne peut plus revenir.
    let presents: Vec<Sortie> =
        avant.iter().filter(|a| lus.iter().any(|l| l.nom == a.nom)).cloned().collect();
    for ordre in retour(&presents) {
        suivre(&[ordre], commander, relever, &mut || true);
    }
    let Some(lus) = relever() else { return false };
    let revenu = |a: &Sortie| {
        lus.iter().any(|l| {
            let pareil = a.copie.is_some() || a.mode.is_none() || (l.mode, l.echelle) == (a.mode, a.echelle);
            l.nom == a.nom && l.allumee == a.allumee && (!a.allumee || l.copie == a.copie && pareil)
        })
    };
    // Le seul écran allumé d'avant est parti : les autres restent comme ils sont.
    if presents.iter().all(|a| !a.allumee) {
        return lus.iter().any(|l| l.allumee);
    }
    presents.iter().all(revenu)
}

/// Le sombre, et une lumière basse si l'écran la règle. Jamais plus vive qu'avant.
fn du_soir(lumiere: Option<&str>) -> Vec<(&'static str, String)> {
    let mut reglages = vec![(Reglage::Nuit.nom(), "true".to_owned())];
    if let Some(n) = lumiere.and_then(|l| l.parse::<u8>().ok()) {
        reglages.push((Reglage::Lumiere.nom(), n.min(LUMIERE_DU_SOIR).to_string()));
    }
    reglages
}

impl Ecrans {
    pub(crate) fn lancer(voix: &Dire<Message>) {
        let voix = voix.clone();
        std::thread::spawn(move || {
            for _ in 0..60 {
                if let Some(lus) = relever() {
                    voix.dire(Message::Ecrans(Reponse::Lu(lus)));
                }
                std::thread::sleep(Duration::from_secs(3));
            }
        });
    }

    /// Après un essai, la page montre ce qui est, pas ce qui était voulu.
    pub(crate) fn relire(voix: &Dire<Message>) {
        let voix = voix.clone();
        std::thread::spawn(move || {
            if let Some(lus) = relever() {
                voix.dire(Message::Ecrans(Reponse::Lu(lus)));
            }
        });
    }

    pub(crate) fn page(&self, page: &mut Page<Quoi>) {
        self.disposition(page);
        page.section(&dire("soir"));
        match self.soir {
            Some(true) => page.note(&dire("assombri")),
            Some(false) => page.erreur(&dire("assombrir-rate")),
            None => page.note(&dire("soir-dit")),
        }
        if self.soir != Some(true) {
            page.boutons([(dire("assombrir"), Bouton::Simple, Quoi::Assombrir)]);
        }
    }

    fn disposition(&self, page: &mut Page<Quoi>) {
        let t = textes();
        let Some((premiere, autres)) = self.sorties.split_first().filter(|(_, a)| !a.is_empty()) else {
            return page.note(&dire("un-seul"));
        };
        page.section(&dire("plusieurs"));
        let copie = self.sorties.iter().any(|s| s.copie.is_some());
        let ici = match (premiere.allumee, autres.iter().any(|s| s.allumee)) {
            (true, true) if copie => Disposition::Dupliquer,
            (true, true) => Disposition::Etendre,
            (false, _) => Disposition::ExterneSeul,
            (true, false) => Disposition::InterneSeul,
        };
        for (voulue, cle) in [
            (Disposition::Etendre, "etendre"),
            (Disposition::Dupliquer, "dupliquer"),
            (Disposition::ExterneSeul, "externe"),
            (Disposition::InterneSeul, "interne"),
        ] {
            let quoi = (voulue != ici).then_some(Quoi::Disposer(voulue));
            page.rangee(&dire(cle), &dire(&format!("{cle}-dit")), "", voulue == ici, quoi);
        }
        for s in autres.iter().filter(|s| s.allumee && s.copie.is_none()) {
            let nom = if s.modele.is_empty() { s.nom.clone() } else { s.modele.clone() };
            let choix = ECHELLES.iter().map(|e| t.dire("part", &[("n", (*e).into())])).collect();
            let place = ECHELLES.iter().position(|e| *e == s.echelle);
            page.ligne(Ligne::nouvelle(
                t.dire("echelle", &[("nom", nom.into())]),
                Controle::Choix(choix, place),
                Quoi::Echelle(s.nom.clone()),
            ));
        }
    }

    /// Ce geste change les écrans : ce qu'il faut faire, et ce qui le défait.
    pub(crate) fn essai(&self, quoi: &Quoi, geste: &Geste) -> Option<(Acte, Acte)> {
        let suite = match (quoi, geste) {
            (Quoi::Disposer(voulue), Geste::Toucher) => ordres(&self.sorties, *voulue),
            (Quoi::Echelle(nom), Geste::Choisir(i)) => {
                let mut s = self.sorties.iter().find(|s| s.nom == *nom).cloned()?;
                s.echelle = *ECHELLES.get(*i)?;
                vec![s.ordre(s.place)?]
            }
            _ => return None,
        };
        (!suite.is_empty()).then(|| (Acte::Ranger(suite), Acte::Remettre(self.sorties.clone())))
    }

    pub(crate) fn geste(quoi: Quoi, geste: &Geste, voix: &Dire<Message>) {
        if let (Quoi::Assombrir, Geste::Toucher) = (quoi, geste) {
            let voix = voix.clone();
            std::thread::spawn(move || {
                let reglages = du_soir(Reglage::Lumiere.lire().as_deref());
                let reglages: Vec<_> = reglages.iter().map(|(r, v)| (*r, v.as_str())).collect();
                let issue = Services::ouvrir().appliquer_ensemble(&reglages, MATIN);
                voix.dire(Message::Ecrans(Reponse::Assombri(issue.is_ok())));
            });
        }
    }

    pub(crate) fn recevoir(&mut self, reponse: Reponse) -> Suite<Quoi> {
        match reponse {
            Reponse::Lu(sorties) => self.sorties = sorties,
            Reponse::Assombri(bien) => self.soir = Some(bien),
        }
        Suite::Rien
    }
}

#[cfg(test)]
mod essais {
    use super::*;

    const KDL: &str = "output \"HDMI-A-1\" enabled=#false {\n  description make=\"Epson\" model=\"EB-X\"\n  modes {\n    mode 1280 800 60000 preferred=#true\n    mode 1024 768 60000\n  }\n}\noutput \"eDP-1\" enabled=#true {\n  position 0 0\n  scale 1.25\n  modes {\n    mode 1920 1080 60008 current=#true preferred=#true\n    mode 1600 900 60000\n  }\n}\n";

    #[test]
    fn le_projecteur_se_place_a_droite_du_portable() {
        let lus = lire(KDL);
        assert_eq!(lus[0].nom, "eDP-1");
        assert_eq!((lus[1].modele.as_str(), lus[1].mode), ("Epson EB-X", Some((1280, 800, 60000))));
        let dits: Vec<String> = ordres(&lus, Disposition::Etendre).iter().map(|o| o.join(" ")).collect();
        assert_eq!(dits[2], "enable HDMI-A-1");
        assert_eq!(dits[3], "mode --refresh 60.000 --scale 1.00 --pos-x=1536 --pos-y=0 HDMI-A-1 1280 800");
    }

    #[test]
    fn aff_007_le_soir_ne_rend_jamais_plus_clair() {
        assert_eq!(du_soir(Some("80")), [("nuit", "true".to_owned()), ("lumiere", "40".to_owned())]);
        assert_eq!(du_soir(Some("20")).last().unwrap().1, "20");
        assert_eq!(du_soir(None).len(), 1, "un écran de bureau ne se règle pas d'ici");
    }

    #[test]
    fn aff_004_on_n_eteint_qu_apres_avoir_allume() {
        let lus = lire(KDL);
        for voulue in [Disposition::ExterneSeul, Disposition::InterneSeul] {
            let suite = ordres(&lus, voulue);
            assert_eq!(suite[0][0], "enable");
            assert_eq!(suite.last().unwrap()[0], "disable");
        }
        assert_eq!(retour(&lus).last().unwrap().join(" "), "disable HDMI-A-1");
        assert!(ordres(&[], Disposition::Etendre).is_empty());
    }

    fn nommee(nom: &str, allumee: bool) -> Sortie {
        let mode = Some((1920, 1080, 60_000));
        Sortie { nom: nom.into(), allumee, mode, echelle: 100, ..Sortie::default() }
    }

    #[test]
    fn aff_004_un_projecteur_qui_refuse_n_eteint_pas_le_portable() {
        let lus = vec![nommee("eDP-1", true), nommee("HDMI-A-1", false)];
        let suite = ordres(&lus, Disposition::ExterneSeul);
        for refuse in ["enable", "mode", "rien"] {
            let mut faits: Vec<String> = Vec::new();
            let mut commander = |o: &[String]| {
                faits.push(o[0].clone());
                o[0] != refuse
            };
            // Même quand la commande dit oui, le projecteur est relu éteint.
            let bien = suivre(&suite, &mut commander, &mut || Some(lus.clone()), &mut || true);
            assert!(!bien && !faits.contains(&"disable".to_owned()), "{refuse} : {faits:?}");
        }
        let allumes = vec![nommee("eDP-1", true), nommee("HDMI-A-1", true)];
        assert!(suivre(&suite, &mut |_| true, &mut || Some(allumes.clone()), &mut || true));
        assert!(!suivre(&suite, &mut |_| true, &mut || None, &mut || true), "sans réponse, on n'éteint pas");
    }

    #[test]
    fn aff_004_un_retour_ne_se_croit_pas_il_se_relit() {
        let avant = vec![nommee("eDP-1", true), nommee("HDMI-A-1", false)];
        let mut etat = vec![nommee("eDP-1", false), nommee("HDMI-A-1", true)];
        let commander = |etat: &mut Vec<Sortie>, o: &[String]| {
            let nom = o.last().filter(|_| o[0] != "mode");
            for s in etat.iter_mut().filter(|s| Some(&s.nom) == nom) {
                s.allumee = o[0] == "enable";
            }
        };
        let partage = std::cell::RefCell::new(&mut etat);
        let bien = remettre_par(
            &avant,
            &mut |o| {
                commander(&mut partage.borrow_mut(), o);
                true
            },
            &mut || Some(partage.borrow().clone()),
        );
        assert!(bien);
        assert_eq!(etat, avant);
        // Tout dit oui, rien ne change : le retour n'est pas fait.
        let fige = vec![nommee("eDP-1", false), nommee("HDMI-A-1", true)];
        assert!(!remettre_par(&avant, &mut |_| true, &mut || Some(fige.clone())));
        // Débranché pendant l'essai : ce qui reste suffit.
        let parti = vec![nommee("HDMI-A-1", true)];
        assert!(remettre_par(&avant, &mut |_| true, &mut || Some(parti.clone())));
    }
}
