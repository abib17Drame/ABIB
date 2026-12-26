// SPDX-License-Identifier: GPL-3.0-or-later
//! Compile le programme noyau (ADR-023).
#![allow(clippy::expect_used, clippy::panic, reason = "une construction ratée s'arrête")]
use std::process::Command;

fn main() {
    println!("cargo::rerun-if-changed=noyau.c");
    let objet = format!("{}/noyau.o", std::env::var("OUT_DIR").expect("fixé par cargo"));
    let etat = Command::new("/usr/bin/clang")
        .args(["-O2", "-g", "-Wall", "-Werror", "-target", "bpf", "-mcpu=v3"])
        .arg(format!("-I/usr/include/{}-linux-gnu", std::env::consts::ARCH))
        .args(["-c", "noyau.c", "-o", &objet])
        .status()
        .expect("clang est installé");
    assert!(etat.success(), "le programme noyau ne compile pas");
}
