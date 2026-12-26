# Risques

Statut : Proposée. Relu à la fin de chaque lot.

| Risque | Signe avant-coureur | Réponse |
|---|---|---|
| Du code que personne ne comprend | le fondateur ne sait pas expliquer un module | plafond de lignes, revue humaine, réécriture ou retrait |
| Perte de données chez quelqu'un | une exception demandée aux tests de panne | aucune exception (VER-001) |
| Fondateur seul, épuisement | revues en retard, versions sautées | deuxième mainteneur avant la bêta publique |
| Trop de choses | une fonction entre, rien ne sort | [règle d'entrée](../00-produit/perimetre.md) |
| COSMIC change ou s'arrête | contrat cassé deux fois de suite | version figée, contribution amont, repli ADR-003 |
| Accessibilité insuffisante | F3 partielle « pour l'instant » | changer de socle tôt |
| Fedora avance trop vite | migration annuelle repoussée | migration planifiée huit semaines après chaque version |
| Interface sans caractère | épreuve « Logo masqué » ratée | direction artistique humaine, pas plus de règles |
| Anglais approximatif | textes livrés sans relecture | la version attend la relecture |
| Clé volée ou perdue | une seule copie | [Publication](../02-securite/publication.md) |
| Dépendance à une seule IA | impossible de continuer sans elle | specs et tests lisibles par tous |
| Annonce trop tôt | captures partagées avant le lot 1 | montrer une preuve, pas une maquette |

## Les questions qui dérangent

**Pourquoi pas simplement Fedora COSMIC ?** Si le Fil, le Témoin et les Échéances n'apportent rien aux vingt pilotes, il n'y a pas de bonne réponse, et ABIB doit devenir un ensemble de composants pour les distributions existantes. C'est une issue honorable, prévue par ARC-005.

**Souverain, avec une base américaine ?** ABIB dépend de Fedora, de COSMIC et de Flathub. La souveraineté visée est pratique : sources disponibles, reconstruction par un tiers, aucun service obligatoire, clés détenues par le projet. Elle n'est pas une indépendance totale, et la communication ne doit pas le laisser croire.
