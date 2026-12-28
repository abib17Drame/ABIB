// SPDX-License-Identifier: GPL-3.0-or-later
//! Ce qui protège n'attend personne : le verrou, le regard sur l'écran et le presse-papiers ont leur propre boucle.
//! Un service muet pendant dix secondes ne retarde ni l'un ni l'autre (SAI-010, AVI-005).
use std::cell::{Cell, RefCell};
use std::path::Path;
use std::time::Duration;

use cosmic::iced::futures::{Stream, StreamExt};
use tokio::sync::Notify;
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender};

use crate::captures::Vues;
use crate::copies::{Copies, Vue};
use crate::services::{Recu, textes};

/// Partagé avec la boucle des services, sur le même fil.
#[derive(Default)]
pub struct Garde {
    pub copies: RefCell<Copies>,
    pub vues: RefCell<Vues>,
    /// Une feuille ouverte est à relire.
    pub change: Notify,
    /// L'écran de verrouillage a posé sa marque depuis le dernier verrou.
    marque: Cell<bool>,
}

/// `cosmic-greeter` garde ce fichier tant que la session est verrouillée, et l'ôte quand la personne revient.
fn verrou_pose(passage: &Path) -> bool {
    let entrees = std::fs::read_dir(passage).into_iter().flatten().flatten();
    entrees
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .any(|n| n.starts_with("cosmic-greeter-") && n.ends_with(".lock"))
}

fn pose() -> bool {
    std::env::var_os("XDG_RUNTIME_DIR").is_none_or(|p| verrou_pose(Path::new(&p)))
}

impl Garde {
    /// Tout s'efface ici et à l'écran, dans le même geste.
    pub fn verrouiller(&self, dire: &impl Fn(Recu)) {
        self.copies.borrow_mut().fermer();
        self.marque.set(false);
        dire(Recu::Purge);
    }

    /// Reprend quand la marque est venue puis repartie. Jamais vue : on ne sait pas, on reste fermé.
    fn veiller(&self, posee: bool, dire: &impl Fn(Recu)) {
        if posee {
            if !self.marque.replace(true) {
                dire(Recu::Verrou(true));
            }
        } else if self.marque.replace(false) {
            self.copies.borrow_mut().rouvrir();
            dire(Recu::Verrou(false));
        }
    }

    /// La personne ouvre l'historique de sa main : la session est à elle, sauf si la marque dit le contraire.
    pub fn demander(&self) {
        if self.copies.borrow().fermees() && !pose() {
            self.copies.borrow_mut().rouvrir();
        }
    }

    fn voir(&self, vues: Vues, dire: &impl Fn(Recu)) {
        let mots = vues.cles.iter().map(|c| textes().dire(c, &[])).collect();
        dire(Recu::Captures(mots, vues.ecran, vues.inconnues));
        self.vues.replace(vues);
        self.change.notify_one();
    }

    /// Tient jusqu'à la fin de la Barre. Le verrou passe toujours le premier.
    pub async fn tenir<S: Stream + Unpin>(
        &self,
        mut verrous: Option<S>,
        mut captures: UnboundedReceiver<Vues>,
        (voie, mut copiees): (UnboundedSender<Vue>, UnboundedReceiver<Vue>),
        dire: &impl Fn(Recu),
    ) {
        // Sans prévenir du verrouillage, l'historique resterait lisible derrière lui : il ne s'allume pas.
        self.copies.borrow_mut().permettre(verrous.is_some());
        self.copies.borrow_mut().suivre_le_reglage(&voie);
        let mut guet_du_verrou = tokio::time::interval(Duration::from_millis(200));
        let mut battement = tokio::time::interval(Duration::from_secs(5));
        loop {
            let verrouille = async {
                match &mut verrous {
                    Some(flux) => flux.next().await.is_some(),
                    None => std::future::pending().await,
                }
            };
            let (fermees, guette) = {
                let copies = self.copies.borrow();
                (copies.fermees(), copies.guette())
            };
            tokio::select! {
                biased;
                prevenu = verrouille => {
                    self.verrouiller(dire);
                    if !prevenu {
                        // Logind ne parle plus : le prochain verrou ne se verrait pas.
                        verrous = None;
                        self.copies.borrow_mut().permettre(false);
                        self.copies.borrow_mut().suivre_le_reglage(&voie);
                    }
                }
                Some(vues) = captures.recv() => self.voir(vues, dire),
                Some(vue) = copiees.recv() => {
                    self.copies.borrow_mut().arriver(&vue);
                    self.change.notify_one();
                }
                _ = guet_du_verrou.tick(), if fermees => self.veiller(pose(), dire),
                _ = battement.tick(), if guette && !fermees => {
                    self.copies.borrow_mut().suivre_le_reglage(&voie);
                }
            }
        }
    }
}

#[cfg(test)]
mod essais {
    use cosmic::iced::futures::channel::mpsc::unbounded;

    use super::*;

    /// Un service se tait dix secondes. Le verrou et le regard passent quand même, tout de suite.
    #[test]
    fn un_service_muet_ne_retarde_pas_la_protection() {
        let moteur = tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap();
        moteur.block_on(async {
            let garde = Garde::default();
            let (verrou, verrous) = unbounded::<()>();
            let (voir, captures) = tokio::sync::mpsc::unbounded_channel();
            let recus = RefCell::new(Vec::new());
            let dire = |r: Recu| recus.borrow_mut().push(r);
            verrou.unbounded_send(()).unwrap();
            voir.send(Vues { ecran: true, ..Vues::default() }).unwrap();
            let muet = tokio::time::sleep(Duration::from_secs(10));
            tokio::select! {
                () = garde.tenir(Some(verrous), captures, tokio::sync::mpsc::unbounded_channel(), &dire) => {}
                () = muet => unreachable!("la protection a attendu le service"),
                () = async {
                    while recus.borrow().len() < 2 { tokio::task::yield_now().await; }
                } => {}
            }
            assert!(matches!(recus.borrow()[..], [Recu::Purge, Recu::Captures(_, true, false)]));
            assert!(garde.copies.borrow().fermees() && garde.vues.borrow().ecran);
        });
    }

    #[test]
    fn la_reprise_attend_que_la_marque_reparte() {
        let garde = Garde::default();
        garde.verrouiller(&|_| ());
        let dits = RefCell::new(Vec::new());
        let dire = |r: Recu| {
            if let Recu::Verrou(pose) = r {
                dits.borrow_mut().push(pose);
            }
        };
        garde.veiller(false, &dire);
        assert!(garde.copies.borrow().fermees(), "la marque n'est pas encore venue");
        garde.veiller(true, &dire);
        garde.veiller(true, &dire);
        assert!(garde.copies.borrow().fermees());
        garde.veiller(false, &dire);
        assert_eq!(*dits.borrow(), [true, false], "la Barre se vide une fois, puis se remplit");
        assert!(!garde.copies.borrow().fermees());
        let ici = std::env::temp_dir().join(format!("abib-verrou-{}", std::process::id()));
        std::fs::create_dir_all(&ici).unwrap();
        assert!(!verrou_pose(&ici));
        std::fs::write(ici.join("cosmic-greeter-3.lock"), "").unwrap();
        assert!(verrou_pose(&ici));
        std::fs::remove_dir_all(ici).unwrap();
    }
}
