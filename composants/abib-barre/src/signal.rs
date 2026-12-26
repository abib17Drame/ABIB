// SPDX-License-Identifier: GPL-3.0-or-later
//! Un ordre par ligne sur une prise locale, lisible par son seul propriétaire.
use std::io::{BufRead, BufReader, Read, Write};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::PathBuf;
use std::time::Duration;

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
        // Un client muet, bavard ou incohérent ne doit ni bloquer ni arrêter la Barre.
        match prise.and_then(lire) {
            Ok(ligne) => recu(ligne),
            Err(erreur) => eprintln!("ordre ignoré : {erreur}"),
        }
    }
    Ok(())
}

fn lire(prise: UnixStream) -> std::io::Result<String> {
    prise.set_read_timeout(Some(Duration::from_millis(200)))?;
    let mut octets = Vec::new();
    BufReader::new(prise.take(256)).read_until(b'\n', &mut octets)?;
    Ok(String::from_utf8_lossy(&octets).trim().to_owned())
}

#[cfg(test)]
mod essais {
    use super::*;

    #[test]
    fn un_client_incoherent_ou_muet_ne_bloque_rien() {
        let (a, mut b) = UnixStream::pair().unwrap();
        b.write_all(b"\xff\n").unwrap();
        assert_eq!(lire(a).unwrap(), "\u{fffd}");
        let (a, _muet) = UnixStream::pair().unwrap();
        assert!(lire(a).is_err());
    }
}
