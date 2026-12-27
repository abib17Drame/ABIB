// SPDX-License-Identifier: GPL-3.0-or-later
//! Les règles des échéances : ni horloge, ni disque, ni D-Bus.
use std::collections::BTreeMap;

use chrono::{NaiveDateTime, TimeDelta};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

pub(crate) const SCHEMA: u32 = 1;
const PREAVIS: i64 = 60;

/// Le moment présent, donné par l'adaptateur.
#[derive(Clone, Debug)]
pub(crate) struct Moment {
    /// Secondes depuis 1970, UTC.
    pub utc: i64,
    /// Secondes depuis le démarrage, veille comprise : insensible à un réglage de l'heure.
    pub marche: i64,
    pub demarrage: String,
    pub locale: NaiveDateTime,
}

/// Ce qui est vrai autour de la machine.
#[derive(Clone, Debug, Default)]
pub(crate) struct Alentour {
    pub peripheriques: Vec<String>,
    pub lieu: Option<String>,
    pub applications: Vec<String>,
    pub inconnu: Inconnu,
}

/// Ce que la machine n'a pas su dire. Une panne de lecture n'est pas une disparition.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Inconnu {
    pub peripheriques: bool,
    pub lieu: bool,
    pub applications: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "genre", rename_all = "lowercase")]
pub(crate) enum Condition {
    /// Du temps écoulé : ni le fuseau ni une horloge corrigée ne la changent (ECH-008).
    Duree {
        utc: i64,
        marche: i64,
        demarrage: String,
    },
    /// Une heure du mur : elle suit le fuseau.
    Heure {
        locale: NaiveDateTime,
    },
    Peripherique {
        nom: String,
    },
    Lieu {
        nom: String,
    },
    Application {
        nom: String,
    },
    Session,
}

impl Condition {
    /// Lit le texte du contrat : `duree:3600`, `heure:18:00`, `date:2027-01-16T09:00`,
    /// `peripherique:HDMI-A-1`, `lieu:UCAD`, `application:us.zoom.Zoom`, `session`.
    pub(crate) fn lire(texte: &str, moment: &Moment) -> Option<Self> {
        if texte == "session" {
            return Some(Self::Session);
        }
        let (genre, valeur) = texte.split_once(':')?;
        let nom = || (!valeur.is_empty()).then(|| valeur.to_owned());
        Some(match genre {
            "duree" => {
                let secondes: i64 = valeur.parse().ok().filter(|s| (1..=31_536_000).contains(s))?;
                Self::Duree {
                    utc: moment.utc + secondes,
                    marche: moment.marche + secondes,
                    demarrage: moment.demarrage.clone(),
                }
            }
            "heure" => {
                let heure = chrono::NaiveTime::parse_from_str(valeur, "%H:%M").ok()?;
                let jour = moment.locale.date().and_time(heure);
                // Une heure déjà passée est celle de demain.
                Self::Heure { locale: if jour > moment.locale { jour } else { jour + TimeDelta::days(1) } }
            }
            // Un jour précis. Déjà passé, il n'a pas de sens.
            "date" => {
                let locale = NaiveDateTime::parse_from_str(valeur, "%Y-%m-%dT%H:%M").ok()?;
                let proche = locale > moment.locale && locale - moment.locale <= TimeDelta::days(365);
                proche.then_some(Self::Heure { locale })?
            }
            "peripherique" => Self::Peripherique { nom: nom()? },
            "lieu" => Self::Lieu { nom: nom()? },
            "application" => Self::Application { nom: nom()? },
            _ => return None,
        })
    }

    /// Le genre et le nom, comme dans le contrat. La fin d'une durée se lit dans `reste`.
    pub(crate) fn dire(&self) -> String {
        match self {
            Self::Duree { .. } => "duree".into(),
            Self::Heure { locale } => format!("heure:{}", locale.format("%H:%M")),
            Self::Peripherique { nom } => format!("peripherique:{nom}"),
            Self::Lieu { nom } => format!("lieu:{nom}"),
            Self::Application { nom } => format!("application:{nom}"),
            Self::Session => "session".into(),
        }
    }

    /// Secondes restantes, quand la fin se prévoit.
    pub(crate) fn reste(&self, moment: &Moment) -> Option<i64> {
        match self {
            Self::Duree { utc, marche, demarrage } => {
                Some(if *demarrage == moment.demarrage { marche - moment.marche } else { utc - moment.utc })
            }
            Self::Heure { locale } => Some((*locale - moment.locale).num_seconds()),
            _ => None,
        }
    }

    /// La fin approche, ou un débranchement peut la donner à tout instant : le registre se relit chaque seconde.
    pub(crate) fn presse(&self, moment: &Moment) -> bool {
        matches!(self, Self::Peripherique { .. }) || self.reste(moment).is_some_and(|r| r < 90)
    }

    pub(crate) fn finie(&self, moment: &Moment, autour: &Alentour) -> bool {
        match self {
            Self::Duree { .. } | Self::Heure { .. } => self.reste(moment).is_some_and(|r| r <= 0),
            Self::Peripherique { nom } => {
                !autour.inconnu.peripheriques && !autour.peripheriques.contains(nom)
            }
            Self::Lieu { nom } => !autour.inconnu.lieu && autour.lieu.as_ref() != Some(nom),
            Self::Application { nom } => !autour.inconnu.applications && !autour.applications.contains(nom),
            // Au démarrage, ouvrir une session suffit à la terminer : voir `reprendre`.
            Self::Session => false,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Provisoire {
    pub reglage: String,
    /// La valeur qui reviendra.
    pub permanente: String,
    pub provisoire: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Echeance {
    pub condition: Condition,
    pub reglages: Vec<Provisoire>,
    #[serde(default)]
    pub annoncee: bool,
    /// Finie, mais ces réglages n'ont pas pu revenir. L'essai se refait en silence jusqu'à ce qu'ils reviennent.
    #[serde(default)]
    pub en_attente: bool,
    /// Le son a déjà été coupé pour elle. Le rendre à la main est un geste, et il gagne (ECH-003, ECH-007).
    #[serde(default)]
    pub tue: bool,
    /// Ce qu'une version plus récente a écrit (CTR-007).
    #[serde(flatten)]
    pub autres: Map<String, Value>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Registre {
    pub schema: u32,
    pub prochaine: u32,
    /// Le démarrage qui a écrit ce registre : après un autre, un écart ne vient pas forcément de la personne.
    #[serde(default)]
    pub demarrage: String,
    pub echeances: BTreeMap<u32, Echeance>,
    #[serde(flatten)]
    pub autres: Map<String, Value>,
}

impl Registre {
    /// Note ce qui va changer. À écrire sur le disque avant d'appliquer.
    pub(crate) fn preparer(
        &mut self,
        demandes: Vec<(String, String)>,
        condition: Condition,
        actuelle: impl Fn(&str) -> Option<String>,
    ) -> Result<u32, String> {
        let mut reglages = Vec::new();
        for (reglage, provisoire) in demandes {
            // Déjà provisoire : on reviendra à la valeur permanente, pas à la provisoire d'avant (ECH-006).
            let permanente = self
                .echeances
                .values()
                .flat_map(|e| &e.reglages)
                .find(|p| p.reglage == reglage)
                .map(|p| p.permanente.clone())
                .or_else(|| actuelle(&reglage))
                .ok_or_else(|| reglage.clone())?;
            reglages.push(Provisoire { reglage, permanente, provisoire });
        }
        for p in &reglages {
            self.liberer(&p.reglage);
        }
        self.schema = self.schema.max(SCHEMA);
        self.prochaine += 1;
        let echeance = Echeance {
            condition,
            reglages,
            annoncee: false,
            en_attente: false,
            tue: false,
            autres: Map::new(),
        };
        self.echeances.insert(self.prochaine, echeance);
        Ok(self.prochaine)
    }

    fn liberer(&mut self, reglage: &str) {
        for echeance in self.echeances.values_mut() {
            echeance.reglages.retain(|p| p.reglage != reglage);
        }
        self.echeances.retain(|_, e| !e.reglages.is_empty());
    }

    /// La personne a rendu le son après notre silence : plus rien de ce qui sonne n'est dû.
    pub(crate) fn son_rendu(&mut self) -> bool {
        let mut change = false;
        for e in self.echeances.values_mut().filter(|e| e.en_attente && e.tue) {
            e.reglages.retain(|p| !sonne(p));
            change = true;
        }
        self.echeances.retain(|_, e| !e.reglages.is_empty());
        change
    }

    /// Compare avec le réel : une valeur changée à la main n'est plus provisoire (ECH-003). Rend vrai si on oublie.
    /// Un appareil débranché change le son tout seul : `parti` le dit, et ce n'est pas un geste.
    pub(crate) fn observer(
        &mut self,
        actuelle: impl Fn(&str) -> Option<String>,
        parti: impl Fn(&Condition) -> bool,
    ) -> bool {
        let changee = |p: &&Provisoire| actuelle(&p.reglage).is_some_and(|v| !proches(&v, &p.provisoire));
        let mut changes: Vec<String> = Vec::new();
        for e in self.echeances.values() {
            let ecarts: Vec<_> = e.reglages.iter().filter(changee).collect();
            let seul = ecarts.iter().any(|p| sonne(p)) && parti(&e.condition);
            changes.extend(ecarts.into_iter().filter(|p| !(seul && sonne(p))).map(|p| p.reglage.clone()));
        }
        for reglage in &changes {
            self.liberer(reglage);
        }
        !changes.is_empty()
    }

    pub(crate) fn finies(&self, moment: &Moment, autour: &Alentour) -> Vec<u32> {
        self.echeances.iter().filter(|(_, e)| e.condition.finie(moment, autour)).map(|(id, _)| *id).collect()
    }

    /// À l'ouverture de session : celles de la session d'avant sont finies aussi (ECH-004).
    pub(crate) fn reprendre(&self, moment: &Moment, autour: &Alentour) -> Vec<u32> {
        let mut finies = self.finies(moment, autour);
        finies.extend(
            self.echeances.iter().filter(|(_, e)| e.condition == Condition::Session).map(|(id, _)| *id),
        );
        finies
    }

    /// Celles qui finissent dans la minute et surprendraient. Chacune n'est rendue qu'une fois (ECH-007).
    pub(crate) fn a_annoncer(&mut self, moment: &Moment) -> Vec<u32> {
        let mut annonces = Vec::new();
        for (id, e) in &mut self.echeances {
            let proche = e.condition.reste(moment).is_some_and(|r| (1..=PREAVIS).contains(&r));
            if proche && !e.annoncee && !e.en_attente && e.reglages.iter().any(Provisoire::surprend) {
                e.annoncee = true;
                annonces.push(*id);
            }
        }
        annonces
    }

    pub(crate) fn prolonger(&mut self, id: u32, condition: Condition) -> bool {
        self.echeances.get_mut(&id).is_some_and(|e| {
            e.condition = condition;
            (e.annoncee, e.en_attente) = (false, false);
            true
        })
    }
}

impl Provisoire {
    /// Le retour du son, ou un écran qui change d'un coup.
    fn surprend(&self) -> bool {
        match self.reglage.as_str() {
            "muet" => self.permanente == "false",
            "sortie" | "nuit" | "reseau" | "wifi" => true,
            "volume" | "lumiere" => {
                let nombre = |t: &str| t.parse::<i32>().unwrap_or(0);
                nombre(&self.permanente) - nombre(&self.provisoire) > 20
            }
            _ => false,
        }
    }
}

/// Un curseur relu arrondit d'une unité : ce n'est pas une décision de la personne.
fn proches(a: &str, b: &str) -> bool {
    match (a.parse::<i32>(), b.parse::<i32>()) {
        (Ok(a), Ok(b)) => a.abs_diff(b) <= 1,
        _ => a == b,
    }
}

/// Un débranchement qui rendrait le son aux haut-parleurs les laisse muets jusqu'à un geste (ECH-007).
pub(crate) fn doit_taire(echeance: &Echeance) -> bool {
    matches!(echeance.condition, Condition::Peripherique { .. }) && echeance.reglages.iter().any(sonne)
}

/// Ce réglage peut faire entendre quelque chose.
pub(crate) fn sonne(p: &Provisoire) -> bool {
    matches!(p.reglage.as_str(), "sortie" | "muet" | "volume")
}
