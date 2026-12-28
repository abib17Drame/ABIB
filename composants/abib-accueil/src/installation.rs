// SPDX-License-Identifier: GPL-3.0-or-later
//! Vérifie une dernière fois, écrit les ordres d'Anaconda en mémoire vive, le lance et raconte où il en est.
use std::fs::{DirBuilder, OpenOptions, read_to_string, remove_dir_all};
use std::io::{BufRead, BufReader, Read, Write};
use std::os::unix::fs::{DirBuilderExt, FileExt, OpenOptionsExt};
use std::os::unix::process::CommandExt;
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use abib_disques::{Choix, Disque, Mode, Refus};
use serde_json::{Value, json};

use crate::journal;
use crate::kickstart::{SOURCE, kickstart};
use crate::secours::{Montage, demarrage};

/// En mémoire vive, root seul : la phrase et la clé y passent.
const DOSSIER: &str = "/run/abib-installation";
/// Où Anaconda recopie ses ordres.
const COPIE: &str = "/run/install/ks.cfg";
/// Écrit par la clé au démarrage, une fois son empreinte vérifiée (INS-008).
const SUPPORT_SAIN: &str = "/run/abib-support-sain";
const CIBLE: &str = "/mnt/sysimage";

fn dire(message: &Value) {
    // L'écran est parti : l'installation continue, elle ne s'arrête pas au milieu d'un disque.
    let mut sortie = std::io::stdout();
    if let Err(e) = writeln!(sortie, "{message}").and_then(|()| sortie.flush()) {
        journal(&format!("écran absent : {e}"));
    }
}

fn poser(nom: &str, texte: &str) -> std::io::Result<()> {
    let mut fichier =
        OpenOptions::new().write(true).create_new(true).mode(0o600).open(Path::new(DOSSIER).join(nom))?;
    fichier.write_all(texte.as_bytes())
}

fn preparer(texte: &str, (phrase, cle): (&str, &str)) -> Result<(), &'static str> {
    let rate = |e: std::io::Error| {
        journal(&format!("préparation : {e}"));
        "rate"
    };
    match remove_dir_all(DOSSIER) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => return Err(rate(e)),
        _ => {}
    }
    DirBuilder::new().mode(0o700).create(DOSSIER).map_err(rate)?;
    // Tué ici, `ExecStopPost` lit ce numéro et efface le dossier.
    poser("pid", &std::process::id().to_string()).map_err(rate)?;
    poser("ks", texte).map_err(rate)?;
    poser("phrase", phrase).and_then(|()| poser("cle", cle)).map_err(rate)
}

/// Les octets déjà posés sur la cible, tant qu'elle est montée.
fn poses() -> Option<u64> {
    let montee = read_to_string("/proc/mounts").ok()?.lines().any(|l| l.split(' ').nth(1) == Some(CIBLE));
    let v = montee.then(|| rustix::fs::statvfs(CIBLE).ok()).flatten()?;
    Some(v.f_blocks.saturating_sub(v.f_bfree).saturating_mul(v.f_frsize))
}

/// Quatre-vingt-quinze pour cent au plus : la fin ne se mesure pas, et une barre pleine qui attend ment.
#[allow(clippy::cast_precision_loss, reason = "une barre d'avancement n'a pas besoin de l'octet près")]
fn part(poses: u64, attendus: u64) -> f64 {
    if attendus == 0 { 0.0 } else { (poses as f64 / attendus as f64).min(0.95) }
}

/// Sans `--liveinst` : avec lui, Anaconda 45 ignore `--kickstart` (`find_kickstart`) et n'installe rien.
const ORDRE: [&str; 6] =
    ["--", "/usr/bin/anaconda", "--cmdline", "--nosave=all", "--kickstart", "/run/abib-installation/ks"];
/// Le premier dossier porte le `systemctl` qui refuse à Anaconda de redémarrer la machine.
const CHEMINS: &str = "/usr/libexec/abib-anaconda:/usr/sbin:/usr/bin";
/// `LANG` est lue sans défaut par `write_vc_configuration` : absente, Anaconda tombe avant de toucher au disque.
const MILIEU: [(&str, &str); 5] =
    [("PATH", CHEMINS), ("HOME", "/root"), ("LANG", "en_US.UTF-8"), ("LC_ALL", "C.UTF-8"), ("TERM", "dumb")];

/// Où Anaconda raconte ce qu'il fait, et le mot qu'il y écrit quand il tombe.
const RECIT: &str = "/tmp/anaconda.log";
const TOMBE: &[u8] = b"running handleException";
/// Le temps qu'il sorte de lui-même.
const SORTIE: Duration = Duration::from_secs(10);

/// Lit ce qui s'ajoute à un récit, depuis son début ou depuis la fin d'une tentative d'avant.
struct Recit<'a> {
    chemin: &'a Path,
    lu: u64,
    fin: Vec<u8>,
}

impl<'a> Recit<'a> {
    fn nouveau(chemin: &'a Path) -> Self {
        Self { chemin, lu: std::fs::metadata(chemin).map_or(0, |m| m.len()), fin: Vec::new() }
    }

    /// Vrai s'il s'est dit tombé depuis la dernière lecture.
    fn tombe(&mut self) -> bool {
        let Ok(fichier) = std::fs::File::open(self.chemin) else { return false };
        if fichier.metadata().is_ok_and(|m| m.len() < self.lu) {
            self.lu = 0;
        }
        let mut morceau = vec![0; 1 << 16];
        while let Ok(n @ 1..) = fichier.read_at(&mut morceau, self.lu) {
            self.lu += n as u64;
            self.fin.extend(morceau.iter().take(n));
            if self.fin.windows(TOMBE.len()).any(|m| m == TOMBE) {
                return true;
            }
            // Le mot peut être coupé entre deux lectures.
            self.fin.drain(..self.fin.len().saturating_sub(TOMBE.len()));
        }
        false
    }
}

/// Attend la fin d'Anaconda. Tombé pendant la copie, il cherche un écran qu'il n'a pas et ne rend jamais la main : il
/// est alors arrêté, avec tout ce qu'il a lancé, pour que la suite puisse se défaire (SEC-004).
fn attendre(
    enfant: &mut Child,
    recit: &mut Recit<'_>,
    sortie: Duration,
    pas: &mut dyn FnMut(),
) -> Result<(), String> {
    let mut limite: Option<Instant> = None;
    loop {
        if let Some(issue) = enfant.try_wait().map_err(|e| e.to_string())? {
            return if issue.success() { Ok(()) } else { Err(issue.to_string()) };
        }
        if limite.is_none() && recit.tombe() {
            limite = Some(Instant::now() + sortie);
        }
        if limite.is_some_and(|l| Instant::now() >= l) {
            let groupe = i32::try_from(enfant.id()).ok().and_then(rustix::process::Pid::from_raw);
            let tue = groupe.map(|g| rustix::process::kill_process_group(g, rustix::process::Signal::KILL));
            if !matches!(tue, Some(Ok(()))) {
                enfant.kill().map_err(|e| e.to_string())?;
            }
            enfant.wait().map_err(|e| e.to_string())?;
            return Err("tombé sans rendre la main, arrêté".into());
        }
        pas();
        std::thread::sleep(Duration::from_millis(500));
    }
}

fn anaconda(suivi: &mut dyn FnMut(&str, Option<f64>)) -> Result<(), &'static str> {
    let attendus: u64 =
        read_to_string(format!("{SOURCE}.octets")).ok().and_then(|t| t.trim().parse().ok()).unwrap_or(0);
    // Anaconda cherche un bus de session pour empêcher la veille. Sans bus, il s'arrête net : on lui en donne un, vide.
    let mut recit = Recit::nouveau(Path::new(RECIT));
    let lance = Command::new("/usr/bin/dbus-run-session")
        .args(ORDRE)
        .env_clear()
        .envs(MILIEU)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::inherit())
        .process_group(0)
        .spawn();
    let mut enfant = lance.map_err(|e| {
        journal(&format!("anaconda : {e}"));
        "rate"
    })?;
    if let Some(sortie) = enfant.stdout.take() {
        std::thread::spawn(move || {
            for ligne in BufReader::new(sortie).lines().map_while(Result::ok) {
                journal(&ligne);
            }
        });
    }
    let mut avant = None;
    let mut raconter = || {
        let ici = poses().map_or(("copie-disque", None), |n| {
            let part = part(n, attendus);
            (if part < 0.95 { "copie-systeme" } else { "copie-fin" }, Some(part))
        });
        if avant != Some(ici) {
            suivi(ici.0, ici.1);
            avant = Some(ici);
        }
    };
    attendre(&mut enfant, &mut recit, SORTIE, &mut raconter).map_err(|e| {
        journal(&format!("anaconda : {e}"));
        "rate-installation"
    })
}

/// Écrit les ordres en mémoire, lance Anaconda, puis efface les ordres. `secrets` : la phrase et la clé de secours.
pub(crate) fn poser_systeme(
    texte: &str,
    secrets: (&str, &str),
    suivi: &mut dyn FnMut(&str, Option<f64>),
) -> Result<(), &'static str> {
    let issue = preparer(texte, secrets).and_then(|()| anaconda(suivi));
    if let Err(e) = remove_dir_all(DOSSIER) {
        journal(&format!("ordres non effacés : {e}"));
    }
    // Anaconda garde sa propre copie des ordres, la phrase comprise.
    match std::fs::remove_file(COPIE) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => journal(&format!("copie non effacée : {e}")),
        _ => {}
    }
    issue
}

/// La santé des disques et la place de leurs fichiers. Lire les disques demande root, l'écran ne l'a pas.
fn examiner() {
    let examens = abib_disques::examiner().unwrap_or_else(|e| {
        journal(&format!("examen : {e}"));
        Vec::new()
    });
    dire(&json!({ "examens": examens }));
}

/// Ce que le programme regarde lui-même avant d'écrire, sans croire l'écran.
struct Constat<'a> {
    /// Ce qui manque à la machine (MAT-001).
    manques: &'a [&'static str],
    /// La marque de la clé relue.
    sain: &'a Path,
    presents: &'a dyn Fn() -> std::io::Result<Vec<Disque>>,
    mourant: &'a dyn Fn(&str) -> bool,
    voisin: &'a dyn Fn(&str) -> Option<bool>,
}

fn voisin(esp: &str) -> Option<bool> {
    let esp = Montage::nouveau(&format!("/dev/{esp}"), "esp-voisin", "ro,nosuid,nodev,noexec")?;
    demarrage::voisin(&esp.0, None, &demarrage::present)
}

fn permettre(choix: &Choix, vu: &Constat<'_>) -> Result<(), &'static str> {
    if let Some(premier) = vu.manques.first() {
        journal(&format!("machine refusée : {:?}", vu.manques));
        return Err(premier);
    }
    if !vu.sain.exists() {
        return Err("refus-support-abime");
    }
    let presents = (vu.presents)().map_err(|e| {
        journal(&format!("lsblk : {e}"));
        "refus-change"
    })?;
    choix.verifier(&presents).map_err(Refus::cle)?;
    // Relu ici : l'écran a pu ne pas attendre la réponse du disque.
    if !choix.malgre_panne && (vu.mourant)(&choix.disque.noyau) {
        return Err(Refus::Mourant.cle());
    }
    // Une reprise y a peut-être déjà posé le nôtre : elle passe (INS-006). À côté, on n'écrase personne (INS-009).
    if let (Mode::ACote, Some(esp)) = (choix.mode, &choix.disque.esp)
        && (vu.voisin)(esp).ok_or("rate")?
    {
        return Err("refus-voisin");
    }
    Ok(())
}

fn installer(ligne: &str, vu: &Constat<'_>) -> Result<(), &'static str> {
    #[expect(clippy::map_err_ignore, reason = "le détail porterait la phrase du disque")]
    let choix: Choix = serde_json::from_str(ligne).map_err(|_| "rate")?;
    permettre(&choix, vu)?;
    journal(&format!("installation : {choix:?}"));
    let texte = kickstart(&choix).ok_or("rate")?;
    poser_systeme(&texte, (&choix.phrase, &choix.cle), &mut |cle, part| {
        dire(&json!({ "etape": [cle, part] }));
    })
}

pub(crate) fn repondre() {
    let mut ligne = String::new();
    let lue = BufReader::new(std::io::stdin().take(65_536)).read_line(&mut ligne);
    if lue.is_ok() && ligne.trim() == "\"examiner\"" {
        return examiner();
    }
    let vu = Constat {
        manques: &abib_disques::machine::manques(),
        sain: Path::new(SUPPORT_SAIN),
        presents: &abib_disques::lire,
        mourant: &abib_disques::mourant,
        voisin: &voisin,
    };
    let issue = if lue.is_ok() { installer(&ligne, &vu) } else { Err("rate") };
    dire(&match issue {
        Ok(()) => json!("fini"),
        Err(cle) => json!({ "erreur": cle }),
    });
}

#[cfg(test)]
mod essais {
    use super::*;

    #[test]
    fn la_barre_ne_se_dit_jamais_pleine_avant_la_fin() {
        assert!((part(50, 100) - 0.5).abs() < 1e-9);
        assert!((part(300, 100) - 0.95).abs() < 1e-9);
        assert!(part(5, 0).abs() < 1e-9);
    }

    #[test]
    fn anaconda_lit_nos_ordres_et_ne_redemarre_pas_la_machine() {
        assert!(!ORDRE.contains(&"--liveinst"), "avec lui, --kickstart est ignoré");
        assert_eq!(ORDRE.last(), Some(&format!("{DOSSIER}/ks").as_str()));
        assert!(MILIEU.iter().any(|(nom, _)| *nom == "LANG"), "sans elle, Anaconda s'arrête");
        let premier = CHEMINS.split(':').next().unwrap();
        let faux = format!("{}/../../image/cle/racine{premier}/systemctl", env!("CARGO_MANIFEST_DIR"));
        let rendu = Command::new(&faux).args(["--no-wall", "reboot"]).output().unwrap();
        assert!(rendu.status.success() && !rendu.stderr.is_empty());
    }

    #[test]
    fn sec_004_un_installateur_tombe_rend_la_main() {
        let recit = std::env::temp_dir().join(format!("abib-recit-{}", std::process::id()));
        std::fs::write(&recit, "hier : running handleException\n").unwrap();
        let essai = |ordre: &str| {
            let mut suite = Recit::nouveau(&recit);
            let mut lance = Command::new("/usr/bin/bash");
            lance.args(["-c", ordre]).env("RECIT", &recit).process_group(0);
            let mut enfant = lance.spawn().unwrap();
            let debut = Instant::now();
            let issue = attendre(&mut enfant, &mut suite, Duration::from_millis(100), &mut || {});
            (issue, debut.elapsed(), enfant.id())
        };
        // Une chute d'avant ne compte pas.
        assert_eq!(essai("sleep 0.7").0, Ok(()));
        assert!(essai("exit 3").0.is_err());
        let (issue, duree, groupe) = essai(
            "printf 'running handle' >> $RECIT; sleep 0.6; echo Exception >> $RECIT; sleep 60 & sleep 60",
        );
        std::fs::remove_file(&recit).unwrap();
        assert!(issue.is_err() && duree < Duration::from_secs(10), "{issue:?} {duree:?}");
        // Ce qu'il avait lancé part avec lui.
        let groupe = rustix::process::Pid::from_raw(i32::try_from(groupe).unwrap()).unwrap();
        std::thread::sleep(Duration::from_millis(200));
        let vivants = std::fs::read_dir("/proc").unwrap().flatten().filter(|p| {
            let etat = read_to_string(p.path().join("stat")).unwrap_or_default();
            let mots: Vec<&str> = etat.rsplit(") ").next().unwrap_or_default().split(' ').collect();
            mots.get(2) == Some(&groupe.as_raw_nonzero().to_string().as_str()) && mots.first() != Some(&"Z")
        });
        assert_eq!(vivants.count(), 0);
    }

    #[test]
    fn une_demande_illisible_n_ecrit_rien() {
        let vu = Constat {
            manques: &[],
            sain: Path::new("/"),
            presents: &|| Ok(Vec::new()),
            mourant: &|_| false,
            voisin: &|_| None,
        };
        assert_eq!(installer("{}", &vu), Err("rate"));
    }

    /// Le disque du choix n'existe pas ici : même si un contrôle sautait, rien ne s'écrirait.
    fn choix() -> Choix {
        let json = r#"{"disque":{"noyau":"absent0","modele":"Essai","serie":"","taille":60000000000,"externe":false,
            "support":false,"contenus":[],"occupe":0,"libre":59000000000,"esp":null,"gpt":false},"mode":"Entier",
            "recopie":"","phrase":"canard violon pluie","cle":"cbde-fghi-jkln-rtuv-cbde-fghi-jkln-rtuv",
            "cle_retapee":"cbde-fghi-jkln-rtuv-cbde-fghi-jkln-rtuv","langue":"fr_FR.UTF-8","clavier":"fr"}"#;
        serde_json::from_str(json).unwrap()
    }

    #[test]
    fn ins_s6_une_cle_non_verifiee_n_ecrit_rien() {
        let c = choix();
        let presents = || Ok(vec![choix().disque]);
        let sain = Constat {
            manques: &[],
            sain: Path::new("/"),
            presents: &presents,
            mourant: &|_| false,
            voisin: &|_| None,
        };
        assert_eq!(permettre(&c, &sain), Ok(()));
        let abime = Constat { sain: Path::new("/absent/marque"), ..sain };
        assert_eq!(permettre(&c, &abime), Err("refus-support-abime"));
        let faible = Constat { manques: &["manque-memoire"], sain: Path::new("/"), ..abime };
        assert_eq!(permettre(&c, &faible), Err("manque-memoire"), "MAT-001 : avant toute écriture");
    }

    #[test]
    fn un_disque_mourant_ou_change_est_refuse_meme_si_l_ecran_l_a_accepte() {
        let mut c = choix();
        let presents = || Ok(vec![choix().disque]);
        let vu = Constat {
            manques: &[],
            sain: Path::new("/"),
            presents: &presents,
            mourant: &|n| n == "absent0",
            voisin: &|_| None,
        };
        assert_eq!(permettre(&c, &vu), Err("refus-mourant"));
        c.malgre_panne = true;
        assert_eq!(permettre(&c, &vu), Ok(()));
        let parti = || Ok(Vec::new());
        assert_eq!(permettre(&c, &Constat { presents: &parti, ..vu }), Err("refus-change"));
    }

    #[test]
    fn ins_009_un_fedora_voisin_garde_son_demarrage() {
        let mut c = choix();
        c.mode = Mode::ACote;
        c.disque.esp = Some("absent0p1".into());
        (c.disque.gpt, c.disque.occupe) = (true, 90_000_000_000);
        let disque = c.disque.clone();
        let presents = || Ok(vec![disque.clone()]);
        let avec = |voisin: &dyn Fn(&str) -> Option<bool>, c: &Choix| {
            permettre(
                c,
                &Constat {
                    manques: &[],
                    sain: Path::new("/"),
                    presents: &presents,
                    mourant: &|_| false,
                    voisin,
                },
            )
        };
        assert_eq!(avec(&|n| Some(n == "absent0p1"), &c), Err("refus-voisin"));
        assert_eq!(avec(&|_| Some(false), &c), Ok(()), "Windows ou Ubuntu : chacun son dossier");
        assert_eq!(avec(&|_| None, &c), Err("rate"), "dans le doute, rien n'est écrit");
    }
}
