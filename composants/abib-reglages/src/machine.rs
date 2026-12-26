// SPDX-License-Identifier: GPL-3.0-or-later
//! Ce que la machine dit d'elle-même, et ses services. Aucun numéro de série n'est lu (REG, Cette machine).
use std::collections::BTreeMap;
use std::fs::read_to_string;
use std::path::{Path, PathBuf};
use std::process::Command;

use abib_machine::Outil;
use abib_textes::{FluentValue, Textes};

pub(crate) type Lignes = Vec<(String, String)>;

fn fichier(chemin: &str) -> Option<String> {
    let texte = read_to_string(chemin).ok()?.trim().trim_matches('\0').to_owned();
    (!texte.is_empty()).then_some(texte)
}

/// Un outil du système, par son chemin complet et sans l'environnement de la personne (COD-005).
fn sortie(mut outil: Command, arguments: &[&str]) -> Option<String> {
    let issue = outil.args(arguments).env_clear().env("LC_ALL", "C.UTF-8").output().ok()?;
    issue.status.success().then(|| String::from_utf8_lossy(&issue.stdout).trim().to_owned())
}

/// Total et libre, en octets.
pub(crate) fn place(chemin: &str) -> Option<(u64, u64)> {
    let texte = sortie(Command::new("/usr/bin/df"), &["-B1", "--output=size,avail", chemin])?;
    let mut mots = texte.lines().nth(1)?.split_whitespace();
    Some((mots.next()?.parse().ok()?, mots.next()?.parse().ok()?))
}

/// Capacité actuelle et capacité à la fabrication, en Wh.
fn batterie() -> Option<(u64, u64)> {
    std::fs::read_dir("/sys/class/power_supply").ok()?.flatten().find_map(|e| {
        let lire = |nom: &str| read_to_string(e.path().join(nom)).ok()?.trim().parse::<u64>().ok();
        let paire = |a: &str, b: &str| lire(a).zip(lire(b));
        if let Some((pleine, usine)) = paire("energy_full", "energy_full_design") {
            return Some((pleine / 1_000_000, usine / 1_000_000));
        }
        let (pleine, usine) = paire("charge_full", "charge_full_design")?;
        let volts = lire("voltage_min_design")?;
        let wh = |c: u64| c.saturating_mul(volts) / 1_000_000_000_000;
        Some((wh(pleine), wh(usine)))
    })
}

fn version() -> String {
    let os = fichier("/usr/lib/os-release").or_else(|| fichier("/etc/os-release")).unwrap_or_default();
    let champ =
        |nom: &str| os.lines().find_map(|l| l.strip_prefix(nom)).map(|v| v.trim_matches('"').to_owned());
    champ("PRETTY_NAME=").unwrap_or_default()
}

/// La dernière octet de la variable EFI vaut 1 quand le démarrage sécurisé est actif.
fn demarrage_verifie() -> Option<bool> {
    let nom = "/sys/firmware/efi/efivars/SecureBoot-8be4df61-93ca-11d2-aa0d-00e098032b8c";
    std::fs::read(nom).ok()?.last().map(|v| *v == 1)
}

pub(crate) fn fiche(t: &Textes) -> Lignes {
    let mut lignes = Vec::new();
    let mut ligne = |cle: &str, valeur: Option<String>| {
        if let Some(valeur) = valeur {
            lignes.push((t.dire(cle, &[]), valeur));
        }
    };
    let dmi = |nom: &str| fichier(&format!("/sys/class/dmi/id/{nom}"));
    let modele = [dmi("sys_vendor"), dmi("product_version").or_else(|| dmi("product_name"))];
    let modele = modele.into_iter().flatten().collect::<Vec<_>>().join(" ");
    ligne("fiche-modele", (!modele.is_empty()).then_some(modele));
    let cpu = fichier("/proc/cpuinfo").unwrap_or_default();
    let puce = cpu.lines().find_map(|l| l.strip_prefix("model name")).and_then(|l| l.split_once(": "));
    ligne("fiche-puce", puce.map(|(_, nom)| nom.to_owned()));
    let memoire = fichier("/proc/meminfo").and_then(|t| {
        t.lines().find_map(|l| l.strip_prefix("MemTotal:"))?.split_whitespace().next()?.parse::<u64>().ok()
    });
    ligne("fiche-memoire", memoire.map(|kio| t.taille(kio.saturating_mul(1024))));
    ligne(
        "fiche-stockage",
        place("/var").map(|(total, libre)| {
            t.dire(
                "fiche-stockage-valeur",
                &[("libre", t.taille(libre).into()), ("total", t.taille(total).into())],
            )
        }),
    );
    ligne(
        "fiche-batterie",
        batterie().map(|(pleine, usine)| {
            let part = (pleine * 100).checked_div(usine).unwrap_or(0);
            let mots =
                [("pleine", FluentValue::from(pleine)), ("usine", usine.into()), ("part", part.into())];
            t.dire("fiche-batterie-valeur", &mots)
        }),
    );
    ligne("fiche-version", Some(version()));
    ligne("fiche-noyau", fichier("/proc/sys/kernel/osrelease"));
    ligne("fiche-verifie", demarrage_verifie().map(|oui| t.dire(if oui { "actif" } else { "inactif" }, &[])));
    lignes
}

/// Le compte ouvert : son nom complet, et s'il administre.
pub(crate) fn compte() -> (String, bool) {
    let nom = std::env::var("USER").unwrap_or_default();
    let ligne = sortie(Command::new("/usr/bin/getent"), &["passwd", &nom]).unwrap_or_default();
    let complet = ligne.split(':').nth(4).and_then(|g| g.split(',').next()).unwrap_or_default();
    let complet = if complet.is_empty() { nom.clone() } else { complet.to_owned() };
    let groupes = sortie(Command::new("/usr/bin/id"), &["-nG", &nom]).unwrap_or_default();
    (complet, groupes.split_whitespace().any(|g| g == "wheel"))
}

pub(crate) fn lecteur_d_ecran(oui: bool) -> Result<(), String> {
    let ordre: &[&str] = if oui {
        &["--user", "enable", "--now", "orca.service"]
    } else {
        &["--user", "disable", "--now", "orca.service"]
    };
    Outil::Systemctl.faire(ordre)
}

/// Le nom et l'état de chaque imprimante connue de CUPS, celle par défaut d'abord.
pub(crate) fn imprimantes() -> Vec<(String, bool)> {
    let liste = sortie(Command::new("/usr/bin/lpstat"), &["-e"]).unwrap_or_default();
    let defaut = sortie(Command::new("/usr/bin/lpstat"), &["-d"]).unwrap_or_default();
    let defaut = defaut.rsplit(": ").next().unwrap_or_default().to_owned();
    let mut toutes: Vec<_> = liste.lines().map(|n| (n.to_owned(), n == defaut)).collect();
    toutes.sort_by_key(|(_, ici)| !ici);
    toutes
}

pub(crate) fn imprimante_par_defaut(nom: &str) -> Result<(), String> {
    // Le nom vient de CUPS, jamais de la personne. Il ne peut pas passer pour une option.
    if nom.starts_with('-') {
        return Err("imprimante inconnue".into());
    }
    let home = std::env::var_os("HOME").unwrap_or_default();
    let issue = Command::new("/usr/bin/lpoptions").env_clear().env("HOME", home).args(["-d", nom]).output();
    match issue {
        Ok(i) if i.status.success() => Ok(()),
        Ok(i) => Err(String::from_utf8_lossy(&i.stderr).trim().to_owned()),
        Err(e) => Err(e.to_string()),
    }
}

/// Le nom d'usage de chaque application installée, par identifiant.
pub(crate) fn applications(anglais: bool) -> BTreeMap<String, String> {
    let mut noms = BTreeMap::new();
    let dossiers = std::env::var("XDG_DATA_DIRS").unwrap_or_else(|_| "/usr/local/share:/usr/share".into());
    let siens = std::env::var("HOME").map(|h| format!("{h}/.local/share")).unwrap_or_default();
    for dossier in dossiers.split(':').chain([siens.as_str(), "/var/lib/flatpak/exports/share"]) {
        for entree in
            std::fs::read_dir(Path::new(dossier).join("applications")).into_iter().flatten().flatten()
        {
            let chemin: PathBuf = entree.path();
            if chemin.extension().is_none_or(|e| e != "desktop") {
                continue;
            }
            let texte = read_to_string(&chemin).unwrap_or_default();
            let debut = texte.split("\n[Desktop Action").next().unwrap_or_default();
            let champ = |nom: &str| debut.lines().find_map(|l| l.strip_prefix(nom)).map(str::to_owned);
            if champ("NoDisplay=").is_some_and(|v| v == "true")
                || champ("Hidden=").is_some_and(|v| v == "true")
            {
                continue;
            }
            let traduit = if anglais { None } else { champ("Name[fr]=") };
            if let (Some(nom), Some(id)) = (traduit.or_else(|| champ("Name=")), chemin.file_stem()) {
                noms.entry(id.to_string_lossy().into_owned()).or_insert(nom);
            }
        }
    }
    noms
}
