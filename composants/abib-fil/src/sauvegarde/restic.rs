// SPDX-License-Identifier: GPL-3.0-or-later
//! Parler à restic, sans interpréteur de commandes ni secret sur la ligne de commande (COD-005).
use std::ffi::OsStr;
use std::io::{BufRead, BufReader, Read};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use serde_json::Value;

use super::domaine::traduire;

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
    pub(crate) resume: Value,
}

impl Issue {
    pub(crate) fn cause(&self) -> &'static str {
        traduire(&self.erreurs, self.code)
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
        let mut enfant =
            self.commande(arguments, dans).spawn().map_err(|_| "erreur-sauvegarde-outil-absent")?;
        partir(enfant.id());
        let plainte = enfant.stderr.take();
        let plaintes = std::thread::spawn(move || {
            let mut texte = String::new();
            // Bornée : un dépôt très abîmé se plaint une fois par fichier.
            let _ = plainte.map(|p| p.take(4_000_000).read_to_string(&mut texte));
            texte
        });
        let mut issue = Issue::default();
        for ligne in
            enfant.stdout.take().into_iter().flat_map(|s| BufReader::new(s).lines()).map_while(Result::ok)
        {
            let Ok(valeur) = serde_json::from_str::<Value>(&ligne) else { continue };
            if valeur.get("message_type").and_then(Value::as_str) == Some("summary") {
                issue.resume = valeur;
            } else {
                voir(&valeur);
            }
        }
        let fin = enfant.wait().map_err(|_| "erreur-sauvegarde-inconnue")?;
        issue.erreurs = plaintes.join().unwrap_or_default();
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
