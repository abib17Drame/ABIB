#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Compile les composants d'ABIB et les pose dans sortie/composants, où image.py les prend.

    composants.py            tous
    composants.py services   sans l'interface, plus longue à compiler
"""
import shutil
import subprocess
import sys
from pathlib import Path

RACINE = Path(__file__).resolve().parent.parent
SORTIE = RACINE / "sortie" / "composants"
# L'espace de travail de l'interface vit dans le dossier de la Barre.
INTERFACE = "abib-barre"
FENETRES = ("abib-fond", "abib-reglages")


def compiler(dossier):
    subprocess.run(["cargo", "build", "--workspace", "--release", "--locked"], cwd=dossier, check=True)


def main(args):
    services = sorted(p.parent.name for p in RACINE.glob("composants/*/Cargo.toml") if p.parent.name not in (INTERFACE, *FENETRES))
    compiler(RACINE)
    poser = [(RACINE, nom) for nom in services]
    if args != ["services"]:
        compiler(RACINE / "composants" / INTERFACE)
        poser += [(RACINE / "composants" / INTERFACE, nom) for nom in (INTERFACE, *FENETRES)]
    shutil.rmtree(SORTIE, ignore_errors=True)
    SORTIE.mkdir(parents=True)
    for dossier, nom in poser:
        shutil.copy2(dossier / "target/release" / nom, SORTIE / nom)
        print(f"{nom} : {(SORTIE / nom).stat().st_size / 1e6:.1f} Mo")


if __name__ == "__main__":
    main(sys.argv[1:])
