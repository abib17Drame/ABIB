---
name: spec-fonction
description: Rédige ou complète une spec de fonction ABIB à partir d'un besoin. À utiliser avant tout plan quand une exigence manque ou change.
argument-hint: '[code ou besoin]'
---
# /spec-fonction : $ARGUMENTS

1. Lis `specs/constitution.md`, `specs/00-produit/perimetre.md` et la spec existante si elle existe.
2. Passe la règle d'entrée du périmètre. Si une réponse est non, dis-le et arrête-toi.
3. Pose 3 questions au plus, seulement celles qui changent la spec.
4. Rédige avec le gabarit de `specs/07-agents/gabarits.md`. Aucune solution technique dans une exigence, sauf contrainte réelle.
5. Cherche ce qui casse : interruption, disque plein, absence de réseau, deux utilisateurs, clavier seul, lecteur d'écran, texte anglais.
6. Vérifie tout fait technique dans une source primaire et ajoute-la à `specs/08-references/sources.md`.
7. Lance `python3 tools/spec_check.py` jusqu'au succès.

Arrête-toi. Statut `Proposée`. Prochaine étape, après un « je valide » explicite : `/plan`.
