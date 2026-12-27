#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""L'ISO d'essai à télécharger : le système livré, sans la commande du banc ni son registre (INS-001, PUB-001).

    iso_essai.py VERSION   sur une machine jetable, après epreuve_installation.py : elle en reprend la clé éphémère
"""
import json
import shutil
import subprocess
import sys

import essai_cle
import essai_livree
import registre
from image import RACINE
from iso import construire
from machine import Echec, exiger_jetable
from registre import lancer

NOM = "localhost/essai:telecharger"
CLE_PUBLIQUE = "usr/share/abib-copie/copie.pub"
# Ce qui n'a rien à faire chez une personne : la commande du banc, son exécutable, sa confiance.
INTERDITS = ("/usr/libexec/abib-essai", "/usr/lib/systemd/system/abib-essai.service", "/usr/share/abib-essai",
             "/etc/containers/registries.conf.d/essai.conf", "/etc/containers/registries.d/essai.yaml", "/usr/libexec/abib-lire",
             "/etc/systemd/user/abib-barre.service.d")


def confiance():
    """Seule la copie sur la clé USB est acceptée. Le registre du banc ne l'est pas."""
    regles = registre.politique(f"/{CLE_PUBLIQUE}")
    del regles["transports"]["docker"]
    return regles


def exiger_propre(image):
    absents = " && ".join(f"test ! -e {chemin}" for chemin in INTERDITS)
    essai = f"{absents} && ! grep -rq '{registre.DEPOT}' /etc/containers/registries.conf.d /etc/containers/registries.d"
    if subprocess.run(["podman", "run", "--rm", "--network=none", image, "bash", "-c", essai], check=False).returncode:
        raise Echec("l'ISO à télécharger porterait un outil du banc")


def fabriquer(version):
    racine = registre.ESSAI / "telecharger"
    shutil.rmtree(racine, ignore_errors=True)
    for fichier in (racine / CLE_PUBLIQUE, racine / "etc/containers/policy.json"):
        fichier.parent.mkdir(parents=True)
    shutil.copyfile(registre.ESSAI / "bonne.pub", racine / CLE_PUBLIQUE)
    (racine / "etc/containers/policy.json").write_text(json.dumps(confiance()), encoding="utf-8")
    lancer("podman", "build", "-q", "--network=none", "--build-arg", f"ORIGINE=localhost/abib:{version}", "-t", NOM,
           "-f", RACINE / "essais/epreuves/telecharger/Containerfile", RACINE)
    exiger_propre(NOM)
    return construire(version, NOM, registre.pour_la_cle(NOM))


def main(version):
    exiger_jetable()
    iso = fabriquer(version)
    # Celle que la personne télécharge s'essaie elle-même : son bureau doit s'ouvrir (INS-007).
    mesures = json.loads((essai_cle.ICI / "mesures.json").read_text(encoding="utf-8"))
    essai_cle.MESURES.update(mesures)
    m = essai_cle.machine(iso, essai_cle.ICI / "essai.raw")
    try:
        essai_cle.essayer_livree(m, mesures["installateur, en secondes"] * 1.3 + 20)
    except Echec:
        m.couper()
        # Le banc est encore dans le même état : la même ISO, avec son journal, dira ce qui s'est passé. L'échec reste un échec.
        print(f"=== la même, avec son journal : {essai_livree.essayer(iso, 1, journal=True)}", flush=True)
        raise
    finally:
        m.couper()


if __name__ == "__main__":
    if len(sys.argv) != 2:
        sys.exit(__doc__)
    try:
        main(sys.argv[1])
    except (Echec, subprocess.CalledProcessError) as e:
        sys.exit(f"ÉCHEC {e}")
