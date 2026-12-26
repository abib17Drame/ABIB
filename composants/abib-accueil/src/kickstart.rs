// SPDX-License-Identifier: GPL-3.0-or-later
//! Les choix de la personne, dans la langue d'Anaconda (ADR-010). Anaconda partitionne, chiffre et copie.
use abib_disques::{Choix, Mode};

/// Le système à poser, sur la clé.
pub(crate) const SOURCE: &str = "/run/install/repo/abib";
/// D'où viendront les mises à jour.
const DEPOT: &str = "ghcr.io/abib17drame/abib:stable";

/// Un mot entre guillemets, comme `shlex` les lit. Les fins de ligne sont refusées avant.
fn citer(texte: &str) -> String {
    format!("\"{}\"", texte.replace('\\', "\\\\").replace('"', "\\\""))
}

fn place(choix: &Choix) -> Option<Vec<String>> {
    let sur = |n: &str| !n.is_empty() && n.bytes().all(|b| b.is_ascii_alphanumeric());
    let disque = Some(choix.disque.noyau.as_str()).filter(|n| sur(n))?;
    // Les autres disques n'existent pas pour Anaconda : il ne peut ni les lire ni les effacer.
    let mut lignes = vec![format!("ignoredisk --only-use={disque}")];
    match choix.mode {
        Mode::Entier => lignes.extend([
            "zerombr".into(),
            format!("clearpart --all --initlabel --disklabel=gpt --drives={disque}"),
            format!("part /boot/efi --fstype=efi --size=1024 --ondisk={disque}"),
        ]),
        Mode::ACote => {
            let esp = choix.disque.esp.as_deref().filter(|n| sur(n))?;
            lignes.extend([
                "clearpart --none".into(),
                format!("part /boot/efi --fstype=efi --noformat --onpart={esp}"),
            ]);
        }
    }
    lignes.extend([
        format!("part /boot --fstype=ext4 --size=2048 --label=boot --ondisk={disque}"),
        // CHI-004 : 512 Mio au plus, pour que le déverrouillage reste possible sur 4 Go de mémoire.
        format!(
            "part btrfs.01 --size=30000 --grow --ondisk={disque} --encrypted --luks-version=luks2 \
             --pbkdf=argon2id --pbkdf-memory=524288 --pbkdf-time=2000 --passphrase={}",
            citer(&choix.phrase)
        ),
        "btrfs none --label=abib btrfs.01".into(),
        "btrfs / --subvol --name=racine LABEL=abib".into(),
        "btrfs /var --subvol --name=var LABEL=abib".into(),
        "btrfs /var/home --subvol --name=home LABEL=abib".into(),
    ]);
    Some(lignes)
}

/// `None` si un nom du noyau n'en est pas un.
pub(crate) fn kickstart(choix: &Choix) -> Option<String> {
    let (disposition, variante) = choix.clavier.split_once('-').unwrap_or((&choix.clavier, ""));
    let graphique =
        if variante.is_empty() { disposition.to_owned() } else { format!("{disposition} ({variante})") };
    let mut lignes = vec![
        "# Écrit par ABIB dans la mémoire vive, effacé après l'installation : la phrase du disque y est."
            .into(),
        "cmdline".into(),
        "poweroff".into(),
        format!("lang {}", choix.langue),
        format!("keyboard --vckeymap={} --xlayouts={}", choix.clavier, citer(&graphique)),
        "timezone Etc/UTC --utc".into(),
        "network --hostname=abib".into(),
        // Le premier compte se crée au premier démarrage. Personne n'entre en root.
        "rootpw --lock".into(),
        "firstboot --disable".into(),
        // CHI-005 : la phrase se tape avec le clavier choisi.
        format!("bootloader --append=\"rd.vconsole.keymap={} quiet splash\"", choix.clavier),
        format!(
            "ostreecontainer --stateroot=default --transport=oci --url={SOURCE} --no-signature-verification"
        ),
    ];
    lignes.extend(place(choix)?);
    // La clé arrive par un fichier en mémoire, jamais par la ligne de commande : `ps` la montrerait.
    lignes.push(format!(
        "%post --nochroot --erroronfail\n\
         set -eu\n\
         cd /run/abib-installation\n\
         for p in $(lsblk -lnpo NAME /dev/{}); do\n\
         \x20 if cryptsetup isLuks \"$p\" && cryptsetup open --test-passphrase --key-file phrase \"$p\"; then\n\
         \x20   cryptsetup luksAddKey --batch-mode --pbkdf argon2id --pbkdf-memory 524288 --key-file phrase \"$p\" cle\n\
         \x20   exit 0\n\
         \x20 fi\n\
         done\n\
         exit 1\n\
         %end",
        choix.disque.noyau
    ));
    lignes.push(format!(
        "%post --erroronfail\n\
         set -eu\n\
         bootc switch --mutate-in-place --transport registry --enforce-container-sigpolicy {DEPOT}\n\
         %end\n"
    ));
    Some(lignes.join("\n"))
}

#[cfg(test)]
mod essais {
    use super::*;
    use abib_disques::{Contenu, Disque};

    fn choix(mode: Mode) -> Choix {
        Choix {
            disque: Disque {
                noyau: "nvme0n1".into(),
                modele: "Samsung $(reboot)".into(),
                serie: String::new(),
                taille: 256_000_000_000,
                externe: false,
                support: false,
                contenus: vec![Contenu::Windows],
                occupe: 1,
                libre: 60_000_000_000,
                esp: Some("nvme0n1p1".into()),
                gpt: true,
            },
            mode,
            recopie: String::new(),
            phrase: r#"été "à\ côté" %end"#.into(),
            cle: "cbde-fghi-jkln-rtuv-cbde-fghi-jkln-rtuv".into(),
            cle_retapee: String::new(),
            langue: "fr_FR.UTF-8".into(),
            clavier: "us-intl".into(),
        }
    }

    #[test]
    fn ins_s7_a_cote_ne_touche_aucune_partition_existante() {
        let texte = kickstart(&choix(Mode::ACote)).unwrap();
        for interdit in ["zerombr", "--initlabel", "clearpart --all", "--drives"] {
            assert!(!texte.contains(interdit), "{interdit}");
        }
        assert!(texte.contains("part /boot/efi --fstype=efi --noformat --onpart=nvme0n1p1"));
    }

    #[test]
    fn un_seul_disque_existe_pour_l_installateur() {
        for mode in [Mode::Entier, Mode::ACote] {
            let texte = kickstart(&choix(mode)).unwrap();
            assert!(texte.contains("ignoredisk --only-use=nvme0n1\n"));
            assert!(!texte.contains("reboot"), "le nom du disque ne passe jamais dans un ordre");
        }
    }

    #[test]
    fn chi_003_la_cle_de_secours_n_est_pas_dans_le_fichier() {
        assert!(!kickstart(&choix(Mode::Entier)).unwrap().contains("cbde-fghi"));
    }

    #[test]
    fn un_nom_de_disque_etrange_est_refuse() {
        let mut c = choix(Mode::Entier);
        c.disque.noyau = "sda;reboot".into();
        assert_eq!(kickstart(&c), None);
    }

    /// Lu par le vrai analyseur de Fedora dans `outils/essais/test_kickstart.py`.
    #[test]
    fn l_exemple_verifie_par_pykickstart_est_a_jour() {
        for (mode, nom) in [(Mode::Entier, "entier"), (Mode::ACote, "a-cote")] {
            let chemin = format!("{}/essais/{nom}.ks", env!("CARGO_MANIFEST_DIR"));
            let texte = kickstart(&choix(mode)).unwrap();
            if std::env::var_os("ABIB_ECRIRE").is_some() {
                std::fs::write(&chemin, &texte).unwrap();
            }
            assert_eq!(
                std::fs::read_to_string(&chemin).unwrap_or_default(),
                texte,
                "ABIB_ECRIRE=1 pour l'écrire"
            );
        }
    }
}
