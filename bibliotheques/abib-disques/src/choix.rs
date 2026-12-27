// SPDX-License-Identifier: MPL-2.0
//! Le choix de la personne, vérifié deux fois : à l'écran, puis par le programme qui écrit.
use serde::{Deserialize, Serialize};

use crate::{Contenu, DISQUE_MIN, Disque, PHRASE_MIN, signe_perdu};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
pub enum Mode {
    /// Tout le disque. Ce qu'il contient est perdu.
    Entier,
    /// Dans l'espace libre. Aucune partition existante ne change, sauf l'ESP, complétée (INS-009).
    ACote,
    /// Les partitions d'une installation « à côté » coupée en route, et rien d'autre (INS-006).
    Reprise,
}

/// Ce que l'installateur reçoit. Jamais écrit dans un journal : la phrase y est.
#[derive(Clone, Deserialize, Serialize)]
pub struct Choix {
    /// Le disque tel que le résumé l'a montré.
    pub disque: Disque,
    pub mode: Mode,
    /// Le nom recopié, si le disque contient quelque chose.
    pub recopie: String,
    pub phrase: String,
    pub cle: String,
    /// La clé de secours, retapée par la personne (CHI-003).
    pub cle_retapee: String,
    pub langue: String,
    pub clavier: String,
    /// La personne a lu que le disque annonce sa panne, et insiste.
    #[serde(default)]
    pub malgre_panne: bool,
}

impl std::fmt::Debug for Choix {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Choix")
            .field("disque", &self.disque)
            .field("mode", &self.mode)
            .finish_non_exhaustive()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refus {
    /// Le disque a changé depuis le résumé, ou n'est plus là.
    Change,
    Support,
    Petit,
    Raid,
    /// La place de ses partitions ne se lit pas.
    Illisible,
    /// Le disque annonce sa panne.
    Mourant,
    /// Rien n'est libre, ou il n'y a pas de partition de démarrage.
    PasACote,
    Recopie,
    Phrase,
    Cle,
    Reglage,
}

impl Refus {
    /// La clé du texte montré.
    pub const fn cle(self) -> &'static str {
        match self {
            Self::Change => "refus-change",
            Self::Support => "refus-support",
            Self::Petit => "refus-petit",
            Self::Raid => "refus-raid",
            Self::Illisible => "refus-illisible",
            Self::Mourant => "refus-mourant",
            Self::PasACote => "refus-a-cote",
            Self::Recopie => "refus-recopie",
            Self::Phrase => "refus-phrase",
            Self::Cle => "refus-cle",
            Self::Reglage => "rate",
        }
    }
}

impl Disque {
    /// Peut-on y installer ABIB, de cette façon ?
    pub fn convient(&self, mode: Mode) -> Result<(), Refus> {
        if self.support {
            return Err(Refus::Support);
        }
        if self.contient(Contenu::Raid) {
            return Err(Refus::Raid);
        }
        if self.illisible {
            return Err(Refus::Illisible);
        }
        if self.taille < DISQUE_MIN {
            return Err(Refus::Petit);
        }
        match mode {
            Mode::ACote if !self.accueille_a_cote() => Err(Refus::PasACote),
            Mode::Reprise if self.reprise.is_none() => Err(Refus::PasACote),
            _ => Ok(()),
        }
    }
}

impl Choix {
    /// Le nom recopié : ni les majuscules ni les espaces en trop ne comptent.
    pub fn nom_pareil(a: &str, b: &str) -> bool {
        let plier = |t: &str| t.split_whitespace().collect::<Vec<_>>().join(" ").to_lowercase();
        plier(a) == plier(b)
    }

    /// Majuscules, espaces et traits ne comptent pas : c'est une note prise à la main.
    pub fn cle_pareille(a: &str, b: &str) -> bool {
        let plier =
            |t: &str| t.chars().filter(char::is_ascii_alphanumeric).collect::<String>().to_lowercase();
        plier(a) == plier(b)
    }

    /// `presents` : les disques relus à l'instant. Le disque visé doit être exactement celui du résumé (INS-003).
    pub fn verifier(&self, presents: &[Disque]) -> Result<(), Refus> {
        if !presents.contains(&self.disque) {
            return Err(Refus::Change);
        }
        self.disque.convient(self.mode)?;
        if self.mode == Mode::Entier
            && !self.disque.vide()
            && !Self::nom_pareil(&self.recopie, self.disque.nom_a_recopier())
        {
            return Err(Refus::Recopie);
        }
        let tapable = |t: &str| signe_perdu(t).is_none() && t.len() <= 512;
        if self.phrase.chars().count() < PHRASE_MIN || !tapable(&self.phrase) {
            return Err(Refus::Phrase);
        }
        let cle_sure = self.cle.len() == 39 && self.cle.bytes().all(|b| b.is_ascii_lowercase() || b == b'-');
        if !cle_sure || !Self::cle_pareille(&self.cle, &self.cle_retapee) {
            return Err(Refus::Cle);
        }
        let simple = |t: &str| {
            !t.is_empty() && t.len() <= 16 && t.bytes().all(|b| b.is_ascii_lowercase() || b == b'-')
        };
        if !matches!(self.langue.as_str(), "fr_FR.UTF-8" | "en_US.UTF-8")
            || !simple(&self.clavier)
            || self.clavier.starts_with('-')
        {
            return Err(Refus::Reglage);
        }
        Ok(())
    }
}

#[cfg(test)]
mod essais {
    use super::*;
    use crate::disque::essais::exemple;

    fn choix(disque: &Disque, mode: Mode) -> Choix {
        let cle = "cbde-fghi-jkln-rtuv-cbde-fghi-jkln-rtuv".to_owned();
        Choix {
            disque: disque.clone(),
            mode,
            recopie: "samsung ssd 980".into(),
            phrase: "canard violon pluie".into(),
            cle_retapee: cle.to_uppercase().replace('-', " "),
            cle,
            langue: "fr_FR.UTF-8".into(),
            clavier: "fr".into(),
            malgre_panne: false,
        }
    }

    #[test]
    fn ins_s2_effacer_exige_le_nom_du_disque() {
        let disques = exemple();
        let mut c = choix(&disques[0], Mode::Entier);
        assert_eq!(c.verifier(&disques), Ok(()));
        for faux in ["", "Samsung", "My Passport"] {
            c.recopie = faux.into();
            assert_eq!(c.verifier(&disques), Err(Refus::Recopie), "{faux}");
        }
        // À côté, rien n'est effacé : rien à recopier.
        c.mode = Mode::ACote;
        assert_eq!(c.verifier(&disques), Ok(()));
    }

    #[test]
    fn un_disque_qui_a_change_depuis_le_resume_est_refuse() {
        let mut disques = exemple();
        let c = choix(&disques[0], Mode::Entier);
        disques[0].occupe += 1;
        assert_eq!(c.verifier(&disques), Err(Refus::Change));
        assert_eq!(c.verifier(&[]), Err(Refus::Change));
    }

    #[test]
    fn mat_001_le_support_et_les_petits_disques_sont_refuses() {
        let disques = exemple();
        assert_eq!(choix(&disques[2], Mode::Entier).verifier(&disques), Err(Refus::Support));
        assert_eq!(disques[1].convient(Mode::ACote), Err(Refus::PasACote));
        assert_eq!(disques[0].convient(Mode::Reprise), Err(Refus::PasACote), "rien à reprendre");
        let petit = Disque { taille: DISQUE_MIN - 1, ..disques[1].clone() };
        for mode in [Mode::Entier, Mode::ACote, Mode::Reprise] {
            assert_eq!(petit.convient(mode), Err(Refus::Petit));
        }
    }

    #[test]
    fn la_phrase_et_la_cle_sont_exigees() {
        let disques = exemple();
        let mut c = choix(&disques[0], Mode::Entier);
        c.phrase = "onze signes".into();
        assert_eq!(c.verifier(&disques), Err(Refus::Phrase));
        c.phrase = "douze signes".into();
        c.cle_retapee = "cbde".into();
        assert_eq!(c.verifier(&disques), Err(Refus::Cle));
    }
}
