# SPDX-License-Identifier: GPL-3.0-or-later
"""Retire le nom de COSMIC des textes que les applications montrent (ADR-087, specs/06-projet/licences-droit.md).

Les textes Fluent sont rangés en clair dans chaque programme. Une phrase est remplacée par une phrase de même longueur,
complétée d'espaces que Fluent ôte en fin de ligne. Aucune instruction du programme n'est touchée."""
import os
import re
import shutil
import sys
from pathlib import Path

MARQUE = re.compile(rb"COSMIC|Cosmic")
MESSAGE = re.compile(r"(\.?[a-z][a-zA-Z0-9_-]* = )(.+)$")
# Là où ôter le mot ne suffit pas.
PHRASES = (
    ("À propos de terminal COSMIC", "À propos du Terminal"),
    ("Applis faites pour COSMIC", "Applis du bureau"),
    ("Made for COSMIC", "Desktop apps"),
    ("Les applications non-COSMIC", "Les autres applications"),
    ("Non-COSMIC apps", "Other apps"),
    (" pour le bureau COSMIC", ""),
    (" for the COSMIC desktop", ""),
    ("COSMIC;", ""),
)
# Une version où leurs textes ne se trouvent plus ne doit pas passer sans être vue.
ATTENDUS = ("cosmic-files", "cosmic-term")


def sans_marque(phrase):
    for avant, apres in PHRASES:
        phrase = phrase.replace(avant, apres)
    return re.sub(r"(?<![\w-]) (?:COSMIC|Cosmic)\b(?!-)|\b(?:COSMIC|Cosmic) |(?<=\w) (?:COSMIC|Cosmic)\b(?!-)", "", phrase)


def nettoyer(octets):
    """Le même programme, de la même taille, et combien de phrases ont changé."""
    neuf, faits = bytearray(octets), 0
    for trouve in MARQUE.finditer(octets):
        debut = max(octets.rfind(b"\n", 0, trouve.start()), octets.rfind(b"\0", 0, trouve.start())) + 1
        fin = octets.find(b"\n", trouve.end())
        if fin < 0 or fin - debut > 1000:
            continue
        try:
            ligne = octets[debut:fin].decode("utf-8")
        except UnicodeDecodeError:
            continue
        message = MESSAGE.search(ligne)
        if not message:
            continue
        voulu = (ligne[: message.start(2)] + sans_marque(message[2])).encode()
        if len(voulu) > fin - debut or voulu == octets[debut:fin] or neuf[debut:fin] != octets[debut:fin]:
            continue
        neuf[debut:fin] = voulu.ljust(fin - debut)
        faits += 1
    return bytes(neuf), faits


def main(racine=Path("/usr")):
    for chemin in sorted([*racine.glob("bin/cosmic-*"), *racine.glob("libexec/xdg-desktop-portal-cosmic")]):
        octets = b"" if chemin.is_symlink() else chemin.read_bytes()
        neuf, faits = nettoyer(octets) if octets.startswith(b"\x7fELF") else (octets, 0)
        if faits:
            # À côté, puis à la place : un fichier partagé par un lien garde son contenu.
            provisoire = chemin.with_name(f".{chemin.name}.abib")
            shutil.copy2(chemin, provisoire)
            provisoire.write_bytes(neuf)
            os.replace(provisoire, chemin)
            print(f"{chemin.name} : {faits} phrases sans la marque")
        elif chemin.name in ATTENDUS:
            sys.exit(f"{chemin.name} : ses textes ne se trouvent plus")


if __name__ == "__main__":
    main()
