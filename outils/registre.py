# SPDX-License-Identifier: GPL-3.0-or-later
"""La chaîne signée d'une épreuve : clé éphémère, registre local, installation. Le même chemin que la vraie image."""
import json
import os
import subprocess

from image import RACINE

ESSAI = RACINE / "sortie" / "essai"
DEPOT = "10.0.2.2:5000/abib"
REGISTRE = "docker.io/library/registry@sha256:a3d8aaa63ed8681a604f1dea0aa03f100d5895b6a58ace528858a7b332415373"


def lancer(*args, **options):
    print("+", *args, flush=True)
    subprocess.run([str(a) for a in args], check=True, **options)


def confiance():
    """Clé éphémère, créée ici et détruite avec la machine. Aucun lien avec une clé de publication."""
    racine = ESSAI / "confiance"
    for d in ("etc/containers/registries.d", "etc/containers/registries.conf.d", "usr/share/abib-essai"):
        (racine / d).mkdir(parents=True, exist_ok=True)
    (ESSAI / "phrase").write_text("")
    for nom in ("bonne", "etrangere"):
        lancer("skopeo", "generate-sigstore-key", "--output-prefix", ESSAI / nom, "--passphrase-file", ESSAI / "phrase")
    (racine / "usr/share/abib-essai/essai.pub").write_bytes((ESSAI / "bonne.pub").read_bytes())
    regle = [{"type": "sigstoreSigned", "keyPath": "/usr/share/abib-essai/essai.pub", "signedIdentity": {"type": "matchRepository"}}]
    politique = {"default": [{"type": "reject"}], "transports": {"docker": {DEPOT: regle}}}
    (racine / "etc/containers/policy.json").write_text(json.dumps(politique))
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


def publier(image, cle="bonne"):
    signature = ["--sign-by-sigstore-private-key", ESSAI / f"{cle}.private", "--sign-passphrase-file", ESSAI / "phrase"] if cle else []
    lancer("skopeo", "copy", "-q", "--dest-tls-verify=false", *signature, f"containers-storage:{image}", f"docker://{DEPOT}:stable")


def installer(image, disque):
    """Installe la version « stable » du registre. Une image non signée est refusée ici comme à la mise à jour."""
    lancer("truncate", "-s", "20G", disque)
    lancer("podman", "run", "--rm", "--privileged", "--pid=host", "--network=host", "--security-opt", "label=type:unconfined_t",
           "-v", "/dev:/dev", "-v", "/var/lib/containers:/var/lib/containers", "-v", f"{disque.parent}:/essai", image,
           "bootc", "install", "to-disk", "--via-loopback", "--generic-image", "--source-imgref", f"docker://{DEPOT}:stable",
           "--target-imgref", f"{DEPOT}:stable", "--enforce-container-sigpolicy", "--karg", "console=ttyS0", f"/essai/{disque.name}")
    return disque
