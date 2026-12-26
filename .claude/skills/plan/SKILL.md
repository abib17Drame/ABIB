---
name: plan
description: Transforme une spec ABIB validée en plan de six tâches au plus, avec un test par scénario.
argument-hint: '[code de la spec]'
---
# /plan : $ARGUMENTS

1. Vérifie le statut `Validée`. Sinon, arrête-toi.
2. Lis la spec, ses liens directs, `specs/01-architecture/code.md` et `contrats.md`.
3. Regarde le code existant. Réutilise avant de créer.
4. Écris `plans/<code>.md` avec le gabarit. Tâche la plus risquée en premier.
5. Aucun besoin nouveau. Un manque dans la spec retourne à `/spec-fonction`.
6. Contrôle : chaque scénario de la tranche a une tâche, chaque tâche a un scénario.

Présente le plan et attends l'accord. Prochaine étape : `/tdd-task`.
