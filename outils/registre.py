# SPDX-License-Identifier: GPL-3.0-or-later
"""La chaîne signée d'une épreuve : clé éphémère, registre local, installation. Le même chemin que la vraie image."""
import json
import os
import subprocess

from image import RACINE
from machine import Echec, exiger_jetable

ESSAI = RACINE / "sortie" / "essai"
DEPOT = "10.0.2.2:5000/abib"
# Le chemin réel de la clé démarrée. /run/install/repo n'est qu'un lien, et la politique ne lit que le chemin réel.
CLE = "/run/initramfs/live/abib"
REGISTRE = "docker.io/library/registry@sha256:a3d8aaa63ed8681a604f1dea0aa03f100d5895b6a58ace528858a7b332415373"


# 1 à 3 suivent stockage.md. La 4 n'est là que pour « --generic-image », qui pose aussi un GRUB pour l'ancien BIOS.
TABLE = b"""label: gpt
4 : size=1MiB, type=21686148-6449-6E6F-744E-656564454649
1 : size=1GiB, type=U
2 : size=2GiB, type=BC13C2FF-59E6-4262-A352-B275FD6F7172
3 : type=4F68BCE3-E8CD-4DB1-96E7-FBCAF984B709
"""


def lancer(*args, **options):
    print("+", *args, flush=True)
    subprocess.run([str(a) for a in args], check=True, **options)


def politique(cle_publique):
    """Tout est refusé, sauf notre dépôt et la clé USB, et seulement signés. Sur la clé, la signature porte le nom du dépôt."""
    def signe(identite):
        return [{"type": "sigstoreSigned", "keyPath": cle_publique, "signedIdentity": identite}]
    return {"default": [{"type": "reject"}], "transports": {
        "docker": {DEPOT: signe({"type": "matchRepository"})},
        "dir": {CLE: signe({"type": "exactRepository", "dockerRepository": DEPOT})}}}


def confiance():
    """Clé éphémère, créée ici et détruite avec la machine. Aucun lien avec une clé de publication."""
    racine = ESSAI / "confiance"
    for d in ("etc/containers/registries.d", "etc/containers/registries.conf.d", "usr/share/abib-essai"):
        (racine / d).mkdir(parents=True, exist_ok=True)
    (ESSAI / "phrase").write_text("")
    for nom in ("bonne", "etrangere"):
        lancer("skopeo", "generate-sigstore-key", "--output-prefix", ESSAI / nom, "--passphrase-file", ESSAI / "phrase")
    (racine / "usr/share/abib-essai/essai.pub").write_bytes((ESSAI / "bonne.pub").read_bytes())
    (racine / "etc/containers/policy.json").write_text(json.dumps(politique("/usr/share/abib-essai/essai.pub")))
    attaches = f"docker:\n  {DEPOT}:\n    use-sigstore-attachments: true\n"
    (racine / "etc/containers/registries.d/essai.yaml").write_text(attaches)
    (racine / "etc/containers/registries.conf.d/essai.conf").write_text(f'[[registry]]\nlocation = "{DEPOT.split("/", maxsplit=1)[0]}"\ninsecure = true\n')
    os.makedirs("/etc/containers/registries.d", exist_ok=True)
    lancer("cp", racine / "etc/containers/registries.d/essai.yaml", "/etc/containers/registries.d/")


def ouvrir():
    ESSAI.mkdir(parents=True, exist_ok=True)
    confiance()
    # 10.0.2.2 est l'hôte vu de la machine virtuelle. La signature porte le nom du dépôt : un seul nom des deux côtés.
    lancer("ip", "address", "replace", "10.0.2.2/32", "dev", "lo")
    lancer("podman", "run", "-d", "--name", "registre", "--network=host", REGISTRE)


def signer(cle):
    return ["--sign-by-sigstore-private-key", ESSAI / f"{cle}.private", "--sign-passphrase-file", ESSAI / "phrase"]


def pour_la_cle(image, cle="bonne"):
    """De quoi copier l'image sur la clé USB, compressée et signée au nom du dépôt."""
    return ["--dest-compress", *signer(cle), "--sign-identity", f"{DEPOT}:stable", f"containers-storage:{image}"]


def publier(image, cle="bonne"):
    signature = signer(cle) if cle else []
    lancer("skopeo", "copy", "-q", "--dest-tls-verify=false", *signature, f"containers-storage:{image}", f"docker://{DEPOT}:stable")


def installer(image, disque):
    """Installe la version « stable » du registre. Une image non signée est refusée ici comme à la mise à jour.

    Partitions de stockage.md : ESP, /boot en ext4, puis Btrfs. GRUB n'écrit pas dans Btrfs : sans /boot séparé, il ne
    compte pas les démarrages ratés et une version cassée tourne en boucle (MAJ-003). Il manque encore LUKS et les sous-volumes."""
    exiger_jetable()
    cible = disque.parent / "cible"
    lancer("truncate", "-s", "20G", disque)
    # Un fichier, jamais un disque : sfdisk ne reçoit que ce chemin.
    lancer("sfdisk", "-q", disque, input=TABLE)
    boucle = subprocess.run(["losetup", "--find", "--show", "--partscan", str(disque)], check=True, capture_output=True, text=True).stdout.strip()
    try:
        lancer("udevadm", "settle")
        lancer("mkfs.fat", "-F", "32", "-n", "EFI-SYSTEM", f"{boucle}p1")
        lancer("mkfs.ext4", "-q", "-L", "boot", f"{boucle}p2")
        lancer("mkfs.btrfs", "-q", "-L", "abib", f"{boucle}p3")
        cible.mkdir(exist_ok=True)
        for partition, dossier in (("p3", cible), ("p2", cible / "boot"), ("p1", cible / "boot" / "efi")):
            dossier.mkdir(exist_ok=True)
            lancer("mount", f"{boucle}{partition}", dossier)
        lancer("podman", "run", "--rm", "--privileged", "--pid=host", "--network=host", "--security-opt", "label=type:unconfined_t",
               "-v", "/dev:/dev", "-v", "/var/lib/containers:/var/lib/containers", "-v", f"{cible}:/target:rslave", image,
               "bootc", "install", "to-filesystem", "--generic-image", "--source-imgref", f"docker://{DEPOT}:stable",
               "--target-imgref", f"{DEPOT}:stable", "--enforce-container-sigpolicy", "--karg", "console=ttyS0", "/target")
    finally:
        demonte = subprocess.run(["umount", "-R", str(cible)], check=False).returncode == 0
        lancer("losetup", "--detach", boucle)
    if not demonte:
        raise Echec("le disque installé reste monté : QEMU ne doit pas l'ouvrir")
    return disque
