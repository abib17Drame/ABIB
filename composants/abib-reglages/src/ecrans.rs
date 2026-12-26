// SPDX-License-Identifier: GPL-3.0-or-later
//! Plusieurs écrans : étendre, dupliquer, un seul. Sans confirmation, tout revient après 15 s (AFF-003, AFF-004).
//! Et le soir, plus sombre pour un moment (AFF-007, ADR-055).
use std::time::{Duration, Instant};

use abib_machine::Reglage;
use abib_widgets::page::{Bouton, Controle, Ligne};
use abib_widgets::{Dire, Geste, Page, Suite};

use crate::ecran::randr;
use crate::reglages::Message;
use crate::services::Services;

abib_textes::textes!("ecrans");

const ESSAI: Duration = Duration::from_secs(15);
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
    Garder,
    Revenir,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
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
    Rate,
    Assombri(bool),
    /// Vingt fois par essai : le compte à rebours, puis le retour.
    Battre(Instant),
}

#[derive(Debug, Default)]
pub(crate) struct Ecrans {
    sorties: Vec<Sortie>,
    /// Ce qu'il y avait avant, et depuis quand on essaie.
    essai: Option<(Vec<Sortie>, Instant)>,
    rate: bool,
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

fn relever() -> Vec<Sortie> {
    let issue = randr().args(["list", "--kdl"]).output();
    issue.map_or_else(|_| Vec::new(), |i| lire(&String::from_utf8_lossy(&i.stdout)))
}

/// Les ordres pour une disposition. On allume toujours avant d'éteindre : jamais zéro écran.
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

fn faire(ordres: &[Vec<String>]) -> bool {
    let mut bien = true;
    for ordre in ordres {
        match randr().args(ordre).output() {
            Ok(i) if i.status.success() => {}
            autre => {
                eprintln!("écrans, {ordre:?} : {autre:?}");
                bien = false;
            }
        }
    }
    bien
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
                voix.dire(Message::Ecrans(Reponse::Lu(relever())));
                std::thread::sleep(Duration::from_secs(3));
            }
        });
    }

    fn essayer(&mut self, suite: Vec<Vec<String>>, voix: &Dire<Message>) -> Suite<Quoi> {
        let debut = Instant::now();
        // Un deuxième choix pendant l'essai garde le tout premier état comme retour.
        let avant = self.essai.take().map_or_else(|| self.sorties.clone(), |(avant, _)| avant);
        self.essai = Some((avant, debut));
        let voix = voix.clone();
        std::thread::spawn(move || {
            if !faire(&suite) {
                voix.dire(Message::Ecrans(Reponse::Rate));
            }
            voix.dire(Message::Ecrans(Reponse::Lu(relever())));
            for _ in 0..20 {
                std::thread::sleep(Duration::from_secs(1));
                voix.dire(Message::Ecrans(Reponse::Battre(debut)));
            }
        });
        Suite::Tenir(Quoi::Garder)
    }

    fn revenir(&mut self) {
        if let Some((avant, _)) = self.essai.take() {
            std::thread::spawn(move || faire(&retour(&avant)));
        }
    }

    pub(crate) fn page(&self, page: &mut Page<Quoi>) {
        let t = textes();
        if self.rate {
            page.erreur(&dire("rate"));
        }
        if let Some((_, debut)) = &self.essai {
            let reste = ESSAI.saturating_sub(debut.elapsed()).as_secs() + 1;
            page.section(&dire("essai"));
            page.texte(&t.dire("essai-dit", &[("n", reste.min(15).into())]));
            page.boutons([
                (dire("garder"), Bouton::Principal, Quoi::Garder),
                (dire("revenir"), Bouton::Simple, Quoi::Revenir),
            ]);
        }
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

    pub(crate) fn geste(&mut self, quoi: Quoi, geste: &Geste, voix: &Dire<Message>) -> Suite<Quoi> {
        self.rate = false;
        match (quoi, geste) {
            (Quoi::Disposer(voulue), Geste::Toucher) => {
                let suite = ordres(&self.sorties, voulue);
                self.essayer(suite, voix)
            }
            (Quoi::Echelle(nom), Geste::Choisir(i)) => {
                let sienne = self.sorties.iter().find(|s| s.nom == nom).cloned();
                let (Some(mut s), Some(echelle)) = (sienne, ECHELLES.get(*i)) else { return Suite::Rien };
                s.echelle = *echelle;
                let suite = s.ordre(s.place).into_iter().collect();
                self.essayer(suite, voix)
            }
            (Quoi::Assombrir, Geste::Toucher) => {
                let voix = voix.clone();
                std::thread::spawn(move || {
                    let reglages = du_soir(Reglage::Lumiere.lire().as_deref());
                    let reglages: Vec<_> = reglages.iter().map(|(r, v)| (*r, v.as_str())).collect();
                    let issue = Services::ouvrir().appliquer_ensemble(&reglages, MATIN);
                    voix.dire(Message::Ecrans(Reponse::Assombri(issue.is_ok())));
                });
                Suite::Rien
            }
            (Quoi::Garder, Geste::Toucher) => {
                self.essai = None;
                Suite::Rien
            }
            (Quoi::Revenir, Geste::Toucher) => {
                self.revenir();
                Suite::Rien
            }
            _ => Suite::Rien,
        }
    }

    pub(crate) fn recevoir(&mut self, reponse: Reponse) -> Suite<Quoi> {
        match reponse {
            Reponse::Lu(sorties) => self.sorties = sorties,
            Reponse::Rate => self.rate = true,
            Reponse::Assombri(bien) => self.soir = Some(bien),
            Reponse::Battre(debut) => {
                if self.essai.as_ref().is_some_and(|(_, d)| *d == debut) && debut.elapsed() >= ESSAI {
                    self.revenir();
                }
            }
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
}
