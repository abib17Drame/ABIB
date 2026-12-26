// SPDX-License-Identifier: MPL-2.0
//! Importer un dossier déjà monté, pour l'épreuve : `importer <source> <destination>`.
use std::path::PathBuf;

#[allow(clippy::print_stdout, reason = "un exemple en ligne de commande")]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut mots = std::env::args_os().skip(1).map(PathBuf::from);
    let (source, destination) = mots.next().zip(mots.next()).ok_or("importer <source> <destination>")?;
    for compte in abib_migration::comptes(&source) {
        for (genre, dossier) in compte.dossiers {
            let b = abib_migration::importer(&dossier, &destination.join(genre.cle()), |_, _| true)?;
            println!(
                "{genre:?} {} {} {} {} {}",
                b.copies,
                b.deja,
                b.renommes.len(),
                b.octets,
                b.laisses.len()
            );
        }
    }
    Ok(())
}
