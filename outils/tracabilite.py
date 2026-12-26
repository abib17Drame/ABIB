#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Relie exigences, scénarios, tests et commits (TST-001).

Échoue si un test ou un commit cite un identifiant inconnu, ou si une spec
« Implémentée » garde un scénario sans test.
"""
import re
import subprocess
import sys
from pathlib import Path

RACINE = Path(__file__).resolve().parent.parent
DEFINITION = re.compile(r"^(?:- \*\*|#{3} |\| \*\*)([A-Z][A-Z0-9]{2}-(?:S\d+|\d{3}))\b", re.M)
FONCTION = re.compile(r"\b(?:fn|def)\s+(?:test_)?([a-z][a-z0-9]{2})_(s\d+|\d{3})_\w+")
CITE = re.compile(r"\b([A-Z][A-Z0-9]{2}-(?:S\d+|\d{3}))\b")
PAS_DES_EXIGENCES = ("ADR", "UTF", "XXX")


def definitions(specs):
    """{identifiant: (fichier, statut)}"""
    connus = {}
    for f in sorted(specs.rglob("*.md")):
        texte = f.read_text(encoding="utf-8")
        statut = re.search(r"^Statut : (\w+)", texte, re.M)
        for i in DEFINITION.findall(re.sub(r"```.*?```", "", texte, flags=re.S)):
            connus[i] = (f.name, statut[1] if statut else "?")
    return connus


def tests(racine):
    """{identifiant: [fichier:ligne]}"""
    trouves = {}
    for motif in ("bibliotheques/**/*.rs", "composants/**/*.rs", "essais/**/*.rs", "essais/**/*.py", "outils/essais/*.py"):
        for f in racine.glob(motif):
            texte = f.read_text(encoding="utf-8")
            for m in FONCTION.finditer(texte):
                ligne = texte.count("\n", 0, m.start()) + 1
                trouves.setdefault(f"{m[1]}-{m[2]}".upper(), []).append(f"{f.relative_to(racine)}:{ligne}")
    return trouves


def verdict(connus, testes, cites):
    erreurs = [f"{lieux[0]} : {i} n'existe dans aucune spec" for i, lieux in sorted(testes.items()) if i not in connus]
    erreurs += [f"commit {c} : {i} n'existe dans aucune spec" for c, i in cites if i not in connus and not i.startswith(PAS_DES_EXIGENCES)]
    erreurs += [f"{f} est Implémentée mais {i} n'a pas de test" for i, (f, statut) in sorted(connus.items())
                if statut == "Implémentée" and "-S" in i and i not in testes]
    return erreurs


def commits():
    sortie = subprocess.run(["git", "-C", str(RACINE), "log", "--format=%h%x09%s"], check=True, capture_output=True, text=True).stdout
    return [(l.split("\t")[0], i) for l in sortie.splitlines() for i in CITE.findall(l)]


def main():
    connus, testes, cites = definitions(RACINE / "specs"), tests(RACINE), commits()
    for i in sorted(testes):
        print(f"{i:9} {connus.get(i, ('?',))[0]:28} {', '.join(testes[i])}")
    erreurs = verdict(connus, testes, cites)
    for e in erreurs:
        print("ERREUR", e)
    scenarios = [i for i in connus if "-S" in i]
    print(f"{sum(i in testes for i in scenarios)} scénarios testés sur {len(scenarios)}, {len(erreurs)} erreur(s)")
    return 1 if erreurs else 0


if __name__ == "__main__":
    sys.exit(main())
