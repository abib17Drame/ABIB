// SPDX-License-Identifier: MPL-2.0
//! Ce que la machine doit avoir pour recevoir ABIB (MAT-001), et ce qui la rendra lente (MAT-002).
use std::fs::read_to_string;
use std::path::Path;

/// Une machine vendue « 4 Go » passe : le noyau et la carte graphique prennent leur part avant de compter.
const MEMOIRE_MIN_MIO: u64 = 3_400;
/// Ce que `x86-64-v2` ajoute, sous les noms du noyau.
const V2: [&str; 7] = ["cx16", "lahf_lm", "popcnt", "pni", "sse4_1", "sse4_2", "ssse3"];
/// Sous cette taille, un parcours peut déborder de l'écran.
const ECRAN: (u32, u32) = (1366, 768);

/// Les clés des manques qui interdisent l'installation. Vide : la machine convient.
pub fn manques() -> Vec<&'static str> {
    let lu = |chemin: &str| read_to_string(chemin).unwrap_or_default();
    juger(&lu("/proc/cpuinfo"), &lu("/sys/firmware/efi/fw_platform_size"), &lu("/proc/meminfo"))
}

fn juger(processeur: &str, micrologiciel: &str, memoire: &str) -> Vec<&'static str> {
    let drapeaux: Vec<&str> = processeur
        .lines()
        .find_map(|l| l.strip_prefix("flags")?.split_once(':'))
        .map(|(_, f)| f.split_whitespace().collect())
        .unwrap_or_default();
    let mio = memoire
        .lines()
        .find_map(|l| l.strip_prefix("MemTotal:")?.split_whitespace().next()?.parse::<u64>().ok())
        .unwrap_or(0)
        / 1024;
    [
        (V2.iter().all(|d| drapeaux.contains(d)), "manque-processeur"),
        // Absent quand la machine a démarré en mode ancien.
        (micrologiciel.trim() == "64", "manque-uefi"),
        (mio >= MEMOIRE_MIN_MIO, "manque-memoire"),
    ]
    .into_iter()
    .filter_map(|(bon, cle)| (!bon).then_some(cle))
    .collect()
}

/// Le plus grand écran allumé est trop petit. Sans réponse du noyau, on ne prétend rien.
pub fn petit_ecran() -> bool {
    trop_petit(&modes(Path::new("/sys/class/drm")))
}

/// Le premier mode de chaque sortie branchée est celui que l'écran préfère.
fn modes(drm: &Path) -> Vec<String> {
    let sorties = std::fs::read_dir(drm).into_iter().flatten().flatten();
    sorties
        .filter(|s| read_to_string(s.path().join("status")).is_ok_and(|e| e.trim() == "connected"))
        .filter_map(|s| read_to_string(s.path().join("modes")).ok()?.lines().next().map(str::to_owned))
        .collect()
}

fn trop_petit(modes: &[String]) -> bool {
    let tailles: Vec<(u32, u32)> = modes
        .iter()
        .filter_map(|m| m.split_once('x'))
        .filter_map(|(l, h)| Some((l.parse().ok()?, h.trim_end_matches('i').parse().ok()?)))
        .collect();
    !tailles.is_empty() && tailles.iter().all(|(l, h)| *l < ECRAN.0 || *h < ECRAN.1)
}

#[cfg(test)]
mod essais {
    use super::*;

    const V2_SEUL: &str =
        "processor : 0\nflags\t\t: fpu cx16 lahf_lm popcnt pni sse4_1 sse4_2 ssse3 sse2\nbugs :";

    #[test]
    fn mat_001_chaque_manque_porte_son_nom() {
        assert!(juger(V2_SEUL, "64\n", "MemTotal:        3481600 kB\n").is_empty(), "3 400 Mio juste");
        assert_eq!(juger(V2_SEUL, "64\n", "MemTotal: 3481599 kB\n"), ["manque-memoire"]);
        assert_eq!(juger(V2_SEUL, "32\n", "MemTotal: 8000000 kB\n"), ["manque-uefi"]);
        assert_eq!(juger(V2_SEUL, "", "MemTotal: 8000000 kB\n"), ["manque-uefi"], "mode ancien");
        // Un Core 2 a tout, sauf SSE 4.2 et popcnt.
        let core2 = V2_SEUL.replace("sse4_2 ", "").replace("popcnt ", "");
        assert_eq!(juger(&core2, "64\n", "MemTotal: 8000000 kB\n"), ["manque-processeur"]);
        assert_eq!(juger("", "", "").len(), 3, "sans réponse, rien ne passe");
    }

    #[test]
    fn mat_002_un_seul_grand_ecran_suffit() {
        let m = |t: &[&str]| t.iter().map(|m| (*m).to_owned()).collect::<Vec<_>>();
        assert!(trop_petit(&m(&["1280x800"])) && trop_petit(&m(&["1024x600"])));
        assert!(!trop_petit(&m(&["1366x768"])) && !trop_petit(&m(&["1280x800", "1920x1080i"])));
        assert!(!trop_petit(&[]), "inconnu n'est pas petit");
    }
}
