// SPDX-License-Identifier: GPL-3.0-or-later
//! Le cycle d'une version. Ni bootc, ni disque, ni D-Bus.
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

/// Sans cette place, on ne commence pas (MAJ-011).
pub(crate) const PLACE: u64 = 10_000_000_000;
pub(crate) const JOUR: i64 = 86_400;
/// Sessions ratées avant de proposer la version précédente (MAJ-014).
pub(crate) const ECHECS: u8 = 2;

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Version {
    /// Ce que l'on montre : « 2027.06.1 ».
    pub(crate) nom: String,
    /// Ce qui l'identifie vraiment.
    pub(crate) empreinte: String,
}

/// Ce que bootc dit de la machine.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Machine {
    /// Ce que la machine suit : `stable`, `pionnier` ou `essai`.
    pub(crate) canal: String,
    pub(crate) courante: Version,
    pub(crate) prete: Option<Version>,
    pub(crate) precedente: Option<Version>,
    /// Ce que le registre propose.
    pub(crate) proposee: Option<Version>,
    pub(crate) retour_choisi: bool,
    /// La version en cours reste sur le disque quoi qu'il arrive (MAJ-007).
    pub(crate) epinglee: bool,
}

/// Ce que `bootc upgrade` a laissé en attente du prochain démarrage.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Pose {
    Voulue,
    /// Rien de neuf : ce qui était prêt avant l'est encore, et reste sain.
    Inchangee,
    /// Le registre a changé d'avis entre la question et le téléchargement. Elle se retire.
    Echangee,
}

pub(crate) fn pose(avant: Option<&Version>, apres: Option<&Version>, voulue: &Version) -> Pose {
    let meme = |a: &Version, b: Option<&Version>| b.is_some_and(|b| a.empreinte == b.empreinte);
    match apres {
        Some(p) if meme(p, Some(voulue)) => Pose::Voulue,
        Some(p) if !meme(p, avant) => Pose::Echangee,
        _ => Pose::Inchangee,
    }
}

/// Une préparation dont on n'a pas encore relu le résultat.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Controle {
    pub(crate) voulue: Version,
    /// Ce qui était prêt avant elle.
    pub(crate) avant: Option<Version>,
    /// Seule l'annoncée est admise.
    pub(crate) stricte: bool,
}

/// Ce que l'on garde d'un démarrage à l'autre, dans `/var` : le retour arrière ne le ramène pas.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Memoire {
    pub(crate) schema: u32,
    /// La version préparée, pas encore vue démarrée.
    pub(crate) attendue: Option<Version>,
    /// Quand elle a été prête, pour l'avis hebdomadaire (MAJ-S4).
    pub(crate) prete_depuis: i64,
    /// Celles qui n'ont pas démarré ici. Jamais reproposées (MAJ-004).
    #[serde(default)]
    pub(crate) refusees: Vec<Version>,
    /// À lire par la personne, une fois.
    pub(crate) a_dire: Option<Version>,
    /// La dernière version où une session a tenu : son empreinte.
    #[serde(default)]
    pub(crate) ouverte: String,
    /// La version dont les sessions échouent, et combien de fois.
    #[serde(default)]
    pub(crate) ratees: (String, u8),
    /// Les ouvertures déjà comptées : démarrage et session. Ce service relancé ne les compte pas deux fois.
    #[serde(default)]
    pub(crate) essais: Vec<String>,
    #[serde(default)]
    pub(crate) controle: Option<Controle>,
    #[serde(flatten)]
    pub(crate) autres: Map<String, Value>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Bilan {
    /// La version attendue tourne.
    Confirmee,
    /// Elle a démarré trois fois sans se confirmer, et la précédente est revenue.
    Refusee,
    /// Rien de neuf, ou l'extinction n'a pas laissé le temps de la poser.
    Rien,
}

impl Memoire {
    /// Au démarrage : que s'est-il passé depuis l'extinction ?
    pub(crate) fn constater(&mut self, machine: &Machine) -> Bilan {
        let Some(attendue) = self.attendue.clone() else { return Bilan::Rien };
        if machine.courante.empreinte == attendue.empreinte {
            self.attendue = None;
            // Une version refusée puis choisie à la main et qui démarre n'est plus fautive.
            self.refusees.retain(|v| v.empreinte != attendue.empreinte);
            return Bilan::Confirmee;
        }
        // Après un retour automatique, la version fautive occupe la place de la « précédente ». Si elle est encore
        // « prête », ou nulle part, elle n'a jamais été posée : une coupure à l'extinction n'est pas sa faute.
        if machine.precedente.as_ref().is_some_and(|p| p.empreinte == attendue.empreinte) {
            self.attendue = None;
            if !self.refusees.contains(&attendue) {
                self.refusees.push(attendue.clone());
            }
            self.a_dire = Some(attendue);
            return Bilan::Refusee;
        }
        if machine.prete.is_none() {
            self.attendue = None;
        }
        Bilan::Rien
    }

    /// Une session a déjà tenu avec cette version.
    pub(crate) fn a_ouvert(&self, version: &Version) -> bool {
        !version.empreinte.is_empty() && self.ouverte == version.empreinte
    }

    /// Une session s'ouvre : elle compte pour ratée tant que la Barre n'a pas tenu. Un écran noir se quitte au bouton
    /// d'alimentation, et rien ne dirait alors l'échec. Rend le nombre d'essais sans bureau, ou `None` si déjà comptée.
    pub(crate) fn session_essayee(&mut self, version: &Version, essai: &str) -> Option<u8> {
        if self.a_ouvert(version) || self.essais.iter().any(|e| e == essai) {
            return None;
        }
        self.essais.push(essai.to_owned());
        // Assez pour toutes les sessions d'un démarrage, sans grandir sans fin.
        let trop = self.essais.len().saturating_sub(64);
        self.essais.drain(..trop);
        if self.ratees.0 != version.empreinte {
            self.ratees = (version.empreinte.clone(), 0);
        }
        self.ratees.1 = self.ratees.1.saturating_add(1);
        Some(self.ratees.1)
    }

    /// La personne a choisi l'ancienne version au menu de démarrage : celle dont les sessions échouaient est quittée.
    pub(crate) fn quittee_au_menu(&self, machine: &Machine) -> Option<Version> {
        let fautive = |v: &&Version| v.empreinte == self.ratees.0 && self.ratees.1 >= ECHECS;
        machine.precedente.as_ref().filter(fautive).filter(|_| self.a_ouvert(&machine.courante)).cloned()
    }

    pub(crate) fn session_tenue(&mut self, version: &Version) {
        self.ouverte.clone_from(&version.empreinte);
        self.ratees = Default::default();
    }

    /// Deux sessions ratées, et une version où aller : l'écran de connexion la propose (MAJ-S6).
    pub(crate) fn retour_propose(&self, machine: &Machine) -> bool {
        machine.precedente.is_some()
            && !machine.retour_choisi
            && !self.a_ouvert(&machine.courante)
            && self.ratees.0 == machine.courante.empreinte
            && self.ratees.1 >= ECHECS
    }

    /// La personne accepte : la version fautive ne se propose plus, et l'écran des versions le dit.
    pub(crate) fn quitter(&mut self, fautive: Version) {
        self.attendue = None;
        self.ratees = Default::default();
        if !self.refusees.contains(&fautive) {
            self.refusees.push(fautive.clone());
        }
        self.a_dire = Some(fautive);
    }

    /// Poser une version de plus effacerait la seule où l'on est sûr de pouvoir travailler (MAJ-014).
    pub(crate) fn doit_attendre(&self, machine: &Machine) -> bool {
        !self.a_ouvert(&machine.courante) && machine.precedente.as_ref().is_some_and(|p| self.a_ouvert(p))
    }

    /// La version à proposer, s'il y en a une.
    pub(crate) fn proposition<'a>(&self, machine: &'a Machine) -> Option<&'a Version> {
        let connue = |v: &Version| {
            v.empreinte == machine.courante.empreinte
                || machine.prete.as_ref().is_some_and(|p| p.empreinte == v.empreinte)
                || self.refusees.iter().any(|r| r.empreinte == v.empreinte)
        };
        machine.proposee.as_ref().filter(|v| !v.empreinte.is_empty() && !connue(v))
    }

    pub(crate) fn noter_prete(&mut self, version: Version, maintenant: i64) {
        self.attendue = Some(version);
        self.prete_depuis = maintenant;
    }

    /// Semaines entières d'attente : un avis par semaine, pas plus (MAJ-S4).
    pub(crate) fn semaines(&self, maintenant: i64) -> i64 {
        if self.attendue.is_some() { (maintenant - self.prete_depuis).max(0) / (7 * JOUR) } else { 0 }
    }
}

/// « 2027.02.9 » vient avant « 2027.02.10 ». `None` : un nom n'a pas cette forme, et ne se compare pas.
pub(crate) fn plus_ancienne(a: &str, b: &str) -> Option<bool> {
    let nombres = |n: &str| n.split('.').map(|m| m.parse::<u32>().ok()).collect::<Option<Vec<_>>>();
    nombres(a).zip(nombres(b)).map(|(a, b)| a < b)
}

fn version(entree: &Value) -> Option<Version> {
    let image = entree.get("image").filter(|i| !i.is_null())?;
    let texte = |cle: &str| image.get(cle).and_then(Value::as_str).unwrap_or_default().to_owned();
    Some(Version { nom: texte("version"), empreinte: texte("imageDigest") })
}

/// `bootc status --format=json`. `None` si la forme n'est pas celle que l'on connaît : on ne devine pas.
pub(crate) fn lire_statut(texte: &str) -> Option<Machine> {
    let json: Value = serde_json::from_str(texte).ok()?;
    let statut = json.get("status")?;
    let place = |cle: &str| statut.get(cle).filter(|v| !v.is_null());
    let cours = place("booted")?;
    let cache = cours.get("cachedUpdate").filter(|c| !c.is_null());
    let texte = |c: &Value, cle: &str| c.get(cle).and_then(Value::as_str).unwrap_or_default().to_owned();
    let suivi = cours.pointer("/image/image/image").and_then(Value::as_str).unwrap_or_default();
    Some(Machine {
        canal: suivi.rsplit_once(':').map(|(_, c)| c.to_owned()).unwrap_or_default(),
        courante: version(cours)?,
        prete: place("staged").and_then(version),
        precedente: place("rollback").and_then(version),
        proposee: cache.map(|c| Version { nom: texte(c, "version"), empreinte: texte(c, "imageDigest") }),
        epinglee: cours.get("pinned").and_then(Value::as_bool).unwrap_or(false),
        retour_choisi: statut.get("rollbackQueued").and_then(Value::as_bool).unwrap_or(false),
    })
}

/// Une ligne de `--progress-fd`. Rend l'étape et sa part, de 0 à 100.
pub(crate) fn lire_progression(ligne: &str) -> Option<(String, u8)> {
    let json: Value = serde_json::from_str(ligne).ok()?;
    let nombre = |cle: &str| json.get(cle).and_then(Value::as_u64);
    let (faits, total) = match json.get("type")?.as_str()? {
        "ProgressBytes" => (nombre("bytes")?, nombre("bytesTotal")?),
        "ProgressSteps" => (nombre("steps")?, nombre("stepsTotal")?),
        _ => return None,
    };
    let part = faits.saturating_mul(100).checked_div(total).unwrap_or(0).min(100);
    Some((json.get("task")?.as_str()?.to_owned(), u8::try_from(part).unwrap_or(100)))
}

/// La clé du contrat d'erreur, d'après ce que bootc a répondu.
pub(crate) fn traduire(erreur: &str) -> &'static str {
    let bas = erreur.to_lowercase();
    let contient = |mots: &[&str]| mots.iter().any(|m| bas.contains(m));
    if contient(&["signature"]) {
        "erreur-maj-signature"
    } else if contient(&["no space left", "not enough free space"]) {
        "erreur-maj-place"
    } else if contient(&[
        "dial tcp",
        "network",
        "timeout",
        "no such host",
        "connection refused",
        "unreachable",
    ]) {
        "erreur-maj-reseau"
    } else {
        "erreur-maj-inconnue"
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::indexing_slicing, reason = "essai")]
mod essais {
    use super::*;

    fn v(nom: &str) -> Version {
        Version { nom: nom.into(), empreinte: format!("sha256:{nom}") }
    }

    #[test]
    fn maj_s6_deux_sessions_ratees_proposent_la_version_d_avant() {
        let mut m = Memoire::default();
        let ancienne = Machine { courante: v("1"), ..Machine::default() };
        m.session_tenue(&ancienne.courante);
        assert!(!m.doit_attendre(&ancienne));
        let neuve = Machine { courante: v("2"), precedente: Some(v("1")), ..Machine::default() };
        assert!(m.doit_attendre(&neuve), "la seule version sûre se garde");
        assert_eq!(m.session_essayee(&neuve.courante, "a/1"), Some(1));
        assert!(!m.retour_propose(&neuve));
        assert_eq!(m.session_essayee(&neuve.courante, "a/1"), None, "le service relancé ne recompte pas");
        assert_eq!(m.session_essayee(&neuve.courante, "b/1"), Some(ECHECS), "même après un arrêt au bouton");
        let mut relu: Memoire = serde_json::from_str(&serde_json::to_string(&m).unwrap()).unwrap();
        assert_eq!(relu.session_essayee(&neuve.courante, "a/1"), None, "A, B, puis A : deux sessions");
        assert!(m.retour_propose(&neuve));
        assert!(!m.retour_propose(&Machine { precedente: None, ..neuve.clone() }), "nulle part où aller");
        assert!(!m.retour_propose(&Machine { retour_choisi: true, ..neuve.clone() }), "déjà choisi");
        // Relue après un redémarrage, elle n'a rien oublié.
        let mut m: Memoire = serde_json::from_str(&serde_json::to_string(&m).unwrap()).unwrap();
        assert!(m.retour_propose(&neuve));
        m.quitter(neuve.courante.clone());
        assert_eq!(m.a_dire, Some(v("2")));
        let revenue = Machine { courante: v("1"), precedente: Some(v("2")), proposee: Some(v("2")), ..neuve };
        assert_eq!(m.proposition(&revenue), None, "jamais reproposée ici");
        assert!(!m.doit_attendre(&revenue));
    }

    #[test]
    fn maj_s6_une_session_qui_tient_efface_les_echecs() {
        let neuve = Machine { courante: v("2"), precedente: Some(v("1")), ..Machine::default() };
        let mut m = Memoire { ouverte: v("1").empreinte, ..Memoire::default() };
        m.session_essayee(&neuve.courante, "a/1");
        m.session_essayee(&neuve.courante, "a/2");
        m.session_tenue(&neuve.courante);
        assert_eq!(m.session_essayee(&neuve.courante, "a/3"), None, "une version sûre ne se compte plus");
        assert!(!m.retour_propose(&neuve) && !m.doit_attendre(&neuve));
        // Les échecs d'une version ne comptent pas pour la suivante.
        assert_eq!(m.session_essayee(&v("3"), "a/4"), Some(1));
    }

    #[test]
    fn maj_s6_l_ancienne_choisie_au_menu_quitte_la_fautive() {
        let mut m = Memoire { ouverte: v("1").empreinte, ..Memoire::default() };
        let au_menu = Machine { courante: v("1"), precedente: Some(v("2")), ..Machine::default() };
        m.session_essayee(&v("2"), "a/1");
        assert_eq!(m.quittee_au_menu(&au_menu), None, "un seul échec n'accuse personne");
        m.session_essayee(&v("2"), "a/2");
        assert_eq!(m.quittee_au_menu(&au_menu), Some(v("2")));
        let fautive = Machine { courante: v("2"), precedente: Some(v("1")), ..Machine::default() };
        assert_eq!(m.quittee_au_menu(&fautive), None);
        m.quitter(v("2"));
        assert_eq!(m.quittee_au_menu(&au_menu), None, "une seule fois");
    }

    #[test]
    fn maj_s3_un_telechargement_rate_ne_retire_pas_la_version_prete() {
        let (deux, trois, autre) = (v("2027.01.2"), v("2027.01.3"), v("2027.01.9"));
        assert_eq!(pose(Some(&deux), Some(&deux), &trois), Pose::Inchangee);
        assert_eq!(pose(None, None, &trois), Pose::Inchangee);
        assert_eq!(pose(Some(&deux), Some(&trois), &trois), Pose::Voulue);
        assert_eq!(pose(Some(&deux), Some(&autre), &trois), Pose::Echangee);
        assert_eq!(pose(None, Some(&autre), &trois), Pose::Echangee);
    }

    fn machine(courante: &str, prete: Option<&str>, precedente: Option<&str>) -> Machine {
        Machine {
            canal: "stable".into(),
            courante: v(courante),
            prete: prete.map(v),
            precedente: precedente.map(v),
            proposee: None,
            retour_choisi: false,
            epinglee: false,
        }
    }

    #[test]
    fn maj_s3_version_cassee() {
        let mut m = Memoire::default();
        m.noter_prete(v("E"), 0);
        assert_eq!(m.constater(&machine("C", None, Some("E"))), Bilan::Refusee);
        assert_eq!(m.a_dire, Some(v("E")));
        let mut suite = machine("C", None, Some("E"));
        suite.proposee = Some(v("E"));
        assert_eq!(m.proposition(&suite), None, "la version fautive n'est plus proposée");
        suite.proposee = Some(v("F"));
        assert_eq!(m.proposition(&suite), Some(&v("F")));
        assert_eq!(m.constater(&suite), Bilan::Rien, "dit une seule fois");
    }

    #[test]
    fn une_coupure_a_l_extinction_n_accuse_personne() {
        let mut m = Memoire::default();
        m.noter_prete(v("D"), 0);
        assert_eq!(m.constater(&machine("C", None, Some("B"))), Bilan::Rien);
        assert!(m.refusees.is_empty() && m.attendue.is_none());
        m.noter_prete(v("D"), 0);
        assert_eq!(m.constater(&machine("D", None, Some("C"))), Bilan::Confirmee);
    }

    #[test]
    fn maj_s4_longue_attente() {
        let mut m = Memoire::default();
        m.noter_prete(v("D"), 1000);
        let semaines = |jours: i64| m.semaines(1000 + jours * JOUR);
        assert_eq!((semaines(6), semaines(7), semaines(20)), (0, 1, 2));
    }

    #[test]
    fn le_statut_de_bootc_se_lit() {
        let texte = r#"{"apiVersion":"org.containers.bootc/v1","status":{"staged":null,"rollbackQueued":false,
          "booted":{"image":{"image":{"image":"ghcr.io/x/abib:stable","transport":"registry"},"version":"2027.06.1","imageDigest":"sha256:a"},"cachedUpdate":{"version":"2027.06.2","imageDigest":"sha256:b"}},
          "rollback":{"image":{"version":"2027.05.9","imageDigest":"sha256:z"},"cachedUpdate":null}}}"#;
        let m = lire_statut(texte).unwrap();
        assert_eq!((m.courante.nom.as_str(), m.precedente.unwrap().nom.as_str()), ("2027.06.1", "2027.05.9"));
        assert_eq!((m.proposee.unwrap().empreinte.as_str(), m.canal.as_str()), ("sha256:b", "stable"));
        assert!(lire_statut("{}").is_none() && lire_statut("pas du json").is_none());
    }

    #[test]
    fn la_progression_et_les_erreurs() {
        let ligne = r#"{"type":"ProgressBytes","task":"pulling","bytes":50,"bytesTotal":200,"subtasks":[]}"#;
        assert_eq!(lire_progression(ligne), Some(("pulling".into(), 25)));
        assert_eq!(
            lire_progression(r#"{"type":"ProgressBytes","task":"x","bytes":0,"bytesTotal":0}"#).unwrap().1,
            0
        );
        // Mots relevés dans l'épreuve F1.
        let refus = "error: Upgrading: Preparing import: A signature was required, but no signature exists";
        assert_eq!(traduire(refus), "erreur-maj-signature");
        assert_eq!(traduire("dial tcp: lookup x: no such host"), "erreur-maj-reseau");
    }
}
