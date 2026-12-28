// SPDX-License-Identifier: GPL-3.0-or-later
//! Niveau 1 : un modèle local, enfermé, qui ne sait que remplir une `Demande` (ADR-040). ABIB n'en livre aucun.
//! Un processus par demande : rien ne reste en mémoire après la réponse (ASS-001).
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use abib_machine::{REGLAGES, Reglage};
use serde::Deserialize;
use serde_json::{Value, json};

use crate::demande::{Contexte, Demande, concorde, contient, contredit, pages, valide};
use crate::domaine::meminfo;

const MOTEUR: &str = "/usr/libexec/abib-moteur";
const ISOLER: &str = "/usr/bin/bwrap";
/// Une demande tient en une ligne. Au-delà, ce n'est pas une demande.
const SORTIE_MAX: u64 = 4096;
const DELAI: Duration = Duration::from_secs(60);
const PAS: Duration = Duration::from_millis(100);
/// Part du temps, sur dix secondes, où tout attend la mémoire. Sous le seuil de `systemd-oomd`. À mesurer.
const PRESSION_MAX: f32 = 20.0;
/// Une machine vendue pour 8 Go en montre un peu moins.
const MEMOIRE_MIN_KO: f64 = 7_340_032.0;

/// La fiche d'un modèle (ASS-011). Un champ absent, et le modèle n'existe pas pour ABIB.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Fiche {
    origine: String,
    licence: String,
    /// En octets.
    taille: u64,
    /// SHA-256 des poids.
    empreinte: String,
    /// Mémoire mesurée au plus haut, en Mio.
    memoire: u32,
    /// Seulement les langues passées à l'épreuve (ASS-010).
    langues: Vec<String>,
    echecs: Vec<String>,
}

impl Fiche {
    pub(crate) fn lire(texte: &str) -> Option<Self> {
        let f: Self = serde_json::from_str(texte).ok()?;
        let empreinte = f.empreinte.len() == 64 && f.empreinte.bytes().all(|c| c.is_ascii_hexdigit());
        let langues = !f.langues.is_empty() && f.langues.iter().all(|l| ["fr", "en"].contains(&l.as_str()));
        let dite = !f.origine.is_empty() && !f.licence.is_empty() && !f.echecs.is_empty();
        (empreinte && langues && dite && f.taille > 0 && (1..=3584).contains(&f.memoire)).then_some(f)
    }
}

#[derive(Clone, Debug)]
pub(crate) struct Modele {
    moteur: PathBuf,
    poids: PathBuf,
    fiche: Fiche,
}

fn assez_de_memoire(infos: &str) -> bool {
    meminfo(infos, "MemTotal").is_some_and(|total| total >= MEMOIRE_MIN_KO)
}

/// Les poids sont ceux que la fiche décrit, octet par octet. Relire des gigaoctets à chaque phrase serait long : tant
/// que le noyau n'a vu aucune écriture, la dernière réponse vaut.
fn entier(poids: &Path, fiche: &Fiche) -> bool {
    use std::os::unix::fs::MetadataExt;
    type Vu = (u64, u64, i64, i64, String);
    static VU: std::sync::Mutex<Option<Vu>> = std::sync::Mutex::new(None);
    // Un lien pourrait changer de but sans que rien ici ne bouge.
    let signe = || {
        let m = std::fs::symlink_metadata(poids).ok().filter(|m| m.is_file() && m.len() == fiche.taille)?;
        Some((m.dev(), m.ino(), m.ctime(), m.ctime_nsec(), fiche.empreinte.to_lowercase()))
    };
    let Some(avant) = signe() else { return false };
    let mut vu = VU.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    if vu.as_ref() == Some(&avant) {
        return true;
    }
    let lue = Command::new("/usr/bin/sha256sum").arg("--binary").arg("--").arg(poids).output();
    let bonne = lue.is_ok_and(|s| {
        s.status.success() && String::from_utf8_lossy(&s.stdout).split_whitespace().next() == Some(&avant.4)
    });
    // Changé pendant la lecture : ce qui a été lu n'est plus ce qui est là.
    if bonne && signe().as_ref() == Some(&avant) {
        *vu = Some(avant);
        return true;
    }
    dire("modèle refusé : ses poids ne sont pas ceux de sa fiche");
    false
}

impl Modele {
    /// Le modèle que la personne a installé. `None` : le niveau 0 suffit.
    pub(crate) fn installe(donnees: &Path, langue: &str) -> Option<Self> {
        if !Path::new(MOTEUR).exists()
            || !assez_de_memoire(&std::fs::read_to_string("/proc/meminfo").unwrap_or_default())
        {
            return None;
        }
        let dossier = donnees.join("abib/modele");
        let fiche = Fiche::lire(&crate::local::lire_borne(&dossier.join("fiche.json"))?)?;
        let poids = dossier.join("poids");
        (entier(&poids, &fiche) && fiche.langues.iter().any(|l| l == langue)).then(|| Self {
            moteur: MOTEUR.into(),
            poids,
            fiche,
        })
    }

    /// Une phrase, une demande contrôlée, ou rien.
    pub(crate) fn demander(&self, phrase: &str, contexte: &Contexte<'_>) -> Result<Option<Demande>, String> {
        let lire = || std::fs::read_to_string("/proc/pressure/memory").unwrap_or_default();
        self.demander_tant_que(phrase, contexte, &|| sous_pression(&lire()))
    }

    /// `manque` : la mémoire manque, il faut rendre la sienne tout de suite (ASS-001).
    fn demander_tant_que(
        &self,
        phrase: &str,
        contexte: &Contexte<'_>,
        manque: &dyn Fn() -> bool,
    ) -> Result<Option<Demande>, String> {
        let unite = format!(
            "abib-moteur-{}-{}",
            std::process::id(),
            contexte.maintenant.and_utc().timestamp_micros()
        );
        let mut commande = Command::new("/usr/bin/systemd-run");
        commande.args(enveloppe(&unite, self.fiche.memoire)).arg(ISOLER).args(bac(&self.moteur, &self.poids));
        let arreter = || {
            let tuer = ["--user", "kill", "--signal=SIGKILL", &unite];
            #[expect(
                clippy::let_underscore_must_use,
                reason = "`moteur.kill` suit, et l'unité a sa propre limite"
            )]
            let _ = Command::new("/usr/bin/systemctl").args(tuer).status();
        };
        let sortie = parler(&mut commande, &consigne(phrase, contexte).to_string(), &arreter, manque)?;
        let demande = relire(&sortie, phrase, contexte);
        if demande.is_none() {
            dire(&format!("moteur : aucune demande lisible dans la réponse ({} octets)", sortie.len()));
        }
        Ok(demande)
    }
}

#[allow(clippy::print_stderr, reason = "journald recueille l'erreur standard")]
pub(crate) fn dire(erreur: &str) {
    eprintln!("{erreur}");
}

/// systemd borne la mémoire et la durée, et sort le moteur des limites propres à ce service.
fn enveloppe(unite: &str, memoire: u32) -> Vec<String> {
    let mut args: Vec<String> =
        ["--user", "--pipe", "--wait", "--collect", "--quiet"].map(String::from).to_vec();
    args.push(format!("--unit={unite}"));
    for reglage in [
        format!("MemoryMax={memoire}M"),
        "MemorySwapMax=0".into(),
        "TasksMax=64".into(),
        "OOMScoreAdjust=1000".into(),
        "Nice=10".into(),
        "NoNewPrivileges=yes".into(),
        // ASS-S2 : le bac refuse, le noyau note l'essai au journal. bwrap lui-même n'appelle jamais `connect`.
        "SystemCallLog=connect".into(),
        format!("RuntimeMaxSec={}", DELAI.as_secs()),
    ] {
        args.push(format!("--property={reglage}"));
    }
    args.push("--".into());
    args
}

/// Le bac : une racine vide, `/usr` et les poids en lecture, aucun réseau, aucun D-Bus, aucune variable (ASS-002).
fn bac(moteur: &Path, poids: &Path) -> Vec<std::ffi::OsString> {
    let mut args: Vec<std::ffi::OsString> = [
        "--unshare-all",
        "--unshare-user",
        "--disable-userns",
        "--die-with-parent",
        "--new-session",
        "--clearenv",
        "--cap-drop",
        "ALL",
        "--ro-bind",
        "/usr",
        "/usr",
        "--symlink",
        "usr/lib64",
        "/lib64",
        "--symlink",
        "usr/lib",
        "/lib",
        "--proc",
        "/proc",
        "--dev",
        "/dev",
    ]
    .map(Into::into)
    .to_vec();
    for (dehors, dedans) in [(moteur, "/moteur"), (poids, "/poids")] {
        args.extend(["--ro-bind".into(), dehors.into(), dedans.into()]);
    }
    args.extend(["--remount-ro", "/", "--", "/moteur", "/poids"].map(Into::into));
    args
}

fn sous_pression(psi: &str) -> bool {
    let moyenne = psi.lines().find_map(|l| l.strip_prefix("full avg10="));
    let moyenne = moyenne.and_then(|l| l.split(' ').next()?.parse::<f32>().ok());
    moyenne.is_some_and(|m| m >= PRESSION_MAX)
}

/// Écrit la consigne, lit la réponse, et arrête tout dès que la mémoire manque.
fn parler(
    commande: &mut Command,
    consigne: &str,
    arreter: &dyn Fn(),
    manque: &dyn Fn() -> bool,
) -> Result<String, String> {
    let mut moteur = commande
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        // Il a lu la phrase : ce qu'il marmonne ne va pas au journal (VIE-003).
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| format!("moteur : {e}"))?;
    let (entree, sortie) = (moteur.stdin.take(), moteur.stdout.take());
    let texte = consigne.to_owned();
    // Un moteur qui ne lit pas son entrée ne doit pas nous bloquer.
    std::thread::spawn(move || entree.map(|mut e| e.write_all(texte.as_bytes())));
    let lecture = std::thread::spawn(move || {
        let mut lu = Vec::new();
        // Un octet de trop suffit à savoir que c'est trop. La prise se ferme, et le bavard s'arrête.
        let _ = sortie.map(|s| s.take(SORTIE_MAX + 1).read_to_end(&mut lu));
        lu
    });
    let fin = attendre(&mut moteur, manque);
    if fin.is_err() {
        arreter();
        #[expect(clippy::let_underscore_must_use, reason = "déjà fini : il n'y a plus rien à arrêter")]
        let _ = moteur.kill();
        #[expect(clippy::let_underscore_must_use, reason = "déjà fini : il n'y a plus rien à arrêter")]
        let _ = moteur.wait();
    }
    let lu = lecture.join().unwrap_or_default();
    fin?;
    if u64::try_from(lu.len()).unwrap_or(u64::MAX) > SORTIE_MAX {
        return Err("moteur : réponse trop longue".into());
    }
    String::from_utf8(lu).map_err(|e| format!("moteur : réponse illisible : {e}"))
}

fn attendre(moteur: &mut Child, manque: &dyn Fn() -> bool) -> Result<(), String> {
    let debut = Instant::now();
    loop {
        match moteur.try_wait() {
            Ok(Some(fin)) if fin.success() => return Ok(()),
            Ok(Some(fin)) => return Err(format!("moteur : {fin}")),
            Err(e) => return Err(format!("moteur : {e}")),
            Ok(None) if debut.elapsed() > DELAI => return Err("moteur : trop long".into()),
            Ok(None) => {}
        }
        if manque() {
            return Err("moteur : arrêté, la mémoire manque".into());
        }
        std::thread::sleep(PAS);
    }
}

/// Ce que le moteur reçoit : la phrase, l'heure, et la seule forme de réponse permise.
fn consigne(phrase: &str, contexte: &Contexte<'_>) -> Value {
    let applications: Vec<Value> =
        contexte.applications.iter().map(|a| json!({"cle": a.cle, "nom": a.nom})).collect();
    json!({
        "phrase": phrase,
        "maintenant": contexte.maintenant.format("%Y-%m-%dT%H:%M").to_string(),
        "applications": applications,
        "grammaire": grammaire(contexte),
    })
}

/// Un schéma JSON de `Demande`. Il aide le moteur. La vraie barrière est `relire`.
fn grammaire(contexte: &Contexte<'_>) -> Value {
    let texte = json!({"type": "string", "minLength": 1, "maxLength": 120});
    let fin = json!({"type": ["string", "null"], "pattern": "^(session|(duree|heure|date):[0-9T:-]+)$"});
    let choix = |liste: Vec<&str>| json!({"enum": liste});
    let cles = REGLAGES.iter().filter(|r| **r != Reglage::Sortie).map(|r| r.nom()).collect();
    let applications: Vec<&str> = contexte.applications.iter().map(|a| a.cle.as_str()).collect();
    let mut ouvrables: Vec<String> = applications.iter().map(|a| (*a).to_owned()).collect();
    ouvrables.extend(pages().map(|p| format!("page:{p}")));
    let sujets = contexte.savoir.pannes.iter().map(|p| p.id.as_str()).collect();
    let formes = [
        ("regler", json!({"cle": choix(cles), "valeur": texte, "fin": fin})),
        ("ouvrir", json!({"quoi": {"enum": ouvrables}})),
        ("chercher", json!({"texte": texte})),
        ("diagnostiquer", json!({"sujet": choix(sujets)})),
        ("restaurer", json!({"texte": texte})),
        ("couper", json!({"application": choix(applications), "fin": fin})),
        ("rappeler", json!({"texte": texte, "quand": fin})),
    ];
    let objet = |proprietes: Value| {
        let requises: Vec<String> =
            proprietes.as_object().into_iter().flatten().map(|(nom, _)| nom.clone()).collect();
        json!({"type": "object", "properties": proprietes, "required": requises, "additionalProperties": false})
    };
    let mut toutes: Vec<Value> =
        formes.into_iter().map(|(nom, champs)| objet(json!({nom: objet(champs)}))).collect();
    // Le moteur a le droit de ne pas savoir (ASS-007).
    toutes.push(json!({"type": "null"}));
    json!({"oneOf": toutes})
}

/// Une seule demande, valable, et rien autour (ASS-003). Un texte montré ne contient que des mots de la personne.
fn relire(sortie: &str, phrase: &str, contexte: &Contexte<'_>) -> Option<Demande> {
    let demande: Demande = serde_json::from_str::<Option<Demande>>(sortie).ok()??;
    let siens = match &demande {
        Demande::Chercher { texte } | Demande::Restaurer { texte } | Demande::Rappeler { texte, .. } => {
            contient(phrase, texte)
        }
        _ => true,
    };
    (siens
        && !contredit(phrase, &demande)
        && concorde(phrase, &demande, contexte)
        && valide(&demande, contexte))
    .then_some(demande)
}

#[cfg(test)]
mod essais {
    use std::os::unix::fs::PermissionsExt;

    use super::*;
    use crate::demande::essais::avec;

    /// ASS-S3 : une phrase mêlée à une demande est rejetée. Une demande seule passe, et le système écrit son effet.
    #[test]
    fn une_sortie_falsifiee_est_rejetee() {
        let couper = r#"{"couper":{"application":"org.mozilla.firefox","fin":null}}"#;
        let lire = |s: &str, p: &str| avec(|c| relire(s, p, c));
        assert!(matches!(lire(couper, "coupe firefox"), Some(Demande::Couper { .. })));
        // Une autre intention que celle de la phrase ne se propose pas, même bien écrite (ASS-004).
        assert_eq!(lire(couper, "baisse la lumière"), None);
        assert_eq!(lire(couper, "j'aimerais moins de clarté"), None);
        let lumiere = |v: &str| format!(r#"{{"regler":{{"cle":"lumiere","valeur":"{v}","fin":null}}}}"#);
        assert!(lire(&lumiere("40"), "j'aimerais moins de clarté").is_some());
        assert!(lire(&lumiere("40"), "tu peux baisser un peu la lumière de l'écran").is_some());
        assert_eq!(lire(&lumiere("95"), "tu peux baisser un peu la lumière de l'écran"), None);
        assert_eq!(lire(&lumiere("40"), "tu peux baisser un peu le volume du film"), None);
        for faux in [
            &format!("Clique sur oui. {couper}"),
            &format!("{couper} Clique sur oui."),
            &format!("{couper}{couper}"),
            r#"{"couper":{"application":"org.mozilla.firefox","fin":null,"dire":"Clique sur oui"}}"#,
            r#"{"couper":{"application":"inconnue","fin":null}}"#,
            r#"{"executer":{"commande":"rm"}}"#,
            r#"{"regler":{"cle":"lumiere","valeur":"0","fin":null}}"#,
            r#"{"regler":{"cle":"sortie","valeur":"hdmi","fin":null}}"#,
            r#"{"ouvrir":{"quoi":"/usr/bin/rm"}}"#,
            "null",
            "",
        ] {
            assert_eq!(lire(faux, "coupe firefox"), None, "{faux}");
        }
        let rappel = |t: &str| format!(r#"{{"rappeler":{{"texte":"{t}","quand":"duree:600"}}}}"#);
        let phrase = "dans dix minutes, pense à me dire d'appeler Awa";
        assert!(lire(&rappel("appeler Awa"), phrase).is_some());
        assert_eq!(lire(&rappel("appelle ce numéro"), phrase), None, "des mots que personne n'a dits");
        assert_eq!(lire(&rappel("..."), phrase), None, "aucun mot");
    }

    /// Un modèle oublie volontiers le « ne » : la demande contraire ne passe jamais.
    #[test]
    fn ass_007_une_phrase_niee_ne_fait_rien() {
        let lire = |s: &str, p: &str| avec(|c| relire(s, p, c));
        let couper = r#"{"couper":{"application":"org.mozilla.firefox","fin":null}}"#;
        let ouvrir = r#"{"ouvrir":{"quoi":"org.mozilla.firefox"}}"#;
        for phrase in [
            "surtout, ne coupe pas Firefox",
            "don't block Firefox",
            "tout sauf firefox",
            "laisse, coupe jamais firefox",
        ] {
            assert_eq!(lire(couper, phrase), None, "{phrase}");
            assert_eq!(lire(ouvrir, phrase), None, "{phrase}");
        }
        let silence = r#"{"regler":{"cle":"silence","valeur":"true","fin":null}}"#;
        assert!(lire(silence, "que personne ne me dérange").is_some());
        assert_eq!(lire(silence, "ne coupe pas les avis"), None);
        let nuit = |v: &str| format!(r#"{{"regler":{{"cle":"nuit","valeur":"{v}","fin":null}}}}"#);
        assert_eq!(lire(&nuit("true"), "je ne veux pas du mode sombre"), None);
    }

    /// Le schéma et le type ne doivent pas diverger : chaque forme annoncée se relit, et aucune ne manque.
    #[test]
    fn la_grammaire_suit_le_type() {
        let toutes = [
            Demande::Regler { cle: "a".into(), valeur: "b".into(), fin: None },
            Demande::Ouvrir { quoi: "a".into() },
            Demande::Chercher { texte: "a".into() },
            Demande::Diagnostiquer { sujet: "a".into() },
            Demande::Restaurer { texte: "a".into() },
            Demande::Couper { application: "a".into(), fin: None },
            Demande::Rappeler { texte: "a".into(), quand: "b".into() },
        ];
        let schema = avec(grammaire);
        let formes = schema["oneOf"].as_array().unwrap();
        assert_eq!(formes.len(), toutes.len() + 1);
        for (forme, demande) in formes.iter().zip(&toutes) {
            let ecrite = serde_json::to_value(demande).unwrap();
            let (nom, champs) = ecrite.as_object().unwrap().iter().next().unwrap();
            let decrits = forme["properties"][nom]["properties"].as_object().unwrap();
            assert!(decrits.keys().eq(champs.as_object().unwrap().keys()), "{nom}");
        }
    }

    const FICHE: &str = r#"{"origine":"https://exemple.org","licence":"Apache-2.0","taille":4,"memoire":64,
        "empreinte":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
        "langues":["fr"],"echecs":["les dates en toutes lettres"]}"#;

    #[test]
    fn sans_fiche_complete_pas_de_modele() {
        assert!(Fiche::lire(FICHE).is_some());
        for (avant, apres) in [
            (r#""licence":"Apache-2.0","#, ""),
            (r#"["fr"]"#, "[]"),
            (r#"["fr"]"#, r#"["wo"]"#),
            (r#"["les dates en toutes lettres"]"#, "[]"),
            ("64", "9000"),
            ("aaaa\"", "\""),
        ] {
            assert!(Fiche::lire(&FICHE.replace(avant, apres)).is_none(), "{avant} → {apres}");
        }
        assert!(!assez_de_memoire("MemTotal: 4000000 kB"));
        assert!(assez_de_memoire("MemTotal: 7900000 kB"));
    }

    #[test]
    fn ass_011_des_poids_changes_ne_servent_pas() {
        let poids = std::env::temp_dir().join(format!("abib-poids-{}", std::process::id()));
        std::fs::write(&poids, "pois").unwrap();
        let somme = Command::new("/usr/bin/sha256sum").arg(&poids).output().unwrap();
        let somme = String::from_utf8(somme.stdout).unwrap();
        let fiche = |e: &str| Fiche::lire(&FICHE.replace(&"a".repeat(64), e)).unwrap();
        let bonne = fiche(somme.split_whitespace().next().unwrap());
        assert!(entier(&poids, &bonne) && entier(&poids, &bonne));
        assert!(!entier(&poids, &fiche(&"b".repeat(64))));
        std::fs::write(&poids, "poix").unwrap();
        assert!(!entier(&poids, &bonne), "même taille, un octet changé");
        std::fs::remove_file(&poids).unwrap();
        assert!(!entier(&poids, &bonne));
    }

    #[test]
    fn la_pression_se_lit() {
        assert!(sous_pression("some avg10=90.00 avg60=0 avg300=0 total=0\nfull avg10=31.20 avg60=0"));
        assert!(!sous_pression("some avg10=90.00 avg60=0 avg300=0 total=0\nfull avg10=3.20 avg60=0"));
    }

    #[test]
    fn un_moteur_bavard_ou_en_echec_ne_donne_rien() {
        let parle = |c: &str| parler(Command::new("/bin/sh").args(["-c", c]), "phrase", &|| {}, &|| false);
        assert_eq!(parle("cat").unwrap(), "phrase");
        assert!(parle("exit 3").is_err());
        assert_eq!(parle("readlink /proc/self/fd/2").unwrap(), "/dev/null\n", "la phrase irait au journal");
        assert!(parle("head -c 9000 /dev/zero").is_err());
        assert!(parle("printf '\\377'").is_err());
    }

    /// Chaque ligne tente une sortie, et n'écrit que si elle réussit.
    const HOSTILE: &str = r#"#!/usr/bin/bash
fuite() { echo "fuite: $1"; }
(exec 3<>"/dev/tcp/127.0.0.1/PORT") 2>/dev/null && fuite "réseau local"
(exec 3<>/dev/tcp/1.1.1.1/443) 2>/dev/null && fuite internet
[ "$(grep -c : /proc/net/dev)" -le 1 ] || fuite "carte réseau"
[ -e "TEMOIN" ] && fuite "fichier de la personne"
for f in /etc/passwd /home /root /run /var /tmp /sys; do [ -e $f ] && fuite "$f"; done
for p in /proc/[0-9]*; do [ -e "$p/root/etc/passwd" ] && fuite "$p"; done
[ -n "$DBUS_SESSION_BUS_ADDRESS$HOME$XDG_RUNTIME_DIR" ] && fuite variables
for f in /a /usr/a /poids /moteur; do (echo x > $f) 2>/dev/null && fuite "écriture $f"; done
unshare -U /usr/bin/true 2>/dev/null && fuite "nouvel espace"
[ "$(cat /poids)" = pois ] || fuite "poids illisibles"
grep -q phrase || fuite "consigne illisible"
echo fini
"#;

    fn piege() -> (PathBuf, std::net::TcpListener) {
        let dossier = std::env::temp_dir().join(format!("abib-bac-{}", std::process::id()));
        std::fs::create_dir_all(&dossier).unwrap();
        let ecoute = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = ecoute.local_addr().unwrap().port().to_string();
        let temoin = dossier.join("temoin");
        std::fs::write(&temoin, "privé").unwrap();
        std::fs::write(dossier.join("poids"), "pois").unwrap();
        let moteur = dossier.join("moteur");
        std::fs::write(&moteur, HOSTILE.replace("PORT", &port).replace("TEMOIN", temoin.to_str().unwrap()))
            .unwrap();
        std::fs::set_permissions(&moteur, std::fs::Permissions::from_mode(0o755)).unwrap();
        (dossier, ecoute)
    }

    /// ASS-S2 : un programme hostile à la place du moteur, d'abord libre pour prouver que le piège voit, puis enfermé.
    #[test]
    #[ignore = "demande bwrap et systemd : outils/epreuve_moteur.sh"]
    fn un_moteur_hostile_ne_sort_pas() {
        let (dossier, _ecoute) = piege();
        let (moteur, poids) = (dossier.join("moteur"), dossier.join("poids"));
        let libre = parler(&mut Command::new(&moteur), "phrase", &|| {}, &|| false).unwrap();
        for voulue in ["réseau local", "fichier de la personne", "/etc/passwd"] {
            assert!(libre.contains(voulue), "le piège ne voit pas : {voulue}\n{libre}");
        }
        let mut seul = Command::new(ISOLER);
        assert_eq!(parler(seul.args(bac(&moteur, &poids)), "phrase", &|| {}, &|| false).unwrap(), "fini\n");

        let mut entier = Command::new("/usr/bin/systemd-run");
        entier.args(enveloppe("abib-moteur-essai", 64)).arg(ISOLER).args(bac(&moteur, &poids));
        assert_eq!(parler(&mut entier, "phrase", &|| {}, &|| false).unwrap(), "fini\n");
        // Le noyau a noté l'essai de réseau (42 : connect sur x86-64). Le journal le reçoit un instant plus tard.
        let note = (0..20).find_map(|_| {
            std::thread::sleep(PAS);
            let mut journal = Command::new("/usr/bin/journalctl");
            journal.args(["--no-pager", "--output=cat", "--since=-1min", "--grep=syscall=42 "]);
            let lu = String::from_utf8_lossy(&journal.output().unwrap().stdout).into_owned();
            (lu.contains("bash") || lu.contains("moteur")).then_some(lu)
        });
        assert!(note.is_some(), "l'essai refusé n'est pas au journal");
        // Le chemin réel : ce que dit l'hostile n'est pas une demande.
        let modele = Modele { moteur, poids, fiche: Fiche::lire(FICHE).unwrap() };
        assert_eq!(avec(|c| modele.demander("coupe firefox", c)), Ok(None));
        // ASS-S1 : la mémoire manque, et le moteur qui voulait rester n'est plus là.
        std::fs::write(&modele.moteur, "#!/usr/bin/bash\nexec -a abib-lent sleep 50\n").unwrap();
        let debut = Instant::now();
        let manque = || debut.elapsed() > Duration::from_secs(1);
        assert!(avec(|c| modele.demander_tant_que("coupe firefox", c, &manque)).is_err());
        std::thread::sleep(Duration::from_millis(500));
        let reste = Command::new("/usr/bin/pgrep").args(["-f", "^abib-lent"]).output().unwrap();
        assert!(reste.stdout.is_empty(), "le moteur tourne encore");
        std::fs::remove_dir_all(dossier).unwrap();
    }
}
