#!/usr/bin/python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""D'où vient cette image : révision des sources, base et verrous (PUB-007). Aucune heure : deux constructions égales.

La forme suit le prédicat de provenance SLSA 1.0. Elle n'est pas signée à part : la signature de l'image la couvre.
"""
import hashlib
import json
import os
import re
import sys
from pathlib import Path

import ranger

DEPOT = "https://github.com/abib17Drame/ABIB"
FICHES = Path("/etapes/verrous")
SORTIE = Path("/usr/share/abib/provenance.json")


def decrire(version, revision, base, fiches):
    if not re.fullmatch(r"[0-9a-f]{40}", revision):
        raise SystemExit(f"révision des sources inconnue : {revision!r}")
    nom, empreinte = re.fullmatch(r"(.+)@sha256:([0-9a-f]{64})", base).groups()
    verrous = [{"name": f.name, "digest": {"sha256": hashlib.sha256(f.read_bytes()).hexdigest()}} for f in sorted(fiches.iterdir())]
    if not verrous:
        raise SystemExit("aucun verrou à décrire")
    return {
        "predicateType": "https://slsa.dev/provenance/v1",
        "predicate": {
            "buildDefinition": {
                "buildType": f"{DEPOT}/blob/{revision}/outils/image.py",
                "externalParameters": {"version": version},
                "resolvedDependencies": [
                    {"uri": f"git+{DEPOT}@{revision}", "digest": {"gitCommit": revision}},
                    {"uri": f"docker://{nom}", "digest": {"sha256": empreinte}}, *verrous],
            },
            "runDetails": {"builder": {"id": f"{DEPOT}/actions"}},
        },
    }


if __name__ == "__main__":
    fiche = decrire(os.environ["ABIB_VERSION"], os.environ["ABIB_REVISION"], os.environ["BASE"], FICHES)
    ranger.poser(SORTIE, json.dumps(fiche, ensure_ascii=False, indent=1) + "\n")
    sys.exit(0)
