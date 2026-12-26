// SPDX-License-Identifier: MPL-2.0
//! Le moteur qui peint : la puce graphique, ou le processeur quand il n'y en a pas.
use std::os::unix::process::CommandExt;

/// À appeler en premier : le programme peut se relancer avec l'autre moteur.
pub fn choisir() {
    // Un pilote Vulkan logiciel coûte 200 Mo pour la même image. Le rendu au processeur en prend 35.
    if std::env::var_os("ICED_BACKEND").is_none()
        && !puce_graphique()
        && let Ok(moi) = std::env::current_exe()
    {
        let mut relance = std::process::Command::new("/usr/bin/env");
        let erreur = relance.arg("ICED_BACKEND=tiny-skia").arg(moi).args(std::env::args_os().skip(1)).exec();
        eprintln!("Rendu au processeur refusé, on continue : {erreur}");
    }
}

/// Une vraie puce ouvre un nœud de rendu. Celui de `virtio_gpu` n'accélère rien sans aide de l'hôte.
fn puce_graphique() -> bool {
    std::fs::read_dir("/sys/class/drm").into_iter().flatten().flatten().any(|e| {
        let pilote = std::fs::read_link(e.path().join("device/driver")).unwrap_or_default();
        e.file_name().to_string_lossy().starts_with("renderD")
            && !matches!(pilote.file_name(), Some(n) if n == "virtio_gpu" || n == "vgem")
    })
}
