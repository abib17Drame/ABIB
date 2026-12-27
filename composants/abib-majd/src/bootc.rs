// SPDX-License-Identifier: GPL-3.0-or-later
//! Les appels à bootc. Il vérifie la signature lui-même, selon la politique de l'image (MAJ-002).
use std::io::{BufRead, BufReader, Read};
use std::process::{Child, Command, Stdio};

use crate::domaine::{Machine, lire_progression, lire_statut};

fn bootc() -> Command {
    let mut commande = Command::new("/usr/bin/bootc");
    commande.env_clear().envs([("PATH", "/usr/bin:/usr/sbin"), ("LC_ALL", "C.UTF-8")]);
    commande
}

fn finir(commande: &mut Command) -> Result<String, String> {
    let issue = commande.output().map_err(|e| e.to_string())?;
    if issue.status.success() {
        return Ok(String::from_utf8_lossy(&issue.stdout).into_owned());
    }
    Err(String::from_utf8_lossy(&issue.stderr).into_owned())
}

pub(crate) fn statut() -> Result<Machine, String> {
    let texte = finir(bootc().args(["status", "--format=json"]))?;
    lire_statut(&texte).ok_or_else(|| "statut de bootc illisible".into())
}

/// Demande au registre s'il y a du neuf. Ne télécharge que la description.
pub(crate) fn verifier() -> Result<Machine, String> {
    finir(bootc().args(["upgrade", "--check"]))?;
    statut()
}

/// Lance le téléchargement. La version en cours n'est jamais touchée : bootc pose la neuve à côté (MAJ-001).
pub(crate) fn preparer() -> Result<Child, String> {
    let mut commande = bootc();
    commande.args(["upgrade", "--quiet", "--progress-fd=1"]).stdin(Stdio::null());
    commande.stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().map_err(|e| e.to_string())
}

/// Lit la progression jusqu'au bout. Rend ce que bootc a dit sur l'erreur standard.
pub(crate) fn suivre(enfant: &mut Child, mut dire: impl FnMut(&str, u8)) -> String {
    let erreurs = enfant.stderr.take().map(|mut e| {
        std::thread::spawn(move || {
            let mut texte = String::new();
            let _ = e.read_to_string(&mut texte);
            texte
        })
    });
    let mut derniere = None;
    for ligne in
        enfant.stdout.take().into_iter().flat_map(|s| BufReader::new(s).lines()).map_while(Result::ok)
    {
        let lue = lire_progression(&ligne);
        // bootc parle dix fois par seconde. Une barre n'a besoin que des changements.
        if lue.is_some() && lue != derniere {
            if let Some((etape, part)) = &lue {
                dire(etape, *part);
            }
            derniere = lue;
        }
    }
    erreurs.and_then(|e| e.join().ok()).unwrap_or_default()
}

/// Oublie la version posée, encore jamais démarrée. ostree la range toujours en tête.
pub(crate) fn retirer_prete() -> Result<(), String> {
    finir(Command::new("/usr/bin/ostree").env_clear().args(["admin", "undeploy", "0"])).map(drop)
}

/// Une version épinglée survit aux mises à jour. Elle reste au menu de démarrage.
pub(crate) fn epingler(oui: bool) -> Result<(), String> {
    let mots: &[&str] =
        if oui { &["admin", "pin", "booted"] } else { &["admin", "pin", "--unpin", "booted"] };
    finir(Command::new("/usr/bin/ostree").env_clear().args(mots)).map(drop)
}

/// La précédente sera la prochaine à démarrer. Rien ne redémarre ici.
pub(crate) fn revenir() -> Result<(), String> {
    finir(bootc().arg("rollback")).map(drop)
}
