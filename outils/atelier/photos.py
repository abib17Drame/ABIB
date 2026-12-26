#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Sort les photos d'écran d'un journal d'épreuve : « PHOTO chemin », puis l'image en base64.

GitHub refuse à ce dépôt le stockage d'artefacts depuis certaines sessions : le journal porte donc les images.
"""
import base64
import re
import sys

journal, prefixe = sys.argv[1:3]
lignes = open(journal, errors="replace").read().split("\n")
for i, ligne in enumerate(lignes):
    if m := re.search(r"PHOTO sortie/\S*/(\S+)$", ligne):
        image = ""
        for suite in lignes[i + 1:]:
            if not re.fullmatch(r"[A-Za-z0-9+/=]+", suite.strip()):
                break
            image += suite.strip()
        if image:
            nom = prefixe + m[1].replace("/", "-")
            with open(nom, "wb") as f:
                f.write(base64.b64decode(image))
            print(nom)
