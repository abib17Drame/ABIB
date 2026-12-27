// SPDX-License-Identifier: MPL-2.0
//! Ce qu'il y a sous un volume monté.

/// Rien ne permet de le dire. Ce n'est ni « chiffré », ni « en clair ».
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Illisible;

/// La partition chiffrée sous `source`, dans ce que rend `lsblk --inverse --raw --output PATH,TYPE,FSTYPE`. Une clé
/// chiffrée branchée à côté n'y est pas. `None` : le volume est en clair.
///
/// # Errors
/// Le volume n'est pas dans la réponse, ou il est déchiffré sans que l'on voie d'où il vient.
pub fn partition_chiffree(source: &str, arbre: &str) -> Result<Option<String>, Illisible> {
    let lignes: Vec<Vec<&str>> = arbre.lines().map(|l| l.split(' ').collect()).collect();
    let champ = |l: &[&str], n: usize, voulu: &str| l.get(n).is_some_and(|v| *v == voulu);
    if !lignes.iter().any(|l| champ(l, 0, source)) {
        return Err(Illisible);
    }
    let chiffree = lignes.iter().find(|l| champ(l, 2, "crypto_LUKS")).and_then(|l| l.first());
    match chiffree {
        // Un volume déchiffré est ouvert, mais rien ne dit d'où il vient.
        None if lignes.iter().any(|l| champ(l, 1, "crypt")) => Err(Illisible),
        lue => Ok(lue.map(|p| (*p).to_owned())),
    }
}
