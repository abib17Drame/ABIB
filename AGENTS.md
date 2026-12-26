# Instructions pour les agents

Tu travailles sur ABIB, un système d'exploitation de bureau. Une erreur peut effacer les documents de quelqu'un. Lis ce fichier en entier, puis [la constitution](specs/constitution.md).

Tu découvres le projet ? Commence par [REPRISE.md](REPRISE.md) : l'état, les tâches dans l'ordre, et comment essayer.

## Avant d'écrire du code

1. Identifie l'exigence (par exemple `MAJ-004`) et son scénario (`MAJ-S2`). Sans identifiant, il n'y a pas de tâche.
2. Lis la spec concernée et les fichiers qu'elle cite. Ne charge pas toutes les specs.
3. Vérifie que la spec a le statut `Validée`. Si elle est `Proposée`, arrête-toi et demande.
4. Si deux documents se contredisent, l'ordre est : constitution, décisions (ADR), spec de fonction, design. Signale la contradiction, ne choisis pas en silence.

## Pendant

- Un test qui échoue pour la bonne raison, puis le code minimal, puis le nettoyage.
- Une tâche, un commit : `feat(maj): T03 refuse une image non signée (MAJ-S2)`.
- Aucune dépendance nouvelle sans ADR.
- Aucune couleur, taille, durée ou chaîne visible écrite en dur. Tout passe par les [jetons](specs/03-design/jetons.md) et les fichiers Fluent.
- Pour un écran, suis la procédure `/ecran`. La première version ne se livre jamais.
- Après deux échecs sur la même tâche, arrête-toi et explique ce que tu as observé.

## Interdits

- Modifier une spec, un test d'acceptation ou une image de référence pour faire passer ton code.
- Contourner un hook, un lint ou une signature (`--no-verify`, `#[allow]` sans justification, politique `insecureAcceptAnything`).
- Lancer sur une machine réelle une commande qui partitionne, formate ou efface. Ces commandes vivent dans une machine virtuelle jetable.
- Lire ou écrire une clé de publication.
- Annoncer « les tests passent » sans avoir lancé la commande et lu sa sortie.
- Inventer un chiffre, une API ou une citation. Écris « non vérifié » et dis comment vérifier.

## Pour finir

Relis ton diff. Lance les vérifications de la [stratégie de test](specs/05-qualite/tests.md). Demande la revue au sous-agent `relecteur` en lui donnant seulement la base git et le chemin de la spec, jamais ton résumé.

## Niveau attendu

Tu n'es pas là pour produire la réponse moyenne. Connais l'état de l'art du sujet, lis la documentation primaire, cherche le cas qui casse. Si ta solution ressemble à ce que n'importe quel modèle aurait écrit sans lire ces specs, elle n'est pas finie.
