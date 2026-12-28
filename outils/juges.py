# SPDX-License-Identifier: GPL-3.0-or-later
"""Ce qui décide si une épreuve est tenue. À part des machines : chaque juge se casse exprès dans `outils/essais/test_juges.py`."""
import hashlib
import json
import re
from pathlib import Path

# Ce que répond l'outil d'image, en anglais quelle que soit la langue. Une panne de réseau n'y est pas.
REFUS = {"image non signée": "A signature was required, but no signature exists",
         "clé étrangère": "cryptographic signature verification failed"}
# Une couleur qu'aucun écran d'ABIB n'emploie.
TEMOIN = (255, 0, 255)


def refuse(nom, code, sortie, avant, apres):
    """MAJ-S2 : dit pourquoi ce n'est pas un refus de signature. `avant`, `apres` : la version prête à démarrer."""
    if code == 0:
        return "l'image a été acceptée"
    if REFUS[nom] not in sortie:
        return "refusée pour une autre raison : l'essai ne prouve rien"
    return "" if avant == apres else f"une version a été préparée : {apres}"


def prete(etat):
    """La version qui démarrera ensuite, d'après `bootc status --format=json`. Un état illisible arrête l'épreuve."""
    suite = json.loads(etat)["status"]["staged"]
    return suite and suite["image"]["imageDigest"]


def sommes(sortie):
    """{nom: empreinte} d'une sortie de `sha256sum`. Une ligne d'un autre genre est une panne, pas un fichier de moins."""
    lues = {}
    for ligne in sortie.splitlines():
        trouve = re.fullmatch(r"([0-9a-f]{64}) [ *](.+)", ligne)
        if not trouve:
            raise ValueError(f"empreinte illisible : {ligne[:200]}")
        lues[trouve[2]] = trouve[1]
    return lues


def ecarts(attendus, trouves):
    """Ce qui manque, ce qui a changé, ce qui est en trop. `attendus` est gardé hors de la machine éprouvée."""
    return ([f"manque {n}" for n in sorted(attendus.keys() - trouves.keys())]
            + [f"en trop {n}" for n in sorted(trouves.keys() - attendus.keys())]
            + [f"changé {n}" for n in sorted(attendus.keys() & trouves.keys()) if attendus[n] != trouves[n]])


def dossier(racine):
    """{chemin: empreinte} de chaque fichier, relu sur le disque."""
    return {str(p.relative_to(racine)): hashlib.sha256(p.read_bytes()).hexdigest() for p in sorted(Path(racine).rglob("*")) if p.is_file()}


def acces_refuse(code, sortie):
    """Un fichier absent ne prouve pas qu'il est protégé. `sortie` vient d'une commande lancée en anglais (LC_ALL=C)."""
    return code != 0 and "Permission denied" in sortie


def part_temoin(points, pas=101):
    """La part de l'écran qui montre la couleur témoin, sur un point tous les `pas`."""
    vus = [points[i:i + 3] for i in range(0, len(points) - 2, 3 * pas)]
    return sum(all(abs(a - b) < 12 for a, b in zip(p, TEMOIN, strict=True)) for p in vus) / len(vus)


def points_changes(a, b, largeur, haut, bas):
    """Le nombre exact de points différents entre deux images brutes, de la ligne `haut` à la ligne `bas`."""
    if len(a) != len(b):
        raise ValueError("deux images de tailles différentes")
    return sum(a[i:i + 3] != b[i:i + 3] for i in range(haut * largeur * 3, bas * largeur * 3, 3))
