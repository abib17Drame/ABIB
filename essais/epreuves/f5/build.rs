// SPDX-License-Identifier: GPL-3.0-or-later
use std::process::Command;

fn main() {
    println!("cargo::rerun-if-changed=noyau.c");
    let objet = format!("{}/noyau.o", std::env::var("OUT_DIR").expect("fixé par cargo"));
    let arch = std::env::consts::ARCH;
    let etat = Command::new("/usr/bin/clang")
        .args(["-O2", "-g", "-Wall", "-Werror", "-target", "bpf", "-mcpu=v3"])
        .arg(format!("-I/usr/include/{arch}-linux-gnu"))
        .args(["-c", "noyau.c", "-o", &objet])
        .status()
        .expect("clang est installé");
    assert!(etat.success(), "le programme noyau ne compile pas");
}
