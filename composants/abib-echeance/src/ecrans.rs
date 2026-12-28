// SPDX-License-Identifier: GPL-3.0-or-later
//! Un ensemble d'écrans jamais vu ouvre la question : étendre, dupliquer, un seul (AFF-003). Connu, rien ne s'affiche :
//! le compositeur remet sa disposition (AFF-002).
//!
//! Aucun écran allumé : les prises sont interrogées de nouveau, puis une image simple est tentée (AFF-009).
use std::collections::BTreeSet;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Duration;

use abib_machine::Outil;

abib_textes::textes!("ecrans");

/// Une seconde demande dans ce délai : la première n'a pas suffi.
const REDEMANDE: Duration = Duration::from_secs(30);
/// Les plus courantes d'abord. Presque tout écran connaît la première.
const SIMPLES: [(u32, u32); 5] = [(1024, 768), (1280, 720), (800, 600), (640, 480), (1920, 1080)];

/// Une sortie du compositeur : son nom, allumée ou non, ses modes en millièmes de hertz.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Sortie {
    nom: String,
    allumee: bool,
    modes: Vec<(u32, u32, u32)>,
}

/// La sortie de `cosmic-randr list --kdl`.
fn lire(kdl: &str) -> Vec<Sortie> {
    let mut toutes: Vec<Sortie> = Vec::new();
    for ligne in kdl.lines() {
        let mots: Vec<&str> = ligne.split_whitespace().collect();
        match mots.as_slice() {
            ["output", nom, reste @ ..] => toutes.push(Sortie {
                nom: nom.trim_matches('"').to_owned(),
                allumee: reste.iter().any(|m| m.contains("enabled=") && m.contains("true")),
                modes: Vec::new(),
            }),
            ["mode", l, h, f, ..] => {
                if let (Some(s), Ok(l), Ok(h), Ok(f)) = (toutes.last_mut(), l.parse(), h.parse(), f.parse()) {
                    s.modes.push((l, h, f));
                }
            }
            _ => {}
        }
    }
    // Un nom devient un argument : jamais une option.
    toutes.retain(|s| s.nom.starts_with(|c: char| c.is_ascii_alphanumeric()));
    toutes
}

/// Allumer, puis la définition la plus répandue que l'écran annonce, à la fréquence la plus basse.
fn simple(sortie: &Sortie) -> Vec<Vec<String>> {
    let mut suite = vec![vec!["enable".to_owned(), sortie.nom.clone()]];
    let basse = |(l, h): &(u32, u32)| {
        sortie
            .modes
            .iter()
            .filter(|(ml, mh, _)| ml == l && mh == h)
            .min_by_key(|(_, _, f)| f.abs_diff(60_000))
    };
    if let Some((l, h, f)) = SIMPLES.iter().find_map(basse) {
        let hertz = format!("{}.{:03}", f / 1000, f % 1000);
        let mots = ["mode", "--refresh", &hertz, "--scale", "1", &sortie.nom, &l.to_string(), &h.to_string()];
        suite.push(mots.map(str::to_owned).to_vec());
    }
    suite
}

fn randr(arguments: &[String]) -> Option<String> {
    let garder =
        ["WAYLAND_DISPLAY", "XDG_RUNTIME_DIR"].iter().filter_map(|n| Some((n, std::env::var_os(n)?)));
    let mut ordre = Command::new("/usr/bin/cosmic-randr");
    let issue = ordre.args(arguments).env_clear().envs(garder).env("LC_ALL", "C.UTF-8").output().ok()?;
    issue.status.success().then(|| String::from_utf8_lossy(&issue.stdout).into_owned())
}

fn sorties() -> Vec<Sortie> {
    lire(&randr(&["list".to_owned(), "--kdl".to_owned()]).unwrap_or_default())
}

/// `demande` : une personne a tapé le raccourci, car elle ne voit rien, quoi qu'en dise le compositeur.
#[allow(clippy::print_stderr, reason = "journald recueille l'erreur standard")]
pub(crate) fn reveiller(demande: bool) {
    let allumees = |s: &[Sortie]| s.iter().any(|s| s.allumee);
    if !demande && allumees(&sorties()) {
        // L'écran dort, il n'est pas perdu.
        return;
    }
    let marque = std::env::var_os("XDG_RUNTIME_DIR").map(|d| PathBuf::from(d).join("abib-ecran-noir"));
    let recente = marque.as_ref().and_then(|m| m.metadata().ok()?.modified().ok()?.elapsed().ok());
    let insiste = demande && recente.is_some_and(|age| age < REDEMANDE);
    if let Some(marque) = marque {
        #[expect(
            clippy::let_underscore_must_use,
            reason = "sans marque, la demande suivante compte comme la première"
        )]
        let _ = std::fs::write(marque, "");
    }
    if let Err(e) = Outil::Systemctl.faire(&["start", "abib-detecter-ecrans.service"]) {
        eprintln!("détection des écrans : {e}");
    }
    // Un écran met jusqu'à deux secondes à répondre.
    std::thread::sleep(Duration::from_secs(3));
    let trouvees = sorties();
    if allumees(&trouvees) && !insiste {
        return;
    }
    eprintln!("aucune image : définition simple sur {} écran(s)", trouvees.len());
    let mut bien = false;
    for ordre in trouvees.iter().flat_map(simple) {
        bien |= randr(&ordre).is_some();
    }
    if bien
        && let Ok(bus) = zbus::block_on(
            zbus::connection::Builder::session().method_timeout(std::time::Duration::from_secs(25)).build(),
        )
    {
        let t = textes();
        let _ =
            crate::avis(&bus, 0, "video-display", &t.dire("simple", &[]), &t.dire("simple-dit", &[]), false);
    }
}

/// Aucune prise n'envoie d'image, d'après le noyau. Un écran en veille y ressemble : `reveiller` tranche.
fn muets(racine: &Path) -> bool {
    let prises = std::fs::read_dir(racine).into_iter().flatten().flatten();
    let etats: Vec<String> =
        prises.filter_map(|e| std::fs::read_to_string(e.path().join("enabled")).ok()).collect();
    !etats.is_empty() && etats.iter().all(|e| e.trim() != "enabled")
}

/// La plaque de l'écran : marque, modèle, série. Sans elle, le nom de la prise.
fn branches(racine: &Path) -> BTreeSet<String> {
    let un = |d: PathBuf| {
        let etat = std::fs::read_to_string(d.join("status")).ok()?;
        (etat.trim() == "connected").then_some(())?;
        let plaque = std::fs::read(d.join("edid")).unwrap_or_default();
        let prise = d.file_name()?.to_string_lossy().into_owned();
        let lue: String = plaque.get(8..18).unwrap_or_default().iter().map(|o| format!("{o:02x}")).collect();
        Some(if lue.is_empty() { prise } else { lue })
    };
    let mut ici = BTreeSet::new();
    for plaque in std::fs::read_dir(racine).into_iter().flatten().flatten().filter_map(|e| un(e.path())) {
        // Deux écrans du même lot n'ont parfois pas de série : ils comptent quand même pour deux.
        let mut nom = plaque.clone();
        for n in 2_u32.. {
            if ici.insert(nom) {
                break;
            }
            nom = format!("{plaque}-{n}");
        }
    }
    ici
}

/// Rend l'ensemble s'il faut poser la question.
fn nouveau(ici: &BTreeSet<String>, connus: &str) -> Option<String> {
    let ligne = ici.iter().map(String::as_str).collect::<Vec<_>>().join(" ");
    (ici.len() > 1 && !connus.lines().any(|l| l == ligne)).then_some(ligne)
}

#[allow(clippy::print_stderr, reason = "journald recueille l'erreur standard")]
fn regarder(memoire: &Path) {
    let connus = std::fs::read_to_string(memoire).unwrap_or_default();
    let Some(ligne) = nouveau(&branches(Path::new("/sys/class/drm")), &connus) else { return };
    if let Err(e) = abib_etat::ecrire(memoire, format!("{connus}{ligne}\n").as_bytes()) {
        eprintln!("écrans connus : {e}");
    }
    if let Err(e) = Outil::Systemctl.faire(&["--user", "start", "abib-ecran.service"]) {
        eprintln!("question sur l'écran : {e}");
    }
}

#[allow(clippy::print_stderr, reason = "journald recueille l'erreur standard")]
fn secourir() {
    if muets(Path::new("/sys/class/drm"))
        && let Err(e) =
            Outil::Systemctl.faire(&["--user", "start", "--no-block", "abib-reveil-ecrans.service"])
    {
        eprintln!("réveil des écrans : {e}");
    }
}

pub(crate) fn guetter(memoire: &Path) {
    // Le bureau d'abord.
    std::thread::sleep(Duration::from_secs(20));
    regarder(memoire);
    secourir();
    let guet = Command::new("/usr/bin/udevadm")
        .args(["monitor", "--udev", "--subsystem-match=drm"])
        .env_clear()
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .spawn();
    let Ok(mut guet) = guet else { return };
    let sortie = guet.stdout.take();
    for ligne in sortie.into_iter().flat_map(|s| BufReader::new(s).lines()).map_while(Result::ok) {
        if ligne.starts_with("UDEV") {
            // Le compositeur allume d'abord : la question vient sur une image (AFF-001).
            std::thread::sleep(Duration::from_secs(2));
            regarder(memoire);
            secourir();
        }
    }
    #[expect(clippy::let_underscore_must_use, reason = "déjà fini : il n'y a plus rien à arrêter")]
    let _ = guet.wait();
}

#[cfg(test)]
mod essais {
    use super::*;

    #[test]
    fn la_meme_salle_demain_ne_demande_rien() {
        let deux = BTreeSet::from(["aa".to_owned(), "bb".to_owned()]);
        assert_eq!(nouveau(&deux, "").as_deref(), Some("aa bb"));
        assert_eq!(nouveau(&deux, "cc\naa bb\n"), None);
        assert_eq!(nouveau(&BTreeSet::from(["aa".to_owned()]), ""), None, "un seul écran");
    }

    #[test]
    fn aff_003_deux_ecrans_jumeaux_sont_deux_ecrans() {
        let ici = std::env::temp_dir().join(format!("abib-jumeaux-{}", std::process::id()));
        for prise in ["card0-DP-1", "card0-DP-2"] {
            std::fs::create_dir_all(ici.join(prise)).unwrap();
            std::fs::write(ici.join(prise).join("status"), "connected\n").unwrap();
            std::fs::write(ici.join(prise).join("edid"), [7; 128]).unwrap();
        }
        let vus = branches(&ici);
        std::fs::remove_dir_all(&ici).unwrap();
        assert_eq!(vus.len(), 2);
        assert!(nouveau(&vus, "").is_some());
    }

    #[test]
    fn aff_009_une_image_simple_se_choisit_dans_ce_que_l_ecran_annonce() {
        let kdl = "output \"HDMI-A-1\" enabled=#false {\n  modes {\n    mode 3840 2160 60000 preferred=#true\n    mode 1024 768 75029\n    mode 1024 768 60004\n  }\n}\noutput \"--help\" enabled=#true {\n}\n";
        let lues = lire(kdl);
        assert_eq!(lues.len(), 1, "un nom qui ressemble à une option est écarté");
        let dits: Vec<String> = simple(&lues[0]).iter().map(|o| o.join(" ")).collect();
        assert_eq!(dits, ["enable HDMI-A-1", "mode --refresh 60.004 --scale 1 HDMI-A-1 1024 768"]);
        let rare = Sortie { modes: vec![(2880, 1800, 60_000)], ..lues[0].clone() };
        assert_eq!(simple(&rare).len(), 1, "sans définition connue, l'écran garde la sienne");
    }

    #[test]
    fn aff_009_aucune_prise_allumee_se_voit_sans_droit() {
        let racine = std::env::temp_dir().join(format!("abib-drm-{}", std::process::id()));
        assert!(!muets(&racine), "sans carte graphique lisible, on ne conclut rien");
        for prise in ["card0-eDP-1", "card0-HDMI-A-1"] {
            std::fs::create_dir_all(racine.join(prise)).unwrap();
            std::fs::write(racine.join(prise).join("enabled"), "disabled\n").unwrap();
        }
        assert!(muets(&racine));
        std::fs::write(racine.join("card0-HDMI-A-1/enabled"), "enabled\n").unwrap();
        assert!(!muets(&racine));
        std::fs::remove_dir_all(&racine).unwrap();
    }
}
