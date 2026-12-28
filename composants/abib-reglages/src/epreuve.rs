// SPDX-License-Identifier: GPL-3.0-or-later
//! Un changement risqué, mené par un programme à part (REG-004, AFF-004).
//!
//! Il applique, compte et défait, dans un seul fil : rien ne s'écrit après le retour. La fenêtre peut se figer, se
//! fermer ou mourir : son tuyau se ferme, et l'ancien état revient quand même.
use std::collections::VecDeque;
use std::ffi::OsString;
use std::io::{BufRead, BufReader, Write};
use std::process::{ChildStdin, Command, Stdio};
use std::sync::mpsc::{Receiver, RecvTimeoutError, TryRecvError, channel};
use std::time::{Duration, Instant};

use abib_widgets::Dire;
use serde::{Deserialize, Serialize};

use crate::catalogue::definition;
use crate::ecrans::{self, Sortie};
use crate::reglages::Message;

pub(crate) const ESSAI: Duration = Duration::from_secs(15);
/// Le temps d'un retour entier, avant que la fermeture dise qu'il n'est pas confirmé.
const RETOUR: Duration = Duration::from_secs(10);

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
pub(crate) enum Acte {
    /// Des ordres d'écran, dans l'ordre.
    Ranger(Vec<Vec<String>>),
    /// Les écrans comme ils étaient.
    Remettre(Vec<Sortie>),
    /// Un réglage, sa valeur, et l'état entier s'il a été gardé.
    Regler(String, String, Option<String>),
}

impl Acte {
    /// Ce que l'acte touche. Le premier état d'avant d'une même chose est le seul bon.
    fn cle(&self) -> &str {
        match self {
            Self::Ranger(_) | Self::Remettre(_) => "ecrans",
            Self::Regler(id, ..) => id,
        }
    }

    fn accomplir(&self, continuer: &mut dyn FnMut() -> bool) -> bool {
        match self {
            Self::Ranger(ordres) => ecrans::ranger(ordres, continuer),
            Self::Remettre(avant) => ecrans::remettre(avant),
            Self::Regler(id, valeur, entier) => {
                let Some(d) = definition(id) else { return false };
                if let Err(e) = d.revenir(valeur, entier.as_deref()) {
                    eprintln!("{id} : {e}");
                    return false;
                }
                // Un écran lent met un instant à se dire changé.
                (0..3).any(|fois| {
                    std::thread::sleep(Duration::from_millis(250 * fois));
                    d.lire().is_some_and(|v| v.brute == *valeur)
                })
            }
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
enum Demande {
    /// Ce qu'il faudra remettre. Arrive toujours avant le premier changement.
    Avant(Vec<Acte>),
    Essayer(Acte),
    Garder,
    Revenir,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
pub(crate) enum Dit {
    /// Le changement est en place, le compte à rebours court.
    Pose,
    /// Le changement a raté. Vrai : l'ancien état est de nouveau là.
    Refuse(bool),
    Garde,
    /// Vrai : l'ancien état est de nouveau là, relu.
    Revenu(bool),
}

impl Dit {
    const fn fini(self) -> bool {
        matches!(self, Self::Garde | Self::Refuse(true) | Self::Revenu(true))
    }
}

/// Lancé par la fenêtre même, il mourrait avec elle : systemd arrête d'un coup tout ce qui vit dans une unité. Il a donc
/// la sienne, et ses tuyaux. Sans gestionnaire de session, il n'y a pas d'unité à craindre.
fn programme(gestionnaire: bool, soi: OsString, lire: impl Fn(&str) -> Option<OsString>) -> Command {
    if !gestionnaire {
        let mut seul = Command::new("/proc/self/exe");
        seul.arg("epreuve");
        return seul;
    }
    let mut unite = Command::new("/usr/bin/systemd-run");
    unite.args(["--user", "--collect", "--quiet", "--pipe", "--slice=session.slice"]);
    for nom in ["WAYLAND_DISPLAY", "XDG_CONFIG_HOME", "XDG_STATE_HOME", "XDG_DATA_HOME", "LANG"] {
        if let Some(valeur) = lire(nom) {
            let mut mot = OsString::from(format!("--setenv={nom}="));
            mot.push(valeur);
            unite.arg(mot);
        }
    }
    unite.args([soi, "epreuve".into()]);
    unite
}

type Faire<'a> = dyn FnMut(&Acte, &mut dyn FnMut() -> bool) -> bool + 'a;

fn defaire(retours: &[Acte], faire: &mut Faire<'_>) -> bool {
    // Le dernier changé revient le premier. Un raté n'empêche pas les autres.
    let rates = retours.iter().rev().filter(|r| !faire(r, &mut || true)).count();
    rates == 0
}

/// Le programme à part, sans ses tuyaux : les essais le mènent avec de faux écrans.
fn mener(ordres: &Receiver<Demande>, faire: &mut Faire<'_>, delai: Duration, dire: &mut dyn FnMut(Dit)) {
    let (mut file, mut retours) = (VecDeque::new(), Vec::new());
    let mut fin: Option<Instant> = None;
    // Vrai tant qu'un changement commencé n'est pas allé au bout : rien à garder.
    let mut coupe = false;
    loop {
        let recu = match (file.pop_front(), fin) {
            (Some(d), _) => Ok(d),
            (None, Some(fin)) => ordres.recv_timeout(fin.saturating_duration_since(Instant::now())),
            (None, None) => ordres.recv().map_err(RecvTimeoutError::from),
        };
        let parti = recu == Err(RecvTimeoutError::Disconnected);
        let dit = match recu {
            Ok(Demande::Avant(avant)) => {
                retours = avant;
                continue;
            }
            Ok(Demande::Essayer(acte)) => {
                // L'échéance part avant le premier changement, pas après le dernier.
                let limite = Instant::now() + delai;
                fin = Some(limite);
                let mut continuer = || {
                    match ordres.try_recv() {
                        Ok(d) => file.push_back(d),
                        Err(TryRecvError::Empty) => {}
                        Err(TryRecvError::Disconnected) => return false,
                    }
                    file.is_empty() && Instant::now() < limite
                };
                coupe = !faire(&acte, &mut continuer);
                if !coupe {
                    Dit::Pose
                } else if file.is_empty() {
                    Dit::Refuse(defaire(&retours, faire))
                } else {
                    // Un autre choix est arrivé : c'est lui qui compte.
                    continue;
                }
            }
            Ok(Demande::Garder) if !coupe => Dit::Garde,
            _ => Dit::Revenu(defaire(&retours, faire)),
        };
        if !parti {
            dire(dit);
        }
        if parti || dit.fini() {
            return;
        }
        if dit != Dit::Pose {
            // L'ancien état n'est pas confirmé : la personne décide, sans échéance.
            (fin, coupe) = (None, false);
        }
    }
}

fn accomplir(acte: &Acte, continuer: &mut dyn FnMut() -> bool) -> bool {
    acte.accomplir(continuer)
}

/// Un écran qui s'allume peut mettre un instant à se dire allumé.
fn remettre(acte: &Acte, continuer: &mut dyn FnMut() -> bool) -> bool {
    if !matches!(acte, Acte::Remettre(_)) {
        return accomplir(acte, continuer);
    }
    (0..3).any(|essai| {
        std::thread::sleep(Duration::from_millis(500 * essai));
        accomplir(acte, continuer)
    })
}

/// `abib-reglages epreuve`.
pub(crate) fn servir() {
    let (voie, ordres) = channel();
    std::thread::spawn(move || {
        for ligne in std::io::stdin().lines().map_while(Result::ok) {
            let Ok(demande) = serde_json::from_str(&ligne) else { return };
            if voie.send(demande).is_err() {
                return;
            }
        }
    });
    mener(&ordres, &mut remettre, ESSAI, &mut |dit| {
        let mut sortie = std::io::stdout().lock();
        if let Ok(mot) = serde_json::to_string(&dit) {
            #[expect(clippy::let_underscore_must_use, reason = "la voie est fermée : personne n'attend plus")]
            let _ = writeln!(sortie, "{mot}").and_then(|()| sortie.flush());
        }
    });
}

#[derive(Debug)]
struct Mene {
    entree: ChildStdin,
    /// Les mêmes réponses que la fenêtre, pour celle qui se ferme et ne lit plus ses messages.
    dits: Receiver<Dit>,
}

/// L'essai vu de la fenêtre.
#[derive(Debug, Default)]
pub(crate) struct Epreuve {
    mene: Option<Mene>,
    /// Compte les programmes : les mots d'un ancien ne ferment pas le suivant.
    numero: u32,
    retours: Vec<Acte>,
    /// `None` : l'ancien état n'a pas pu revenir, plus rien ne court.
    fin: Option<Instant>,
    pose: bool,
}

/// Où en est l'essai, pour la page.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Etape {
    Pose,
    /// Les secondes qui restent.
    Compte(u64),
    Rate,
}

impl Epreuve {
    pub(crate) fn etape(&self) -> Option<Etape> {
        self.mene.as_ref()?;
        Some(match self.fin {
            None => Etape::Rate,
            Some(_) if !self.pose => Etape::Pose,
            Some(fin) => Etape::Compte(fin.saturating_duration_since(Instant::now()).as_secs()),
        })
    }

    fn demander(&mut self, demandes: &[Demande]) -> bool {
        let Some(mene) = &mut self.mene else { return false };
        demandes.iter().all(|d| {
            let Ok(mot) = serde_json::to_string(d) else { return false };
            writeln!(mene.entree, "{mot}").and_then(|()| mene.entree.flush()).is_ok()
        })
    }

    fn lancer(&mut self, voix: &Dire<Message>) -> std::io::Result<()> {
        let passage = std::env::var_os("XDG_RUNTIME_DIR").map(std::path::PathBuf::from).unwrap_or_default();
        let gestionnaire = passage.join("systemd/private").exists();
        let soi = std::env::current_exe()?.into_os_string();
        let mut enfant = programme(gestionnaire, soi, |nom| std::env::var_os(nom))
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()?;
        let tuyaux = enfant.stdin.take().zip(enfant.stdout.take());
        let (entree, sortie) = tuyaux.ok_or_else(|| std::io::Error::other("sans tuyau"))?;
        let (vers, dits) = channel();
        self.numero = self.numero.wrapping_add(1);
        let (numero, voix) = (self.numero, voix.clone());
        std::thread::spawn(move || {
            let dire = |dit: Dit| {
                #[expect(
                    clippy::let_underscore_must_use,
                    reason = "la voie est fermée : personne n'attend plus"
                )]
                let _ = vers.send(dit);
                voix.dire(Message::Epreuve(numero, Some(dit)));
            };
            let mut fini = false;
            for ligne in BufReader::new(sortie).lines().map_while(Result::ok) {
                if let Ok(dit) = serde_json::from_str::<Dit>(&ligne) {
                    fini = dit.fini();
                    dire(dit);
                }
            }
            #[expect(clippy::let_underscore_must_use, reason = "déjà fini : il n'y a plus rien à arrêter")]
            let _ = enfant.wait();
            if !fini {
                // Il est mort en route. La page garde le bouton, qui en lance un autre.
                dire(Dit::Revenu(false));
            }
        });
        self.mene = Some(Mene { entree, dits });
        Ok(())
    }

    /// `retour` défait `acte`. Faux : rien n'a été tenté.
    pub(crate) fn essayer(&mut self, acte: Acte, retour: Acte, voix: &Dire<Message>) -> bool {
        if self.mene.is_none() {
            self.retours.clear();
            if let Err(e) = self.lancer(voix) {
                eprintln!("essai : {e}");
                return false;
            }
        }
        if self.retours.iter().all(|r| r.cle() != retour.cle()) {
            self.retours.push(retour);
        }
        let demandes = [Demande::Avant(self.retours.clone()), Demande::Essayer(acte)];
        if !self.demander(&demandes) {
            return false;
        }
        (self.fin, self.pose) = (Some(Instant::now() + ESSAI), false);
        let (numero, voix) = (self.numero, voix.clone());
        std::thread::spawn(move || {
            for _ in 0..ESSAI.as_secs() {
                std::thread::sleep(Duration::from_secs(1));
                voix.dire(Message::Epreuve(numero, None));
            }
        });
        true
    }

    pub(crate) fn garder(&mut self, voix: &Dire<Message>) -> bool {
        if self.demander(&[Demande::Garder]) {
            return true;
        }
        // Celui qui comptait n'est plus là, et rien ne court : ce qui est en place reste.
        if self.mene.is_some() && self.fin.is_none() {
            voix.dire(Message::Epreuve(self.numero, Some(Dit::Garde)));
        }
        self.mene.is_some()
    }

    pub(crate) fn revenir(&mut self, voix: &Dire<Message>) -> bool {
        if self.mene.is_none() || self.demander(&[Demande::Revenir]) {
            return self.mene.is_some();
        }
        self.lancer(voix).is_ok() && self.demander(&[Demande::Avant(self.retours.clone()), Demande::Revenir])
    }

    /// Ce qui vient d'être dit, si cela concerne l'essai en cours. À la fin, les états d'avant sortent.
    pub(crate) fn recevoir(&mut self, numero: u32, dit: Dit) -> Option<(Dit, Vec<Acte>)> {
        if numero != self.numero || self.mene.is_none() {
            return None;
        }
        match dit {
            Dit::Pose => self.pose = true,
            Dit::Refuse(false) | Dit::Revenu(false) => self.fin = None,
            _ => {
                self.mene = None;
                return Some((dit, std::mem::take(&mut self.retours)));
            }
        }
        Some((dit, Vec::new()))
    }

    /// Fermer pendant un essai, c'est ne pas l'avoir confirmé. Faux : l'ancien état n'est pas revenu.
    pub(crate) fn fermer(&mut self, voix: &Dire<Message>) -> bool {
        if self.mene.is_none() {
            return true;
        }
        // Les mots d'avant cette demande ne répondent pas pour elle.
        while let Some(Ok(dit)) = self.mene.as_ref().map(|m| m.dits.try_recv()) {
            if dit.fini() {
                // Gardé ou revenu, juste avant la fermeture : défaire serait contredire la réponse.
                self.mene = None;
                return true;
            }
        }
        self.revenir(voix);
        let limite = Instant::now() + RETOUR;
        while let Some(mene) = &self.mene {
            match mene.dits.recv_timeout(limite.saturating_duration_since(Instant::now())) {
                Ok(dit) if dit.fini() => self.mene = None,
                Ok(Dit::Pose) => {}
                Ok(_) | Err(_) => {
                    self.fin = None;
                    return false;
                }
            }
        }
        true
    }
}

#[cfg(test)]
mod essais {
    use super::*;

    fn regler(id: &str, valeur: &str) -> Acte {
        Acte::Regler(id.into(), valeur.into(), None)
    }

    /// Mène `demandes`, puis laisse le tuyau ouvert ou non. Rend ce qui a été écrit et ce qui a été dit.
    fn jouer(demandes: Vec<Demande>, ouvert: bool, rate: &[&str]) -> (Vec<String>, Vec<Dit>) {
        let (voie, ordres) = channel();
        demandes.into_iter().for_each(|d| voie.send(d).unwrap());
        let voie = ouvert.then_some(voie);
        let (mut ecrits, mut dits) = (Vec::new(), Vec::new());
        let mut faire = |acte: &Acte, continuer: &mut dyn FnMut() -> bool| {
            let Acte::Regler(id, valeur, _) = acte else { return false };
            let mot = format!("{id}={valeur}");
            let bien = continuer() && !rate.contains(&mot.as_str());
            if bien {
                ecrits.push(mot);
            }
            bien
        };
        mener(&ordres, &mut faire, Duration::from_millis(40), &mut |d| dits.push(d));
        drop(voie);
        (ecrits, dits)
    }

    #[test]
    fn reg_004_sans_reponse_l_ancien_revient() {
        let demandes = vec![
            Demande::Avant(vec![regler("clavier", "fr"), regler("affichage", "grand")]),
            Demande::Essayer(regler("affichage", "petit")),
        ];
        let (ecrits, dits) = jouer(demandes, true, &[]);
        assert_eq!(ecrits, ["affichage=petit", "affichage=grand", "clavier=fr"]);
        assert_eq!(dits, [Dit::Pose, Dit::Revenu(true)]);
    }

    #[test]
    fn reg_004_une_fenetre_disparue_n_a_rien_confirme() {
        let (voie, ordres) = channel();
        voie.send(Demande::Avant(vec![regler("clavier", "fr")])).unwrap();
        voie.send(Demande::Essayer(regler("clavier", "us"))).unwrap();
        let (mut voie, mut ecrits) = (Some(voie), Vec::new());
        let mut faire = |acte: &Acte, _: &mut dyn FnMut() -> bool| {
            let Acte::Regler(_, valeur, _) = acte else { return false };
            ecrits.push(valeur.clone());
            voie.take();
            true
        };
        // Une heure de délai : seul le tuyau fermé peut le faire revenir.
        mener(&ordres, &mut faire, Duration::from_secs(3600), &mut |_| {});
        assert_eq!(ecrits, ["us", "fr"]);
    }

    #[test]
    fn reg_004_un_choix_depasse_ne_s_ecrit_plus() {
        let demandes = vec![
            Demande::Avant(vec![regler("clavier", "fr")]),
            Demande::Essayer(regler("clavier", "us")),
            Demande::Essayer(regler("clavier", "gb")),
            Demande::Revenir,
        ];
        let (ecrits, dits) = jouer(demandes, true, &[]);
        assert_eq!((ecrits, dits), (vec!["clavier=fr".to_owned()], vec![Dit::Revenu(true)]));
    }

    #[test]
    fn reg_004_un_refus_defait_ce_qui_etait_commence() {
        let essai = |rate: &[&str], suite: Vec<Demande>| {
            let mut demandes = vec![Demande::Avant(vec![regler("clavier", "fr")])];
            demandes.push(Demande::Essayer(regler("clavier", "us")));
            // Le tuyau fermé termine l'essai quand l'ancien état refuse de revenir.
            let (voie, ordres) = channel();
            demandes.into_iter().for_each(|d| voie.send(d).unwrap());
            let (mut dits, mut suite, mut voie) = (Vec::new(), suite.into_iter(), Some(voie));
            let mut faire = |acte: &Acte, _: &mut dyn FnMut() -> bool| {
                let Acte::Regler(_, valeur, _) = acte else { return false };
                !rate.contains(&valeur.as_str())
            };
            mener(&ordres, &mut faire, Duration::from_secs(5), &mut |d| {
                dits.push(d);
                match suite.next() {
                    Some(d) => voie.as_ref().unwrap().send(d).unwrap(),
                    None => drop(voie.take()),
                }
            });
            dits
        };
        assert_eq!(essai(&["us"], vec![]), [Dit::Refuse(true)]);
        // L'ancien état refuse : l'essai reste ouvert, et une seconde demande essaie vraiment.
        assert_eq!(essai(&["us", "fr"], vec![Demande::Revenir]), [Dit::Refuse(false), Dit::Revenu(false)]);
        assert_eq!(essai(&["us", "fr"], vec![Demande::Garder]), [Dit::Refuse(false), Dit::Garde]);
    }

    #[test]
    fn reg_004_l_essai_vit_dans_sa_propre_unite() {
        let lire = |nom: &str| (nom == "WAYLAND_DISPLAY").then(|| "wayland-1".into());
        let ordre = programme(true, "/x".into(), lire);
        assert_eq!(ordre.get_program(), "/usr/bin/systemd-run");
        let mots: Vec<_> = ordre.get_args().collect();
        // Sans `--pipe`, la fermeture de la fenêtre ne se verrait pas.
        assert!(mots.iter().any(|m| *m == "--pipe"));
        assert!(mots.iter().any(|m| *m == "--setenv=WAYLAND_DISPLAY=wayland-1"));
        assert_eq!(mots[mots.len() - 2..], ["/x", "epreuve"]);
        assert_eq!(programme(false, "/x".into(), lire).get_program(), "/proc/self/exe");
    }

    #[test]
    fn un_ancien_programme_ne_ferme_pas_le_suivant() {
        let mut e = Epreuve { numero: 4, ..Epreuve::default() };
        assert_eq!(e.recevoir(4, Dit::Revenu(true)), None, "aucun essai en cours");
        assert_eq!(e.etape(), None);
    }
}
