// SPDX-License-Identifier: GPL-3.0-or-later
//! Le micro, le volume de chaque application, et le choix séparé d'aller plus fort (AUD-004 à AUD-006).
use std::time::Duration;

use abib_machine::Outil;
use abib_widgets::page::{Bouton, Controle, Ligne};
use abib_widgets::{Dire, Geste, Page, Suite};

use crate::reglages::Message;

abib_textes::textes!("son");

const MICRO: &str = "@DEFAULT_AUDIO_SOURCE@";
const ENCEINTE: &str = "@DEFAULT_AUDIO_SINK@";
/// Le plus loin qu'on aille, après l'avertissement.
const FORT: u8 = 150;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Quoi {
    Micro,
    MicroNiveau,
    Entree,
    Application(String),
    Fort,
    Normal,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Releve {
    /// Le niveau, et s'il écoute. `None` : aucun micro.
    micro: Option<(u8, bool)>,
    /// Numéro, nom, choisie.
    entrees: Vec<(String, String, bool)>,
    /// Numéros des flux, nom, niveau.
    applications: Vec<(Vec<String>, String, u8)>,
    sortie: u8,
}

#[derive(Clone, Debug)]
pub(crate) enum Reponse {
    Lu(Releve),
    Rate,
}

#[derive(Debug, Default)]
pub(crate) struct Son {
    releve: Releve,
    rate: bool,
}

fn dire(cle: &str) -> String {
    textes().dire(cle, &[])
}

/// Les lignes d'une partie de `wpctl status`, dans le bloc « Audio ».
fn partie<'a>(status: &'a str, nom: &str) -> impl Iterator<Item = &'a str> {
    let audio = status.split_once("\nAudio").map_or("", |(_, s)| s);
    let audio = audio.split_once("\nVideo").map_or(audio, |(s, _)| s);
    let bloc = audio.split_once(&format!("─ {nom}:")).map_or("", |(_, s)| s);
    bloc.lines().skip(1).take_while(|l| !l.contains("─ "))
}

/// « │  *   46. Micro interne  [vol: 0.40] » : le numéro, le nom, l'étoile.
fn rang(ligne: &str) -> Option<(String, String, bool)> {
    let nu = ligne.trim_start_matches(['│', ' ', '*']);
    let (numero, nom) = nu.split_once(". ")?;
    numero.parse::<u32>().ok()?;
    let nom = nom.split(" [vol").next().unwrap_or_default().trim().to_owned();
    Some((numero.to_owned(), nom, ligne.contains('*')))
}

/// Les applications qui jouent. Sous chacune, ses liens : `>` part vers une sortie, `<` vient d'un micro.
fn joueuses(status: &str) -> Vec<(String, String)> {
    let mut toutes: Vec<(String, String, bool)> = Vec::new();
    for ligne in partie(status, "Streams") {
        let lien = ligne.contains(" > ") || ligne.contains(" < ");
        match (lien, rang(ligne)) {
            (true, _) => {
                if let Some(derniere) = toutes.last_mut() {
                    derniere.2 |= ligne.contains(" > ") && !ligne.contains("monitor");
                }
            }
            // `output_FL`, sans lien : un canal, pas une application.
            (false, Some((numero, nom, _)))
                if !nom.starts_with("output_")
                && !nom.starts_with("input_")
                // Le module muet de la voix : un nom technique, sans son à régler.
                && !nom.starts_with("speech-dispatcher-dummy") =>
            {
                toutes.push((numero, nom, false));
            }
            _ => {}
        }
    }
    toutes.into_iter().filter(|(.., joue)| *joue).map(|(numero, nom, _)| (numero, nom)).collect()
}

/// « Volume: 0.45 [MUTED] »
fn niveau(cible: &str) -> Option<(u8, bool)> {
    let texte = Outil::Wpctl.lire(&["get-volume", cible])?;
    let part: f64 = texte.split_whitespace().nth(1)?.parse().ok()?;
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "borné entre 0 et 150")]
    Some(((part * 100.0).round().clamp(0.0, f64::from(FORT)) as u8, texte.contains("MUTED")))
}

fn relever() -> Releve {
    let status = Outil::Wpctl.lire(&["status"]).unwrap_or_default();
    let mut applications: Vec<(Vec<String>, String, u8)> = Vec::new();
    for (numero, nom) in joueuses(&status) {
        let Some((n, _)) = niveau(&numero) else { continue };
        // Un navigateur a un flux par onglet : une seule ligne pour la personne.
        match applications.iter_mut().find(|(_, autre, _)| *autre == nom) {
            Some((numeros, ..)) => numeros.push(numero),
            None => applications.push((vec![numero], nom, n)),
        }
    }
    Releve {
        micro: niveau(MICRO).map(|(n, coupe)| (n, !coupe)),
        entrees: partie(&status, "Sources").filter_map(rang).collect(),
        applications,
        sortie: niveau(ENCEINTE).map_or(0, |(n, _)| n),
    }
}

impl Son {
    pub(crate) fn suivre(voix: &Dire<Message>) {
        let voix = voix.clone();
        std::thread::spawn(move || {
            for _ in 0..150 {
                voix.dire(Message::Son(Reponse::Lu(relever())));
                std::thread::sleep(Duration::from_secs(2));
            }
        });
    }

    pub(crate) fn page(&self, page: &mut Page<Quoi>) {
        let t = textes();
        if self.rate {
            page.erreur(&dire("rate"));
        }
        let part = |n: u8| t.dire("part", &[("n", u32::from(n).into())]);
        if self.releve.sortie > 100 {
            page.erreur(&t.dire("danger", &[("n", u32::from(self.releve.sortie).into())]));
            page.boutons([(dire("normal"), Bouton::Principal, Quoi::Normal)]);
        } else if self.releve.sortie == 100 {
            page.note(&dire("plus-fort-dit"));
            page.boutons([(dire("plus-fort"), Bouton::Simple, Quoi::Fort)]);
        }
        page.section(&dire("micro"));
        if let Some((n, ecoute)) = self.releve.micro {
            let mot = dire(if ecoute { "ecoute" } else { "coupe" });
            let mut ligne =
                Ligne::nouvelle(dire("micro-ouvert"), Controle::Bascule(ecoute, mot), Quoi::Micro);
            ligne.detail = dire("micro-dit");
            page.ligne(ligne);
            page.ligne(Ligne::nouvelle(
                dire("niveau"),
                Controle::Curseur(n.min(100), part(n)),
                Quoi::MicroNiveau,
            ));
            if self.releve.entrees.len() > 1 {
                let noms = self.releve.entrees.iter().map(|(_, nom, _)| nom.clone()).collect();
                let ici = self.releve.entrees.iter().position(|(.., ici)| *ici);
                page.ligne(Ligne::nouvelle(dire("entree"), Controle::Choix(noms, ici), Quoi::Entree));
            }
        } else {
            page.note(&dire("sans-micro"));
        }
        page.section(&dire("applications"));
        for (_, nom, n) in &self.releve.applications {
            let controle = Controle::Curseur((*n).min(100), part(*n));
            page.ligne(Ligne::nouvelle(nom.clone(), controle, Quoi::Application(nom.clone())));
        }
        if self.releve.applications.is_empty() {
            page.note(&dire("silence"));
        }
    }

    pub(crate) fn geste(&mut self, quoi: Quoi, geste: &Geste, voix: &Dire<Message>) -> Suite<Quoi> {
        self.rate = false;
        let mut ordres: Vec<Vec<String>> = Vec::new();
        let volume = |cible: &str, n: u8| vec!["set-volume".into(), cible.into(), format!("{n}%")];
        match (quoi, geste) {
            (Quoi::Micro, Geste::Toucher) => {
                ordres.push(vec!["set-mute".into(), MICRO.into(), "toggle".into()]);
            }
            (Quoi::MicroNiveau, Geste::Regler(n)) => {
                self.releve.micro = self.releve.micro.map(|(_, ecoute)| (*n, ecoute));
                ordres.push(volume(MICRO, *n));
            }
            (Quoi::Entree, Geste::Choisir(i)) => {
                let Some((numero, ..)) = self.releve.entrees.get(*i) else { return Suite::Rien };
                ordres.push(vec!["set-default".into(), numero.clone()]);
            }
            (Quoi::Application(nom), Geste::Regler(n)) => {
                let Some(sienne) = self.releve.applications.iter_mut().find(|(_, autre, _)| *autre == nom)
                else {
                    return Suite::Rien;
                };
                sienne.2 = *n;
                ordres.extend(sienne.0.iter().map(|numero| volume(numero, *n)));
            }
            // AUD-005 : un pas à la fois. L'avertissement reste affiché tant que c'est plus fort.
            (Quoi::Fort, Geste::Toucher) => ordres.push(volume(ENCEINTE, 125)),
            (Quoi::Normal, Geste::Toucher) => ordres.push(volume(ENCEINTE, 100)),
            _ => return Suite::Rien,
        }
        let voix = voix.clone();
        std::thread::spawn(move || {
            for ordre in ordres {
                let mots: Vec<&str> = ordre.iter().map(String::as_str).collect();
                if let Err(e) = Outil::Wpctl.faire(&mots) {
                    eprintln!("son : {e}");
                    voix.dire(Message::Son(Reponse::Rate));
                }
            }
            voix.dire(Message::Son(Reponse::Lu(relever())));
        });
        Suite::Rien
    }

    pub(crate) fn recevoir(&mut self, reponse: Reponse) -> Suite<Quoi> {
        match reponse {
            Reponse::Lu(releve) => self.releve = releve,
            Reponse::Rate => self.rate = true,
        }
        Suite::Rien
    }
}

#[cfg(test)]
mod essais {
    use super::*;

    const STATUS: &str = "PipeWire 'pipewire-0' [1.6.0]\n\nAudio\n ├─ Devices:\n │      40. Interne [alsa]\n │\n ├─ Sinks:\n │  *   46. Haut-parleurs [vol: 0.40]\n │\n ├─ Sources:\n │  *   47. Micro interne [vol: 1.00]\n │      48. Casque [vol: 0.50 MUTED]\n │\n ├─ Filters:\n │\n └─ Streams:\n        64. Firefox\n             69. output_FL       > Haut-parleurs:playback_FL\t[active]\n        70. Appel\n             71. input_FL        < Micro interne:capture_FL\t[active]\n\nVideo\n └─ Streams:\n        90. Webcam\n";

    #[test]
    fn seules_les_applications_qui_jouent_ont_un_volume() {
        assert_eq!(joueuses(STATUS), [("64".to_owned(), "Firefox".to_owned())]);
    }

    #[test]
    fn les_micros_et_celui_qui_sert() {
        let lus: Vec<_> = partie(STATUS, "Sources").filter_map(rang).collect();
        let voulus = [("47", "Micro interne", true), ("48", "Casque", false)];
        assert_eq!(lus, voulus.map(|(n, nom, ici)| (n.to_owned(), nom.to_owned(), ici)));
    }
}
