# REC : recherche

Statut : Proposée · Lot 2 · Dépend de : [Contrats](../01-architecture/contrats.md)

## But
Une touche, quelques lettres, la bonne chose. Applications, fichiers, réglages, fenêtres, calculs, aide.

## Comportement
`Super` ouvre un champ près du bord bas, au-dessus de la Barre, là où est déjà le regard. Une liste unique, classée. Chaque ligne : nom, nature en toutes lettres, chemin ou valeur. Un réglage se change **dans la liste** : « luminosité 40 » puis `Entrée`. `Maj+Entrée` l'applique pour un temps. Voir l'[écran de référence](../03-design/ecrans-reference.md).

Avant toute frappe : les cinq derniers éléments utilisés, rien d'autre. Pas de suggestions, pas de salutation, pas d'actualités.

## Classement
1. Correspondance exacte du nom. 2. Début de mot. 3. Synonyme. 4. Approximation à une faute. À égalité : usage récent, puis fréquence. L'ordre ne change plus après affichage : un résultat lent s'ajoute à la suite, jamais au-dessus.

## Exigences
- **REC-001** : le champ DOIT accepter la frappe en moins de 100 ms sur la machine de référence, et les touches tapées avant l'affichage NE DOIVENT PAS être perdues. → S1
- **REC-002** : applications et réglages DOIVENT s'afficher en moins de 50 ms après chaque lettre. → mesure
- **REC-003** : un résultat déjà affiché NE DOIT PAS changer de place. → S2
- **REC-004** : aucune requête NE DOIT quitter la machine. « Chercher sur le web » est une ligne à choisir, toujours la plus éloignée du champ, avec le jeton `sort`, la flèche sortante et les mots « Sort de l'ordinateur ». → S3
- **REC-005** : l'index des fichiers DOIT couvrir noms et dossiers. Le contenu n'est indexé que sur demande, par dossier. → revue
- **REC-006** : l'indexation DOIT cesser sur batterie sous 30 % et rester sous 5 % d'un cœur en moyenne. → mesure
- **REC-007** : chaque réglage DOIT avoir au moins trois synonymes, tirés des mots entendus en test. La machine contrôle le nombre, une personne la provenance. → lint, revue
- **REC-008** : une action irréversible NE DOIT PAS être exécutable directement depuis la Recherche. → revue
- **REC-009** : accents, orthographes d'usage et lettres nationales sont gérés selon LNG-007. → revue

## Sans résultat
« Rien pour "xyz". » puis : chercher dans le contenu des fichiers, chercher une application à installer, chercher sur le web.

## Scénarios
### REC-S1 : frappe rapide
Étant donné la Recherche fermée, quand on tape `Super` puis `fire` puis `Entrée` en 300 ms, alors Firefox s'ouvre.
### REC-S2 : disque lent
Étant donné une recherche de fichiers qui répond en 800 ms, quand ses résultats arrivent, alors la première ligne est restée la même.
### REC-S3 : capture réseau
Étant donné une capture en cours, quand on tape vingt recherches, alors aucun paquet n'est émis.
