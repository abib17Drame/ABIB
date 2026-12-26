#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Contrôle les specs : liens, identifiants uniques, vérifications rattachées, références connues."""
import re
import sys
from pathlib import Path

RACINE = Path(__file__).resolve().parent.parent
EXIGENCE = re.compile(r"^- \*\*([A-Z0-9]{3}-\d{3})\*\* : (.+)$", re.M)
SCENARIO = re.compile(r"^#{3} ([A-Z0-9]{3}-S\d+) : ", re.M)
LIEN = re.compile(r"\[[^\]]+\]\(([^)\s]+)\)")
CITATION = re.compile(r"\b([A-Z][A-Z0-9]{2}-(?:\d{3}|S\d+))\b")
AUTRES = {"mesure", "lint", "revue"}


def sans_code(texte):
    texte = re.sub(r"```.*?```", "", texte, flags=re.S)
    return re.sub(r"`[^`\n]*`", "", texte)


def main():
    fichiers = [RACINE / n for n in ("README.md", "AGENTS.md", "CLAUDE.md")]
    fichiers += sorted((RACINE / "specs").rglob("*.md"))
    erreurs, connus, citations = [], {}, []
    n_exigences = n_scenarios = n_liens = 0

    for f in fichiers:
        nom, texte = f.relative_to(RACINE), sans_code(f.read_text(encoding="utf-8"))
        scenarios = SCENARIO.findall(texte)
        lignes = EXIGENCE.findall(texte)
        budgets = re.findall(r"^\| \*\*(BUD-\d{3})\*\*", texte, re.M)
        for i in scenarios + [e[0] for e in lignes] + budgets:
            if i in connus:
                erreurs.append(f"{nom} : {i} existe déjà dans {connus[i]}")
            connus[i] = nom
        utilises = set()
        for ident, corps in lignes:
            morceaux = corps.rsplit("→ ", 1)
            if len(morceaux) != 2:
                erreurs.append(f"{nom} : {ident} sans vérification")
                continue
            for v in (x.strip(" .") for x in morceaux[1].split(",")):
                complet = f"{ident[:3]}-{v}"
                if v in AUTRES:
                    continue
                if complet in scenarios:
                    utilises.add(complet)
                else:
                    erreurs.append(f"{nom} : {ident} cite {v}, introuvable")
        erreurs += [f"{nom} : {s} n'est rattaché à aucune exigence" for s in scenarios if s not in utilises]
        for cible in LIEN.findall(texte):
            if cible.startswith(("http", "#", "mailto:")):
                continue
            n_liens += 1
            if not (f.parent / cible.split("#")[0]).exists():
                erreurs.append(f"{nom} : lien mort {cible}")
        if "04-fonctions" in str(nom) and "Statut : " not in texte:
            erreurs.append(f"{nom} : statut absent")
        citations += [(nom, c) for c in CITATION.findall(texte) if not c.startswith(("ADR", "XXX", "UTF"))]
        n_exigences += len(lignes)
        n_scenarios += len(scenarios)

    erreurs += [f"{n} : référence inconnue {c}" for n, c in citations if c not in connus]
    for e in sorted(set(erreurs)):
        print("ERREUR", e)
    print(f"{len(fichiers)} fichiers, {n_exigences} exigences, {n_scenarios} scénarios, {n_liens} liens, {len(set(erreurs))} erreur(s)")
    return 1 if erreurs else 0


if __name__ == "__main__":
    sys.exit(main())
