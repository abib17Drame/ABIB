// SPDX-License-Identifier: GPL-3.0-or-later
//! Le démarrage de l'autre système : ses versions, sa partition EFI, sa place dans le micrologiciel (SEC-003).
use std::fs::{File, create_dir_all, read, read_dir, read_to_string, rename};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::Command;

use super::outils::{deja_dit, faire};
use crate::journal;

/// Une version au menu, la plus récente d'abord.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Entree {
    rang: u32,
    pub(super) titre: String,
    noyau: String,
    /// Le système qu'elle lance, vu depuis sa racine.
    lance: Option<String>,
}

fn champ<'a>(texte: &'a str, nom: &str) -> Option<&'a str> {
    texte.lines().find_map(|l| l.trim().strip_prefix(nom)?.strip_prefix([' ', '\t'])).map(str::trim)
}

fn entree(texte: &str) -> Option<Entree> {
    Some(Entree {
        rang: champ(texte, "version")?.parse().ok()?,
        titre: champ(texte, "title")?.to_owned(),
        noyau: champ(texte, "linux")?.to_owned(),
        lance: champ(texte, "options")
            .and_then(|o| o.split_whitespace().find_map(|m| m.strip_prefix("ostree=")))
            .map(|c| c.trim_start_matches('/').to_owned()),
    })
}

/// `boot` : la partition de démarrage, montée.
pub(super) fn versions(boot: &Path) -> Vec<Entree> {
    let dossier = read_dir(boot.join("loader/entries")).into_iter().flatten().flatten();
    let mut versions: Vec<Entree> = dossier.filter_map(|e| entree(&read_to_string(e.path()).ok()?)).collect();
    versions.sort_by_key(|e| std::cmp::Reverse(e.rang));
    versions
}

/// Le numéro dans « ABIB 2026.12.1 (…) », ou le titre entier.
pub(super) fn numero(titre: &str) -> String {
    let mots = titre.split(|c: char| c.is_whitespace() || c == '(' || c == ')');
    let numero = |m: &&str| m.contains('.') && m.starts_with(|c: char| c.is_ascii_digit());
    mots.clone().find(numero).unwrap_or(titre).to_owned()
}

/// Vrai si une version au moins a son noyau sur la partition, et son système dans `racine`. Après une réinstallation
/// ratée, `/boot` peut ne connaître que le système neuf, qui n'est plus là.
pub(super) fn demarrable(boot: &Path, racine: Option<&Path>) -> bool {
    let la = |e: &Entree| racine.zip(e.lance.as_ref()).is_none_or(|(r, c)| r.join(c).exists());
    let present = |e: &Entree| {
        let chemin = e.noyau.trim_start_matches('/');
        boot.join(chemin).exists() || boot.join(chemin.trim_start_matches("boot/")).exists()
    };
    versions(boot).iter().any(|e| present(e) && la(e)) && boot.join("grub2/grub.cfg").exists()
}

/// Une fois seulement : au démarrage d'après, l'ordre habituel revient.
const PRECEDENTE: &str = "\
# ABIB : la version précédente, une seule fois, à la demande du Secours.
if [ \"${abib_precedente}\" = \"1\" ]; then
  set default=1
  unset abib_precedente
  save_env abib_precedente
fi
";

pub(super) fn poser(chemin: &Path, contenu: &[u8]) -> std::io::Result<()> {
    let neuf = chemin.with_extension("abib-neuf");
    let mut fichier = File::create(&neuf)?;
    fichier.write_all(contenu)?;
    fichier.sync_all()?;
    rename(&neuf, chemin)
}

/// Demande au menu de prendre la deuxième version. Rien n'est effacé.
pub(super) fn precedente(boot: &Path) -> Result<(), &'static str> {
    if versions(boot).len() < 2 {
        return Err("rate-precedente");
    }
    let rate = |e: std::io::Error| {
        journal(&format!("menu : {e}"));
        "rate-ecriture"
    };
    let perso = boot.join("grub2/custom.cfg");
    let ici = read_to_string(&perso).unwrap_or_default();
    if !ici.contains("abib_precedente") {
        poser(&perso, format!("{PRECEDENTE}{ici}").as_bytes()).map_err(rate)?;
    }
    let grubenv = boot.join("grub2/grubenv");
    let grubenv = grubenv.to_str().ok_or("rate")?;
    faire(Command::new("/usr/bin/grub2-editenv"), &[grubenv, "set", "abib_precedente=1"])
        .map(drop)
        .map_err(deja_dit("rate-ecriture"))
}

/// Les fichiers EFI que le système garde pour lui-même, selon l'âge de `bootupd`.
fn reserves(systeme: &Path) -> Vec<PathBuf> {
    let mut lieux = vec![systeme.join("usr/lib/bootupd/updates/EFI")];
    for paquet in read_dir(systeme.join("usr/lib/efi")).into_iter().flatten().flatten() {
        for version in read_dir(paquet.path()).into_iter().flatten().flatten() {
            lieux.push(version.path().join("EFI"));
        }
    }
    lieux.retain(|l| l.is_dir());
    lieux
}

fn copier(source: &Path, cible: &Path) -> std::io::Result<()> {
    create_dir_all(cible)?;
    for e in read_dir(source)? {
        let e = e?;
        let vers = cible.join(e.file_name());
        if e.file_type()?.is_dir() {
            copier(&e.path(), &vers)?;
        } else {
            poser(&vers, &read(e.path())?)?;
        }
    }
    Ok(())
}

/// Les identités de disque d'un menu. `cryptomount` écrit les siennes sans traits.
fn identites(menu: &str) -> Vec<String> {
    let mots = menu.split(|c: char| !(c.is_ascii_alphanumeric() || c == '-'));
    mots.filter_map(|m| {
        let nu = m.replace('-', "").to_lowercase();
        if nu.len() != 32 || !nu.bytes().all(|b| b.is_ascii_hexdigit()) {
            return None;
        }
        let bouts = [nu.get(..8)?, nu.get(8..12)?, nu.get(12..16)?, nu.get(16..20)?, nu.get(20..)?];
        Some(bouts.join("-"))
    })
    .collect()
}

/// Un menu de démarrage tient en quelques Kio. Au-delà, on ne le lit pas : la partition vient peut-être d'ailleurs.
const MENU_MAX: u64 = 1 << 20;

/// Vrai si un autre système que `nous` démarre par le dossier du chargeur signé de Fedora, que nous partageons avec
/// lui (INS-009). Son menu nomme ses disques : tous disparus, le dossier n'est qu'un reste. `None` : il ne se lit pas.
pub(crate) fn voisin(esp: &Path, nous: Option<&str>, present: &dyn Fn(&str) -> bool) -> Option<bool> {
    let dossier = esp.join("EFI/fedora");
    if !dossier.try_exists().ok()? {
        return Some(false);
    }
    // Le menu de Fedora écrit l'identité lui-même. Celui de `bootupd`, le nôtre, la range à côté.
    for nom in ["grub.cfg", "bootuuid.cfg"] {
        let mut octets = Vec::new();
        match File::open(dossier.join(nom)) {
            Ok(f) => f.take(MENU_MAX + 1).read_to_end(&mut octets).ok()?,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => continue,
            Err(_) => return None,
        };
        if u64::try_from(octets.len()).ok()? > MENU_MAX {
            return None;
        }
        let uuids = identites(&String::from_utf8_lossy(&octets));
        if !uuids.is_empty() {
            return Some(uuids.iter().any(|u| nous != Some(u) && present(u)));
        }
    }
    // Un chargeur sans menu lisible : au Secours, c'est le nôtre, à réparer. À l'installation, le doute protège.
    Some(nous.is_none() && read_dir(&dossier).ok()?.next().is_some())
}

/// La preuve qu'aucun autre système ne démarre par notre dossier. Seule [`libre`] la donne.
pub(super) struct Libre(());

pub(super) fn libre(esp: &Path, nous: &str, present: &dyn Fn(&str) -> bool) -> Result<Libre, &'static str> {
    match voisin(esp, Some(nous), present) {
        Some(false) => Ok(Libre(())),
        Some(true) => Err("refus-voisin"),
        None => Err("rate-esp"),
    }
}

/// Ce système de fichiers est sur un disque de cette machine.
pub(crate) fn present(uuid: &str) -> bool {
    Path::new("/dev/disk/by-uuid").join(uuid).exists()
}

/// Remet nos fichiers sur l'ESP. `Microsoft/` et les autres dossiers ne sont ni lus ni changés.
/// Rend le chemin du programme de démarrage, vu par le micrologiciel.
pub(super) fn esp(systeme: &Path, esp: &Path, uuid_boot: &str, _: &Libre) -> Result<String, &'static str> {
    let rate = |e: std::io::Error| {
        journal(&format!("partition EFI : {e}"));
        "rate-ecriture"
    };
    let mut nous = None;
    for reserve in reserves(systeme) {
        for vendeur in read_dir(&reserve).map_err(rate)?.flatten() {
            let nom = vendeur.file_name().to_string_lossy().into_owned();
            let cible = esp.join("EFI").join(&nom);
            if nom.eq_ignore_ascii_case("boot") {
                // Le programme de secours du micrologiciel est parfois celui de Windows : il reste.
                if !cible.join("BOOTX64.EFI").exists() {
                    copier(&vendeur.path(), &cible).map_err(rate)?;
                }
                continue;
            }
            copier(&vendeur.path(), &cible).map_err(rate)?;
            if cible.join("shimx64.efi").exists() {
                nous = Some(nom);
            }
        }
    }
    let nous = nous.ok_or("rate-reserve")?;
    let ici = esp.join("EFI").join(&nous);
    let statique = read(systeme.join("usr/lib/bootupd/grub2-static/grub-static-efi.cfg")).map_err(rate)?;
    poser(&ici.join("grub.cfg"), &statique).map_err(rate)?;
    poser(&ici.join("bootuuid.cfg"), format!("set BOOT_UUID=\"{uuid_boot}\"\n").as_bytes()).map_err(rate)?;
    Ok(format!("\\EFI\\{nous}\\shimx64.efi"))
}

/// Ce que dit `efibootmgr` : l'ordre, et le numéro de l'entrée qui lance `programme` depuis la partition `partuuid`.
pub(super) fn ordre(sortie: &str, partuuid: &str, programme: &str) -> (Vec<String>, Option<String>) {
    let mut ordre = Vec::new();
    let mut nous = None;
    let (partuuid, programme) = (partuuid.to_lowercase(), programme.to_lowercase());
    for ligne in sortie.lines() {
        if let Some(reste) = ligne.strip_prefix("BootOrder:") {
            ordre = reste.split(',').map(|n| n.trim().to_owned()).filter(|n| !n.is_empty()).collect();
        }
        let bas = ligne.to_lowercase();
        if let Some(numero) = ligne.strip_prefix("Boot").and_then(|r| r.get(..4))
            && numero.bytes().all(|b| b.is_ascii_hexdigit())
            && bas.contains(&partuuid)
            && bas.contains(&programme)
        {
            nous = Some(numero.to_owned());
        }
    }
    (ordre, nous)
}

/// Remet ABIB en tête du micrologiciel. Toutes les autres entrées restent, dans leur ordre.
pub(super) fn micrologiciel(
    disque: &str,
    partition: u32,
    partuuid: &str,
    programme: &str,
) -> Result<(), &'static str> {
    let outil = || Command::new("/usr/sbin/efibootmgr");
    let rate = |_| "rate-micrologiciel";
    let mut dit = faire(outil(), &["-v"]).map_err(rate)?;
    if ordre(&dit, partuuid, programme).1.is_none() {
        let numero = partition.to_string();
        let creer =
            ["--create", "--disk", disque, "--part", &numero, "--loader", programme, "--label", "ABIB"];
        faire(outil(), &creer).map_err(rate)?;
        dit = faire(outil(), &["-v"]).map_err(rate)?;
    }
    let (autres, nous) = ordre(&dit, partuuid, programme);
    let nous = nous.ok_or("rate-micrologiciel")?;
    let mut suite = vec![nous.clone()];
    suite.extend(autres.into_iter().filter(|n| !n.eq_ignore_ascii_case(&nous)));
    faire(outil(), &["--bootorder", &suite.join(",")]).map(drop).map_err(rate)
}

#[cfg(test)]
mod essais {
    use super::*;

    #[test]
    fn ins_009_un_reste_n_est_pas_un_voisin_et_un_doute_en_est_un() {
        let lieu = std::env::temp_dir().join(format!("abib-voisin-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&lieu);
        let (la, nous) = ("11111111-2222-3333-4444-555555555555", "aaaaaaaa-2222-3333-4444-555555555555");
        let present = |u: &str| u == la || u == nous;
        let vu = |qui| voisin(&lieu, qui, &present);
        assert_eq!(vu(None), Some(false));
        let ici = lieu.join("EFI/fedora");
        create_dir_all(&ici).unwrap();
        assert_eq!(vu(None), Some(false), "un dossier vide");
        std::fs::write(ici.join("shimx64.efi"), "").unwrap();
        assert_eq!((vu(None), vu(Some(nous))), (Some(true), Some(false)));
        std::fs::write(ici.join("grub.cfg"), "search --fs-uuid \"${BOOT_UUID}\" --set prefix\n").unwrap();
        std::fs::write(ici.join("bootuuid.cfg"), format!("set BOOT_UUID=\"{nous}\"\n")).unwrap();
        assert_eq!((vu(None), vu(Some(nous))), (Some(true), Some(false)));
        // Un Fedora posé après nous a remplacé le menu, et laissé notre second fichier.
        let menu = |u: &str| {
            format!("search --no-floppy --root-dev-only --fs-uuid --set=dev {u}\nset prefix=($dev)/grub2\n")
        };
        std::fs::write(ici.join("grub.cfg"), menu(la)).unwrap();
        assert_eq!((vu(None), vu(Some(nous))), (Some(true), Some(true)));
        std::fs::write(ici.join("grub.cfg"), menu("99999999-2222-3333-4444-555555555555")).unwrap();
        assert_eq!((vu(None), vu(Some(nous))), (Some(false), Some(false)), "effacé depuis");
        // `/boot` chiffré : le disque intérieur est fermé, donc absent. L'extérieur est bien là.
        let ferme = format!(
            "cryptomount -u {}\n{}",
            la.replace('-', ""),
            menu("99999999-2222-3333-4444-555555555555")
        );
        std::fs::write(ici.join("grub.cfg"), ferme).unwrap();
        assert_eq!((vu(None), vu(Some(nous))), (Some(true), Some(true)));
        assert_eq!(libre(&lieu, nous, &present).err(), Some("refus-voisin"));
        // Notre disque d'abord, un autre ensuite : c'est un voisin.
        std::fs::write(ici.join("grub.cfg"), format!("{}{}", menu(nous), menu(la))).unwrap();
        assert_eq!(vu(Some(nous)), Some(true));
        std::fs::write(ici.join("grub.cfg"), " ".repeat(2 << 20)).unwrap();
        assert_eq!(vu(None), None, "trop gros pour être un menu");
        // Un menu illisible n'est pas une absence.
        std::fs::remove_file(ici.join("grub.cfg")).unwrap();
        create_dir_all(ici.join("grub.cfg")).unwrap();
        assert_eq!(vu(None), None);
        assert_eq!(libre(&lieu, nous, &present).err(), Some("rate-esp"));
        std::fs::remove_dir_all(&lieu).unwrap();
    }

    const EFI: &str = "BootCurrent: 0003\nTimeout: 1 seconds\nBootOrder: 0000,0003,0001\n\
        Boot0000* Windows Boot Manager\tHD(1,GPT,AAAA-1,0x800,0x200000)/File(\\EFI\\Microsoft\\Boot\\bootmgfw.efi)\n\
        Boot0001* UEFI: USB\tPciRoot(0x0)\n\
        Boot0003* Fedora\tHD(1,GPT,aaaa-1,0x800,0x200000)/File(\\EFI\\fedora\\shimx64.efi)\n";

    #[test]
    fn sec_s3_windows_garde_son_entree_et_nous_passons_devant() {
        let (autres, nous) = ordre(EFI, "AAAA-1", "\\EFI\\fedora\\shimx64.efi");
        assert_eq!(autres, ["0000", "0003", "0001"]);
        assert_eq!(nous.as_deref(), Some("0003"));
        assert_eq!(ordre(EFI, "bbbb-2", "\\EFI\\fedora\\shimx64.efi").1, None, "une autre partition");
    }

    #[test]
    fn la_version_se_lit_dans_le_titre() {
        assert_eq!(numero("ABIB 2026.11.4 (ostree:1)"), "2026.11.4");
        assert_eq!(numero("ABIB"), "ABIB");
    }

    #[test]
    fn le_menu_et_l_esp_d_un_faux_disque() {
        let lieu = std::env::temp_dir().join(format!("abib-demarrage-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&lieu);
        let (boot, systeme, part) = (lieu.join("boot"), lieu.join("systeme"), lieu.join("esp"));
        for d in [
            boot.join("loader/entries"),
            boot.join("grub2"),
            boot.join("ostree/a"),
            systeme.join("usr/lib/bootupd/grub2-static"),
            systeme.join("usr/lib/efi/shim/16/EFI/fedora"),
            systeme.join("usr/lib/efi/shim/16/EFI/BOOT"),
            part.join("EFI/BOOT"),
            part.join("EFI/Microsoft"),
        ] {
            create_dir_all(d).unwrap();
        }
        for (n, titre) in [(1, "ABIB 2026.11.4"), (2, "ABIB 2026.12.1")] {
            let texte = format!(
                "title {titre}\nversion {n}\nlinux /ostree/a/vmlinuz\noptions root=x ostree=/ostree/boot.1/default/a{n}/0\n"
            );
            std::fs::write(boot.join(format!("loader/entries/ostree-{n}.conf")), texte).unwrap();
        }
        assert!(!demarrable(&boot, None));
        std::fs::write(boot.join("ostree/a/vmlinuz"), "").unwrap();
        std::fs::write(boot.join("grub2/grub.cfg"), "").unwrap();
        assert!(demarrable(&boot, None));
        assert!(!demarrable(&boot, Some(&lieu)), "le système que le menu lance n'est plus là");
        create_dir_all(lieu.join("ostree/boot.1/default/a1/0")).unwrap();
        assert!(demarrable(&boot, Some(&lieu)));
        assert_eq!(versions(&boot)[0].titre, "ABIB 2026.12.1");

        let reserve = systeme.join("usr/lib/efi/shim/16/EFI");
        std::fs::write(reserve.join("fedora/shimx64.efi"), "shim").unwrap();
        std::fs::write(reserve.join("BOOT/BOOTX64.EFI"), "nous").unwrap();
        std::fs::write(part.join("EFI/BOOT/BOOTX64.EFI"), "windows").unwrap();
        std::fs::write(systeme.join("usr/lib/bootupd/grub2-static/grub-static-efi.cfg"), "cfg").unwrap();
        assert_eq!(esp(&systeme, &part, "u-u", &Libre(())).unwrap(), "\\EFI\\fedora\\shimx64.efi");
        assert_eq!(std::fs::read_to_string(part.join("EFI/BOOT/BOOTX64.EFI")).unwrap(), "windows");
        assert!(std::fs::read_to_string(part.join("EFI/fedora/bootuuid.cfg")).unwrap().contains("u-u"));
        std::fs::remove_dir_all(lieu).unwrap();
    }
}
