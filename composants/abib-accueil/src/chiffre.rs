// SPDX-License-Identifier: GPL-3.0-or-later
//! Le chiffrement après l'installation : changer la phrase, relier la puce TPM2, tout rendre illisible avant une vente.
//!
//! Lancé par `pkexec`, comme les comptes. La clé de secours n'est jamais retirée par un changement de phrase (CHI-009).
use std::io::{BufRead, BufReader, Read, Write};
use std::path::Path;
use std::process::Command;

use abib_disques::secours::cle_tapee;
use abib_disques::{phrase_courte, signe_perdu};
use serde::Deserialize;
use serde_json::{Value, json};

use crate::comptes::{
    JETON, ajouter_une_phrase, balayer, entete, nommer_la_place, partition, retirer_la_place, seul,
};
use crate::secours::outils::{deja_dit, faire, lancer, lancer_avec};
use crate::secours::{SANS_PUCE, ouvrir_luks};
use crate::{Issue, journal, rate};

/// Lisible par tous : les Réglages disent ainsi si la puce sert, sans demander un administrateur.
#[cfg(not(test))]
const MARQUE: &str = "/var/lib/abib/puce";
#[cfg(test)]
const MARQUE: &str = "/tmp/abib-puce-essai/puce";
/// Sans cette option, l'écran de démarrage ne demanderait que la phrase.
const OPTION: &str = "rd.luks.options=tpm2-device=auto";

#[derive(Deserialize)]
#[serde(tag = "acte", rename_all = "lowercase", deny_unknown_fields)]
enum Demande {
    Changer {
        phrase: String,
        neuve: String,
    },
    /// La puce rend la clé si le démarrage n'a pas changé et si le code est bon (CHI-007).
    Relier {
        phrase: String,
        code: String,
    },
    Delier,
    /// Définitif : plus rien n'ouvrira ce disque (CHI-010).
    Effacer {
        phrase: String,
    },
}

fn bonne(neuve: &str, phrase: &str) -> Issue<()> {
    if phrase_courte(neuve) || neuve == phrase {
        return Err("rate-phrase-neuve");
    }
    if signe_perdu(neuve).is_some() { Err("rate-phrase-signe") } else { Ok(()) }
}

/// Un code de puce : assez long pour ne pas se deviner. La puce se bloque après quelques essais.
fn bon_code(code: &str) -> Issue<()> {
    let sur = (6..=64).contains(&code.chars().count()) && signe_perdu(code).is_none();
    if sur { Ok(()) } else { Err("rate-code") }
}

/// « Key slot 3 unlocked. »
fn place_ouverte(dit: &str) -> Option<u32> {
    dit.lines().find_map(|l| l.strip_prefix("Key slot ")?.strip_suffix(" unlocked.")?.parse().ok())
}

fn trouver_la_place(partition: &str, phrase: &str) -> Issue<u32> {
    let mots = ["open", "--test-passphrase", "--verbose", SANS_PUCE, "--key-file", "-", partition];
    let dit = lancer(Command::new("/usr/sbin/cryptsetup"), &mots, phrase).map_err(deja_dit("rate-phrase"))?;
    place_ouverte(&dit).ok_or("rate-entete")
}

/// Ce que la personne a tapé, sous la forme qui ouvre, et si c'est la clé de secours. Telle quelle d'abord : une
/// phrase peut avoir les lettres d'une clé.
pub(crate) fn qui_ouvre(partition: &str, tape: &str) -> Issue<(String, bool)> {
    ouvrir_luks(partition, tape, None)?;
    let cle = cle_tapee(tape);
    if trouver_la_place(partition, tape).is_ok() {
        return Ok((tape.to_owned(), cle.as_deref() == Some(tape)));
    }
    cle.map(|c| (c, true)).ok_or("rate-phrase")
}

/// Le compte nommé sur cette place, et le numéro de son jeton.
fn jeton_de(entete: &Value, place: u32) -> Option<(String, String)> {
    let place = place.to_string();
    entete.get("tokens")?.as_object()?.iter().find_map(|(numero, j)| {
        let sienne = j.get("type")?.as_str()? == JETON
            && j.get("keyslots")?.as_array()?.iter().any(|p| p.as_str() == Some(&place));
        sienne.then(|| Some((numero.clone(), j.get("compte")?.as_str()?.to_owned())))?
    })
}

/// Le compte annoncé sur cette place, si elle n'a pas encore reçu son nom.
fn annoncee_a(entete: &Value, place: u32) -> Option<String> {
    if jeton_de(entete, place).is_some() {
        return None;
    }
    let place = place.to_string();
    entete.get("tokens")?.as_object()?.values().find_map(|j| {
        let sienne = j.get("type")?.as_str()? == JETON && j.get("neuve")?.as_str()? == place;
        sienne.then(|| Some(j.get("compte")?.as_str()?.to_owned()))?
    })
}

/// La neuve d'abord, essayée, puis l'ancienne part. Coupé au milieu, les deux ouvrent, et recommencer finit.
fn changer(partition: &str, phrase: &str, neuve: &str) -> Issue<Value> {
    bonne(neuve, phrase)?;
    // La clé de secours ouvre aussi. Elle ajoute une phrase, et reste.
    let (connue, secours) = qui_ouvre(partition, phrase)?;
    let avant = trouver_la_place(partition, &connue)?;
    let ici = entete(partition)?;
    let nom = if secours { None } else { jeton_de(&ici, avant).map(|(_, compte)| compte) };
    // La clé de secours, tapée comme phrase neuve, n'en est pas une : elle resterait seule.
    let deja =
        if secours || cle_tapee(neuve).is_some() { None } else { trouver_la_place(partition, neuve).ok() };
    // Coupée avant de recevoir son nom, la neuve n'a que son annonce : elle est à nous aussi, et le reçoit maintenant.
    let annoncee = deja.filter(|p| nom.is_some() && annoncee_a(&ici, *p) == nom);
    if let (Some(place), Some(compte)) = (annoncee, &nom) {
        nommer_la_place(partition, &place.to_string(), compte)?;
    }
    let deja = deja.filter(|p| annoncee.is_some() || jeton_de(&ici, *p).map(|(_, compte)| compte) == nom);
    if deja.is_none() {
        let place = ajouter_une_phrase(partition, &connue, neuve, nom.as_deref())?;
        if !trouver_la_place(partition, neuve).is_ok_and(|p| p.to_string() == place) {
            retirer_la_place(partition, &place)?;
            return Err("rate-phrase-neuve");
        }
        if let Some(compte) = &nom
            && let Err(cle) = nommer_la_place(partition, &place, compte)
        {
            // « L'ancienne marche toujours » doit être vrai, et la neuve ne doit pas rester.
            retirer_la_place(partition, &place)?;
            return Err(cle);
        }
    }
    if secours {
        return Ok(json!({ "fait": "ajoutee" }));
    }
    // L'ancienne garde son nom tant qu'elle ouvre : sinon, elle ne partirait plus avec le compte (CPT-013).
    retirer_la_place(partition, &avant.to_string())?;
    balayer(partition);
    if trouver_la_place(partition, &connue).is_ok() {
        return Err("rate-phrase-reste");
    }
    Ok(json!({ "fait": "changee" }))
}

fn inscrire(partition: &str, mots: &[&str], secrets: &[(&str, &str)]) -> Issue<()> {
    let mots = [mots, &[partition]].concat();
    let commande = Command::new("/usr/bin/systemd-cryptenroll");
    lancer_avec(commande, &mots, "", secrets).map(drop).map_err(deja_dit("rate-puce"))
}

/// `ostree` sait poser cette option sur les versions déjà là, pas la retirer. Sans place de puce, elle ne fait rien.
fn option_de_demarrage() -> Issue<()> {
    let mots = ["admin", "kargs", "edit-in-place", &format!("--append-if-missing={OPTION}")];
    faire(Command::new("/usr/bin/ostree"), &mots).map(drop).map_err(deja_dit("rate-demarrage"))
}

fn relier(partition: &str, phrase: &str, code: &str) -> Issue<Value> {
    bon_code(code)?;
    let (connue, _) = qui_ouvre(partition, phrase)?;
    // La marque d'abord : disque plein, rien n'a encore changé. Une puce reliée sans marque ne pourrait plus se délier.
    let marque = Path::new(MARQUE);
    let deja = marque.exists();
    abib_etat::ecrire(marque, b"reliee\n").map_err(rate("marque"))?;
    // Registre 7 : Secure Boot et ses clés. Un micrologiciel changé redemande la phrase (CHI-S4).
    // `--wipe-slot` retire la place de l'ancienne inscription, après la neuve. La phrase et la clé restent.
    let mots = ["--tpm2-device=auto", "--tpm2-with-pin=yes", "--tpm2-pcrs=7", "--wipe-slot=tpm2"];
    if let Err(cle) = inscrire(partition, &mots, &[("PASSWORD", &connue), ("NEWPIN", code)]) {
        if !deja {
            abib_etat::oter(marque);
        }
        return Err(cle);
    }
    #[expect(clippy::map_err_ignore, reason = "`ouvrir_luks` a déjà dit sa panne au journal")]
    let suite =
        ouvrir_luks(partition, phrase, None).map_err(|_| "rate-puce").and_then(|()| option_de_demarrage());
    if let Err(cle) = suite {
        // Reliée sans servir au démarrage, elle se dirait active à tort.
        if !deja {
            #[expect(
                clippy::let_underscore_must_use,
                reason = "la panne est au journal, et la première compte seule"
            )]
            let _ = delier(partition);
        }
        return Err(cle);
    }
    Ok(json!({ "fait": "reliee" }))
}

fn delier(partition: &str) -> Issue<Value> {
    inscrire(partition, &["--wipe-slot=tpm2"], &[])?;
    // Restée, la marque ferait dire aux Réglages que la puce sert encore. Recommencer ne risque rien.
    match std::fs::remove_file(MARQUE) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => return Err(rate("marque")(e)),
        _ => {}
    }
    Ok(json!({ "fait": "deliee" }))
}

/// Plus une seule place dans l'en-tête.
fn sans_cle(entete: &Value) -> bool {
    entete.get("keyslots").and_then(Value::as_object).is_some_and(serde_json::Map::is_empty)
}

/// Les deux copies de l'en-tête perdent toutes leurs places. Le système tourne encore, jusqu'à l'arrêt.
fn effacer(partition: &str, phrase: &str) -> Issue<Value> {
    ouvrir_luks(partition, phrase, None)?;
    faire(Command::new("/usr/bin/sync"), &[]).map_err(deja_dit("rate"))?;
    journal("effacement avant revente demandé");
    let mots = ["erase", "--batch-mode", partition];
    faire(Command::new("/usr/sbin/cryptsetup"), &mots).map_err(deja_dit("rate-effacement"))?;
    // CHI-S6 : on le vérifie, on ne le suppose pas.
    if !sans_cle(&entete(partition)?) || ouvrir_luks(partition, phrase, None).is_ok() {
        return Err("rate-effacement");
    }
    Ok(json!({ "fait": "efface" }))
}

fn agir(ligne: &str) -> Issue<Value> {
    std::env::var("PKEXEC_UID").map_err(rate("demandeur"))?;
    let partition = partition()?.ok_or("rate-sans-chiffre")?;
    let _verrou = seul()?;
    #[expect(clippy::map_err_ignore, reason = "le détail porterait un secret")]
    match serde_json::from_str::<Demande>(ligne).map_err(|_| "rate")? {
        Demande::Changer { phrase, neuve } => changer(&partition, &phrase, &neuve),
        Demande::Relier { phrase, code } => relier(&partition, &phrase, &code),
        Demande::Delier => delier(&partition),
        Demande::Effacer { phrase } => effacer(&partition, &phrase),
    }
}

pub(crate) fn repondre() {
    let mut ligne = String::new();
    let lue = BufReader::new(std::io::stdin().take(8192)).read_line(&mut ligne);
    let issue = lue.map_err(rate("demande")).and_then(|_| agir(&ligne));
    let reponse = issue.unwrap_or_else(|cle| json!({ "erreur": cle }));
    if let Err(e) = writeln!(std::io::stdout(), "{reponse}") {
        journal(&format!("réponse : {e}"));
    }
}

#[cfg(test)]
mod essais {
    use super::*;
    use crate::faux::{self, Coffre};

    #[test]
    fn chi_009_la_phrase_neuve_est_verifiee_avant_tout() {
        assert_eq!(bonne("lune sable foret mangue pont", "ancienne phrase"), Ok(()));
        assert_eq!(bonne("courte", "ancienne phrase"), Err("rate-phrase-neuve"));
        assert_eq!(bonne("la même phrase ici", "la même phrase ici"), Err("rate-phrase-neuve"));
        assert_eq!(bonne("forêt de baobabs là-bas", "x"), Err("rate-phrase-signe"));
    }

    #[test]
    fn la_place_ouverte_et_son_compte_se_lisent() {
        assert_eq!(place_ouverte("Key slot 3 unlocked.\nCommand successful.\n"), Some(3));
        assert_eq!(place_ouverte("No key available with this passphrase.\n"), None);
        let entete = json!({ "tokens": {
            "0": { "type": "systemd-tpm2", "keyslots": ["2"] },
            "4": { "type": JETON, "keyslots": ["3"], "compte": "awa" },
        }});
        assert_eq!(jeton_de(&entete, 3), Some(("4".into(), "awa".into())));
        assert_eq!(jeton_de(&entete, 2), None, "la place de la puce n'est à personne");
        assert_eq!(jeton_de(&json!({}), 0), None);
    }

    const CLE: &str = "cbde-fghi-jkln-rtuv-cbde-fghi-jkln-rtuv";
    /// Trente-deux lettres sans accent : cette phrase ressemble à une clé de secours.
    const LONGUE: &str = "papyrus vortex cupide colibri tuteur";

    fn coffre(phrase: &str) -> Coffre {
        Coffre {
            places: [(0, phrase.to_owned()), (1, CLE.to_owned())].into(),
            jetons: [(0, json!({ "type": JETON, "keyslots": ["0"], "compte": "awa" }))].into(),
            ..Coffre::default()
        }
    }

    fn phrases() -> Vec<String> {
        faux::voir().places.into_values().collect()
    }

    /// Un seul fichier de secret pour tout l'essai : ces gestes ne se croisent pas, comme sur la machine.
    #[test]
    fn chi_009_changer_garde_toujours_la_cle_de_secours() {
        for phrase in [LONGUE, "lune sable foret mangue pont"] {
            faux::poser(coffre(phrase));
            assert_eq!(changer("p", phrase, "une phrase toute neuve"), Ok(json!({ "fait": "changee" })));
            assert_eq!(phrases(), [CLE, "une phrase toute neuve"], "l'ancienne part, la clé reste");
            let entete = entete("p").unwrap();
            assert_eq!(jeton_de(&entete, 2).map(|j| j.1), Some("awa".into()), "la neuve porte le même nom");
        }
        // Tapée à la main, sans tirets et en capitales, la clé ajoute une phrase et ne retire rien.
        faux::poser(coffre(LONGUE));
        let tapee = CLE.replace('-', " ").to_uppercase();
        assert_eq!(changer("p", &tapee, "une phrase toute neuve"), Ok(json!({ "fait": "ajoutee" })));
        assert_eq!(phrases(), [LONGUE, CLE, "une phrase toute neuve"]);
        assert_eq!(changer("p", LONGUE, CLE), Err("rate-phrase-neuve"), "la clé n'est pas une phrase");
        assert_eq!(changer("p", "pas la bonne phrase", "encore une autre phrase"), Err("rate-phrase"));
        assert_eq!(phrases().len(), 3);
    }

    /// Un retrait qui rate se dit, ne perd pas le nom de l'ancienne, et recommencer finit sans rien ajouter.
    #[test]
    fn chi_009_l_ancienne_qui_reste_garde_son_nom_et_recommencer_finit() {
        for nommee in [true, false] {
            let mut c = Coffre { tenace: true, ..coffre(LONGUE) };
            if !nommee {
                c.jetons.clear();
            }
            faux::poser(c);
            let changer = || changer("p", LONGUE, "une phrase toute neuve");
            assert_eq!(changer(), Err("rate-phrase-reste"));
            let nom = jeton_de(&entete("p").unwrap(), 0).map(|j| j.1);
            assert_eq!(nom.as_deref(), nommee.then_some("awa"), "elle partira avec le compte");
            faux::poser(Coffre { tenace: false, ..faux::voir() });
            assert_eq!(changer(), Ok(json!({ "fait": "changee" })));
            assert_eq!(phrases(), [CLE, "une phrase toute neuve"]);
            assert_eq!(faux::voir().jetons.len(), usize::from(nommee));
        }
    }

    /// Coupé entre la phrase neuve et son nom : recommencer finit, et rien ne traîne.
    #[test]
    fn chi_009_coupe_avant_le_nom_recommencer_finit() {
        let mut c = coffre(LONGUE);
        c.places.insert(2, "une phrase toute neuve".into());
        let annonce = json!({ "type": JETON, "keyslots": [], "compte": "awa", "neuve": "2" });
        c.jetons.insert(1, annonce);
        faux::poser(c);
        assert_eq!(changer("p", LONGUE, "une phrase toute neuve"), Ok(json!({ "fait": "changee" })));
        assert_eq!(phrases(), [CLE, "une phrase toute neuve"]);
        assert_eq!(jeton_de(&entete("p").unwrap(), 2).map(|j| j.1), Some("awa".into()));
        assert_eq!(faux::voir().jetons.len(), 1);
    }

    #[test]
    fn chi_007_la_puce_demande_un_code_et_les_autres_cles_restent() {
        for tape in [LONGUE, CLE] {
            faux::poser(coffre(LONGUE));
            assert_eq!(relier("p", tape, "482193"), Ok(json!({ "fait": "reliee" })));
            assert_eq!(faux::voir().puce.as_deref(), Some("482193"), "la puce n'ouvre pas sans son code");
            assert_eq!(phrases(), [LONGUE, CLE]);
            assert!(Path::new(MARQUE).exists());
            // CHI-S4 : les mesures ont changé, la même phrase relie de nouveau.
            assert_eq!(relier("p", tape, "739105"), Ok(json!({ "fait": "reliee" })));
            assert_eq!(faux::voir().puce.as_deref(), Some("739105"));
            delier("p").unwrap();
            assert!(faux::voir().puce.is_none() && !Path::new(MARQUE).exists());
        }
    }

    /// CHI-S6 : après l'effacement, plus aucune phrase, clé ni puce. Un effacement qui n'a rien fait se dit.
    #[test]
    fn chi_s6_l_effacement_ne_laisse_aucune_cle() {
        faux::poser(Coffre { puce: Some("482193".into()), ..coffre(LONGUE) });
        assert_eq!(effacer("p", "pas la bonne phrase"), Err("rate-phrase"));
        assert_eq!(phrases().len(), 2, "sans la phrase, rien ne part");
        assert_eq!(effacer("p", LONGUE), Ok(json!({ "fait": "efface" })));
        assert!(phrases().is_empty() && faux::voir().puce.is_none());
        faux::poser(Coffre { sourd: true, ..coffre(LONGUE) });
        assert_eq!(effacer("p", LONGUE), Err("rate-effacement"));
    }

    #[test]
    fn chi_s6_une_seule_place_restante_est_un_echec() {
        assert!(sans_cle(&json!({ "keyslots": {} })));
        assert!(!sans_cle(&json!({ "keyslots": { "1": {} } })));
        assert!(!sans_cle(&json!({})), "un en-tête illisible ne prouve rien");
    }

    #[test]
    fn chi_007_un_code_court_est_refuse() {
        assert_eq!(bon_code("4821"), Err("rate-code"));
        assert_eq!(bon_code("482193"), Ok(()));
    }
}
