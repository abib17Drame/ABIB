---
name: tdd-task
description: Réalise les tâches d'un plan ABIB validé, test d'abord, un commit par tâche. À lancer par l'utilisateur.
argument-hint: '[Tnn]'
---
# /tdd-task : $ARGUMENTS (vide : la prochaine tâche non cochée)

1. Lis la tâche, son scénario, les fichiers concernés.
2. Écris le test nommé d'après le scénario. Lance `just rouge <scenario>`. S'il échoue pour une autre raison, corrige le test.
3. Écris le minimum de code qui le fait passer.
4. Ajoute la panne à injecter prévue au plan.
5. Nettoie, sans élargir. Lance `just verifier`.
6. Relis le diff : une ligne inutile à la tâche s'enlève.
7. Commit `type(code): Tnn résumé (CODE-Sn)`. Coche la tâche.

Après deux échecs : arrête-toi, montre les sorties, donne ton hypothèse. Pour une interface, passe par `/ecran`. Prochaine étape quand tout est coché : `/converge`.
