---
name: converge
description: Vérifie qu'une fonction ABIB respecte sa spec, avec traçabilité et relecteur indépendant. À lancer quand toutes les tâches du plan sont cochées.
argument-hint: '[code de la spec]'
---
# /converge : $ARGUMENTS

1. `python3 tools/spec_check.py`, `just trace`, `just controler`. Un échec se corrige avant la suite.
2. Lance `relecteur` avec la base git et le chemin de la spec. Rien d'autre.
3. Pour `abib-temoind`, `abib-majd` ou un contenu externe, demande aussi l'avis d'une seconde IA et la relecture humaine.
4. Écart bloquant : ajoute une tâche au plan, `/tdd-task`, puis recommence. Deux passages au plus.
5. Au troisième, présente les écarts au fondateur, qui tranche.

Convergé : propose le statut `Implémentée`. Ne publie rien.
