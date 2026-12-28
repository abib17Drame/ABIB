// SPDX-License-Identifier: GPL-3.0-or-later
//! Le disque relu en entier chaque mois : sur secteur, quand personne ne travaille. Un fichier abîmé est nommé (STO-004).
//!
//! systemd l'appelle chaque heure. Presque toujours, il n'est pas l'heure et il rend la main.
use std::collections::BTreeMap;
use std::fs::{Permissions, create_dir_all, read_dir, remove_file, set_permissions, symlink_metadata};
use std::os::unix::fs::{MetadataExt, PermissionsExt, chown};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::secours::outils::{deja_dit, faire, tenter};
use crate::{Issue, journal, rate, usb};

/// Lisible par tous : une date et des nombres, aucun nom.
const ETAT: &str = "/var/lib/abib/entretien.json";
/// Un fichier par personne, qu'elle seule peut lire : un nom de fichier en dit déjà trop.
const ABIMES: &str = "/var/lib/abib/abimes";
const VOLUME: &str = "/var";

const JOUR: i64 = 86_400;
const MOIS: i64 = 30 * JOUR;
/// Une semaine de retard : la machine n'est jamais seule. On relit quand même, en passant après tout le monde.
const RETARD: i64 = 37 * JOUR;
const PAS: Duration = Duration::from_secs(10);

#[derive(Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
struct Etat {
    /// La première fois que ce programme a vu ce disque.
    vu: i64,
    finie: i64,
    /// Quand la vérification en cours a commencé. Zéro : aucune.
    commencee: i64,
    reparees: u64,
    perdues: u64,
    /// Tous les fichiers nommés, ceux du système compris.
    fichiers: u64,
}

impl Etat {
    /// Une horloge qui recule ne repousse pas la vérification pour toujours, et n'efface pas le dernier bilan.
    fn recaler(&mut self, ici: i64) -> bool {
        let avant = (self.vu, self.finie, self.commencee);
        self.vu = if self.vu == 0 { ici } else { self.vu.min(ici) };
        self.finie = self.finie.min(ici);
        self.commencee = self.commencee.min(ici);
        avant != (self.vu, self.finie, self.commencee)
    }
}

/// Le journal du noyau, tous démarrages compris : `--dmesg` s'arrêterait à celui-ci, et une vérification peut en
/// traverser plusieurs.
const NOYAU: [&str; 3] = ["_TRANSPORT=kernel", "--output=cat", "--quiet"];

#[derive(Debug, Serialize)]
struct Abimes<'a> {
    finie: i64,
    fichiers: &'a [String],
}

#[derive(Debug, PartialEq, Eq)]
enum Moment {
    PasEncore,
    /// Quand personne n'est là.
    Seul,
    Maintenant,
}

fn moment(etat: &Etat, ici: i64) -> Moment {
    let depuis = ici - etat.finie.max(etat.vu);
    match depuis {
        _ if etat.commencee == 0 && depuis < MOIS => Moment::PasEncore,
        _ if depuis < RETARD => Moment::Seul,
        _ => Moment::Maintenant,
    }
}

fn permis(moment: &Moment, secteur: bool, personne: bool) -> bool {
    secteur && (*moment == Moment::Maintenant || !personne)
}

/// « BTRFS warning (device dm-0): checksum error at logical 42 on dev /dev/dm-0, physical 42, root 257, inode 9,
/// offset 0, length 4096, links 1 (path: awa/Photos/plage (1).jpg) »
fn abimes(journal: &str) -> Vec<(u64, String)> {
    let un = |ligne: &str| {
        let (_, suite) = ligne.split_once(" at logical ")?;
        let (avant, chemin) = suite.split_once("(path: ")?;
        let racine = avant.split_once("root ")?.1.split([',', ' ']).next()?.parse().ok()?;
        Some((racine, chemin.trim_end().strip_suffix(')')?.to_owned()))
    };
    let mut tous: Vec<(u64, String)> = journal.lines().filter_map(un).collect();
    tous.sort();
    tous.dedup();
    tous
}

/// `sous` : le chemin du sous-volume dans le disque, tel que Btrfs le rend.
fn ou_est(sous: &str, chemin: &str) -> PathBuf {
    let base = match sous.split_once('/').unwrap_or((sous, "")) {
        ("home", reste) => Path::new("/var/home").join(reste),
        ("var", reste) => Path::new("/var").join(reste),
        (_, reste) => Path::new("/sysroot").join(reste),
    };
    base.join(chemin)
}

/// `None` : la ligne manque ou ne se lit pas. Ce n'est pas zéro.
fn nombre(statistiques: &str, cle: &str) -> Option<u64> {
    let ligne = statistiques.lines().find_map(|l| l.trim().strip_prefix(cle)?.strip_prefix(':'));
    ligne.and_then(|v| v.trim().parse().ok())
}

/// Btrfs finit avec 3 quand une erreur n'a pas pu être réparée : il y en a donc au moins une, quoi que dise le reste.
fn perdues(code: i32, statistiques: &str) -> u64 {
    let lues = nombre(statistiques, "uncorrectable_errors").unwrap_or(0);
    if code == 3 { lues.max(1) } else { lues }
}

fn relire(reprendre: bool) -> Issue<Child> {
    let geste = if reprendre { "resume" } else { "start" };
    // `-c 3` : le disque ne sert cette lecture que lorsqu'il n'a rien d'autre à faire.
    Command::new("/usr/sbin/btrfs")
        .args(["scrub", geste, "-B", "-c", "3", VOLUME])
        .env_clear()
        .env("LC_ALL", "C.UTF-8")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::inherit())
        .spawn()
        .map_err(rate("btrfs"))
}

/// Vrai quand tout est relu. Débranchée ou reprise en main, la machine garde l'endroit pour la prochaine fois.
fn suivre(mut enfant: Child, moment: &Moment) -> Issue<Option<i32>> {
    loop {
        if let Some(fin) = enfant.try_wait().map_err(rate("btrfs"))? {
            return Ok(fin.code());
        }
        if !permis(moment, abib_machine::secteur(), usb::quelqu_un()) {
            tenter(Command::new("/usr/sbin/btrfs"), &["scrub", "cancel", VOLUME]);
            enfant.wait().map_err(rate("btrfs"))?;
            return Ok(None);
        }
        std::thread::sleep(PAS);
    }
}

/// Range les noms par propriétaire. Un fichier du système n'est à personne : la version d'avant le remplace.
fn dire_les_noms(noms: &[(u64, String)], finie: i64) -> Issue<()> {
    let mut sous: BTreeMap<u64, String> = BTreeMap::new();
    let mut par_personne: BTreeMap<u32, Vec<String>> = BTreeMap::new();
    for (racine, chemin) in noms {
        let nom = sous.entry(*racine).or_insert_with(|| {
            let mots = ["inspect-internal", "subvolid-resolve", &racine.to_string(), VOLUME];
            faire(Command::new("/usr/sbin/btrfs"), &mots).unwrap_or_default().trim().to_owned()
        });
        let lieu = ou_est(nom, chemin);
        // Le journal du système se lit et se partage : un numéro, jamais le nom d'un document.
        journal(&format!("abîmé : un fichier du sous-volume {racine}"));
        if let Ok(fiche) = symlink_metadata(&lieu) {
            par_personne.entry(fiche.uid()).or_default().push(lieu.display().to_string());
        }
    }
    create_dir_all(ABIMES).map_err(rate("abîmés"))?;
    set_permissions(ABIMES, Permissions::from_mode(0o755)).map_err(rate("abîmés"))?;
    for ancien in read_dir(ABIMES).map_err(rate("abîmés"))?.flatten() {
        remove_file(ancien.path()).map_err(rate("abîmés"))?;
    }
    for (personne, fichiers) in &par_personne {
        let chemin = Path::new(ABIMES).join(format!("{personne}.json"));
        let abimes = Abimes { finie, fichiers };
        abib_etat::garder(&chemin, &abimes).map_err(rate("abîmés"))?;
        set_permissions(&chemin, Permissions::from_mode(0o600)).map_err(rate("abîmés"))?;
        chown(&chemin, Some(*personne), None).map_err(rate("abîmés"))?;
    }
    Ok(())
}

fn garder(etat: &Etat) -> Issue<()> {
    abib_etat::garder(Path::new(ETAT), etat).map_err(rate("entretien"))?;
    set_permissions(ETAT, Permissions::from_mode(0o644)).map_err(rate("entretien"))
}

fn passer() -> Issue<()> {
    let ici = chrono::Utc::now().timestamp();
    let mut etat: Etat = abib_etat::lire(Path::new(ETAT)).map_err(rate("entretien"))?.unwrap_or_default();
    if etat.recaler(ici) {
        garder(&etat)?;
    }
    let moment = moment(&etat, ici);
    if moment == Moment::PasEncore || !permis(&moment, abib_machine::secteur(), usb::quelqu_un()) {
        return Ok(());
    }
    let reprendre = etat.commencee != 0;
    if !reprendre {
        etat.commencee = ici;
        garder(&etat)?;
    }
    let mut code = suivre(relire(reprendre)?, &moment)?;
    if reprendre && code == Some(2) {
        // Rien à reprendre : Btrfs avait déjà fini, ou perdu l'endroit.
        etat.commencee = ici;
        garder(&etat)?;
        code = suivre(relire(false)?, &moment)?;
    }
    let code = match code {
        None => return Ok(()),
        // 3 : des erreurs que rien n'a pu réparer. C'est un résultat, pas une panne.
        Some(code @ (0 | 3)) => code,
        Some(_) => return Err("rate"),
    };
    let chiffres = faire(Command::new("/usr/sbin/btrfs"), &["scrub", "status", "-R", VOLUME])
        .map_err(deja_dit("rate"))?;
    let depuis = format!("--since=@{}", etat.commencee);
    let noyau = faire(Command::new("/usr/bin/journalctl"), &[&NOYAU[..], &[&depuis]].concat())
        .map_err(deja_dit("rate"))?;
    let noms = abimes(&noyau);
    let finie = chrono::Utc::now().timestamp();
    dire_les_noms(&noms, finie)?;
    garder(&Etat {
        vu: etat.vu,
        finie,
        commencee: 0,
        reparees: nombre(&chiffres, "corrected_errors").unwrap_or_else(|| {
            journal("vérification : le nombre d'erreurs réparées ne se lit pas");
            0
        }),
        perdues: perdues(code, &chiffres),
        fichiers: noms.len().try_into().unwrap_or(u64::MAX),
    })
}

pub(crate) fn verifier() -> bool {
    passer().is_ok()
}

#[cfg(test)]
mod essais {
    use super::*;

    #[test]
    fn une_erreur_que_btrfs_annonce_n_est_jamais_comptee_zero() {
        assert_eq!(perdues(3, "\tuncorrectable_errors: 4\n"), 4);
        assert_eq!(perdues(3, ""), 1);
        assert_eq!(perdues(3, "uncorrectable_errors: ?"), 1);
        assert_eq!(perdues(0, "uncorrectable_errors: 0"), 0);
    }

    #[test]
    fn sto_004_chaque_mois_quand_personne_n_est_la() {
        let etat = Etat { vu: 1000, finie: 5000, ..Etat::default() };
        assert_eq!(moment(&etat, 5000 + MOIS - 1), Moment::PasEncore);
        assert_eq!(moment(&etat, 5000 + MOIS), Moment::Seul);
        assert_eq!(moment(&etat, 5000 + RETARD), Moment::Maintenant);
        let coupee = Etat { commencee: 6000, ..etat };
        assert_eq!(moment(&coupee, 6000 + JOUR), Moment::Seul, "une vérification coupée se finit d'abord");
    }

    #[test]
    fn sto_004_une_horloge_qui_recule_garde_le_bilan() {
        let mut etat = Etat { vu: 1000, finie: 5000, commencee: 0, reparees: 2, perdues: 1, fichiers: 1 };
        assert!(!etat.recaler(6000));
        assert!(etat.recaler(3000));
        assert_eq!(etat, Etat { vu: 1000, finie: 3000, commencee: 0, reparees: 2, perdues: 1, fichiers: 1 });
        assert_eq!(moment(&etat, 3000), Moment::PasEncore, "rien ne se relance pour une horloge");
        let mut neuf = Etat::default();
        assert!(neuf.recaler(3000) && neuf.vu == 3000);
    }

    /// Coupée puis reprise, une vérification traverse un redémarrage : les fichiers nommés avant comptent aussi.
    #[test]
    fn sto_004_le_journal_ne_s_arrete_pas_a_ce_demarrage() {
        assert!(!NOYAU.iter().any(|m| ["--dmesg", "-k", "-b", "--boot"].contains(m)));
    }

    #[test]
    fn sto_004_jamais_sur_batterie_ni_sous_les_mains() {
        assert!(permis(&Moment::Seul, true, false));
        assert!(!permis(&Moment::Seul, true, true));
        assert!(permis(&Moment::Maintenant, true, true));
        assert!(!permis(&Moment::Maintenant, false, false), "en retard, la batterie passe quand même avant");
    }

    #[test]
    fn sto_s3_le_noyau_nomme_le_fichier() {
        let dit = "BTRFS info (device dm-0): scrub: started on devid 1\n\
            BTRFS warning (device dm-0): checksum error at logical 42 on dev /dev/dm-0, physical 42, root 257, inode 9, offset 0, length 4096, links 1 (path: awa/Photos/plage (1).jpg)\n\
            BTRFS warning (device dm-0): checksum error at logical 46 on dev /dev/dm-0, physical 46, root 257, inode 9, offset 4096, length 4096, links 1 (path: awa/Photos/plage (1).jpg)\n\
            BTRFS warning (device dm-0): i/o error at logical 9 on dev /dev/dm-0, physical 9 root 5 inode 7 offset 0 length 4096 links 1 (path: x)\n";
        assert_eq!(abimes(dit), [(5, "x".into()), (257, "awa/Photos/plage (1).jpg".into())]);
    }

    #[test]
    fn le_chemin_est_celui_que_la_personne_connait() {
        assert_eq!(ou_est("home", "awa/a.txt"), Path::new("/var/home/awa/a.txt"));
        assert_eq!(ou_est("home/fil/3", "awa/a.txt"), Path::new("/var/home/fil/3/awa/a.txt"));
        assert_eq!(ou_est("racine", "ostree/repo/x"), Path::new("/sysroot/ostree/repo/x"));
    }

    #[test]
    fn les_chiffres_de_btrfs_se_lisent() {
        let dit = "UUID: x\n\tcsum_errors: 3\n\tcorrected_errors: 1\n\tuncorrectable_errors: 2\n";
        assert_eq!(
            (nombre(dit, "corrected_errors"), nombre(dit, "uncorrectable_errors")),
            (Some(1), Some(2))
        );
    }
}
