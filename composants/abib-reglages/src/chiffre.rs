// SPDX-License-Identifier: GPL-3.0-or-later
//! Le chiffrement du disque : changer sa phrase, relier la puce TPM2, tout effacer avant de vendre (CHI-007, CHI-009, CHI-010).
use std::path::Path;
use std::process::Command;

use abib_machine::Outil;
use abib_widgets::page::Bouton;
use abib_widgets::{Dire, Geste, Page, Suite};
use serde_json::{Value, json};

use crate::comptes::administrer;
use crate::reglages::Message;

abib_textes::textes!("chiffrement");

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Quoi {
    Changer,
    Relier,
    Delier,
    Vendre,
    Phrase,
    Neuve,
    AutrePhrase,
    Code,
    Valider,
    EffacerTout,
    Eteindre,
    Retour,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Etat {
    chiffre: bool,
    /// La machine a une puce TPM 2.0.
    puce: bool,
    reliee: bool,
}

#[derive(Clone, Debug)]
pub(crate) enum Reponse {
    Lu(Etat),
    Fait(String),
    Rate(String),
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Vue {
    #[default]
    Liste,
    Changer,
    Relier,
    Vendre,
    /// La seconde confirmation : après elle, plus rien ne revient (C4).
    Certain,
    Efface,
}

#[derive(Default)]
pub(crate) struct Chiffre {
    etat: Etat,
    vue: Vue,
    phrase: String,
    neuve: String,
    code: String,
    attend: bool,
    mot: String,
    rate: bool,
}

fn dire(cle: &str) -> String {
    textes().dire(cle, &[])
}

fn relever() -> Reponse {
    let arbre = Command::new("/usr/bin/lsblk").args(["--noheadings", "--raw", "--output", "FSTYPE"]).output();
    let chiffre = arbre.is_ok_and(|s| String::from_utf8_lossy(&s.stdout).lines().any(|l| l == "crypto_LUKS"));
    let version = std::fs::read_to_string("/sys/class/tpm/tpm0/tpm_version_major").unwrap_or_default();
    let reliee = Path::new("/var/lib/abib/puce").exists();
    Reponse::Lu(Etat { chiffre, puce: version.trim() == "2", reliee })
}

impl Chiffre {
    pub(crate) fn lire(voix: &Dire<Message>) {
        let voix = voix.clone();
        std::thread::spawn(move || voix.dire(Message::Chiffre(relever())));
    }

    pub(crate) fn occupe(&self) -> bool {
        self.vue != Vue::Liste
    }

    /// Après les pages des copies : la même rubrique ne confond pas ses lieux.
    pub(crate) fn lieu(&self) -> usize {
        100 + self.vue as usize
    }

    pub(crate) fn annonce(&self) -> &str {
        &self.mot
    }

    fn mot(&self, page: &mut Page<Quoi>) {
        if !self.mot.is_empty() {
            if self.rate { page.erreur(&self.mot) } else { page.note(&self.mot) }
        }
    }

    pub(crate) fn liste(&self, page: &mut Page<Quoi>) {
        page.section(&dire("titre"));
        self.mot(page);
        if !self.etat.chiffre {
            return page.note(&dire("en-clair"));
        }
        page.note(&dire(if self.etat.reliee { "reliee-dit" } else { "chiffre-dit" }));
        let mut gestes = vec![(dire("changer"), Bouton::Simple, Quoi::Changer)];
        if self.etat.reliee {
            // Un micrologiciel changé a brouillé la mesure : la raison se dit, et refaire le lien suffit (CHI-S4).
            page.note(&dire("reliee-raison"));
            gestes.push((dire("refaire"), Bouton::Simple, Quoi::Relier));
            gestes.push((dire("delier"), Bouton::Simple, Quoi::Delier));
        } else if self.etat.puce {
            gestes.push((dire("relier"), Bouton::Simple, Quoi::Relier));
        }
        gestes.push((dire("vendre"), Bouton::Lien, Quoi::Vendre));
        page.boutons(gestes);
        if self.attend {
            page.progres(None, &dire("attente"));
        }
    }

    pub(crate) fn page(&self, page: &mut Page<Quoi>) {
        match self.vue {
            Vue::Liste => {}
            Vue::Changer => {
                page.tete(&dire("changer"), &dire("changer-sous"));
                self.mot(page);
                page.champ(&dire("phrase"), &self.phrase, "", true, Quoi::Phrase);
                page.champ(&dire("neuve"), &self.neuve, "", false, Quoi::Neuve);
                page.boutons([(dire("autre-phrase"), Bouton::Simple, Quoi::AutrePhrase)]);
                page.note(&dire("changer-dit"));
                self.fin(page, (dire("valider"), Bouton::Principal, Quoi::Valider));
            }
            Vue::Relier => {
                page.tete(&dire("relier"), &dire("relier-sous"));
                self.mot(page);
                page.texte(&dire("relier-dit"));
                page.champ(&dire("phrase"), &self.phrase, "", true, Quoi::Phrase);
                page.champ(&dire("code"), &self.code, "", true, Quoi::Code);
                page.note(&dire("relier-limite"));
                self.fin(page, (dire("relier-oui"), Bouton::Principal, Quoi::Valider));
            }
            Vue::Vendre => {
                page.tete(&dire("vendre"), &dire("vendre-sous"));
                self.mot(page);
                page.texte(&dire("vendre-dit"));
                page.texte(&dire("vendre-copies"));
                page.champ(&dire("phrase"), &self.phrase, "", true, Quoi::Phrase);
                page.note(&dire("vendre-limite"));
                self.fin(page, (dire("vendre-suite"), Bouton::Simple, Quoi::Valider));
            }
            Vue::Certain => {
                page.tete(&dire("certain"), &dire("certain-sous"));
                self.mot(page);
                page.texte(&dire("certain-dit"));
                self.fin(page, (dire("effacer"), Bouton::Irreversible, Quoi::EffacerTout));
            }
            Vue::Efface => {
                page.tete(&dire("efface"), &dire("efface-sous"));
                self.mot(page);
                page.texte(&dire("efface-dit"));
                page.boutons([(dire("eteindre"), Bouton::Principal, Quoi::Eteindre)]);
            }
        }
    }

    fn fin(&self, page: &mut Page<Quoi>, acte: (String, Bouton, Quoi)) {
        if self.attend {
            page.progres(None, &dire("attente"));
            page.note(&dire("attente"));
        }
        page.espace(12.0);
        page.boutons([acte, (dire("retour"), Bouton::Lien, Quoi::Retour)]);
    }

    fn demander(&mut self, voix: &Dire<Message>, demande: Value) {
        if self.attend {
            return;
        }
        self.attend = true;
        let voix = voix.clone();
        std::thread::spawn(move || {
            let fait = |v: Value| {
                Reponse::Fait(v.get("fait").and_then(Value::as_str).unwrap_or_default().to_owned())
            };
            let reponse = administrer("chiffrement", &demande).map_or_else(Reponse::Rate, fait);
            voix.dire(Message::Chiffre(reponse));
            voix.dire(Message::Chiffre(relever()));
        });
    }

    fn ouvrir(&mut self, vue: Vue) -> Suite<Quoi> {
        self.vider();
        self.vue = vue;
        Suite::Tenir(Quoi::Phrase)
    }

    /// Les secrets ne restent pas dans une page fermée.
    fn vider(&mut self) {
        self.vue = Vue::Liste;
        for secret in [&mut self.phrase, &mut self.neuve, &mut self.code] {
            *secret = String::new();
        }
    }

    fn dit(&mut self, cle: &str, rate: bool) {
        (self.mot, self.rate) = (dire(cle), rate);
    }

    fn refuser(&mut self, cle: &str, ou: Quoi) -> Suite<Quoi> {
        self.dit(cle, true);
        Suite::Tenir(ou)
    }

    pub(crate) fn geste(&mut self, quoi: Quoi, geste: Geste, voix: &Dire<Message>) -> Suite<Quoi> {
        match (quoi, geste) {
            (Quoi::Phrase, Geste::Ecrire(t)) => self.phrase = t,
            (Quoi::Neuve, Geste::Ecrire(t)) => self.neuve = t,
            (Quoi::Code, Geste::Ecrire(t)) => self.code = t,
            (quoi, Geste::Toucher) if !self.attend => {
                self.mot.clear();
                return self.toucher(quoi, voix);
            }
            _ => {}
        }
        Suite::Rien
    }

    fn toucher(&mut self, quoi: Quoi, voix: &Dire<Message>) -> Suite<Quoi> {
        match quoi {
            Quoi::Changer => {
                let suite = self.ouvrir(Vue::Changer);
                self.neuve = crate::comptes::phrase_au_hasard();
                return suite;
            }
            Quoi::Relier => return self.ouvrir(Vue::Relier),
            Quoi::Vendre => return self.ouvrir(Vue::Vendre),
            Quoi::Delier => self.demander(voix, json!({ "acte": "delier" })),
            Quoi::AutrePhrase => self.neuve = crate::comptes::phrase_au_hasard(),
            Quoi::Valider => return self.valider(voix),
            Quoi::EffacerTout if self.vue == Vue::Certain => {
                self.demander(voix, json!({ "acte": "effacer", "phrase": self.phrase }));
            }
            Quoi::Eteindre => {
                if let Err(e) = Outil::Systemctl.faire(&["poweroff"]) {
                    eprintln!("arrêt : {e}");
                    self.dit("eteindre-rate", true);
                }
            }
            Quoi::Retour => {
                self.vider();
                return Suite::Tenir(Quoi::Changer);
            }
            Quoi::Phrase | Quoi::Neuve | Quoi::Code | Quoi::EffacerTout => {}
        }
        Suite::Rien
    }

    fn valider(&mut self, voix: &Dire<Message>) -> Suite<Quoi> {
        if self.phrase.is_empty() {
            return self.refuser("rate-phrase", Quoi::Phrase);
        }
        match self.vue {
            Vue::Changer => {
                if abib_disques::signe_perdu(&self.neuve).is_some() {
                    return self.refuser("rate-phrase-signe", Quoi::Neuve);
                }
                if self.neuve.chars().count() < abib_disques::PHRASE_MIN {
                    return self.refuser("rate-phrase-neuve", Quoi::Neuve);
                }
                let demande = json!({ "acte": "changer", "phrase": self.phrase, "neuve": self.neuve });
                self.demander(voix, demande);
            }
            Vue::Relier => {
                if self.code.chars().count() < 6 {
                    return self.refuser("rate-code", Quoi::Code);
                }
                self.demander(voix, json!({ "acte": "relier", "phrase": self.phrase, "code": self.code }));
            }
            Vue::Vendre => {
                self.vue = Vue::Certain;
                // Le clavier attend sur « Retour », jamais sur le bouton irréversible.
                return Suite::Tenir(Quoi::Retour);
            }
            Vue::Liste | Vue::Certain | Vue::Efface => {}
        }
        Suite::Rien
    }

    pub(crate) fn recevoir(&mut self, reponse: Reponse) -> Suite<Quoi> {
        match reponse {
            Reponse::Lu(etat) => {
                self.etat = etat;
                return Suite::Rien;
            }
            Reponse::Fait(quoi) => {
                self.attend = false;
                self.vider();
                if quoi == "efface" {
                    self.vue = Vue::Efface;
                    return Suite::Tenir(Quoi::Eteindre);
                }
                self.dit(&format!("fait-{quoi}"), false);
                return Suite::Tenir(Quoi::Changer);
            }
            Reponse::Rate(cle) => {
                self.attend = false;
                if self.vue == Vue::Certain {
                    self.vue = Vue::Vendre;
                }
                self.dit(&cle, true);
            }
        }
        Suite::Rien
    }
}

#[cfg(test)]
mod essais {
    use super::*;

    #[test]
    fn chi_010_deux_confirmations_et_le_clavier_loin_du_bouton() {
        let mut page = Chiffre { vue: Vue::Vendre, ..Chiffre::default() };
        let voix = Dire::nouvelle(drop);
        assert_eq!(page.toucher(Quoi::EffacerTout, &voix), Suite::Rien);
        assert!(!page.attend, "la première page n'efface rien");
        assert_eq!(page.toucher(Quoi::Valider, &voix), Suite::Tenir(Quoi::Phrase), "sans phrase, rien");
        page.phrase = "une phrase".into();
        assert_eq!(page.toucher(Quoi::Valider, &voix), Suite::Tenir(Quoi::Retour));
        assert_eq!(page.vue, Vue::Certain);
    }

    #[test]
    fn les_secrets_partent_avec_la_page() {
        let mut page = Chiffre { vue: Vue::Relier, code: "482193".into(), ..Chiffre::default() };
        page.phrase = "une phrase".into();
        page.toucher(Quoi::Retour, &Dire::nouvelle(drop));
        assert!(page.phrase.is_empty() && page.code.is_empty() && !page.occupe());
    }
}
