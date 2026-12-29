// SPDX-License-Identifier: GPL-3.0-or-later
//! Un faux coffre LUKS2, en mémoire, à la place de `cryptsetup` et de la puce. Les essais voient ainsi l'état du
//! disque après chaque geste, sans qu'aucun disque ne soit touché.
use std::cell::RefCell;
use std::collections::BTreeMap;

use serde_json::{Value, json};

#[derive(Clone, Default)]
pub(crate) struct Coffre {
    pub(crate) places: BTreeMap<u32, String>,
    pub(crate) jetons: BTreeMap<u32, Value>,
    /// Le code qui ouvre par la puce. `Some("")` : la puce ouvre sans rien demander.
    pub(crate) puce: Option<String>,
    /// L'effacement se dit fini sans rien faire.
    pub(crate) sourd: bool,
    /// Aucune place ne part, quoi qu'on demande.
    pub(crate) tenace: bool,
}

thread_local!(static COFFRE: RefCell<Option<Coffre>> = const { RefCell::new(None) });

pub(crate) fn poser(coffre: Coffre) {
    COFFRE.set(Some(coffre));
}

pub(crate) fn voir() -> Coffre {
    COFFRE.with_borrow(|c| c.clone().unwrap())
}

type Rendu = Result<String, Option<i32>>;

/// `None` : aucun coffre posé dans cet essai, ou un programme qui n'y touche pas.
pub(crate) fn repondre(
    programme: &str,
    mots: &[&str],
    entree: &str,
    secrets: &[(&str, &str)],
) -> Option<Rendu> {
    let nom = programme.rsplit('/').next()?;
    COFFRE.with_borrow_mut(|coffre| {
        let c = coffre.as_mut()?;
        match nom {
            "cryptsetup" => Some(c.cryptsetup(mots, entree)),
            "systemd-cryptenroll" => Some(c.puce(mots, secrets)),
            "sync" | "ostree" => Some(Ok(String::new())),
            _ => panic!("un essai ne lance pas {programme}"),
        }
    })
}

impl Coffre {
    fn place(&self, phrase: &str) -> Option<u32> {
        self.places.iter().find(|(_, p)| *p == phrase).map(|(n, _)| *n)
    }

    fn cryptsetup(&mut self, mots: &[&str], entree: &str) -> Rendu {
        let apres = |mot: &str| mots.iter().position(|m| *m == mot).and_then(|i| mots.get(i + 1)).copied();
        let nombre = |mot: Option<&str>| mot.unwrap().parse::<u32>().unwrap();
        match *mots.first().unwrap() {
            // Vu en machine virtuelle : une puce à code inscrite, la phrase ouvre mais sa place ne se lit plus.
            "open"
                if self.puce.as_ref().is_some_and(|code| !code.is_empty())
                    && !mots.contains(&"--disable-external-tokens") =>
            {
                self.place(entree).map(|_| String::new()).ok_or(Some(2))
            }
            "open" => self.place(entree).map(|n| format!("Key slot {n} unlocked.\n")).ok_or(Some(2)),
            "luksDump" => {
                let places: Value = self.places.keys().map(|n| (n.to_string(), json!({}))).collect();
                let jetons: Value = self.jetons.iter().map(|(n, j)| (n.to_string(), j.clone())).collect();
                Ok(json!({ "keyslots": places, "tokens": jetons }).to_string())
            }
            "token" if mots[1] == "import" => {
                let libre = (0..32).find(|n| !self.jetons.contains_key(n)).unwrap();
                self.jetons.insert(libre, serde_json::from_str(entree).unwrap());
                Ok(String::new())
            }
            "token" => self.jetons.remove(&nombre(apres("--token-id"))).map(|_| String::new()).ok_or(Some(1)),
            "luksAddKey" => {
                self.place(entree).ok_or(Some(2))?;
                let neuve = std::fs::read_to_string(mots.last().unwrap()).unwrap();
                self.places.insert(nombre(apres("--key-slot")), neuve);
                Ok(String::new())
            }
            "luksKillSlot" if self.tenace => Err(Some(1)),
            "luksKillSlot" => {
                let place = mots.last().copied().unwrap();
                // Comme le vrai : un jeton ne nomme jamais une place partie.
                for jeton in self.jetons.values_mut() {
                    jeton["keyslots"].as_array_mut().unwrap().retain(|p| p != place);
                }
                self.places.remove(&nombre(Some(place))).map(|_| String::new()).ok_or(Some(1))
            }
            "erase" => {
                if !self.sourd {
                    self.places.clear();
                    self.puce = None;
                }
                Ok(String::new())
            }
            autre => panic!("cryptsetup {autre} n'est pas imité"),
        }
    }

    fn puce(&mut self, mots: &[&str], secrets: &[(&str, &str)]) -> Rendu {
        let secret = |nom: &str| secrets.iter().find(|(n, _)| *n == nom).map(|(_, v)| (*v).to_owned());
        if mots.contains(&"--tpm2-device=auto") {
            self.place(&secret("PASSWORD").unwrap()).ok_or(Some(1))?;
            let code = secret("NEWPIN").filter(|_| mots.contains(&"--tpm2-with-pin=yes"));
            self.puce = Some(code.unwrap_or_default());
        } else if mots.contains(&"--wipe-slot=tpm2") {
            self.puce = None;
        }
        Ok(String::new())
    }
}
