// SPDX-License-Identifier: GPL-3.0-or-later
//! Les autres comptes : en ajouter un, en retirer un (CPT-002, CPT-010, CPT-013).
//!
//! Lancé par `pkexec` : polkit a demandé un administrateur avant la première ligne. Une demande sur l'entrée standard,
//! une réponse sur la sortie, puis fin. Aucun service ne reste ouvert.
use std::fs::{DirBuilder, File, OpenOptions, read_to_string, remove_dir_all};
use std::io::{BufRead, BufReader, Read, Write};
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use abib_disques::signe_perdu;
use serde::Deserialize;
use serde_json::{Value, json};

use crate::chiffre::qui_ouvre;
use crate::domaine::{self, Refus, comptes, personne, qui};
use crate::secours::outils::{faire, lancer};
use crate::secours::ouvrir_luks;
use crate::{Issue, PASSWD, defaire, effacer_marque, inscrire, journal, rate};

const EN_COURS: &str = "/var/lib/abib/compte-en-cours";
/// En mémoire : une phrase de disque ne touche jamais le disque.
#[cfg(not(test))]
fn secrets() -> PathBuf {
    "/run/abib-comptes".into()
}
#[cfg(test)]
fn secrets() -> PathBuf {
    std::env::temp_dir().join(format!("abib-comptes-{:?}", std::thread::current().id()))
}
const VERROU: &str = "/run/abib-comptes.verrou";
pub(crate) const JETON: &str = "abib-compte";

#[derive(Deserialize)]
#[serde(tag = "acte", rename_all = "lowercase")]
enum Demande {
    Creer {
        nom: String,
        passe: String,
        /// Celle que la personne présente connaît, puis celle du nouveau compte. Vides : pas de phrase à part.
        #[serde(default)]
        phrase: String,
        #[serde(default)]
        neuve: String,
    },
    Peser {
        compte: String,
    },
    Supprimer {
        compte: String,
        garder: bool,
    },
}

/// Le compte visé existe, c'est une personne, et ce n'est pas celle qui demande.
fn vise(connus: &[(String, u32)], compte: &str, demandeur: u32) -> Issue<u32> {
    match connus.iter().find(|(nom, n)| nom == compte && personne(*n)) {
        Some((_, n)) if *n == demandeur => Err("compte-soi"),
        Some((_, n)) => Ok(*n),
        None => Err("compte-inconnu"),
    }
}

fn connus() -> Issue<Vec<(String, u32)>> {
    read_to_string(PASSWD).map(|t| comptes(&t)).map_err(rate("comptes"))
}

/// La partition chiffrée sous le système. `None` : le disque n'est pas chiffré.
pub(crate) fn partition() -> Option<String> {
    let source = faire(Command::new("/usr/bin/findmnt"), &["-no", "SOURCE", "/sysroot"]).ok()?;
    let source = source.trim().split('[').next()?.to_owned();
    let mots = ["--inverse", "--noheadings", "--raw", "--output", "PATH,FSTYPE", &source];
    let arbre = faire(Command::new("/usr/bin/lsblk"), &mots).ok()?;
    arbre.lines().find_map(|l| l.strip_suffix(" crypto_LUKS")).map(str::to_owned)
}

pub(crate) fn entete(partition: &str) -> Issue<Value> {
    let lu = faire(Command::new("/usr/sbin/cryptsetup"), &["luksDump", "--dump-json-metadata", partition]);
    serde_json::from_str(&lu.map_err(|_| "rate-entete")?).map_err(rate("en-tête"))
}

/// La première place libre. LUKS2 en a trente-deux.
pub(crate) fn place_libre(entete: &Value) -> Option<u32> {
    let prises = entete.get("keyslots")?.as_object()?;
    (0..32).find(|n| !prises.contains_key(&n.to_string()))
}

/// Les places de ce compte, et de lui seul. La dernière clé du disque ne part jamais : plus rien ne l'ouvrirait.
fn places_de(entete: &Value, compte: &str) -> Issue<Vec<String>> {
    let texte = |j: &Value, cle: &str| j.get(cle).and_then(Value::as_str).map(str::to_owned);
    let est_a_lui = |j: &&Value| {
        texte(j, "type").as_deref() == Some(JETON) && texte(j, "compte").as_deref() == Some(compte)
    };
    let jetons = entete.get("tokens").and_then(Value::as_object);
    let jetons: Vec<&Value> = jetons.into_iter().flat_map(serde_json::Map::values).collect();
    let nommees = |j: &&Value| -> Vec<String> {
        let places = j.get("keyslots").and_then(Value::as_array).into_iter().flatten();
        places.filter_map(|p| p.as_str().map(str::to_owned)).collect()
    };
    let mut places: Vec<String> = jetons.iter().filter(|j| est_a_lui(j)).flat_map(nommees).collect();
    // Coupée entre la phrase et son nom : l'annonce dit à qui elle est, si personne d'autre ne la nomme.
    let annoncees = jetons.iter().filter(|j| est_a_lui(j)).filter_map(|j| texte(j, "neuve"));
    let prise = |p: &String| entete.get("keyslots").is_some_and(|k| k.get(p).is_some());
    let orphelines: Vec<String> =
        annoncees.filter(|p| prise(p) && !jetons.iter().any(|j| nommees(j).contains(p))).collect();
    places.extend(orphelines);
    let toutes = entete.get("keyslots").and_then(Value::as_object).map_or(0, serde_json::Map::len);
    if !places.is_empty() && toutes <= places.len() { Err("rate-derniere-cle") } else { Ok(places) }
}

pub(crate) struct Secrets(PathBuf);

impl Secrets {
    fn poser(phrase: &str) -> Issue<Self> {
        let _ = remove_dir_all(secrets());
        DirBuilder::new().mode(0o700).create(secrets()).map_err(rate("dossier en mémoire"))?;
        let moi = Self(secrets().join("neuve"));
        let ouvert = OpenOptions::new().write(true).create_new(true).mode(0o600).open(&moi.0);
        ouvert.and_then(|mut f| f.write_all(phrase.as_bytes())).map_err(rate("dossier en mémoire"))?;
        Ok(moi)
    }
}

impl Drop for Secrets {
    fn drop(&mut self) {
        let _ = remove_dir_all(secrets());
    }
}

/// Les jetons de comptes qui ne nomment plus aucune place prise : l'en-tête n'en tient que trente-deux, et chaque
/// compte passé en laissait un.
fn perimes(entete: &Value) -> Vec<String> {
    let prise = |p: &Value| {
        let Some(p) = p.as_str() else { return false };
        entete.get("keyslots").is_some_and(|k| k.get(p).is_some())
    };
    let jetons = entete.get("tokens").and_then(Value::as_object).into_iter().flatten();
    let morts = jetons.filter(|(_, j)| {
        let nommees = j.get("keyslots").and_then(Value::as_array).into_iter().flatten();
        j.get("type").and_then(Value::as_str) == Some(JETON) && !nommees.chain(j.get("neuve")).any(prise)
    });
    morts.map(|(numero, _)| numero.clone()).collect()
}

/// Un jeton de trop n'ouvre rien : le garder ne fait échouer aucun geste.
pub(crate) fn balayer(partition: &str) {
    let morts = entete(partition).map(|e| perimes(&e)).unwrap_or_default();
    for numero in morts {
        let mots = ["token", "remove", "--token-id", &numero, partition];
        let _ = faire(Command::new("/usr/sbin/cryptsetup"), &mots);
    }
}

/// Les annonces qui visent cette place.
fn annonces(entete: &Value, place: &str) -> Vec<String> {
    let jetons = entete.get("tokens").and_then(Value::as_object).into_iter().flatten();
    let siennes = jetons.filter(|(_, j)| {
        j.get("type").and_then(Value::as_str) == Some(JETON)
            && j.get("neuve").and_then(Value::as_str) == Some(place)
    });
    siennes.map(|(numero, _)| numero.clone()).collect()
}

fn oublier_les_annonces(partition: &str, entete: &Value, place: &str) -> Issue<()> {
    for numero in annonces(entete, place) {
        let mots = ["token", "remove", "--token-id", &numero, partition];
        faire(Command::new("/usr/sbin/cryptsetup"), &mots).map_err(|_| "rate-phrase-reste")?;
    }
    Ok(())
}

fn poser_un_jeton(partition: &str, jeton: &Value) -> Issue<()> {
    let mots = ["token", "import", "--json-file", "-", partition];
    let issue = lancer(Command::new("/usr/sbin/cryptsetup"), &mots, &jeton.to_string());
    issue.map(drop).map_err(|_| "rate-phrase-neuve")
}

/// Une phrase de plus dans l'en-tête, à côté des autres. Rend sa place. Son propriétaire est annoncé avant : coupée
/// au milieu, elle part quand même avec le compte (CPT-013).
pub(crate) fn ajouter_une_phrase(
    partition: &str,
    phrase: &str,
    neuve: &str,
    compte: Option<&str>,
) -> Issue<String> {
    balayer(partition);
    let entete = entete(partition)?;
    let place = place_libre(&entete).ok_or("rate-places")?.to_string();
    // Une vieille annonce donnerait cette place à quelqu'un d'autre.
    oublier_les_annonces(partition, &entete, &place)?;
    if let Some(compte) = compte {
        let annonce = json!({ "type": JETON, "keyslots": [], "compte": compte, "neuve": place });
        poser_un_jeton(partition, &annonce)?;
    }
    let secrets = Secrets::poser(neuve)?;
    let fichier = secrets.0.to_string_lossy();
    let force = ["luksAddKey", "--batch-mode", "--pbkdf", "argon2id", "--pbkdf-memory", "524288"];
    let mut ajout = force.to_vec();
    ajout.extend(["--key-slot", &place, "--key-file", "-", partition, &fichier]);
    if lancer(Command::new("/usr/sbin/cryptsetup"), &ajout, phrase).is_err() {
        // L'annonce de cette place ne sert plus.
        balayer(partition);
        return Err("rate-phrase");
    }
    Ok(place)
}

/// Le jeton de l'en-tête qui dit à qui est cette place.
pub(crate) fn nommer_la_place(partition: &str, place: &str, compte: &str) -> Issue<()> {
    poser_un_jeton(partition, &json!({ "type": JETON, "keyslots": [place], "compte": compte }))?;
    // Nommée, elle n'a plus besoin d'être annoncée. Une annonce restée ne change rien : la place a son nom.
    let _ = entete(partition).and_then(|e| oublier_les_annonces(partition, &e, place));
    Ok(())
}

/// Cette place n'ouvre plus rien. L'en-tête relu le dit, pas la réponse du programme.
pub(crate) fn retirer_la_place(partition: &str, place: &str) -> Issue<()> {
    let mots = ["luksKillSlot", "--batch-mode", partition, place];
    let _ = faire(Command::new("/usr/sbin/cryptsetup"), &mots);
    let reste = entete(partition).map(|e| e.get("keyslots").is_none_or(|k| k.get(place).is_some()));
    if reste == Ok(false) { Ok(()) } else { Err("rate-phrase-reste") }
}

/// Toutes les phrases de ce compte, puis les jetons qui portaient son nom.
fn retirer_les_phrases(partition: &str, places: &[String]) -> Issue<()> {
    for place in places {
        retirer_la_place(partition, place)?;
    }
    balayer(partition);
    Ok(())
}

/// Une phrase part avec son compte (CPT-013). Celles d'un compte que ce système n'a pas ouvriraient le disque pour
/// personne. `presents` se lit dans `passwd` : illisible, l'appelant ne vient pas ici.
pub(crate) fn retirer_les_absents(partition: &str, presents: &[(String, u32)]) -> Issue<()> {
    let entete = entete(partition)?;
    let jetons = entete.get("tokens").and_then(Value::as_object).into_iter().flat_map(|t| t.values());
    let mut absents: Vec<&str> = jetons
        .filter(|j| j.get("type").and_then(Value::as_str) == Some(JETON))
        .filter_map(|j| j.get("compte")?.as_str())
        .filter(|compte| !presents.iter().any(|(nom, _)| nom == compte))
        .collect();
    absents.sort_unstable();
    absents.dedup();
    for compte in absents {
        retirer_les_phrases(partition, &places_de(&self::entete(partition)?, compte)?)?;
        journal("phrase d'un compte absent retirée du disque");
    }
    Ok(())
}

/// Un seul geste à la fois sur les comptes et sur l'en-tête : deux demandes prendraient la même place.
pub(crate) fn seul() -> Issue<File> {
    let verrou = OpenOptions::new().create(true).truncate(false).write(true).mode(0o600).open(VERROU);
    verrou.and_then(|f| f.lock().map(|()| f)).map_err(rate("verrou"))
}

/// Une phrase de disque à cette personne. Un jeton dans l'en-tête dit à qui elle est : il suit le disque, pas `/var`.
fn donner_une_phrase(partition: &str, compte: &str, phrase: &str, neuve: &str) -> Issue<()> {
    let place = ajouter_une_phrase(partition, phrase, neuve, Some(compte))?;
    if nommer_la_place(partition, &place, compte).is_err() {
        // Sans son nom, cette phrase ne pourrait plus être retirée avec le compte.
        let _ = retirer_les_phrases(partition, &[place]);
        return Err("rate-phrase-neuve");
    }
    Ok(())
}

fn creer(nom: &str, passe: &str, phrase: &str, neuve: &str) -> Issue<Value> {
    qui(nom, passe).map_err(Refus::cle)?;
    // Une création coupée a pu laisser sa phrase : elle part avec le compte inachevé.
    if let (Ok(inacheve), Some(p)) = (std::fs::read_to_string(EN_COURS), crate::comptes::partition()) {
        retirer_les_phrases(&p, &places_de(&entete(&p)?, domaine::inacheve(&inacheve).nom)?)?;
    }
    defaire(EN_COURS)?;
    if let Some(p) = crate::comptes::partition()
        && let Err(cle) = retirer_les_absents(&p, &connus()?)
    {
        journal(&format!("phrases des comptes absents : {cle}"));
    }
    let partition = if neuve.is_empty() { None } else { Some(partition().ok_or("rate-sans-chiffre")?) };
    if let Some(p) = &partition {
        if neuve.chars().count() < 12 || neuve == phrase {
            return Err("rate-phrase-neuve");
        }
        if signe_perdu(neuve).is_some() {
            return Err("rate-phrase-signe");
        }
        ouvrir_luks(p, phrase, None)?;
    }
    let compte = inscrire(nom, passe, false, connus()?, EN_COURS)?;
    if let Some(p) = &partition
        && let Err(cle) =
            qui_ouvre(p, phrase).and_then(|(connue, _)| donner_une_phrase(p, &compte, &connue, neuve))
    {
        // Entier ou pas du tout.
        defaire(EN_COURS)?;
        return Err(cle);
    }
    faire(Command::new("/usr/bin/sync"), &[]).map_err(|_| "rate")?;
    effacer_marque(EN_COURS).map_err(rate("marque"))?;
    Ok(json!({ "compte": compte }))
}

fn dossier(compte: &str) -> PathBuf {
    Path::new("/var/home").join(compte)
}

fn peser(compte: &str) -> Issue<u64> {
    let ici = dossier(compte);
    let mots = ["--summarize", "--block-size=1", "--one-file-system", "--", &*ici.to_string_lossy()];
    let lu = faire(Command::new("/usr/bin/du"), &mots).map_err(|_| "rate")?;
    lu.split_whitespace().next().and_then(|n| n.parse().ok()).ok_or("rate")
}

/// L'archive chez la personne qui demande, relue en entier avant que quoi que ce soit parte (CPT-S5).
fn archiver(compte: &str, demandeur: &str) -> Issue<PathBuf> {
    let jour = faire(Command::new("/usr/bin/date"), &["+%F"]).map_err(|_| "rate")?;
    let base = format!("{compte} {}", jour.trim());
    let chez = dossier(demandeur);
    let suite = (2..100).map(|n| format!("{base} ({n}).tar.gz"));
    let noms = std::iter::once(format!("{base}.tar.gz")).chain(suite).map(|n| chez.join(n));
    let libre = noms.into_iter().find(|p| p.symlink_metadata().is_err()).ok_or("rate-archive")?;
    let place = rustix::fs::statvfs(&chez).map_err(rate("place"))?;
    // Au pire, rien ne se compresse. Un gigaoctet reste toujours au système.
    if place.f_bavail.saturating_mul(place.f_frsize) < peser(compte)?.saturating_add(1 << 30) {
        return Err("rate-place");
    }
    let neuf = OpenOptions::new().write(true).create_new(true).mode(0o600).open(&libre);
    let sortie = neuf.map_err(rate("archive"))?;
    let faite = remplir(compte, &sortie).and_then(|()| relire(compte, &libre)).and_then(|()| {
        let a_qui = [&*format!("--reference={}", chez.display()), "--", &*libre.to_string_lossy()];
        faire(Command::new("/usr/bin/chown"), &a_qui).map(drop).map_err(|_| "rate-archive")
    });
    if let Err(cle) = faite {
        let _ = std::fs::remove_file(&libre);
        return Err(cle);
    }
    Ok(libre)
}

fn tar(mots: &[&str], sortie: Stdio) -> Issue<()> {
    let issue = Command::new("/usr/bin/tar")
        .args(mots)
        .env_clear()
        .env("LC_ALL", "C.UTF-8")
        .env("PATH", "/usr/bin")
        .stdin(Stdio::null())
        .stdout(sortie)
        .status();
    if issue.map_err(rate("tar"))?.success() { Ok(()) } else { Err("rate-archive") }
}

fn remplir(compte: &str, sortie: &File) -> Issue<()> {
    let copie = sortie.try_clone().map_err(rate("archive"))?;
    let mots = ["--create", "--gzip", "--acls", "--one-file-system", "--directory=/var/home", "--", compte];
    tar(&mots, copie.into())?;
    sortie.sync_all().map_err(rate("archive"))
}

/// tar relit l'archive et compare chaque fichier à l'original.
fn relire(compte: &str, archive: &Path) -> Issue<()> {
    let fichier = format!("--file={}", archive.display());
    let mots = ["--compare", "--gzip", "--force-local", &fichier, "--directory=/var/home", "--", compte];
    tar(&mots, Stdio::null())
}

fn supprimer(compte: &str, garder: bool, demandeur: u32) -> Issue<Value> {
    let connus = connus()?;
    let numero = vise(&connus, compte, demandeur)?;
    let moi = connus.iter().find(|(_, n)| *n == demandeur).map(|(nom, _)| nom.clone()).ok_or("rate")?;
    // Une session ouverte écrit encore : l'archive serait fausse et des fichiers resteraient.
    if faire(Command::new("/usr/bin/pgrep"), &["--uid", &numero.to_string()]).is_ok() {
        return Err("compte-ouvert");
    }
    let partition = partition();
    let places = partition.as_deref().map_or(Ok(Vec::new()), |p| places_de(&entete(p)?, compte))?;
    let archive = garder.then(|| archiver(compte, &moi)).transpose()?;
    // La phrase d'abord : si elle ne part pas, rien d'autre ne part.
    retirer_les_phrases(partition.as_deref().unwrap_or_default(), &places)?;
    faire(Command::new("/usr/sbin/userdel"), &["--remove", "--", compte]).map_err(|_| "rate-userdel")?;
    let archive = archive.map(|p| p.file_name().unwrap_or_default().to_string_lossy().into_owned());
    Ok(json!({ "archive": archive }))
}

fn agir(ligne: &str) -> Issue<Value> {
    // `pkexec` pose le numéro de la personne qui demande. Sans lui, ce programme n'a pas été lancé comme prévu.
    let numero = std::env::var("PKEXEC_UID").ok().and_then(|n| n.parse::<u32>().ok());
    let demandeur = numero.filter(|n| personne(*n)).ok_or("rate")?;
    let _verrou = seul()?;
    // Une demande illisible n'est pas répétée au journal : elle peut porter le secret de quelqu'un.
    match serde_json::from_str::<Demande>(ligne).map_err(|_| "rate")? {
        Demande::Creer { nom, passe, phrase, neuve } => creer(&nom, &passe, &phrase, &neuve),
        Demande::Peser { compte } => {
            vise(&connus()?, &compte, demandeur)?;
            peser(&compte).map(|octets| json!({ "octets": octets }))
        }
        Demande::Supprimer { compte, garder } => supprimer(&compte, garder, demandeur),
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

    fn disque() -> Value {
        json!({
            "keyslots": { "0": {}, "1": {}, "2": {} },
            "tokens": {
                "0": { "type": "systemd-fido2", "keyslots": ["1"] },
                "1": { "type": JETON, "keyslots": ["2"], "compte": "moussa" },
            },
        })
    }

    #[test]
    fn cpt_s6_seule_la_phrase_du_compte_part() {
        assert_eq!(places_de(&disque(), "moussa"), Ok(vec!["2".to_owned()]));
        assert_eq!(places_de(&disque(), "awa"), Ok(vec![]), "la clé du propriétaire n'a pas de jeton");
        assert_eq!(place_libre(&disque()), Some(3));
    }

    /// La nouvelle phrase est posée, puis la machine s'éteint avant qu'elle ait son nom.
    #[test]
    fn cpt_s6_une_phrase_coupee_avant_son_nom_part_aussi() {
        let mut d = disque();
        d["keyslots"]["3"] = json!({});
        d["tokens"]["2"] = json!({ "type": JETON, "keyslots": [], "compte": "moussa", "neuve": "3" });
        assert_eq!(places_de(&d, "moussa"), Ok(vec!["2".to_owned(), "3".to_owned()]));
        assert_eq!(annonces(&d, "3"), ["2"]);
        // Coupée avant la phrase elle-même : la place est vide, rien à retirer.
        d["keyslots"].as_object_mut().unwrap().remove("3");
        assert_eq!(places_de(&d, "moussa"), Ok(vec!["2".to_owned()]));
        // Une annonce périmée ne retire jamais la clé d'un autre.
        d["tokens"]["2"]["neuve"] = json!("1");
        assert_eq!(places_de(&d, "moussa"), Ok(vec!["2".to_owned()]));
    }

    /// Un compte par semaine ne remplit pas l'en-tête, et une phrase sans compte ne reste pas.
    #[test]
    fn cpt_013_aucune_trace_d_un_compte_parti() {
        use crate::faux::{self, Coffre};
        let coffre = Coffre { places: [(0, "phrase d'awa".to_owned())].into(), ..Coffre::default() };
        faux::poser(coffre.clone());
        for _ in 0..40 {
            let e = |e: &str| format!("une phrase {e}");
            donner_une_phrase("p", "moussa", "phrase d'awa", &e("de moussa")).unwrap();
            donner_une_phrase("p", "fatou", "phrase d'awa", &e("de fatou")).unwrap();
            let places = places_de(&entete("p").unwrap(), "moussa").unwrap();
            retirer_les_phrases("p", &places).unwrap();
            // Réinstallée sans Fatou : sa phrase part, celle d'Awa reste.
            retirer_les_absents("p", &[("awa".into(), 1000)]).unwrap();
            assert_eq!(faux::voir().places, coffre.places);
            assert!(faux::voir().jetons.is_empty(), "{:?}", faux::voir().jetons);
        }
        // Une mauvaise phrase ne laisse pas d'annonce.
        assert_eq!(donner_une_phrase("p", "moussa", "fausse", "une phrase de moussa"), Err("rate-phrase"));
        assert!(faux::voir().jetons.is_empty());
        // Retirer qui ne retire rien n'est pas un succès.
        donner_une_phrase("p", "moussa", "phrase d'awa", "une phrase de moussa").unwrap();
        faux::poser(Coffre { tenace: true, ..faux::voir() });
        assert_eq!(retirer_les_phrases("p", &["1".into()]), Err("rate-phrase-reste"));
        assert_eq!(places_de(&entete("p").unwrap(), "moussa"), Ok(vec!["1".into()]), "elle garde son nom");
    }

    #[test]
    fn la_derniere_cle_du_disque_ne_part_jamais() {
        let seul = json!({
            "keyslots": { "2": {} },
            "tokens": { "1": { "type": JETON, "keyslots": ["2"], "compte": "moussa" } },
        });
        assert_eq!(places_de(&seul, "moussa"), Err("rate-derniere-cle"));
    }

    #[test]
    fn on_ne_vise_ni_soi_ni_un_service() {
        let connus = [("root".to_owned(), 0), ("awa".to_owned(), 1000), ("moussa".to_owned(), 1001)];
        assert_eq!(vise(&connus, "awa", 1000), Err("compte-soi"));
        assert_eq!(vise(&connus, "moussa", 1000), Ok(1001));
        assert_eq!(vise(&connus, "root", 1000), Err("compte-inconnu"));
        assert_eq!(vise(&connus, "../awa", 1000), Err("compte-inconnu"));
    }
}
