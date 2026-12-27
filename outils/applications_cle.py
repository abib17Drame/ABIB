#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Les applications que porte la clé d'installation (INS-S1, IMG-001, ADR-080). Flathub signe, notre verrou fige.

    applications_cle.py verrouiller   prend les versions du jour et réécrit image/verrous/applications-cle.txt
    applications_cle.py telecharger   remplit sortie/applications et contrôle chaque version
"""
import os
import re
import shlex
import shutil
import subprocess
import sys

from image import IDENTITE, IMAGE, RACINE, RPMS, VERROUS, Echec, base, construire_identite, lancer, lignes_utiles

DOSSIER = RACINE / "sortie" / "applications"
VERROU = VERROUS / "applications-cle.txt"
# Sous brevets, ou à prendre chez leur éditeur seulement. Ils arrivent de Flathub avec internet, jamais sur notre clé.
ECARTES = ("org.freedesktop.Platform.openh264", "org.freedesktop.Platform.codecs-extra", "org.freedesktop.Platform.ffmpeg-full",
           "org.freedesktop.Platform.GL.default/*/*extra")
REFERENCE = r"(?:app|runtime)/[\w.-]+/x86_64/[\w.-]+"


def demandees():
    return lignes_utiles((IMAGE / "applications-cle.txt").read_text(encoding="utf-8"))


def lire(texte):
    """Rend {référence: version}. Refuse une ligne mal formée, un doublon, ou un composant écarté."""
    verrou = {}
    for ligne in lignes_utiles(texte):
        m = re.fullmatch(rf"([0-9a-f]{{64}}(?:-[a-z]{{2}})*)  ({REFERENCE})", ligne)
        if not m or m[2] in verrou:
            raise Echec(f"verrou illisible ou en double : {ligne}")
        verrou[m[2]] = m[1]
    controler(verrou)
    return verrou


def controler(versions):
    interdits = [r for r in versions if re.search(r"openh264|codecs-extra|ffmpeg-full|/[\w.-]*extra$", r)]
    if interdits:
        raise Echec("à ne pas distribuer sur la clé : " + ", ".join(interdits))
    absentes = [a for a in demandees() if not any(r.startswith(f"app/{a}/") for r in versions)]
    if absentes:
        raise Echec("absentes : " + ", ".join(absentes))


def posees(racine):
    """Ce que Flatpak a vraiment posé : chaque « active » mène au dossier de sa version : l'empreinte, puis les langues gardées."""
    liens = [l for genre in ("app", "runtime") for l in (racine / genre).glob("*/x86_64/*/active")]
    return {str(l.parent.relative_to(racine)): os.readlink(l) for l in liens}


def ordres(verrou):
    """Installe ce qui manque, puis ramène chaque morceau à la version du verrou, s'il y en a un."""
    ecartes = " ".join(shlex.quote(e) for e in ECARTES)
    suite = [
        "dnf -y --disablerepo='*' --setopt=install_weak_deps=False install --allowerasing /systeme/*.rpm /identite/*.rpm > /dev/null",
        "flatpak config --system --set languages 'fr;en'",
        f"for e in {ecartes}; do flatpak mask --system \"$e\"; done",
        f"flatpak install --system --noninteractive --assumeyes flathub {' '.join(demandees())}",
    ]
    for reference, version in sorted(verrou.items()):
        suite.append(f"[ \"$(readlink /var/lib/flatpak/{reference}/active)\" = {version} ] || "
                     f"flatpak update --system --noninteractive --assumeyes --commit={version[:64]} {reference}")
    suite.append(f"for e in {ecartes}; do flatpak mask --system --remove \"$e\"; done")
    # Une version remplacée ne prend pas de place, et rien d'abîmé ne part sur une clé.
    suite.append("flatpak repair --system")
    return "\n".join(suite)


def poser(verrou):
    construire_identite("2000.01.0")
    shutil.rmtree(DOSSIER, ignore_errors=True)
    DOSSIER.mkdir(parents=True)
    montages = {RPMS / "systeme": "/systeme:ro", IDENTITE: "/identite:ro", DOSSIER: "/var/lib/flatpak",
                VERROUS / "flathub.flatpakrepo": "/usr/share/flatpak/remotes.d/flathub.flatpakrepo:ro"}
    options = [o for source, cible in montages.items() for o in ("-v", f"{source}:{cible}")]
    # Flatpak enferme ses propres outils : il lui faut le droit de monter, dans ce conteneur jetable.
    lancer("podman", "run", "--rm", "--privileged", *options, base(), "bash", "-euc", ordres(verrou))
    versions = posees(DOSSIER)
    controler(versions)
    return versions


def verrouiller():
    versions = poser({})
    corps = "".join(f"{v}  {r}\n" for r, v in sorted(versions.items()))
    VERROU.write_text(f"# Écrit par outils/applications_cle.py verrouiller. Ne pas éditer.\n{corps}", encoding="utf-8")
    lire(VERROU.read_text(encoding="utf-8"))
    print(f"{len(versions)} morceaux verrouillés")


def telecharger():
    verrou = lire(VERROU.read_text(encoding="utf-8"))
    versions = poser(verrou)
    if ecarts := sorted(versions.items() ^ verrou.items()):
        raise Echec("Flathub ne donne plus le verrou. Lancer verrouiller :\n" + "\n".join(f"{r} {v}" for r, v in ecarts))
    print(f"{len(versions)} morceaux conformes au verrou")


if __name__ == "__main__":
    COMMANDES = {"verrouiller": verrouiller, "telecharger": telecharger}
    if len(sys.argv) != 2 or sys.argv[1] not in COMMANDES:
        sys.exit(__doc__)
    os.umask(0o022)
    try:
        COMMANDES[sys.argv[1]]()
    except (Echec, subprocess.CalledProcessError) as e:
        sys.exit(f"ÉCHEC {e}")
