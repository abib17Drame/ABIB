// SPDX-License-Identifier: GPL-3.0-or-later
//! Un ordre par ligne sur une prise locale, lisible par son seul propriétaire.
use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::PathBuf;

fn chemin() -> PathBuf {
    let dossier = std::env::var_os("XDG_RUNTIME_DIR").map_or_else(std::env::temp_dir, PathBuf::from);
    dossier.join("abib-barre.sock")
}

pub fn envoyer(ordre: &str) -> std::io::Result<()> {
    writeln!(UnixStream::connect(chemin())?, "{ordre}")
}

/// Bloque son fil et rend chaque ordre reçu.
pub fn ecouter(mut recu: impl FnMut(String)) -> std::io::Result<()> {
    if UnixStream::connect(chemin()).is_ok() {
        return Err(std::io::Error::other("une Barre tourne déjà"));
    }
    let _ = std::fs::remove_file(chemin());
    for prise in UnixListener::bind(chemin())?.incoming() {
        let mut ligne = String::new();
        BufReader::new(prise?).read_line(&mut ligne)?;
        recu(ligne.trim().to_owned());
    }
    Ok(())
}
