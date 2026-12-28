#!/usr/bin/python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Les applications du bureau portent leur nom d'usage et l'icône d'ABIB.

COSMIC est une marque de System76 : l'interface n'en porte pas le nom (specs/06-projet/licences-droit.md). Les
auteurs et leurs licences restent dans l'inventaire et dans /usr/share/licenses.
"""
import re
import sys
from pathlib import Path

import ranger

DOSSIER = Path("/usr/share/applications")
ICONE = "io.github.abib17drame.Abib."
# Fichier : anglais, français, ce que cela fait dans les deux langues, icône.
APPLICATIONS = {
    "com.system76.CosmicFiles": ("Files", "Fichiers", "Browse folders and documents", "Parcourir les dossiers et les documents", "Fichiers"),
    "com.system76.CosmicTerm": ("Terminal", "Terminal", "Type commands", "Taper des commandes", "Terminal"),
    "com.system76.CosmicStore": ("Applications", "Applications", "Find, install and remove applications", "Trouver, installer et retirer des applications", "Applications"),
    "com.system76.CosmicEdit": ("Text", "Texte", "Write plain text", "Écrire du texte simple", "Texte"),
    "com.system76.CosmicScreenshot": ("Screenshot", "Capture", "Take a picture of the screen", "Prendre une image de l'écran", None),
    # Les deux boutons de la barre de secours lisent leur nom ici, et l'amont ne l'a pas en français (SES-002).
    "com.system76.CosmicWorkspaces": ("Workspaces", "Espaces", "See every workspace", "Voir tous les espaces", None),
    "com.system76.CosmicAppLibrary": ("Applications", "Applications", "See every application", "Voir toutes les applications", None),
}

# Nos Réglages l'ouvrent page par page. Deux applications du même nom perdraient la personne.
CACHEES = ("com.system76.CosmicSettings",)


def couper(texte):
    """Avant l'entrée principale, son contenu, puis les groupes suivants."""
    tete, apres = re.split(r"(?m)^\[Desktop Entry\][^\n]*\n", texte, maxsplit=1)
    groupe = re.search(r"(?m)^\[", apres)
    return (tete, apres[:groupe.start()], apres[groupe.start():]) if groupe else (tete, apres, "")


def habiller(texte, en, fr, dit_en, dit_fr, icone):
    """Remplace nom, description et icône de l'entrée principale. Les actions et le reste ne changent pas."""
    tete, principale, suite = couper(texte)
    refait = "Name|GenericName|Comment" + ("|Icon" if icone else "")
    garde = [ligne for ligne in principale.splitlines() if not re.match(rf"({refait})(\[[^]]*\])?\s*=", ligne)]
    neuf = [f"Name={en}", f"Name[fr]={fr}", f"Comment={dit_en}", f"Comment[fr]={dit_fr}"]
    if icone:
        neuf.append(f"Icon={ICONE}{icone}")
    return tete + "\n".join(["[Desktop Entry]", *neuf, *garde]).rstrip() + "\n" + (f"\n{suite}" if suite else "")


def visibles_nommees(dossier):
    """Les applications encore montrées à la personne sous le nom de COSMIC."""
    restes = []
    for fichier in sorted(dossier.glob("*.desktop")):
        _, principale, suite = couper(fichier.read_text(encoding="utf-8"))
        if not re.search(r"(?mi)^(NoDisplay|Hidden)\s*=\s*true", principale) and re.search(r"(?mi)^(Name|GenericName|Comment)(\[(fr|en)[^]]*\])?\s*=.*cosmic", principale + suite):
            restes.append(fichier.name)
    return restes


def presenter(texte, en, fr, dit_en, dit_fr, _icone):
    """La fiche que montre la page des applications. L'auteur, la licence et les liens ne changent pas."""
    texte = re.sub(r"(?s)[ \t]*<(name|summary|description)( [^>]*)?>.*?</\1>\n?", "", texte)
    neuf = (f"  <name>{en}</name>\n  <name xml:lang=\"fr\">{fr}</name>\n  <summary>{dit_en}</summary>\n"
            f"  <summary xml:lang=\"fr\">{dit_fr}</summary>\n")
    return re.sub(r"(</id>\n)", lambda t: t[1] + neuf, texte, count=1)


def main(dossier=DOSSIER):
    fiches = dossier.parent / "metainfo"
    for nom, valeurs in APPLICATIONS.items():
        fichier = dossier / f"{nom}.desktop"
        if fichier.exists():
            ranger.poser(fichier, habiller(fichier.read_text(encoding="utf-8"), *valeurs))
        for fiche in fiches.glob(f"{nom}.*.xml"):
            ranger.poser(fiche, presenter(fiche.read_text(encoding="utf-8"), *valeurs))
    for nom in CACHEES:
        fichier = dossier / f"{nom}.desktop"
        if fichier.exists():
            texte = re.sub(r"(?m)^NoDisplay\s*=.*\n", "", fichier.read_text(encoding="utf-8"))
            ranger.poser(fichier, texte.replace("[Desktop Entry]\n", "[Desktop Entry]\nNoDisplay=true\n", 1))
    if restes := visibles_nommees(dossier):
        sys.exit(f"applications encore nommées COSMIC : {', '.join(restes)}")


if __name__ == "__main__":
    main()
