// SPDX-License-Identifier: GPL-3.0-or-later
//! La preuve que les documents n'ont pas bougé pendant une réinstallation (SEC-004), et le retour des comptes.
use std::fs::{File, read_dir, symlink_metadata};
use std::io::Read;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::MetadataExt;
use std::path::Path;

/// Un résumé de tout un dossier : deux dossiers identiques ont le même, un octet changé le change.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Preuve {
    pub(super) fichiers: u64,
    somme: u128,
}

/// FNV-1a sur 128 bits. Il repère une erreur, pas une fraude : personne n'attaque ici sa propre copie.
struct Resume(u128);

impl Resume {
    const fn nouveau() -> Self {
        Self(0x6c62_272e_07bb_0142_62b8_2175_6295_c58d)
    }

    fn mettre(&mut self, octets: &[u8]) {
        for o in octets {
            self.0 ^= u128::from(*o);
            self.0 = self.0.wrapping_mul(0x0000_0000_0100_0000_0000_0000_0000_013b);
        }
    }

    /// La longueur d'abord : « ab » puis « c » n'est pas « a » puis « bc ».
    fn champ(&mut self, octets: &[u8]) {
        self.mettre(&(octets.len() as u64).to_le_bytes());
        self.mettre(octets);
    }
}

/// Droits étendus et contexte SELinux : tout ce que le noyau garde à côté du fichier.
fn attributs(chemin: &Path, resume: &mut Resume) -> std::io::Result<()> {
    let mut noms = vec![0_u8; 65_536];
    let n = rustix::fs::llistxattr(chemin, noms.as_mut_slice())?;
    let mut noms: Vec<&[u8]> =
        noms.get(..n).unwrap_or_default().split(|b| *b == 0).filter(|m| !m.is_empty()).collect();
    noms.sort_unstable();
    let mut valeur = vec![0_u8; 65_536];
    for nom in noms {
        let n = rustix::fs::lgetxattr(chemin, std::ffi::OsStr::from_bytes(nom), valeur.as_mut_slice())?;
        resume.champ(nom);
        resume.champ(valeur.get(..n).unwrap_or_default());
    }
    Ok(())
}

fn un(chemin: &Path, relatif: &Path, tampon: &mut [u8]) -> std::io::Result<u128> {
    let m = symlink_metadata(chemin)?;
    let mut r = Resume::nouveau();
    r.champ(relatif.as_os_str().as_bytes());
    for n in [u64::from(m.mode()), u64::from(m.uid()), u64::from(m.gid()), m.mtime().cast_unsigned()] {
        r.mettre(&n.to_le_bytes());
    }
    if !m.is_dir() {
        r.mettre(&m.nlink().to_le_bytes());
    }
    attributs(chemin, &mut r)?;
    if m.is_symlink() {
        r.champ(std::fs::read_link(chemin)?.as_os_str().as_bytes());
    } else if m.is_file() {
        r.mettre(&m.len().to_le_bytes());
        let mut f = File::open(chemin)?;
        loop {
            match f.read(tampon)? {
                0 => break,
                n => r.mettre(tampon.get(..n).unwrap_or_default()),
            }
        }
    }
    Ok(r.0)
}

/// Une erreur de lecture arrête tout : on ne réinstalle pas par-dessus un disque qui ne se lit plus.
pub(super) fn prouver(racine: &Path, suivi: &mut dyn FnMut(u64)) -> std::io::Result<Preuve> {
    let mut preuve = Preuve::default();
    let mut tampon = vec![0_u8; 1 << 20];
    let mut reste = vec![racine.to_path_buf()];
    while let Some(ici) = reste.pop() {
        let relatif = ici.strip_prefix(racine).unwrap_or(&ici);
        // L'addition ne dépend pas de l'ordre, et le système ne promet pas le sien.
        preuve.somme = preuve.somme.wrapping_add(un(&ici, relatif, &mut tampon)?);
        if symlink_metadata(&ici)?.is_dir() {
            for e in read_dir(&ici)? {
                reste.push(e?.path());
            }
        } else {
            preuve.fichiers = preuve.fichiers.saturating_add(1);
            suivi(preuve.fichiers);
        }
    }
    Ok(preuve)
}

/// Les lignes des personnes, d'un fichier `passwd`, `shadow` ou `group`, absentes de l'autre.
pub(super) fn personnes(ancien: &str, nouveau: &str, noms: &[String]) -> String {
    let nom = |l: &str| l.split(':').next().unwrap_or_default().to_owned();
    let pris: Vec<String> = nouveau.lines().map(nom).collect();
    let garde = |l: &&str| noms.contains(&nom(l)) && !pris.contains(&nom(l));
    ancien.lines().filter(garde).map(|l| format!("{l}\n")).collect()
}

/// Remet les personnes dans leurs groupes : « wheel:x:10: » devient « wheel:x:10:awa ».
pub(super) fn groupes(ancien: &str, nouveau: &str, noms: &[String]) -> String {
    let couper = |l: &str| -> Option<(String, Vec<String>)> {
        let (tete, membres) = l.rsplit_once(':')?;
        Some((tete.to_owned(), membres.split(',').filter(|m| !m.is_empty()).map(str::to_owned).collect()))
    };
    let nom = |tete: &str| tete.split(':').next().unwrap_or_default().to_owned();
    let avant: Vec<_> = ancien.lines().filter_map(couper).collect();
    let refaire = |l: &str| {
        let Some((tete, mut membres)) = couper(l) else { return format!("{l}\n") };
        if let Some((_, eux)) = avant.iter().find(|(t, _)| nom(t) == nom(&tete)) {
            for m in eux.iter().filter(|m| noms.contains(m)) {
                if !membres.contains(m) {
                    membres.push(m.clone());
                }
            }
        }
        format!("{tete}:{}\n", membres.join(","))
    };
    nouveau.lines().map(refaire).collect()
}

#[cfg(test)]
mod essais {
    use super::*;
    use std::fs;
    use std::os::unix::fs::PermissionsExt;

    #[test]
    fn sec_004_un_octet_un_droit_ou_un_nom_change_la_preuve() {
        let lieu = std::env::temp_dir().join(format!("abib-preuve-{}", std::process::id()));
        let _ = fs::remove_dir_all(&lieu);
        fs::create_dir_all(lieu.join("awa/Documents")).unwrap();
        let f = lieu.join("awa/Documents/lettre");
        fs::write(&f, "bonjour").unwrap();
        fs::write(lieu.join("awa/autre"), "x").unwrap();
        let date = fs::metadata(&f).unwrap().modified().unwrap();
        let mut rien = |_| {};
        let avant = prouver(&lieu, &mut rien).unwrap();
        assert_eq!(avant.fichiers, 2);
        assert_eq!(prouver(&lieu, &mut rien).unwrap(), avant);

        fs::write(&f, "bonjouR").unwrap();
        File::options().write(true).open(&f).unwrap().set_modified(date).unwrap();
        assert_ne!(prouver(&lieu, &mut rien).unwrap(), avant, "même taille, même date, un octet");
        fs::write(&f, "bonjour").unwrap();
        File::options().write(true).open(&f).unwrap().set_modified(date).unwrap();
        assert_eq!(prouver(&lieu, &mut rien).unwrap(), avant);

        fs::set_permissions(&f, fs::Permissions::from_mode(0o666)).unwrap();
        assert_ne!(prouver(&lieu, &mut rien).unwrap(), avant, "un droit");
        fs::remove_dir_all(lieu).unwrap();
    }

    #[test]
    fn les_personnes_reviennent_les_services_non() {
        let ancien = "root:x:0:0::/root:/bin/bash\nvieux:x:990:990::/:/sbin/nologin\nawa:x:1000:1000:Awa:/var/home/awa:/usr/bin/bash\n";
        let noms = ["awa".to_owned()];
        let lignes = personnes(ancien, "root:x:0:0::/root:/bin/bash\n", &noms);
        assert_eq!(lignes, "awa:x:1000:1000:Awa:/var/home/awa:/usr/bin/bash\n");
        assert_eq!(personnes(ancien, ancien, &noms), "", "déjà là");
        assert_eq!(
            groupes("wheel:x:10:awa,intrus\n", "wheel:x:10:\nlp:x:7:\n", &noms),
            "wheel:x:10:awa\nlp:x:7:\n"
        );
    }
}
