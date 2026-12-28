// SPDX-License-Identifier: GPL-3.0-or-later
//! Les gestes d'administration qu'aucun compte ne peut faire : avant le premier, ou quand plus rien ne démarre.
//!
//!     abib-accueil              crée le premier compte (ACC-007, CPT-002)
//!     abib-accueil installer    installe ABIB, sur la clé seulement (INS)
//!     abib-accueil comptes      ajoute ou retire un compte, avec l'accord de polkit (CPT)
//!     abib-accueil chiffrement  change la phrase, relie la puce TPM2, efface avant une vente (CHI)
//!     abib-accueil famille      pose un cadre avec un enfant, `famille-garde` le tient (FAM)
//!     abib-accueil usb          retient les appareils neufs, écran verrouillé (PER-003)
//!     abib-accueil verifier     relit le disque chaque mois et nomme un fichier abîmé (STO-004)
//!     abib-accueil secours      répare, depuis la clé ou le menu de démarrage (SEC)
//!
//! systemd ouvre la prise et la réserve à l'écran d'accueil. Dès qu'une personne a son compte, toute demande est
//! refusée.
#![cfg_attr(
    test,
    allow(clippy::let_underscore_must_use, reason = "un essai range ses restes sans s'y arrêter")
)]
mod chiffre;
mod comptes;
mod domaine;
mod entretien;
mod famille;
#[cfg(test)]
#[allow(clippy::indexing_slicing, clippy::panic, clippy::unwrap_used, reason = "essai")]
mod faux;
mod installation;
mod kickstart;
mod secours;
mod usb;

use std::fs::{File, Permissions, read_to_string, remove_file, set_permissions};
use std::io::{BufRead, BufReader, ErrorKind, Read, Write};
use std::os::unix::fs::{MetadataExt, PermissionsExt};
use std::path::Path;
use std::process::{Command, Stdio};

use domaine::{Demande, Refus, comptes, identifiant, inacheve, numero_libre, personne};

/// Présent : ce compte n'est pas fini. Il part au prochain essai.
const EN_COURS: &str = "/var/lib/abib/accueil-en-cours";
const DOSSIER: &str = "/var/lib/abib";
const PASSWD: &str = "/etc/passwd";

type Issue<T> = Result<T, &'static str>;

#[allow(clippy::print_stderr, reason = "journald recueille l'erreur standard")]
pub(crate) fn journal(texte: &str) {
    eprintln!("{texte}");
}

fn rate<E: std::fmt::Display>(etape: &'static str) -> impl Fn(E) -> &'static str {
    move |e| {
        journal(&format!("{etape} : {e}"));
        "rate"
    }
}

/// La même panne au journal, avec la phrase que l'écran doit montrer.
fn perdu<E: std::fmt::Display>(etape: &'static str, cle: &'static str) -> impl Fn(E) -> &'static str {
    move |e| {
        journal(&format!("{etape} : {e}"));
        cle
    }
}

fn lancer(mut commande: Command, arguments: &[&str], entree: &str) -> Result<(), String> {
    let mut enfant = commande
        .args(arguments)
        .env_clear()
        .env("LC_ALL", "C.UTF-8")
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::inherit())
        .spawn()
        .map_err(|e| e.to_string())?;
    if let Some(mut tuyau) = enfant.stdin.take() {
        tuyau.write_all(entree.as_bytes()).map_err(|e| e.to_string())?;
    }
    let issue = enfant.wait().map_err(|e| e.to_string())?;
    if issue.success() { Ok(()) } else { Err(issue.to_string()) }
}

fn effacer_marque(marque: &str) -> std::io::Result<()> {
    remove_file(marque)?;
    File::open(DOSSIER)?.sync_all()
}

/// Un compte commencé puis coupé n'a jamais ouvert de session : la marque part avant la réponse. Son dossier ne part que
/// si la marque dit qu'il est né avec lui : celui d'avant une réinstallation porte des documents (C1, SEC-004).
fn defaire(marque: &str) -> Issue<()> {
    let marquee = match read_to_string(marque) {
        Ok(texte) => texte,
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(()),
        Err(e) => return Err(rate("marque illisible")(e)),
    };
    let inacheve = inacheve(&marquee);
    let passwd = read_to_string(PASSWD).map_err(rate("comptes"))?;
    if comptes(&passwd).iter().any(|(nom, n)| *nom == inacheve.nom && personne(*n)) {
        lancer(Command::new("/usr/sbin/userdel"), &inacheve.retirer(), "").map_err(rate("userdel"))?;
        journal("compte inachevé retiré");
    }
    effacer_marque(marque).map_err(rate("marque"))
}

/// Les dossiers personnels déjà là, avec leur propriétaire. Un système réinstallé en a, sans compte encore (SEC-004).
fn proprietaires() -> Vec<(String, u32)> {
    let dossiers = std::fs::read_dir("/var/home").into_iter().flatten().flatten();
    dossiers.filter_map(|d| Some((d.file_name().into_string().ok()?, d.metadata().ok()?.uid()))).collect()
}

/// Le compte et son dossier, fermé aux autres (CPT-001). La marque reste : l'appelant la retire quand tout est fini.
fn inscrire(
    entier: &str,
    passe: &str,
    administre: bool,
    mut connus: Vec<(String, u32)>,
    marque: &str,
) -> Issue<String> {
    let mut lies = proprietaires();
    lies.extend(connus.iter().filter(|(_, n)| personne(*n)).cloned());
    // Les comptes de service de l'image, hors de /etc.
    connus.extend(comptes(&read_to_string("/usr/lib/passwd").unwrap_or_default()));
    let pris: Vec<String> = connus.into_iter().map(|(nom, _)| nom).collect();
    let nom = identifiant(entier, &pris);

    let absent = matches!(Path::new("/var/home").join(&nom).symlink_metadata(), Err(e) if e.kind() == ErrorKind::NotFound);
    abib_etat::ecrire(Path::new(marque), domaine::marquer(&nom, absent).as_bytes())
        .map_err(rate("marque"))?;
    let affiche = domaine::affiche(entier);
    let numero = numero_libre(&nom, &lies).to_string();
    let mut compte =
        vec!["--create-home", "--uid", &numero, "--shell", "/usr/bin/bash", "--comment", &affiche];
    if administre {
        compte.extend(["--groups", "wheel"]);
    }
    compte.extend(["--", &nom]);
    lancer(Command::new("/usr/sbin/useradd"), &compte, "").map_err(rate("useradd"))?;
    lancer(Command::new("/usr/sbin/chpasswd"), &[], &format!("{nom}:{passe}\n")).map_err(rate("chpasswd"))?;
    set_permissions(Path::new("/var/home").join(&nom), Permissions::from_mode(0o700))
        .map_err(rate("dossier"))?;
    Ok(nom)
}

fn creer(demande: &Demande) -> Issue<String> {
    demande.verifier().map_err(Refus::cle)?;
    defaire(EN_COURS)?;
    let passwd = read_to_string(PASSWD).map_err(rate("comptes"))?;
    let connus = comptes(&passwd);
    if connus.iter().any(|(_, n)| personne(*n)) {
        return Err(Refus::DejaFait.cle());
    }
    let nom = inscrire(&demande.nom, &demande.passe, true, connus, EN_COURS)?;

    // La langue et le clavier de l'écran de connexion. Un raté se corrige dans les Réglages : le compte reste.
    let (disposition, variante) = demande.disposition();
    let langue = format!("LANG={}", demande.langue);
    let clavier = ["set-x11-keymap", disposition, "", variante];
    for (etape, ordre) in [("langue", ["set-locale", &langue].as_slice()), ("clavier", &clavier)] {
        if let Err(e) = lancer(Command::new("/usr/bin/localectl"), ordre, "") {
            journal(&format!("{etape} : {e}"));
        }
    }
    if !demande.fuseau.is_empty()
        && let Err(e) = lancer(Command::new("/usr/bin/timedatectl"), &["set-timezone", &demande.fuseau], "")
    {
        journal(&format!("fuseau : {e}"));
    }
    // Tout sur le disque, puis la marque part : à partir d'ici le compte existe en entier.
    lancer(Command::new("/usr/bin/sync"), &[], "").map_err(rate("sync"))?;
    effacer_marque(EN_COURS).map_err(rate("marque"))?;
    Ok(nom)
}

fn main() {
    match std::env::args().nth(1).as_deref() {
        Some("installer") => return installation::repondre(),
        Some("comptes") => return comptes::repondre(),
        Some("chiffrement") => return chiffre::repondre(),
        Some("verifier") => std::process::exit(i32::from(!entretien::verifier())),
        Some("famille") => return famille::repondre(),
        Some("famille-garde") => return famille::tenir(),
        Some("usb") => std::process::exit(i32::from(usb::garder() != std::process::ExitCode::SUCCESS)),
        Some("usb-rouvrir") => return usb::rouvrir(),
        Some("secours") => return secours::repondre(),
        _ => {}
    }
    let mut ligne = String::new();
    let lue = BufReader::new(std::io::stdin().take(8192)).read_line(&mut ligne);
    let issue = match (lue, serde_json::from_str::<Demande>(&ligne)) {
        (Ok(_), Ok(demande)) => creer(&demande),
        // Le contenu n'est pas répété : il porte un mot de passe.
        _ => Err(rate("demande")("illisible")),
    };
    let reponse = match issue {
        Ok(nom) => serde_json::json!({ "compte": nom }),
        Err(cle) => serde_json::json!({ "erreur": cle }),
    };
    if let Err(e) = writeln!(std::io::stdout(), "{reponse}") {
        journal(&format!("réponse : {e}"));
    }
}
