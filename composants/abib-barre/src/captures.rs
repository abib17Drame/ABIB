// SPDX-License-Identifier: GPL-3.0-or-later
//! Qui écoute, regarde ou filme : lu chez PipeWire, au changement (TEM-004).
use std::collections::BTreeMap;
use std::io::{BufRead, BufReader};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use serde_json::Value;

use crate::systeme::Outil;

/// Entre deux essais, puis le double, sans dépasser le maximum.
const ATTENTE: Duration = Duration::from_secs(1);
const ATTENTE_MAX: Duration = Duration::from_secs(30);
/// Un guet qui a tenu ce temps n'était pas en panne.
const TENU: Duration = Duration::from_mins(1);

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Capture {
    Micro,
    Camera,
    Ecran,
}

#[derive(Debug, Default)]
struct Noeuds(BTreeMap<u64, Capture>);

impl Noeuds {
    /// Un lot de `pw-dump` : les objets nouveaux, changés ou partis.
    fn recevoir(&mut self, lot: &str) {
        let Ok(Value::Array(objets)) = serde_json::from_str(lot) else { return };
        for objet in objets {
            let Some(id) = objet.get("id").and_then(Value::as_u64) else { continue };
            match objet.get("info").and_then(nature) {
                Some(quoi) => drop(self.0.insert(id, quoi)),
                None => drop(self.0.remove(&id)),
            }
        }
    }

    fn cles(&self) -> (Vec<&'static str>, bool) {
        let mut vues: Vec<_> = self.0.values().copied().collect();
        vues.sort_unstable();
        vues.dedup();
        let cle = |c: &Capture| match c {
            Capture::Micro => "capture-micro",
            Capture::Camera => "capture-camera",
            Capture::Ecran => "capture-ecran",
        };
        (vues.iter().map(cle).collect(), vues.contains(&Capture::Ecran))
    }
}

fn nature(info: &Value) -> Option<Capture> {
    if info.get("state")?.as_str()? != "running" {
        return None;
    }
    let proprietes = info.get("props")?;
    let mot = |cle: &str| proprietes.get(cle).and_then(Value::as_str).unwrap_or_default();
    // Écouter ce que jouent les haut-parleurs n'ouvre pas le micro.
    let sortie = matches!(proprietes.get("stream.capture.sink"), Some(Value::Bool(true)))
        || mot("stream.capture.sink") == "true";
    match mot("media.class") {
        "Stream/Input/Audio" if !sortie && mot("stream.monitor") != "true" => Some(Capture::Micro),
        // Une caméra a un pilote. Une image d'écran vient du bureau, qui n'en a pas.
        "Video/Source" if !mot("device.api").is_empty() => Some(Capture::Camera),
        "Video/Source" | "Stream/Output/Video" => Some(Capture::Ecran),
        _ => None,
    }
}

/// Dit aux fenêtres d'ABIB que l'écran est regardé : elles masquent ce qui se vole d'un coup d'œil (AUD-010).
pub fn prevenir(regarde: bool) {
    let Some(marque) = abib_widgets::regard() else { return };
    let issue = if regarde { std::fs::write(marque, "") } else { std::fs::remove_file(marque) };
    match issue {
        Err(erreur) if erreur.kind() != std::io::ErrorKind::NotFound => {
            eprintln!("écran regardé : {erreur}");
        }
        _ => {}
    }
}

/// Ce qui capte en ce moment.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Vues {
    pub cles: Vec<&'static str>,
    pub ecran: bool,
    /// Le guet est tombé alors que PipeWire est là : quelqu'un regarde peut-être (AVI-005).
    pub inconnues: bool,
}

/// Bloque son fil, et relance le guet chaque fois qu'il tombe.
pub fn tenir(mut dire: impl FnMut(Vues)) {
    let mut attente = ATTENTE;
    loop {
        let debut = Instant::now();
        if let Err(erreur) = suivre(&mut Outil::PwDump.commande(), &mut dire) {
            eprintln!("captures : {erreur}");
        }
        dire(tombe(pipewire_present()));
        if debut.elapsed() > TENU {
            attente = ATTENTE;
        }
        std::thread::sleep(attente);
        attente = (attente * 2).min(ATTENTE_MAX);
    }
}

/// Sans PipeWire, aucun portail ne montre l'écran : rien à craindre, rien à dire.
fn tombe(present: bool) -> Vues {
    Vues { inconnues: present, ..Vues::default() }
}

fn pipewire_present() -> bool {
    std::env::var_os("XDG_RUNTIME_DIR").is_some_and(|p| std::path::Path::new(&p).join("pipewire-0").exists())
}

/// Bloque son fil. Rend la main si PipeWire est absent ou s'arrête.
fn suivre(commande: &mut Command, dire: &mut impl FnMut(Vues)) -> std::io::Result<()> {
    let mut enfant = commande
        .args(["--monitor", "--no-colors"])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()?;
    let (mut noeuds, mut lot, mut derniere) = (Noeuds::default(), String::new(), None);
    for ligne in enfant.stdout.take().into_iter().flat_map(|s| BufReader::new(s).lines()) {
        let Ok(ligne) = ligne else { break };
        lot.push_str(&ligne);
        lot.push('\n');
        // Chaque lot est un tableau, fermé en début de ligne.
        if ligne == "]" {
            noeuds.recevoir(&lot);
            lot.clear();
            let (cles, ecran) = noeuds.cles();
            let vues = Vues { cles, ecran, inconnues: false };
            // Le premier lot se dit toujours : il lève le doute laissé par une chute.
            if derniere.as_ref() != Some(&vues) {
                dire(vues.clone());
                derniere = Some(vues);
            }
        }
    }
    #[expect(clippy::let_underscore_must_use, reason = "déjà fini : il n'y a plus rien à arrêter")]
    let _ = enfant.kill();
    Err(std::io::Error::other(format!("pw-dump : {}", enfant.wait()?)))
}

#[cfg(test)]
mod essais {
    use super::*;

    fn noeud(id: u64, classe: &str, etat: &str, reste: &str) -> String {
        format!(
            r#"[{{"id":{id},"type":"PipeWire:Interface:Node","info":{{"state":"{etat}","props":{{"media.class":"{classe}"{reste}}}}}}}]"#
        )
    }

    #[test]
    fn tem_s3_le_micro_se_voit_tant_qu_il_est_ouvert() {
        let mut n = Noeuds::default();
        n.recevoir(&noeud(7, "Stream/Input/Audio", "running", ""));
        assert_eq!(n.cles(), (vec!["capture-micro"], false));
        n.recevoir(&noeud(8, "Stream/Output/Video", "running", ""));
        n.recevoir(&noeud(9, "Video/Source", "running", r#","device.api":"v4l2""#));
        assert_eq!(n.cles(), (vec!["capture-micro", "capture-camera", "capture-ecran"], true));
        n.recevoir(&noeud(7, "Stream/Input/Audio", "suspended", ""));
        n.recevoir(r#"[{"id":8,"info":null},{"id":9,"info":null}]"#);
        assert_eq!(n.cles(), (vec![], false));
    }

    #[test]
    fn un_guet_tombe_laisse_un_doute_que_le_suivant_leve() {
        let mut dites = Vec::new();
        let issue = suivre(Command::new("/bin/sh").args(["-c", "exit 1"]), &mut |v| dites.push(v));
        assert!(issue.is_err() && dites.is_empty());
        assert!(tombe(true).inconnues && !tombe(false).inconnues);
        let _ =
            suivre(Command::new("/bin/sh").args(["-c", "printf '[\\n]\\n[\\n]\\n'"]), &mut |v| dites.push(v));
        assert_eq!(dites, [Vues::default()], "le premier lot se dit, même vide");
    }

    #[test]
    fn le_volume_affiche_n_est_pas_le_micro() {
        let mut n = Noeuds::default();
        n.recevoir(&noeud(7, "Stream/Input/Audio", "running", r#","stream.capture.sink":true"#));
        n.recevoir(&noeud(6, "Stream/Input/Audio", "running", r#","stream.monitor":"true""#));
        n.recevoir("pas du json");
        assert_eq!(n.cles().0.len(), 0);
    }
}
