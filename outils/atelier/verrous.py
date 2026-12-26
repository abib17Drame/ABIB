#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Recopie dans image/verrous/ les listes du workflow `verrouiller`, après un changement de paquets.

    python3 outils/atelier/verrous.py 51951129376

Puis `git diff --stat image/verrous` : seuls les paquets voulus et leurs dépendances doivent bouger.
"""
import json
import re
import subprocess
import sys
from pathlib import Path

VERROUS = Path(__file__).resolve().parents[2] / "image/verrous"
ACTIONS = "repos/abib17drame/abib/actions"


def gh(chemin):
    return subprocess.run(["gh", "api", chemin], check=True, capture_output=True, text=True).stdout


travail = json.loads(gh(f"{ACTIONS}/runs/{sys.argv[1]}/jobs"))["jobs"][0]
if travail["conclusion"] != "success":
    sys.exit(f"verrouiller : {travail['status']}, {travail['conclusion']}")
nom, listes = None, {}
for ligne in gh(f"{ACTIONS}/jobs/{travail['id']}/logs").splitlines():
    texte = re.sub(r"^\S+Z ", "", ligne)
    if m := re.fullmatch(r"=== (\S+\.txt)", texte):
        nom = m[1]
        listes[nom] = []
    elif texte.startswith("=== fin"):
        nom = None
    elif nom:
        listes[nom].append(texte)
for nom, lignes in listes.items():
    if not (VERROUS / nom).exists() or not lignes:
        sys.exit(f"liste inattendue : {nom}, {len(lignes)} lignes")
    (VERROUS / nom).write_text("\n".join(lignes) + "\n")
    print(nom, len(lignes))
