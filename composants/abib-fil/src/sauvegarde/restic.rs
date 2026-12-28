// SPDX-License-Identifier: GPL-3.0-or-later
//! Parler à restic, sans interpréteur de commandes ni secret sur la ligne de commande (COD-005).
use std::ffi::OsStr;
use std::io::{BufRead, BufReader, Read};
use std::mem::take;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Instant;

use serde_json::Value;

use super::domaine::{Plaintes, illisible, traduire, vaine};

const GARDEES: [&str; 5] = ["HOME", "XDG_RUNTIME_DIR", "HTTPS_PROXY", "NO_PROXY", "LANG"];

/// Un dépôt joignable, sa clé, et de quoi s'authentifier.
#[derive(Clone, Debug)]
pub(crate) struct Depot {
    pub(crate) lieu: String,
    pub(crate) cle: PathBuf,
    pub(crate) acces: Vec<(String, String)>,
    pub(crate) cache: PathBuf,
}

/// Ce que restic a fini par dire.
#[derive(Debug, Default)]
pub(crate) struct Issue {
    pub(crate) code: i32,
    pub(crate) erreurs: String,
    /// Tous les fichiers que restic n'a pas pu lire. `None` : la liste n'est pas sûre d'être entière (SAU-008).
    pub(crate) illisibles: Option<Vec<String>>,
    pub(crate) resume: Value,
}

impl Issue {
    pub(crate) fn cause(&self) -> &'static str {
        traduire(&self.erreurs, self.code)
    }
}

/// Lit tout ce dont restic se plaint. Le texte gardé est borné : un dépôt très abîmé se plaint une fois par fichier. La
/// liste des fichiers, elle, est entière, ou absente.
fn ecouter(plainte: impl Read, mut guetter: impl FnMut(&str)) -> (String, Option<Vec<String>>) {
    const GARDE: usize = 4_000_000;
    let (mut texte, mut noms, mut entiere) = (String::new(), Vec::new(), true);
    let (mut lecteur, mut ligne) = (BufReader::new(plainte), Vec::new());
    loop {
        match lecteur.read_until(b'\n', &mut ligne) {
            Ok(0) => break,
            Ok(_) => {}
            Err(_) => {
                entiere = false;
                break;
            }
        }
        let octets = take(&mut ligne);
        let dite = String::from_utf8_lossy(&octets);
        guetter(&dite);
        match illisible(&dite) {
            // Un nom que le texte ne sait pas écrire ne désigne plus le fichier.
            Some(Some(nom)) if !nom.contains(char::REPLACEMENT_CHARACTER) => noms.push(nom),
            Some(_) => entiere = false,
            None => {}
        }
        if texte.len() + dite.len() <= GARDE {
            texte.push_str(&dite);
        }
    }
    (texte, entiere.then_some(noms))
}

/// Arrête restic quand il s'entête pour rien. Son numéro peut resservir : c'est lui que l'on tient, pas le numéro.
fn gardien(pid: u32, avance: Arc<AtomicBool>) -> impl FnMut(&str) {
    use rustix::process::{Pid, PidfdFlags, Signal, pidfd_open, pidfd_send_signal};
    let depart = Instant::now();
    let tenu = i32::try_from(pid).ok().and_then(Pid::from_raw);
    let mut tenu = tenu.and_then(|p| pidfd_open(p, PidfdFlags::empty()).ok());
    let mut plaintes = Plaintes::default();
    move |ligne| {
        let depuis = depart.elapsed();
        let travaillait = plaintes.entendre(ligne, depuis) || avance.load(Ordering::Relaxed);
        if vaine(ligne, travaillait, depuis)
            && let Some(lui) = tenu.take()
            && let Err(e) = pidfd_send_signal(lui, Signal::INT)
        {
            super::journal(&format!("restic, arrêt : {e}"));
        }
    }
}

impl Depot {
    fn commande(&self, arguments: &[&OsStr], dans: &Path) -> Command {
        let mut commande = Command::new("/usr/bin/restic");
        commande.env_clear().env("PATH", "/usr/bin").env("GOMAXPROCS", "2").env("RESTIC_PROGRESS_FPS", "2");
        for nom in GARDEES {
            if let Some(valeur) = std::env::var_os(nom) {
                commande.env(nom, valeur);
            }
        }
        commande
            .env("RESTIC_REPOSITORY", &self.lieu)
            .env("RESTIC_PASSWORD_FILE", &self.cle)
            .env("RESTIC_CACHE_DIR", &self.cache)
            .envs(self.acces.iter().map(|(n, v)| (n, v)))
            .args(arguments)
            .arg("--json")
            .current_dir(dans)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        commande
    }

    /// `voir` reçoit chaque ligne. `partir` reçoit le processus, pour pouvoir l'arrêter.
    pub(crate) fn suivre(
        &self,
        arguments: &[&OsStr],
        dans: &Path,
        partir: impl FnOnce(u32),
        mut voir: impl FnMut(&Value),
    ) -> Result<Issue, &'static str> {
        let mut enfant = self
            .commande(arguments, dans)
            .spawn()
            .map_err(super::perdu("restic", "erreur-sauvegarde-outil-absent"))?;
        partir(enfant.id());
        let plainte = enfant.stderr.take();
        let avance = Arc::new(AtomicBool::new(false));
        let guetter = gardien(enfant.id(), avance.clone());
        let plaintes = std::thread::spawn(move || plainte.map(|p| ecouter(p, guetter)));
        let mut issue = Issue::default();
        for ligne in
            enfant.stdout.take().into_iter().flat_map(|s| BufReader::new(s).lines()).map_while(Result::ok)
        {
            let Ok(valeur) = serde_json::from_str::<Value>(&ligne) else { continue };
            avance.store(true, Ordering::Relaxed);
            if valeur.get("message_type").and_then(Value::as_str) == Some("summary") {
                issue.resume = valeur;
            } else {
                voir(&valeur);
            }
        }
        let fin = enfant.wait().map_err(super::perdu("restic", "erreur-sauvegarde-inconnue"))?;
        (issue.erreurs, issue.illisibles) = plaintes.join().ok().flatten().unwrap_or_default();
        issue.code = fin.code().unwrap_or(-1);
        Ok(issue)
    }

    /// Une commande courte. Le résumé, ou la dernière valeur dite.
    pub(crate) fn dire(&self, arguments: &[&str]) -> Result<Value, &'static str> {
        let arguments: Vec<&OsStr> = arguments.iter().map(OsStr::new).collect();
        let mut dernier = Value::Null;
        let issue = self.suivre(&arguments, Path::new("/"), |_| {}, |v| dernier = v.clone())?;
        if issue.code != 0 {
            return Err(issue.cause());
        }
        Ok(if issue.resume.is_null() { dernier } else { issue.resume })
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, reason = "essai")]
mod essais {
    use super::ecouter;

    #[test]
    fn sau_008_la_derniere_plainte_compte_autant_que_la_premiere() {
        let bruit = "un disque fatigué\n".repeat(300_000);
        let dit = format!(
            "{bruit}{{\"message_type\":\"error\",\"error\":{{}},\"item\":\"/home/awa/these.odt\"}}\n"
        );
        let (texte, noms) = ecouter(dit.as_bytes(), |_| {});
        assert!(texte.len() <= 4_000_000);
        assert_eq!(noms.unwrap(), ["/home/awa/these.odt"]);
        // Une erreur sans fichier, ou un nom perdu : la liste n'est pas sûre.
        for dit in
            [r#"{"message_type":"error","error":{}}"#, r#"{"message_type":"error","item":"/a/\ufffd"}"#]
        {
            assert_eq!(ecouter(dit.as_bytes(), |_| {}).1, None, "{dit}");
        }
    }
}
