#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Fabrique l'image de la clé d'installation. Elle porte le système entier : aucun réseau n'est nécessaire (INS-001).

    iso.py VERSION DEPOT       depuis localhost/abib:VERSION, et sa copie signée docker://DEPOT

Le système voyage avec sa signature : l'installation la vérifie comme une mise à jour (PUB-001). Le format « oci » de
skopeo ne sait pas porter de signature, « dir » le sait.
"""
import hashlib
import json
import shutil
import subprocess
import sys
from pathlib import Path

import applications_cle
from image import RACINE, Echec, figes, lancer

ICI = RACINE / "sortie" / "iso"
NOM = "ABIB"
MENU = """set default=0
set timeout=4
search --no-floppy --set=root --label {nom}
menuentry "ABIB" {{
  linux /boot/vmlinuz root=live:CDLABEL={nom} rd.live.image enforcing=0 quiet splash {options}
  initrd /boot/initramfs.img
}}
menuentry "ABIB, affichage simple / basic display" {{
  linux /boot/vmlinuz root=live:CDLABEL={nom} rd.live.image enforcing=0 nomodeset {options}
  initrd /boot/initramfs.img
}}
"""


def lire(*args):
    return subprocess.run(args, check=True, capture_output=True, text=True).stdout.strip()


def un_seul(racine, nom):
    """Les paquets de Fedora rangent ces fichiers à des endroits qui changent d'une version à l'autre."""
    trouves = sorted(p for d in ("boot", "usr/lib") for p in (racine / d).rglob(nom) if p.is_file())
    if not trouves:
        raise Echec(f"{nom} absent de l'image de la clé")
    return trouves[0]


def demarrage(racine, arbre, options):
    """UEFI seulement : shim, puis GRUB signé, puis le noyau signé."""
    efi = arbre / "EFI" / "BOOT"
    efi.mkdir(parents=True)
    for source, cible in (("shimx64.efi", "BOOTX64.EFI"), ("mmx64.efi", "mmx64.efi"), ("gcdx64.efi", "grubx64.efi")):
        shutil.copyfile(un_seul(racine, source), efi / cible)
    (efi / "grub.cfg").write_text(MENU.format(nom=NOM, options=options), encoding="utf-8")
    (arbre / "boot").mkdir()
    noyau = next((racine / "usr/lib/modules").iterdir())
    shutil.copyfile(noyau / "vmlinuz", arbre / "boot/vmlinuz")
    shutil.copyfile(noyau / "initramfs.img", arbre / "boot/initramfs.img")
    # La même chose dans une petite image FAT : c'est elle que lit le micrologiciel.
    fat = ICI / "efi.img"
    fat.unlink(missing_ok=True)
    lancer("truncate", "-s", "20M", str(fat))
    lancer("mkfs.fat", "-n", "EFI", str(fat))
    lancer("mcopy", "-s", "-i", str(fat), str(arbre / "EFI"), "::/")
    return fat


def empreintes(arbre):
    lignes = []
    for f in sorted(p for p in arbre.rglob("*") if p.is_file()):
        with f.open("rb") as flux:
            lignes.append(f"{hashlib.file_digest(flux, 'sha256').hexdigest()}  {f.relative_to(arbre)}\n")
    (arbre / "abib.sha256").write_text("".join(lignes), encoding="utf-8")


def ranger(arbre, *copie):
    """Copie le système signé sur la clé. Sans signature, l'installation refuserait : autant le dire maintenant."""
    lancer("skopeo", "copy", "-q", *copie, f"dir:{arbre / 'abib'}")
    if not (arbre / "abib/signature-1").is_file():
        raise Echec("l'image de la clé n'est pas signée : aucune machine ne l'installerait")


def construire(version, origine, copie, options=""):
    shutil.rmtree(ICI, ignore_errors=True)
    arbre = ICI / "arbre"
    (arbre / "LiveOS").mkdir(parents=True)
    # Les versions posées sont celles du verrou (IMG-001). Leur contenu, Flatpak l'a comparé à leur empreinte en les posant.
    verrou = applications_cle.lire(applications_cle.VERROU.read_text(encoding="utf-8"))
    if applications_cle.posees(applications_cle.DOSSIER) != verrou:
        raise Echec("applications de la clé absentes ou différentes du verrou : lancer outils/applications_cle.py telecharger")
    cle = f"localhost/abib-cle:{version}"
    with figes("cle") as rpms:
        lancer("podman", "build", "--network=none", "--pull=never", "--build-arg", f"ORIGINE={origine}",
               "-v", f"{rpms}:/run/rpms:ro", "-v", f"{applications_cle.DOSSIER}:/run/applications:ro", "-t", cle, "-f", str(RACINE / "image/cle/Containerfile"), str(RACINE))
    racine = Path(lire("podman", "image", "mount", cle))
    try:
        fat = demarrage(racine, arbre, options)
        lancer("mksquashfs", str(racine), str(arbre / "LiveOS/squashfs.img"), "-comp", "zstd", "-Xcompression-level", "15",
               "-b", "1M", "-no-progress", "-wildcards", "-e", "sysroot/ostree/*", "run/*", "proc/*", "sys/*", "dev/*")
    finally:
        lancer("podman", "image", "unmount", cle)
    lancer("podman", "rmi", cle)
    ranger(arbre, *copie)
    taille = json.loads(lire("podman", "image", "inspect", origine))[0]["Size"]
    # L'écran compte ce qui s'écrit sur le disque : le système, puis les applications de la clé (C12).
    taille += int(lire("du", "-s", "--block-size=1", str(applications_cle.DOSSIER)).split()[0])
    (arbre / "abib.octets").write_text(f"{taille}\n", encoding="utf-8")
    empreintes(arbre)
    iso = ICI / f"abib-{version}.iso"
    lancer("xorriso", "-as", "mkisofs", "-quiet", "-V", NOM, "-iso-level", "3", "-J", "-joliet-long", "-R", "-o", str(iso),
           "-append_partition", "2", "0xef", str(fat), "-appended_part_as_gpt", "-partition_offset", "16",
           "-eltorito-alt-boot", "-e", "--interval:appended_partition_2:all::", "-no-emul-boot", str(arbre))
    shutil.rmtree(arbre)
    print(f"{iso.name} : {iso.stat().st_size / 1e9:.2f} Go")
    return iso


if __name__ == "__main__":
    if len(sys.argv) != 3:
        sys.exit(__doc__)
    try:
        construire(sys.argv[1], f"localhost/abib:{sys.argv[1]}", ["--preserve-digests", f"docker://{sys.argv[2]}"])
    except (Echec, subprocess.CalledProcessError) as e:
        sys.exit(f"ÉCHEC {e}")
