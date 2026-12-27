#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Contrôle les dépendances Rust (PUB-009, ADR-059).

    dependances.py            failles, licences, crates retirées, sources, éditeurs. Demande cargo-deny.
    dependances.py editeurs   les éditeurs seulement, sans réseau
    dependances.py ecrire     demande à crates.io qui a publié ce qui manque, puis réécrit le verrou

Une version publiée par quelqu'un d'autre que la précédente est marquée « à relire ». Le contrôle échoue tant
qu'une personne n'a pas regardé puis retiré la marque.
"""
import json
import subprocess
import sys
import time
import tomllib
import urllib.request
from pathlib import Path

RACINE = Path(__file__).resolve().parent.parent
VERROU = RACINE / "image/verrous/editeurs.txt"
# Ce qui part dans l'image. L'épreuve essais/epreuves/f5 n'est pas livrée.
ATELIERS = (RACINE, RACINE / "composants/abib-barre")
CRATES_IO = "registry+https://github.com/rust-lang/crates.io-index"
ENTETE = "# Écrit par outils/dependances.py ecrire : crate, version, qui l'a publiée. Seule la marque « à relire » s'édite.\n"
MARQUE = "  # à relire, avant : "


def paquets():
    trouves = set()
    for atelier in ATELIERS:
        for p in tomllib.loads((atelier / "Cargo.lock").read_text(encoding="utf-8"))["package"]:
            if p.get("source") == CRATES_IO:
                trouves.add((p["name"], p["version"]))
    return trouves


def lire(texte):
    """Rend {(crate, version): (éditeur, marque)}."""
    verrou = {}
    for ligne in texte.splitlines():
        if ligne and not ligne.startswith("#"):
            utile, _, avant = ligne.partition(MARQUE)
            nom, version, editeur = utile.split()
            verrou[nom, version] = (editeur, avant)
    return verrou


def ecrire(verrou):
    lignes = [f"{n} {v} {e}{MARQUE + avant if avant else ''}\n" for (n, v), (e, avant) in sorted(verrou.items())]
    return ENTETE + "".join(lignes)


def constats(voulus, verrou):
    for nom, version in sorted(voulus - verrou.keys()):
        yield f"éditeur inconnu : {nom} {version}. Lance outils/dependances.py ecrire"
    for nom, version in sorted(verrou.keys() - voulus):
        yield f"crate absente des verrous : {nom} {version}. Lance outils/dependances.py ecrire"
    for (nom, version), (editeur, avant) in sorted(verrou.items()):
        if avant:
            yield f"nouvel éditeur : {nom} {version} vient de {editeur}, avant de {avant}. Regarde le code, puis retire la marque"


def editeur(nom, version):
    demande = urllib.request.Request(f"https://crates.io/api/v1/crates/{nom}/{version}", headers={"User-Agent": "abib-dependances"})
    with urllib.request.urlopen(demande, timeout=30) as reponse:
        dit = json.load(reponse)["version"]
    if dit.get("published_by"):
        return dit["published_by"]["login"]
    confiance = dit.get("trustpub_data") or {}
    # Publiée par une construction : le dépôt répond d'elle.
    return f"{confiance.get('provider', 'inconnu')}:{confiance.get('repository', '-')}"


def completer(voulus, verrou, demander):
    """Garde ce qui sert, demande ce qui manque. Un premier verrou n'a rien à comparer."""
    neuf = {cle: verrou[cle] for cle in voulus & verrou.keys()}
    for nom, version in sorted(voulus - verrou.keys()):
        qui = demander(nom, version)
        # Un éditeur encore à relire n'est pas connu : monter la crate une seconde fois ne vaut pas une relecture.
        passes = [(e, avant) for (n, _), (e, avant) in verrou.items() if n == nom]
        connus = sorted({c for e, avant in passes for c in (avant.split(", ") if avant else [e])})
        neuf[nom, version] = (qui, "" if not connus or qui in connus else ", ".join(connus))
    return neuf


def poliment(nom, version):
    # crates.io demande une question par seconde au plus.
    time.sleep(1)
    return editeur(nom, version)


def cargo_deny():
    codes = [subprocess.run(
        ["cargo", "deny", "--locked", "--manifest-path", str(a / "Cargo.toml"), "--config", str(RACINE / "deny.toml"), "check"],
        check=False).returncode for a in ATELIERS]
    return any(codes)


def main():
    ordre = sys.argv[1] if len(sys.argv) > 1 else "tout"
    verrou = lire(VERROU.read_text(encoding="utf-8")) if VERROU.exists() else {}
    if ordre == "ecrire":
        verrou = completer(paquets(), verrou, poliment)
        VERROU.write_text(ecrire(verrou), encoding="utf-8")
    vus = list(constats(paquets(), verrou))
    print("\n".join(vus) or f"{len(verrou)} crates, aucun nouvel éditeur")
    if (ordre == "tout" and cargo_deny()) or vus:
        sys.exit(1)


if __name__ == "__main__":
    main()
