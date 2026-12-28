// SPDX-License-Identifier: GPL-3.0-or-later
//! Les personnes de cette machine : en ajouter une, prêter l'ordinateur, voir partir quelqu'un (CPT).
use std::io::Write;
use std::process::{Command, Stdio};

use abib_machine::Outil;
use abib_widgets::page::{Bouton, Controle, Ligne};
use abib_widgets::{Dire, Geste, Page, Suite};
use serde_json::{Value, json};

use crate::reglages::Message;

abib_textes::textes!("comptes");

/// logind ouvre la session Invité quand cet écran devient le premier (abib-invite).
const ECRAN_INVITE: u32 = 5;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Quoi {
    Personne(u32),
    Ajouter,
    Preter,
    Nom,
    Passe,
    APart,
    Neuve,
    AutrePhrase,
    Phrase,
    Creer,
    Garder,
    Effacer,
    Supprimer,
    Retour,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Personne {
    numero: u32,
    pub(crate) compte: String,
    pub(crate) nom: String,
    pub(crate) administre: bool,
    pub(crate) ici: bool,
}

#[derive(Clone, Debug)]
pub(crate) enum Reponse {
    /// Les personnes, puis vrai si le disque est chiffré.
    Lus(Vec<Personne>, bool),
    /// Le compte pesé, et ses octets.
    Pese(String, Result<u64, String>),
    Cree(String),
    Parti(Option<String>),
    Rate(String),
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Vue {
    #[default]
    Liste,
    Ajout,
    Depart,
}

#[derive(Default)]
pub(crate) struct Comptes {
    vue: Vue,
    personnes: Vec<Personne>,
    chiffre: bool,
    qui: u32,
    nom: String,
    passe: String,
    a_part: bool,
    phrase: String,
    neuve: String,
    poids: Option<u64>,
    /// Le compte en cours de mesure.
    pese: Option<String>,
    effacer: bool,
    attend: bool,
    mot: String,
    rate: bool,
}

fn dire(cle: &str) -> String {
    textes().dire(cle, &[])
}

fn lire(mut programme: Command, mots: &[&str]) -> String {
    let issue = programme.args(mots).env_clear().env("LC_ALL", "C.UTF-8").output();
    issue.map(|i| String::from_utf8_lossy(&i.stdout).into_owned()).unwrap_or_default()
}

/// Les lignes de `getent passwd` qui sont des personnes.
fn personnes(comptes: &str, wheel: &str, moi: u32) -> Vec<Personne> {
    let administrent: Vec<&str> = wheel.trim().rsplit(':').next().unwrap_or_default().split(',').collect();
    let une = |ligne: &str| {
        let champs: Vec<&str> = ligne.split(':').collect();
        let [compte, _, numero, _, complet, ..] = champs.as_slice() else { return None };
        let numero = numero.parse().ok().filter(|n| (1000..60_000).contains(n))?;
        let entier = complet.split(',').next().filter(|n| !n.is_empty()).unwrap_or(compte);
        Some(Personne {
            numero,
            compte: (*compte).to_owned(),
            nom: entier.to_owned(),
            administre: administrent.contains(compte),
            ici: numero == moi,
        })
    };
    let mut toutes: Vec<Personne> = comptes.lines().filter_map(une).collect();
    toutes.sort_by_key(|p| (!p.ici, p.numero));
    toutes
}

pub(crate) fn phrase_au_hasard() -> String {
    abib_disques::phrase(abib_textes::Langue::du_systeme() == abib_textes::Langue::Francais)
        .unwrap_or_default()
}

fn relever() -> Reponse {
    let moi = lire(Command::new("/usr/bin/id"), &["-u"]).trim().parse().unwrap_or(0);
    let gens = lire(Command::new("/usr/bin/getent"), &["passwd"]);
    let wheel = lire(Command::new("/usr/bin/getent"), &["group", "wheel"]);
    Reponse::Lus(personnes(&gens, &wheel, moi), crate::chiffre::disque_chiffre() == Some(true))
}

/// Une demande au programme d'administration. polkit demande un administrateur avant qu'il démarre.
pub(crate) fn administrer(mode: &str, demande: &Value) -> Result<Value, String> {
    let rate = |_| "rate".to_owned();
    let mut enfant = Command::new("/usr/bin/pkexec")
        .args(["/usr/libexec/abib-accueil", mode])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .map_err(rate)?;
    if let Some(mut tuyau) = enfant.stdin.take() {
        #[expect(
            clippy::let_underscore_must_use,
            reason = "refusé, il n'attend rien : son code de fin le dira"
        )]
        let _ = writeln!(tuyau, "{demande}");
    }
    let issue = enfant.wait_with_output().map_err(rate)?;
    juger(issue.status.code(), &issue.stdout)
}

/// Réussi : le programme a fini sans erreur, et sa réponse se lit. Le reste est un échec.
fn juger(code: Option<i32>, sortie: &[u8]) -> Result<Value, String> {
    if [Some(126), Some(127)].contains(&code) {
        return Err("refuse".to_owned());
    }
    let lu: Value = serde_json::from_slice(sortie)
        .map_err(|e| crate::perdu("réponse des comptes", "rate")(e).to_owned())?;
    match lu.get("erreur") {
        Some(cle) => Err(cle.as_str().unwrap_or("rate").to_owned()),
        None if code == Some(0) && lu.is_object() => Ok(lu),
        None => Err("rate".to_owned()),
    }
}

/// Verrouille, puis montre l'écran de l'Invité : la session d'ici reste fermée à clé (CPT-008).
fn preter() -> Result<(), String> {
    Outil::Loginctl.faire(&["lock-session"])?;
    let siege = ["call", "org.freedesktop.login1", "/org/freedesktop/login1/seat/seat0"];
    let numero = ECRAN_INVITE.to_string();
    let geste = ["org.freedesktop.login1.Seat", "SwitchTo", "u", &numero];
    Outil::Busctl.faire(&[&siege[..], &geste[..]].concat())
}

impl Comptes {
    pub(crate) fn lire(voix: &Dire<Message>) {
        let voix = voix.clone();
        std::thread::spawn(move || voix.dire(Message::Comptes(relever())));
    }

    pub(crate) fn personnes(&self) -> &[Personne] {
        &self.personnes
    }

    pub(crate) fn occupe(&self) -> bool {
        self.vue != Vue::Liste
    }

    pub(crate) fn lieu(&self) -> usize {
        self.vue as usize
    }

    pub(crate) fn annonce(&self) -> &str {
        &self.mot
    }

    fn mot(&self, page: &mut Page<Quoi>) {
        if !self.mot.is_empty() {
            if self.rate { page.erreur(&self.mot) } else { page.note(&self.mot) }
        }
    }

    fn vise(&self) -> Option<&Personne> {
        self.personnes.iter().find(|p| p.numero == self.qui)
    }

    pub(crate) fn liste(&self, page: &mut Page<Quoi>) {
        self.mot(page);
        for p in &self.personnes {
            let detail = dire(if p.administre { "administre" } else { "ordinaire" });
            let quoi = (!p.ici).then_some(Quoi::Personne(p.numero));
            page.rangee(&p.nom, &detail, &if p.ici { dire("toi") } else { String::new() }, p.ici, quoi);
        }
        page.espace(12.0);
        page.boutons([(dire("ajouter"), Bouton::Simple, Quoi::Ajouter)]);
        page.section(&dire("invite"));
        page.note(&dire("invite-dit"));
        page.boutons([(dire("preter"), Bouton::Simple, Quoi::Preter)]);
        page.note(&dire("invite-verrou"));
    }

    pub(crate) fn page(&self, page: &mut Page<Quoi>) {
        match self.vue {
            Vue::Liste => {}
            Vue::Ajout => self.ajout(page),
            Vue::Depart => self.depart(page),
        }
    }

    fn ajout(&self, page: &mut Page<Quoi>) {
        page.tete(&dire("ajouter"), &dire("ajout-sous"));
        self.mot(page);
        page.champ(&dire("nom"), &self.nom, &dire("nom-indice"), false, Quoi::Nom);
        page.champ(&dire("passe"), &self.passe, "", true, Quoi::Passe);
        page.section(&dire("limite"));
        page.texte(&dire("limite-dit"));
        if self.chiffre {
            page.texte(&dire("limite-disque"));
            let mut ligne = Ligne::nouvelle(
                dire("a-part"),
                Controle::Bascule(self.a_part, dire(if self.a_part { "oui" } else { "non" })),
                Quoi::APart,
            );
            ligne.detail = dire("a-part-dit");
            page.ligne(ligne);
            if self.a_part {
                page.champ(&dire("neuve"), &self.neuve, "", false, Quoi::Neuve);
                page.boutons([(dire("autre-phrase"), Bouton::Simple, Quoi::AutrePhrase)]);
                page.champ(&dire("phrase"), &self.phrase, "", true, Quoi::Phrase);
            }
        }
        self.fin(page, (dire("creer"), Bouton::Principal, Quoi::Creer), "creer-attente");
    }

    fn fin(&self, page: &mut Page<Quoi>, acte: (String, Bouton, Quoi), attente: &str) {
        if self.attend || self.pese.is_some() {
            page.progres(None, &dire(attente));
            page.note(&dire(attente));
        }
        page.espace(12.0);
        page.boutons([acte, (dire("retour"), Bouton::Lien, Quoi::Retour)]);
    }

    fn depart(&self, page: &mut Page<Quoi>) {
        let Some(p) = self.vise() else { return };
        let t = textes();
        page.tete(&p.nom, &dire(if p.administre { "administre" } else { "ordinaire" }));
        self.mot(page);
        let Some(poids) = self.poids else {
            return self.fin(
                page,
                (dire("peser"), Bouton::Simple, Quoi::Personne(p.numero)),
                "peser-attente",
            );
        };
        page.texte(&t.dire("depart-poids", &[("taille", t.taille(poids).into())]));
        page.option(&dire("garder"), &dire("garder-dit"), !self.effacer, Quoi::Garder);
        page.option(&dire("effacer"), &dire("effacer-dit"), self.effacer, Quoi::Effacer);
        page.note(&dire("depart-phrase"));
        let mot = t.dire(
            if self.effacer { "supprimer-tout" } else { "supprimer" },
            &[("nom", p.nom.clone().into())],
        );
        self.fin(page, (mot, Bouton::Irreversible, Quoi::Supprimer), "supprimer-attente");
    }

    fn demander(&mut self, voix: &Dire<Message>, demande: Value, lire: fn(&Value) -> Option<Reponse>) {
        if self.attend {
            return;
        }
        self.attend = true;
        let voix = voix.clone();
        std::thread::spawn(move || {
            let reponse = administrer("comptes", &demande).and_then(|v| lire(&v).ok_or("rate".into()));
            let reponse = reponse.unwrap_or_else(Reponse::Rate);
            voix.dire(Message::Comptes(reponse));
            voix.dire(Message::Comptes(relever()));
        });
    }

    /// À part des autres demandes : ouvrir une seconde fiche pendant la mesure de la première mesure la seconde.
    fn peser(&mut self, voix: &Dire<Message>) {
        let Some(compte) = self.vise().map(|p| p.compte.clone()) else { return };
        if self.pese.replace(compte.clone()).as_ref() == Some(&compte) {
            return;
        }
        let voix = voix.clone();
        std::thread::spawn(move || {
            let lu = administrer("comptes", &json!({ "acte": "peser", "compte": compte }));
            let lu = lu.and_then(|v| v.get("octets").and_then(Value::as_u64).ok_or("rate".into()));
            voix.dire(Message::Comptes(Reponse::Pese(compte, lu)));
        });
    }

    pub(crate) fn geste(&mut self, quoi: Quoi, geste: Geste, voix: &Dire<Message>) -> Suite<Quoi> {
        match (quoi, geste) {
            (Quoi::Nom, Geste::Ecrire(t)) => self.nom = t,
            (Quoi::Passe, Geste::Ecrire(t)) => self.passe = t,
            (Quoi::Neuve, Geste::Ecrire(t)) => self.neuve = t,
            (Quoi::Phrase, Geste::Ecrire(t)) => self.phrase = t,
            (quoi, Geste::Toucher) => {
                self.mot.clear();
                return self.toucher(quoi, voix);
            }
            _ => {}
        }
        Suite::Rien
    }

    fn toucher(&mut self, quoi: Quoi, voix: &Dire<Message>) -> Suite<Quoi> {
        match quoi {
            Quoi::Personne(numero) => {
                (self.vue, self.qui, self.poids, self.effacer) = (Vue::Depart, numero, None, false);
                self.peser(voix);
                return Suite::Tenir(Quoi::Retour);
            }
            Quoi::Ajouter => {
                self.vider();
                self.vue = Vue::Ajout;
                self.a_part = self.chiffre;
                self.neuve = phrase_au_hasard();
                return Suite::Tenir(Quoi::Nom);
            }
            Quoi::Preter => {
                if let Err(e) = preter() {
                    eprintln!("invité : {e}");
                    self.dit("invite-rate", true);
                }
            }
            Quoi::APart => self.a_part = !self.a_part,
            Quoi::AutrePhrase => self.neuve = phrase_au_hasard(),
            Quoi::Creer => {
                let a_part = self.chiffre && self.a_part;
                if self.nom.trim().is_empty() {
                    self.dit("rate-nom", true);
                    return Suite::Tenir(Quoi::Nom);
                }
                if self.passe.is_empty() {
                    self.dit("rate-passe", true);
                    return Suite::Tenir(Quoi::Passe);
                }
                if a_part && self.phrase.is_empty() {
                    self.dit("rate-phrase", true);
                    return Suite::Tenir(Quoi::Phrase);
                }
                if a_part && abib_disques::signe_perdu(&self.neuve).is_some() {
                    self.dit("rate-phrase-signe", true);
                    return Suite::Tenir(Quoi::Neuve);
                }
                let (phrase, neuve) = if a_part { (&*self.phrase, &*self.neuve) } else { ("", "") };
                let demande = json!({
                    "acte": "creer", "nom": self.nom, "passe": self.passe, "phrase": phrase, "neuve": neuve,
                });
                self.demander(voix, demande, |v| {
                    let compte = v.get("compte").and_then(Value::as_str).filter(|c| !c.is_empty())?;
                    Some(Reponse::Cree(compte.to_owned()))
                });
            }
            Quoi::Garder => self.effacer = false,
            Quoi::Effacer => self.effacer = true,
            Quoi::Supprimer => {
                if let Some(p) = self.vise() {
                    let demande = json!({ "acte": "supprimer", "compte": p.compte, "garder": !self.effacer });
                    // L'archive demandée a un nom. Sans lui, on n'annonce pas qu'elle existe.
                    let lire: fn(&Value) -> Option<Reponse> = if self.effacer {
                        |v| v.get("archive")?.is_null().then_some(Reponse::Parti(None))
                    } else {
                        |v| Some(Reponse::Parti(Some(v.get("archive")?.as_str()?.to_owned())))
                    };
                    self.demander(voix, demande, lire);
                }
            }
            Quoi::Retour => {
                self.vider();
                return Suite::Tenir(Quoi::Ajouter);
            }
            Quoi::Nom | Quoi::Passe | Quoi::Neuve | Quoi::Phrase => {}
        }
        Suite::Rien
    }

    /// Les secrets ne restent pas dans une page fermée.
    fn vider(&mut self) {
        (self.vue, self.pese) = (Vue::Liste, None);
        for secret in [&mut self.nom, &mut self.passe, &mut self.phrase, &mut self.neuve] {
            *secret = String::new();
        }
    }

    fn dit(&mut self, cle: &str, rate: bool) {
        (self.mot, self.rate) = (dire(cle), rate);
    }

    pub(crate) fn recevoir(&mut self, reponse: Reponse) -> Suite<Quoi> {
        self.attend &= matches!(reponse, Reponse::Lus(..) | Reponse::Pese(..));
        match reponse {
            Reponse::Lus(personnes, chiffre) => (self.personnes, self.chiffre) = (personnes, chiffre),
            Reponse::Pese(compte, poids) if self.pese.as_ref() == Some(&compte) => {
                self.pese = None;
                match poids {
                    Ok(poids) => self.poids = Some(poids),
                    Err(cle) => self.dit(&cle, true),
                }
                return Suite::Tenir(if self.poids.is_some() { Quoi::Garder } else { Quoi::Retour });
            }
            // La mesure d'un autre compte ne dit rien de celui-ci.
            Reponse::Pese(..) => {}
            Reponse::Cree(compte) => {
                self.vider();
                (self.mot, self.rate) = (textes().dire("cree", &[("nom", compte.into())]), false);
                return Suite::Tenir(Quoi::Ajouter);
            }
            Reponse::Parti(archive) => {
                self.vider();
                self.mot = match archive {
                    Some(nom) => textes().dire("parti-garde", &[("nom", nom.into())]),
                    None => dire("parti"),
                };
                self.rate = false;
                return Suite::Tenir(Quoi::Ajouter);
            }
            Reponse::Rate(cle) => self.dit(&cle, true),
        }
        Suite::Rien
    }
}

#[cfg(test)]
mod essais {
    use super::*;

    #[test]
    fn une_reponse_a_moitie_n_est_pas_une_reussite() {
        assert_eq!(juger(Some(0), br#"{"compte":"awa"}"#), Ok(json!({ "compte": "awa" })));
        assert_eq!(juger(Some(1), b"{}"), Err("rate".into()));
        assert_eq!(juger(None, br#"{"compte":"awa"}"#), Err("rate".into()), "tué");
        assert_eq!(juger(Some(0), b"[]"), Err("rate".into()));
        assert_eq!(juger(Some(0), br#"{"erreur":3}"#), Err("rate".into()));
        assert_eq!(juger(Some(1), br#"{"erreur":"rate-nom"}"#), Err("rate-nom".into()));
        assert_eq!(juger(Some(126), b""), Err("refuse".into()));
    }

    #[test]
    fn cpt_010_le_poids_d_un_compte_ne_sert_pas_a_en_effacer_un_autre() {
        let gens = "awa:x:1001:1001:Awa::/h:/b\nmo:x:1000:1000::/h:/b";
        let mut page = Comptes { personnes: personnes(gens, "", 1), ..Comptes::default() };
        (page.vue, page.qui, page.pese) = (Vue::Depart, 1000, Some("mo".into()));
        page.recevoir(Reponse::Pese("awa".into(), Ok(12)));
        assert!(page.poids.is_none(), "sans sa mesure, rien ne se supprime");
        page.recevoir(Reponse::Pese("mo".into(), Ok(9)));
        assert_eq!(page.poids, Some(9));
    }

    #[test]
    fn la_liste_nomme_les_personnes_et_pas_les_services() {
        let gens = "root:x:0:0:root:/root:/bin/sh\nawa:x:1001:1001:Awa Sarr,,:/h:/b\nmo:x:1000:1000::/h:/b\nnobody:x:65534:65534::/:/b";
        let lues = personnes(gens, "wheel:x:10:mo\n", 1001);
        let noms: Vec<_> = lues.iter().map(|p| (p.nom.as_str(), p.administre, p.ici)).collect();
        assert_eq!(noms, [("Awa Sarr", false, true), ("mo", true, false)]);
    }
}
