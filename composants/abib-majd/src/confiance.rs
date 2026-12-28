// SPDX-License-Identifier: GPL-3.0-or-later
//! À qui croire, et quelle version est la bonne (PUB-004, PUB-011, PUB-012, ADR-059). Ni disque, ni réseau.
//!
//! Deux textes signés. La liste de confiance nomme les clés de publication : deux clés racines la signent. L'état des
//! versions dit la dernière version de chaque canal : une clé de la liste le signe, au moins toutes les trois semaines.
use std::collections::{BTreeMap, BTreeSet};

use chrono::{DateTime, Utc};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

use crate::domaine::{JOUR, Machine, Version, plus_ancienne};

/// Une seule clé racine volée ne suffit pas.
const RACINES: usize = 2;
/// Six mois, en comptant les plus longs.
const VIE: i64 = 184 * JOUR;
const SILENCE: i64 = 21 * JOUR;

/// Deux racines et de la marge. Chaque signature lance OpenSSL : un serveur hostile en enverrait des milliers.
const SIGNATURES: usize = 16;

/// Cette clé a-t-elle signé ce texte ? Clé publique PEM, texte, signature. `Refus::Panne` si l'on n'a pas pu le savoir.
pub(crate) type Verifier<'a> = &'a dyn Fn(&str, &[u8], &[u8]) -> Result<bool, Refus>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Refus {
    Signature,
    /// Plus ancien que ce que l'on a déjà, ou le même numéro avec un autre texte.
    Recul(u64),
    Forme,
    Perimee,
    /// Le registre ne donne pas la version annoncée.
    Ecart,
    Retenue,
    /// Cette machine n'a pas pu vérifier ou écrire : disque plein, mémoire. Rien ne s'oublie, rien ne s'installe.
    Panne,
}

impl Refus {
    /// La clé du texte montré.
    pub(crate) fn cle(self) -> &'static str {
        match self {
            Self::Signature | Self::Forme => "erreur-maj-confiance",
            Self::Recul(_) | Self::Ecart => "erreur-maj-ecart",
            Self::Perimee => "erreur-maj-perimee",
            Self::Retenue => "erreur-maj-retenue",
            Self::Panne => "erreur-maj-inconnue",
        }
    }
}

/// Le texte tel qu'il a été signé, à l'octet près, et ses signatures en hexadécimal.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Enveloppe {
    pub(crate) texte: String,
    pub(crate) signatures: BTreeMap<String, String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub(crate) enum Role {
    /// Signe les images. Hors ligne, sur un support matériel (PUB-003).
    Image,
    /// Signe l'état des versions. Volée, elle ne fabrique aucune version.
    Etat,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Cle {
    pub(crate) nom: String,
    pub(crate) role: Role,
    pub(crate) pem: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Liste {
    genre: String,
    pub(crate) numero: u64,
    date: DateTime<Utc>,
    expire: DateTime<Utc>,
    pub(crate) cles: Vec<Cle>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Etat {
    genre: String,
    pub(crate) numero: u64,
    date: DateTime<Utc>,
    canaux: BTreeMap<String, Version>,
}

fn hexa(texte: &str) -> Option<Vec<u8>> {
    let chiffres: Option<Vec<u32>> = texte.chars().map(|c| c.to_digit(16)).collect();
    let (paires, reste) = chiffres.as_deref()?.as_chunks::<2>();
    if !reste.is_empty() {
        return None;
    }
    paires.iter().map(|[a, b]| u8::try_from(a * 16 + b).ok()).collect()
}

impl Enveloppe {
    /// Combien de ces clés ont signé. Une clé rangée sous deux noms ne compte qu'une fois.
    fn signataires<'a>(
        &self,
        cles: impl Iterator<Item = &'a str>,
        verifier: Verifier<'_>,
    ) -> Result<usize, Refus> {
        if self.signatures.len() > SIGNATURES {
            return Err(Refus::Forme);
        }
        let signatures: Vec<Vec<u8>> = self.signatures.values().filter_map(|s| hexa(s)).collect();
        let cles: BTreeSet<&str> = cles.map(str::trim).collect();
        let mut compte = 0;
        for cle in cles {
            for signature in &signatures {
                if verifier(cle, self.texte.as_bytes(), signature)? {
                    compte += 1;
                    break;
                }
            }
        }
        Ok(compte)
    }

    fn lire<T: DeserializeOwned>(&self) -> Result<T, Refus> {
        #[expect(
            clippy::map_err_ignore,
            reason = "un document mal formé est refusé, quelle que soit sa faute"
        )]
        serde_json::from_str(&self.texte).map_err(|_| Refus::Forme)
    }
}

/// Le même numéro n'a qu'un texte. Un numéro plus petit est un vieux texte que l'on nous rejoue.
fn avance(neuf: (u64, &Enveloppe), garde: Option<(u64, &Enveloppe)>) -> Result<(), Refus> {
    match garde {
        Some((n, e)) if neuf.0 < n || (neuf.0 == n && neuf.1.texte != e.texte) => Err(Refus::Recul(neuf.0)),
        _ => Ok(()),
    }
}

/// La liste, si deux racines l'ont signée et qu'elle ne recule pas. Périmée, elle se garde encore : elle révoque.
pub(crate) fn liste(
    neuve: &Enveloppe,
    racines: &[String],
    gardee: Option<(u64, &Enveloppe)>,
    verifier: Verifier<'_>,
) -> Result<Liste, Refus> {
    if neuve.signataires(racines.iter().map(String::as_str), verifier)? < RACINES {
        return Err(Refus::Signature);
    }
    let liste: Liste = neuve.lire()?;
    let vie = (liste.expire - liste.date).num_seconds();
    if liste.genre != "abib-confiance" || !(1..=VIE).contains(&vie) {
        return Err(Refus::Forme);
    }
    avance((liste.numero, neuve), gardee)?;
    Ok(liste)
}

impl Liste {
    fn de(&self, role: Role) -> impl Iterator<Item = &Cle> {
        self.cles.iter().filter(move |c| c.role == role)
    }

    /// Les clés qui signent les images aujourd'hui. Aucune si la liste est périmée : tout est alors refusé.
    pub(crate) fn images(&self, maintenant: i64) -> Vec<&Cle> {
        if self.perimee(maintenant) { Vec::new() } else { self.de(Role::Image).collect() }
    }

    pub(crate) fn perimee(&self, maintenant: i64) -> bool {
        maintenant >= self.expire.timestamp()
    }

    /// L'horloge d'une machine à la pile vide retarde. Un texte signé donne une date au plus tôt.
    pub(crate) fn date(&self) -> i64 {
        self.date.timestamp()
    }

    pub(crate) fn etat(
        &self,
        neuf: &Enveloppe,
        garde: Option<(u64, &Enveloppe)>,
        verifier: Verifier<'_>,
    ) -> Result<Etat, Refus> {
        if neuf.signataires(self.de(Role::Etat).map(|c| c.pem.as_str()), verifier)? == 0 {
            return Err(Refus::Signature);
        }
        let etat: Etat = neuf.lire()?;
        if etat.genre != "abib-versions" {
            return Err(Refus::Forme);
        }
        avance((etat.numero, neuf), garde)?;
        Ok(etat)
    }
}

impl Etat {
    pub(crate) fn date(&self) -> i64 {
        self.date.timestamp()
    }

    /// La version proposée est-elle celle que l'on annonce ? Une bonne signature ne suffit pas : une ancienne en a une.
    pub(crate) fn admettre(&self, machine: &Machine) -> Result<(), Refus> {
        let annoncee = self.canaux.get(&machine.canal);
        // L'empreinte et le nom : un nom échangé tromperait la personne et la comparaison d'âge.
        let tient = |v: &Version| annoncee.is_some_and(|a| a == v);
        // PUB-S2 : même annoncée, une version plus ancienne que la nôtre ne se prend pas. Revenir se choisit ici.
        let recule = |v: &Version| plus_ancienne(&v.nom, &machine.courante.nom);
        match &machine.proposee {
            Some(v) if v.empreinte != machine.courante.empreinte => {
                if tient(v) && recule(v) == Some(false) {
                    Ok(())
                } else {
                    Err(Refus::Ecart)
                }
            }
            _ => {
                // Le registre dit « rien de neuf » alors qu'une version plus récente est annoncée.
                let prete = machine.prete.as_ref().is_some_and(tient);
                // Un canal que l'état ne nomme pas, ou un nom illisible : on ne sait pas si l'on est à jour.
                let a_jour = |a: &Version| {
                    a.empreinte == machine.courante.empreinte
                        || plus_ancienne(&machine.courante.nom, &a.nom) == Some(false)
                };
                let cachee = !annoncee.is_some_and(a_jour);
                if cachee && !prete { Err(Refus::Ecart) } else { Ok(()) }
            }
        }
    }
}

/// PUB-S4. Sans réseau, le silence est normal.
pub(crate) fn retenue(frais: i64, maintenant: i64, reseau: bool) -> bool {
    reseau && maintenant - frais >= SILENCE
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::indexing_slicing, reason = "essai")]
mod essais {
    use super::*;

    /// Une fausse signature : le nom de la clé et la longueur du texte. La vraie est essayée dans `gardien`.
    fn faux(cle: &str, texte: &[u8], signature: &[u8]) -> Result<bool, Refus> {
        Ok(signature == [cle.as_bytes(), &[u8::try_from(texte.len() % 251).unwrap()]].concat())
    }

    fn signer(texte: String, cles: &[&str]) -> Enveloppe {
        let longueur = u8::try_from(texte.len() % 251).unwrap();
        let signe = |c: &&str| {
            let octets = [c.as_bytes(), &[longueur]].concat();
            ((*c).to_owned(), octets.iter().map(|o| format!("{o:02x}")).collect())
        };
        Enveloppe { signatures: cles.iter().map(signe).collect(), texte }
    }

    fn texte_liste(numero: u64, expire: &str, image: &str) -> String {
        format!(
            r#"{{"genre":"abib-confiance","numero":{numero},"date":"2027-01-01T00:00:00Z","expire":"{expire}",
            "cles":[{{"nom":"stable","role":"image","pem":"{image}"}},{{"nom":"etat","role":"etat","pem":"E"}}]}}"#
        )
    }

    fn etat(numero: u64, nom: &str) -> Enveloppe {
        signer(
            format!(
                r#"{{"genre":"abib-versions","numero":{numero},"date":"2027-02-01T00:00:00Z",
                "canaux":{{"stable":{{"nom":"{nom}","empreinte":"sha256:{nom}"}}}}}}"#
            ),
            &["E"],
        )
    }

    fn v(nom: &str) -> Version {
        Version { nom: nom.into(), empreinte: format!("sha256:{nom}") }
    }

    fn machine(courante: &str, proposee: &str) -> Machine {
        Machine {
            canal: "stable".into(),
            courante: v(courante),
            proposee: Some(v(proposee)),
            ..Machine::default()
        }
    }

    const JUIN: &str = "2027-06-30T00:00:00Z";

    #[test]
    fn pub_004_il_faut_deux_racines_et_six_mois_au_plus() {
        let racines = ["A", "B", "B "].map(str::to_owned);
        let lire = |e: &Enveloppe| liste(e, &racines, None, &faux).map(|l| l.numero);
        assert_eq!(lire(&signer(texte_liste(1, JUIN, "I"), &["A", "B"])), Ok(1));
        assert_eq!(lire(&signer(texte_liste(1, JUIN, "I"), &["B"])), Err(Refus::Signature));
        assert_eq!(lire(&signer(texte_liste(1, JUIN, "I"), &["B", "X"])), Err(Refus::Signature));
        let long = signer(texte_liste(1, "2027-08-01T00:00:00Z", "I"), &["A", "B"]);
        assert_eq!(lire(&long), Err(Refus::Forme));
        // Un état bien signé par les racines n'est pas une liste.
        assert_eq!(lire(&signer(etat(1, "x").texte, &["A", "B"])), Err(Refus::Forme));
    }

    #[test]
    fn pub_011_la_liste_ne_recule_pas_et_perime() {
        let racines = ["A", "B"].map(str::to_owned);
        let deux = signer(texte_liste(2, JUIN, "I"), &["A", "B"]);
        let lire = |e: &Enveloppe| liste(e, &racines, Some((2, &deux)), &faux).map(|l| l.numero);
        assert_eq!(lire(&signer(texte_liste(1, JUIN, "I"), &["A", "B"])), Err(Refus::Recul(1)));
        assert_eq!(lire(&signer(texte_liste(2, JUIN, "J"), &["A", "B"])), Err(Refus::Recul(2)));
        assert_eq!((lire(&deux), lire(&signer(texte_liste(3, JUIN, "J"), &["A", "B"]))), (Ok(2), Ok(3)));
        let l = liste(&deux, &racines, None, &faux).unwrap();
        let fin = l.date() + 180 * JOUR;
        assert_eq!((l.images(fin - 1).len(), l.images(fin).len()), (1, 0));
    }

    #[test]
    fn pub_s2_une_ancienne_version_bien_signee_est_refusee() {
        let racines = ["A", "B"].map(str::to_owned);
        let l = liste(&signer(texte_liste(1, JUIN, "I"), &["A", "B"]), &racines, None, &faux).unwrap();
        let e = l.etat(&etat(7, "2027.02.10"), None, &faux).unwrap();
        assert_eq!(e.admettre(&machine("2027.02.9", "2027.02.10")), Ok(()));
        assert_eq!(e.admettre(&machine("2027.02.9", "2027.02.8")), Err(Refus::Ecart));
        assert_eq!(e.admettre(&machine("2027.02.10", "2027.02.10")), Ok(()));
        // Annoncée mais cachée, ou annoncée mais plus ancienne que la nôtre.
        assert_eq!(e.admettre(&machine("2027.02.9", "2027.02.9")), Err(Refus::Ecart));
        assert_eq!(e.admettre(&machine("2027.03.1", "2027.02.10")), Err(Refus::Ecart));
        // Un nom vide, sans nombres, trop grand ou échangé ne se compare pas : refus.
        for nom in ["", "neuve", "2027.02.99999999999", "2027.02.11"] {
            let mut m = machine("2027.02.9", "2027.02.10");
            m.proposee.as_mut().unwrap().nom = nom.into();
            assert_eq!(e.admettre(&m), Err(Refus::Ecart), "{nom}");
            let l = l.etat(&etat(8, nom), None, &faux).unwrap();
            assert!(nom == "2027.02.11" || l.admettre(&machine("2027.02.9", nom)).is_err(), "{nom}");
        }
        let inconnu = Machine { canal: "pionnier".into(), ..machine("2027.02.10", "2027.02.10") };
        assert_eq!(
            e.admettre(&inconnu),
            Err(Refus::Ecart),
            "« à jour » sans avoir trouvé son canal serait faux"
        );
        let ancien = etat(6, "2027.02.9");
        assert_eq!(l.etat(&ancien, Some((7, &etat(7, "2027.02.10"))), &faux), Err(Refus::Recul(6)));
        assert_eq!(l.etat(&signer(ancien.texte, &["I"]), None, &faux), Err(Refus::Signature));
    }

    #[test]
    fn pub_s4_vingt_et_un_jours_de_silence() {
        assert!(!retenue(0, 21 * JOUR - 1, true) && retenue(0, 21 * JOUR, true));
        assert!(!retenue(0, 90 * JOUR, false), "sans réseau, personne ne retient rien");
    }

    #[test]
    fn l_hexadecimal_se_lit_ou_se_refuse() {
        assert_eq!(hexa("00fF10"), Some(vec![0, 255, 16]));
        assert!(hexa("0").is_none() && hexa("zz").is_none());
    }
}
