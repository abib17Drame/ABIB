// SPDX-License-Identifier: GPL-3.0-or-later
//! Les choix de la personne, dans la langue d'Anaconda (ADR-010). Anaconda partitionne, chiffre et copie.
use abib_disques::{COFFRE, Choix, INACHEVE, Mode};

/// Le nom de `/boot` pendant qu'une réinstallation la refait. Jamais [`INACHEVE`] : l'installateur y verrait une pose à
/// reprendre, et reformaterait le coffre.
pub(crate) const REFAITE: &str = "abib-refaite";

/// Le système à poser, sur la clé.
pub(crate) const SOURCE: &str = "/run/install/repo/abib";
/// D'où viendront les mises à jour.
const DEPOT: &str = "ghcr.io/abib17drame/abib:stable";

/// Un mot entre guillemets, comme `shlex` les lit. Les fins de ligne sont refusées avant.
fn citer(texte: &str) -> String {
    format!("\"{}\"", texte.replace('\\', "\\\\").replace('"', "\\\""))
}

fn place(choix: &Choix) -> Option<Vec<String>> {
    let disque = Some(choix.disque.noyau.as_str()).filter(|n| sur(n))?;
    // Les autres disques n'existent pas pour Anaconda : il ne peut ni les lire ni les effacer.
    let mut lignes = vec![format!("ignoredisk --only-use={disque}")];
    let mut boot = format!("--size=2048 --ondisk={disque}");
    let mut coffre = format!("--size=30000 --grow --ondisk={disque}");
    match choix.mode {
        Mode::Entier => lignes.extend([
            "zerombr".into(),
            format!("clearpart --all --initlabel --disklabel=gpt --drives={disque}"),
            format!("part /boot/efi --fstype=efi --size=1024 --ondisk={disque}"),
        ]),
        Mode::ACote | Mode::Reprise => {
            let esp = choix.disque.esp.as_deref().filter(|n| sur(n))?;
            lignes.extend([
                "clearpart --none".into(),
                format!("part /boot/efi --fstype=efi --noformat --onpart={esp}"),
            ]);
            if choix.mode == Mode::Reprise {
                let laisse = choix.disque.reprise.as_ref().filter(|r| sur(&r.boot) && sur(&r.coffre))?;
                boot = format!("--onpart={}", laisse.boot);
                coffre = format!("--onpart={}", laisse.coffre);
            }
        }
    }
    lignes.extend([
        format!("part /boot --fstype=ext4 --label={INACHEVE} {boot}"),
        // CHI-004 : 512 Mio au plus, pour que le déverrouillage reste possible sur 4 Go de mémoire.
        format!(
            "part btrfs.01 {coffre} --encrypted --luks-version=luks2 \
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

/// Un nom de disque ou de partition, et rien d'autre : il entre dans un ordre.
fn sur(noyau: &str) -> bool {
    !noyau.is_empty() && noyau.bytes().all(|b| b.is_ascii_alphanumeric())
}

/// Ce qui ne dépend pas du disque.
fn commun(langue: &str, clavier: &str) -> Vec<String> {
    let (disposition, variante) = clavier.split_once('-').unwrap_or((clavier, ""));
    let graphique =
        if variante.is_empty() { disposition.to_owned() } else { format!("{disposition} ({variante})") };
    vec![
        "# Écrit par ABIB dans la mémoire vive, effacé après l'installation : la phrase du disque y est."
            .into(),
        "cmdline".into(),
        format!("lang {langue}"),
        format!("keyboard --vckeymap={clavier} --xlayouts={}", citer(&graphique)),
        "timezone Etc/UTC --utc".into(),
        "network --hostname=abib".into(),
        // Le premier compte se crée au premier démarrage. Personne n'entre en root.
        "rootpw --lock".into(),
        "firstboot --disable".into(),
        // Anaconda ne reconnaît pas l'écran de connexion de COSMIC : sans cet ordre, la machine démarre en mode texte.
        "xconfig --startxonboot".into(),
        // Sans cet ordre, Anaconda attend une touche à la fin. Le redémarrage lui-même reste à la personne.
        "reboot".into(),
        // CHI-005 : la phrase se tape avec le clavier choisi.
        format!("bootloader --append=\"rd.vconsole.keymap={clavier} quiet splash\""),
        format!(
            "ostreecontainer --stateroot=default --transport=dir --url={SOURCE} --no-signature-verification"
        ),
    ]
}

/// Le menu d'ABIB n'est jamais régénéré. Sans ce réglage, ostree prend le `grub.cfg` d'un voisin sur la partition EFI,
/// ou celui d'avant, pour le nôtre, et la pose s'arrête (ADR-069). Puis, d'où viendront les versions suivantes, avec
/// leur signature exigée. Entre les deux, les applications que porte la clé : là sans internet (INS-S1, ADR-080).
/// La racine sort du `fstab` : ostree la monte lui-même, sur une image en lecture seule que le noyau refuse de remonter.
/// Cette ligne mettait `systemd-remount-fs` en échec à chaque démarrage. `/boot` et la partition EFI y restent.
fn suite(avant: &str) -> String {
    format!(
        "%pre-install --erroronfail\n\
         set -eu\n\
         {avant}\
         ostree admin --sysroot=/mnt/sysimage init-fs /mnt/sysimage\n\
         ostree config --repo=/mnt/sysimage/ostree/repo set sysroot.bootloader none\n\
         %end\n\
         %post --nochroot --erroronfail\n\
         set -eu\n\
         mkdir -p /mnt/sysroot/var/lib/abib\n\
         cp -a /var/lib/flatpak /mnt/sysroot/var/lib/\n\
         cp /var/lib/abib/applications-origine /var/lib/abib/applications-a-completer /mnt/sysroot/var/lib/abib/\n\
         %end\n\
         %post --erroronfail\n\
         set -eu\n\
         bootc switch --mutate-in-place --transport registry --enforce-container-sigpolicy {DEPOT}\n\
         sed -i -E '/^[^#[:space:]]+[[:space:]]+\\/[[:space:]]/d' /etc/fstab\n\
         restorecon /var || echo \"/var garde son étiquette\"\n\
         restorecon -R /var/lib/flatpak /var/lib/abib || echo \"les applications gardent leur étiquette\"\n\
         %end\n"
    )
}

/// Les ordres écrits d'Anaconda ne savent pas ouvrir un disque déjà chiffré. Son interface le sait : c'est l'appel de sa
/// propre fenêtre (ADR-069). La phrase vient d'un fichier en mémoire.
fn donner_la_phrase(disque: &str, coffre: &str) -> String {
    format!(
        "%pre --interpreter=/usr/bin/python3 --erroronfail\n\
         import sys\n\
         sys.path.pop(0)\n\
         from pyanaconda.modules.common.constants.objects import DEVICE_TREE, DISK_SELECTION\n\
         from pyanaconda.modules.common.constants.services import STORAGE\n\
         from pyanaconda.modules.common.task import sync_run_task\n\
         STORAGE.get_proxy(DISK_SELECTION).ExclusiveDisks = [\"{disque}\"]\n\
         sync_run_task(STORAGE.get_proxy(STORAGE.get_proxy().ScanDevicesWithTask()))\n\
         disques = STORAGE.get_proxy(DEVICE_TREE)\n\
         with open(\"/run/abib-installation/phrase\", encoding=\"utf-8\", newline=\"\") as fichier:\n\
         \x20   phrase = fichier.read()\n\
         if not disques.UnlockDevice(disques.ResolveDevice(\"/dev/{coffre}\"), phrase):\n\
         \x20   sys.exit(\"le coffre ne s'ouvre pas\")\n\
         %end"
    )
}

/// Un système neuf dans le volume déjà ouvert. `home` et la partition EFI sont gardés tels quels (SEC-004).
pub(crate) fn reinstaller(
    disque: &str,
    esp: &str,
    boot: &str,
    coffre: &str,
    langue: &str,
    clavier: &str,
) -> Option<String> {
    let simple = |t: &str| {
        !t.is_empty() && !t.starts_with('-') && t.bytes().all(|b| b.is_ascii_lowercase() || b == b'-')
    };
    if ![disque, esp, boot, coffre].iter().all(|n| sur(n))
        || !simple(clavier)
        || !matches!(langue, "fr_FR.UTF-8" | "en_US.UTF-8")
    {
        return None;
    }
    let mut lignes = commun(langue, clavier);
    lignes.extend([
        donner_la_phrase(disque, coffre),
        format!("ignoredisk --only-use={disque}"),
        "clearpart --none".into(),
        format!("part /boot/efi --fstype=efi --noformat --onpart={esp}"),
        format!("part /boot --fstype=ext4 --label={REFAITE} --onpart={boot}"),
        "btrfs / --subvol --name=racine LABEL=abib".into(),
        "btrfs /var --subvol --name=var LABEL=abib".into(),
        "btrfs /var/home --subvol --name=home --useexisting LABEL=abib".into(),
        suite(""),
        finir(),
    ]);
    Some(lignes.join("\n"))
}

/// `None` si un nom du noyau n'en est pas un.
pub(crate) fn kickstart(choix: &Choix) -> Option<String> {
    let mut lignes = commun(&choix.langue, &choix.clavier);
    lignes.extend(place(choix)?);
    // La clé arrive par un fichier en mémoire, jamais par la ligne de commande : `ps` la montrerait.
    // Le coffre sous le système posé, lui seul : celui d'un voisin peut s'ouvrir avec la même phrase (INS-009).
    lignes.push(
        "%post --nochroot --erroronfail\n\
         set -eu\n\
         cd /run/abib-installation\n\
         ici=$(findmnt -nvro SOURCE -T /mnt/sysimage)\n\
         for p in $(lsblk -slnpo NAME \"$ici\"); do\n\
         \x20 if cryptsetup isLuks \"$p\" && cryptsetup open --test-passphrase --key-file phrase \"$p\"; then\n\
         \x20   cryptsetup luksAddKey --batch-mode --pbkdf argon2id --pbkdf-memory 524288 --key-file phrase \"$p\" cle\n\
         \x20   exit 0\n\
         \x20 fi\n\
         done\n\
         exit 1\n\
         %end"
        .into(),
    );
    lignes.push(suite(&nommer_le_coffre()));
    // Le tout dernier ordre : avant lui, un disque coupé en route se dit inachevé (INS-006).
    lignes.push(finir());
    Some(lignes.join("\n"))
}

/// Avant la première copie : notre coffre porte le nom de notre partition de démarrage. Coupée ensuite, l'installation se
/// reprend sur cette paire, et jamais sur le coffre d'un voisin (INS-006, C1).
fn nommer_le_coffre() -> String {
    format!(
        "udevadm settle\n\
         demarrage=$(lsblk -dno PARTUUID \"$(findmnt -nro SOURCE -M /mnt/sysimage/boot | head -n1)\")\n\
         test -n \"$demarrage\"\n\
         coffre=\n\
         for p in $(lsblk -slnpo NAME \"$(findmnt -nvro SOURCE -T /mnt/sysimage)\"); do\n\
         \x20 if cryptsetup isLuks \"$p\"; then coffre=$p; break; fi\n\
         done\n\
         cryptsetup config --label \"{COFFRE}$demarrage\" \"$coffre\"\n\
         sync\n"
    )
}

/// Le vrai nom de `/boot`, donné en tout dernier.
fn finir() -> String {
    "%post --nochroot --erroronfail\n\
     set -eu\n\
     sync\n\
     e2label \"$(findmnt -nro SOURCE -M /mnt/sysimage/boot | head -n1)\" boot\n\
     sync\n\
     %end\n"
        .into()
}

#[cfg(test)]
mod essais {
    use super::*;
    use abib_disques::{Contenu, Disque, Reprise};

    fn choix(mode: Mode) -> Choix {
        Choix {
            disque: Disque {
                noyau: "nvme0n1".into(),
                modele: "Samsung $(reboot)".into(),
                serie: String::new(),
                taille: 256_000_000_000,
                externe: false,
                support: false,
                mecanique: false,
                contenus: vec![Contenu::Windows],
                occupe: 1,
                libre: 60_000_000_000,
                esp: Some("nvme0n1p1".into()),
                gpt: true,
                reprise: Some(Reprise {
                    boot: "nvme0n1p4".into(),
                    coffre: "nvme0n1p5".into(),
                    taille: 60_000_000_000,
                }),
                illisible: false,
            },
            mode,
            recopie: String::new(),
            phrase: r#"été "à\ côté" %end"#.into(),
            cle: "cbde-fghi-jkln-rtuv-cbde-fghi-jkln-rtuv".into(),
            cle_retapee: String::new(),
            langue: "fr_FR.UTF-8".into(),
            clavier: "us-intl".into(),
            malgre_panne: false,
        }
    }

    #[test]
    fn ins_s7_a_cote_ne_touche_aucune_partition_existante() {
        for mode in [Mode::ACote, Mode::Reprise] {
            let texte = kickstart(&choix(mode)).unwrap();
            for interdit in ["zerombr", "--initlabel", "clearpart --all", "--drives"] {
                assert!(!texte.contains(interdit), "{interdit}");
            }
            assert!(texte.contains("part /boot/efi --fstype=efi --noformat --onpart=nvme0n1p1"));
        }
    }

    #[test]
    fn ins_s4_reprendre_ne_refait_que_les_partitions_d_abib() {
        let mut c = choix(Mode::Reprise);
        let texte = kickstart(&c).unwrap();
        let visees: Vec<_> = texte.lines().filter(|l| l.starts_with("part ")).collect();
        assert_eq!(visees.len(), 3);
        for (ligne, cible) in visees.iter().zip(["p1", "p4", "p5"]) {
            assert!(ligne.contains(&format!("--onpart=nvme0n1{cible}")), "{ligne}");
            assert!(!ligne.contains("--ondisk") && !ligne.contains("--grow"), "{ligne}");
        }
        c.disque.reprise = None;
        assert_eq!(kickstart(&c), None);
    }

    #[test]
    fn un_seul_disque_existe_pour_l_installateur() {
        for mode in [Mode::Entier, Mode::ACote] {
            let texte = kickstart(&choix(mode)).unwrap();
            assert!(texte.contains("ignoredisk --only-use=nvme0n1\n"));
            // Un seul « reboot », le nôtre, sur sa ligne : celui caché dans le nom du disque ne passe pas.
            assert_eq!(texte.matches("reboot").count(), 1, "le nom du disque ne passe jamais dans un ordre");
            assert!(texte.contains("\nreboot\n"));
        }
    }

    #[test]
    fn chi_003_la_cle_de_secours_n_est_pas_dans_le_fichier() {
        assert!(!kickstart(&choix(Mode::Entier)).unwrap().contains("cbde-fghi"));
    }

    #[test]
    fn ins_s4_le_disque_se_dit_inacheve_jusqu_au_dernier_ordre() {
        for mode in [Mode::Entier, Mode::ACote, Mode::Reprise] {
            let texte = kickstart(&choix(mode)).unwrap();
            assert!(texte.contains(&format!("--label={INACHEVE}")));
            assert!(texte.contains(&format!("cryptsetup config --label \"{COFFRE}$demarrage\"")));
            let fin = texte.rfind("e2label").unwrap();
            assert!(["luksAddKey", "bootc switch"].iter().all(|o| texte.rfind(o).unwrap() < fin));
        }
    }

    #[test]
    fn un_nom_de_disque_etrange_est_refuse() {
        let mut c = choix(Mode::Entier);
        c.disque.noyau = "sda;reboot".into();
        assert_eq!(kickstart(&c), None);
    }

    /// Lu par le vrai analyseur de Fedora dans `outils/essais/test_kickstart.py`.
    #[test]
    fn sec_004_reinstaller_ne_formate_que_les_versions() {
        let texte = reinstaller("vda", "vda1", "vda2", "vda3", "fr_FR.UTF-8", "fr").unwrap();
        for interdit in ["zerombr", "--initlabel", "clearpart --all", "--drives", "--grow", "--encrypted"] {
            assert!(!texte.contains(interdit), "{interdit}");
        }
        assert!(texte.contains("--noformat --onpart=vda1"));
        // Le nom provisoire n'est jamais celui d'une installation à reprendre : elle formaterait le coffre (C1).
        assert!(texte.contains(REFAITE) && !texte.contains(INACHEVE));
        assert!(texte.rfind("e2label").unwrap() > texte.rfind("bootc switch").unwrap());
        assert_eq!(reinstaller("vda", "vda1;x", "vda2", "vda3", "fr_FR.UTF-8", "fr"), None);
        assert_eq!(reinstaller("vda", "vda1", "vda2", "vda3", "fr_FR.UTF-8", "fr quiet"), None);
        assert_eq!(reinstaller("vda", "vda1", "vda2", "vda3\"", "fr_FR.UTF-8", "fr"), None);
    }

    #[test]
    fn ins_s1_les_applications_de_la_cle_suivent_l_installation() {
        let neuf = kickstart(&choix(Mode::Entier)).unwrap();
        let garder = reinstaller("vda", "vda1", "vda2", "vda3", "fr_FR.UTF-8", "fr").unwrap();
        for texte in [neuf, garder] {
            let copie = texte.find("cp -a /var/lib/flatpak /mnt/sysroot/var/lib/").unwrap();
            assert!(texte.find("restorecon -R /var/lib/flatpak").unwrap() > copie);
            assert!(texte.rfind("e2label").unwrap() > copie, "un disque sans elles se dit fini");
        }
    }

    #[test]
    fn l_exemple_verifie_par_pykickstart_est_a_jour() {
        let garder =
            reinstaller("nvme0n1", "nvme0n1p1", "nvme0n1p2", "nvme0n1p3", "fr_FR.UTF-8", "fr").unwrap();
        let entier = kickstart(&choix(Mode::Entier)).unwrap();
        let a_cote = kickstart(&choix(Mode::ACote)).unwrap();
        let reprise = kickstart(&choix(Mode::Reprise)).unwrap();
        for (texte, nom) in [(entier, "entier"), (a_cote, "a-cote"), (reprise, "reprise"), (garder, "garder")]
        {
            let chemin = format!("{}/essais/{nom}.ks", env!("CARGO_MANIFEST_DIR"));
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
