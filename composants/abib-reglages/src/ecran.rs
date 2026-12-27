// SPDX-License-Identifier: GPL-3.0-or-later
//! La définition et l'échelle de l'écran, par `cosmic-randr`. Une valeur : `sortie|LxH|Hz|échelle`.
use std::process::Command;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Affichage {
    pub sortie: String,
    pub large: u32,
    pub haut: u32,
    /// En millièmes de hertz.
    pub frequence: u32,
    /// En pour cent.
    pub echelle: u32,
}

pub(crate) fn randr() -> Command {
    // Un compositeur qui ne répond plus ne doit pas retenir le retour des écrans.
    let mut c = Command::new("/usr/bin/timeout");
    c.args(["--kill-after=1", "4", "/usr/bin/cosmic-randr"]).env_clear().env("LC_ALL", "C.UTF-8");
    for nom in ["WAYLAND_DISPLAY", "XDG_RUNTIME_DIR"] {
        if let Some(v) = std::env::var_os(nom) {
            c.env(nom, v);
        }
    }
    c
}

/// L'écran du portable, pas le projecteur branché à côté.
pub(crate) fn interne(nom: &str) -> bool {
    ["eDP", "LVDS", "DSI"].iter().any(|d| nom.starts_with(d))
}

/// Les modes d'un écran allumé, celui en cours d'abord. L'écran interne passe avant les autres.
fn modes(kdl: &str) -> Vec<Affichage> {
    let mut blocs: Vec<String> = Vec::new();
    for ligne in kdl.lines() {
        if ligne.starts_with("output ") || blocs.is_empty() {
            blocs.push(String::new());
        }
        if let Some(bloc) = blocs.last_mut() {
            bloc.push_str(ligne);
            bloc.push('\n');
        }
    }
    blocs.sort_by_key(|b| !interne(b.split('"').nth(1).unwrap_or_default()));
    lire_modes(&blocs.concat())
}

fn lire_modes(kdl: &str) -> Vec<Affichage> {
    let (mut sortie, mut echelle, mut allumee) = (String::new(), 100, false);
    let (mut tous, mut ici) = (Vec::new(), None);
    for ligne in kdl.lines().map(str::trim) {
        let mots: Vec<&str> = ligne.split_whitespace().collect();
        match mots.as_slice() {
            ["output", nom, reste @ ..] => {
                if ici.is_some() {
                    break;
                }
                tous.clear();
                nom.trim_matches('"').clone_into(&mut sortie);
                allumee = reste.iter().any(|m| m.contains("enabled=") && m.contains("true"));
            }
            ["scale", v, ..] => {
                #[allow(
                    clippy::cast_possible_truncation,
                    clippy::cast_sign_loss,
                    reason = "une échelle d'écran"
                )]
                let pour_cent =
                    v.parse::<f64>().map_or(100, |v| (v * 100.0).round().clamp(50.0, 400.0) as u32);
                echelle = pour_cent;
            }
            ["mode", l, h, f, reste @ ..] if allumee => {
                let (Ok(large), Ok(haut), Ok(frequence)) = (l.parse(), h.parse(), f.parse()) else {
                    continue;
                };
                let mode = Affichage { sortie: sortie.clone(), large, haut, frequence, echelle };
                if reste.iter().any(|m| m.contains("current=") && m.contains("true")) {
                    ici = Some(mode);
                } else {
                    tous.push(mode);
                }
            }
            _ => {}
        }
    }
    let Some(ici) = ici else { return Vec::new() };
    let mut gardes = vec![ici.clone()];
    for mode in tous {
        let mode = Affichage { echelle: ici.echelle, ..mode };
        // Une fréquence par définition : la plus haute, donnée en premier par l'écran.
        if !gardes.iter().any(|g| (g.large, g.haut) == (mode.large, mode.haut)) && mode.large >= 1024 {
            gardes.push(mode);
        }
    }
    gardes
}

impl Affichage {
    pub(crate) fn valeur(&self) -> String {
        format!("{}|{}x{}|{}|{}", self.sortie, self.large, self.haut, self.frequence, self.echelle)
    }

    pub(crate) fn depuis(valeur: &str) -> Option<Self> {
        let mut parts = valeur.split('|');
        let sortie = parts.next()?.to_owned();
        let (large, haut) = parts.next()?.split_once('x')?;
        let (frequence, echelle) = (parts.next()?.parse().ok()?, parts.next()?.parse().ok()?);
        let propre =
            !sortie.starts_with('-') && sortie.chars().all(|c| c.is_ascii_alphanumeric() || c == '-');
        propre.then_some(Self {
            sortie,
            large: large.parse().ok()?,
            haut: haut.parse().ok()?,
            frequence,
            echelle,
        })
    }
}

fn tous() -> Vec<Affichage> {
    let issue = randr().args(["list", "--kdl"]).output();
    issue.map_or_else(|_| Vec::new(), |i| modes(&String::from_utf8_lossy(&i.stdout)))
}

pub(crate) fn lire() -> Option<String> {
    tous().first().map(Affichage::valeur)
}

/// Les définitions à l'échelle en cours, puis les échelles à la définition en cours.
pub(crate) fn choix() -> Vec<Affichage> {
    let mut liste = tous();
    if let Some(ici) = liste.first().cloned() {
        for echelle in [100, 125, 150, 175, 200] {
            if echelle != ici.echelle && ici.large * 100 / echelle >= 1024 {
                liste.push(Affichage { echelle, ..ici.clone() });
            }
        }
    }
    liste
}

pub(crate) fn ecrire(valeur: &str) -> Result<(), String> {
    let a = Affichage::depuis(valeur).ok_or("affichage inconnu")?;
    #[allow(clippy::cast_lossless, reason = "un nombre affiché")]
    let (hertz, echelle) = (a.frequence as f64 / 1000.0, a.echelle as f64 / 100.0);
    let issue = randr()
        .args(["mode", "--refresh", &format!("{hertz:.3}"), "--scale", &format!("{echelle}")])
        .args([&a.sortie, &a.large.to_string(), &a.haut.to_string()])
        .output()
        .map_err(|e| e.to_string())?;
    if issue.status.success() {
        Ok(())
    } else {
        Err(String::from_utf8_lossy(&issue.stderr).trim().to_owned())
    }
}

#[cfg(test)]
mod essais {
    use super::*;

    #[test]
    fn les_modes_se_lisent_et_se_redisent() {
        let kdl = "output \"HDMI-A-1\" enabled=#false {\n  modes {\n    mode 800 600 60000\n  }\n}\noutput \"eDP-1\" enabled=#true {\n  scale 1.25\n  modes {\n    mode 1920 1080 60008 current=#true preferred=#true\n    mode 1920 1080 48000\n    mode 1600 900 60000\n    mode 640 480 60000\n  }\n}\n";
        let lus = modes(kdl);
        assert_eq!(
            lus.iter().map(Affichage::valeur).collect::<Vec<_>>(),
            ["eDP-1|1920x1080|60008|125", "eDP-1|1600x900|60000|125"]
        );
        assert_eq!(lus.first().and_then(|a| Affichage::depuis(&a.valeur())), lus.first().cloned());
        assert_eq!(Affichage::depuis("--help|1x1|1|100"), None);
        assert!(modes("n'importe quoi").is_empty());
    }

    #[test]
    fn l_ecran_du_portable_passe_avant_celui_qu_on_branche() {
        let un = |nom: &str| {
            format!(
                "output \"{nom}\" enabled=#true {{\n  modes {{\n    mode 1920 1080 60000 current=#true\n  }}\n}}\n"
            )
        };
        let deux = un("DP-3") + &un("eDP-1");
        assert_eq!(modes(&deux).first().map(|a| a.sortie.clone()), Some("eDP-1".into()));
        assert_eq!(modes(&un("DP-3")).first().map(|a| a.sortie.clone()), Some("DP-3".into()));
    }
}
