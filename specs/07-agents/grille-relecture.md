# Grille de relecture

## Bloquants

1. Un scénario de la tâche n'a pas de test, ou son test ne prouve pas le scénario.
2. Une exigence de la spec n'est pas respectée.
3. Un risque de perte de données : écriture non atomique, suppression sans point, migration sans retour.
4. Une frontière franchie : privilège, donnée d'un autre composant, contenu externe vers action.
5. Une erreur tue, masquée ou affichée sans action.
6. Un article de la constitution violé.
7. Un fichier protégé ou hors périmètre modifié.
8. Un défaut avéré, avec sa reproduction.

## Non signalé

Style, nommage, refactoring souhaitable, préférence. Un relecteur trop zélé charge le code d'abstractions.

## Preuve

Chaque constat cite un fichier et une ligne, ou une commande et sa sortie. Un doute va dans « À vérifier par un humain ».

## Verdict

`Convergé` ou `N écarts bloquants`. Rien entre les deux.

## Grille d'écran

Bloquants : signe coloré sans sens défini ; bleu sans envoi ni captation ; deux actions principales ; état manquant ; clavier incomplet ; texte tronqué ; information perdue à 1366 × 768 ; phrase contraire aux règles d'écriture ; structure que l'on retrouverait à l'identique dans n'importe quel produit, avec les éléments précis qui le montrent.

Question finale, à laquelle répondre en une phrase : **qu'est-ce qui, dans cet écran, ne pouvait venir que d'ABIB ?** Pour un écran courant, « rien, et c'est voulu, parce que… » est une réponse valable.
