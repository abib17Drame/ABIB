// SPDX-License-Identifier: GPL-3.0-or-later
//! Les programmes du système, par leur chemin, sans environnement (COD-005). Les secrets passent par l'entrée standard.
use std::io::Write;
use std::process::{Command, Stdio};

use crate::journal;

/// La sortie, ou le code de fin. `None` : le programme n'a pas démarré.
pub(crate) fn lancer(commande: Command, arguments: &[&str], entree: &str) -> Result<String, Option<i32>> {
    lancer_avec(commande, arguments, entree, &[])
}

/// `secrets` : pour un programme qui ne les lit que dans son environnement. Seul root peut l'y voir.
pub(crate) fn lancer_avec(
    mut commande: Command,
    arguments: &[&str],
    entree: &str,
    secrets: &[(&str, &str)],
) -> Result<String, Option<i32>> {
    let nom = commande.get_program().to_string_lossy().into_owned();
    #[cfg(test)]
    if let Some(rendu) = crate::faux::repondre(&nom, arguments, entree, secrets) {
        return rendu;
    }
    let rate = |e: std::io::Error| {
        journal(&format!("{nom} : {e}"));
        None
    };
    let mut enfant = commande
        .args(arguments)
        .env_clear()
        .env("LC_ALL", "C.UTF-8")
        .env("PATH", "/usr/sbin:/usr/bin")
        .envs(secrets.iter().copied())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(rate)?;
    if let Some(mut tuyau) = enfant.stdin.take() {
        #[expect(
            clippy::let_underscore_must_use,
            reason = "un programme qui n'attend rien ferme sa porte : son code de fin dira le reste"
        )]
        let _ = tuyau.write_all(entree.as_bytes());
    }
    let issue = enfant.wait_with_output().map_err(rate)?;
    if issue.status.success() {
        return Ok(String::from_utf8_lossy(&issue.stdout).into_owned());
    }
    journal(&format!("{nom} : {} {}", issue.status, String::from_utf8_lossy(&issue.stderr).trim()));
    Err(issue.status.code())
}

pub(crate) fn faire(commande: Command, arguments: &[&str]) -> Result<String, Option<i32>> {
    lancer(commande, arguments, "")
}

/// Une panne de `faire` est déjà au journal : il reste à choisir la phrase de l'écran.
pub(crate) fn deja_dit(cle: &'static str) -> impl Fn(Option<i32>) -> &'static str {
    move |_| cle
}

/// Un geste dont la panne ne change pas la suite. `faire` l'écrit au journal.
pub(crate) fn tenter(commande: Command, arguments: &[&str]) {
    drop(faire(commande, arguments));
}

pub(super) fn dev(noyau: &str) -> Option<String> {
    let sur = !noyau.is_empty()
        && !noyau.starts_with(['.', '-'])
        && noyau.bytes().all(|b| b.is_ascii_alphanumeric() || b"-_.".contains(&b));
    sur.then(|| format!("/dev/{noyau}"))
}

/// Le noyau refuse alors toute écriture, même celle d'un montage qui voudrait rejouer son journal (SEC-009).
pub(super) fn verrouiller(noyau: &str, seulement_lire: bool) -> Result<(), &'static str> {
    let chemin = dev(noyau).ok_or("rate")?;
    let sens = if seulement_lire { "--setro" } else { "--setrw" };
    faire(Command::new("/usr/sbin/blockdev"), &[sens, &chemin]).map(drop).map_err(deja_dit("rate-verrou"))
}
