# Icônes

Statut : Proposée. Deuxième jeu, 71 icônes. Le premier (26) est remplacé.

![Les 71 icônes, en 48 et 16 px](../../design/reference/5-icones.png)

## La règle

**Une pièce tient, une pièce bouge.** La pièce qui tient a des angles droits. La pièce qui bouge porte la courbe du logo : un demi-disque, un quart de disque ou un bout rond. Un jour les sépare. C'est ce demi-disque, répété partout, qui fait reconnaître la famille.

La pièce qui bouge porte l'état : l'anse quitte le verrou, le couvercle se soulève, la flèche sort de l'ordinateur.

Le sens passe avant la règle. Six icônes ont une seule pièce, car les couper les rendait moins claires : `ajouter`, `fermer`, `lecture`, `enregistrement`, `nuit`, et `invite`, à qui il manque la pièce fixe parce que rien n'en reste après la session. Les flèches, les ondes du Wi-Fi et la bouée de `secours` gardent aussi leur forme connue.

## Construction

- **Grille de 16.** Les bords droits sont sur des coordonnées entières, donc nets à 16 et à 32 px.
- Tailles : 16, 32 et 48. À 24, chaque icône employée est vérifiée et recalée si un bord devient flou.
- Jour de 2 entre les pièces. Formes pleines, aucun contour ajouté.
- Dessin permis de 0 à 16. L'espace autour appartient au composant.
- Classes SVG : `ancre`, `detache`, et `coupe` pour la barre oblique.
- Barre oblique réservée à ce qui est coupé ou absent : son, micro, caméra, Wi-Fi, avis, imprimante.
- La couleur est celle du texte voisin. `temoin`, `micro` et `camera` prennent `sort` pendant un envoi ou une captation.

## Tuiles et états

![Tuiles d'applications et états](../../design/reference/6-tuiles-etats.png)

La tuile d'une application ABIB est un carré encre, l'icône au centre, sur la moitié de la largeur. Application fermée : tout est zinc clair. **Application ouverte : la pièce qui bouge devient soufre.** La couleur reste une information, même dans une grille d'applications. Le Témoin passe au bleu pendant un envoi.

Les applications des autres gardent leur icône, sans masque imposé.

| Icône | Changement d'état | Durée |
|---|---|---|
| `verrou` vers `ouvert` | l'anse monte puis se décale à droite | 160 ms |
| `corbeille` | le couvercle se soulève de 12° au survol d'un dépôt | 90 ms |
| `temoin` | la flèche monte de 2, revient deux secondes après la fin | 90 puis 160 ms |
| `avis` | le battant se décale de 2 et revient, une fois | 160 ms |
| `version` | la nouvelle image glisse sur l'ancienne | 220 ms |
| `son`, `micro`, `camera` coupés | la barre apparaît, sans délai : une coupure doit se voir tout de suite | 0 |

## Exigences

- **ICO-001** : chaque icône DOIT contenir une pièce `ancre` et une pièce `detache`, sauf les six nommées plus haut. → lint
- **ICO-002** : un fichier d'icône NE DOIT contenir ni contour visible, ni dégradé, ni couleur. → lint
- **ICO-003** : une icône DOIT être accompagnée d'un mot, sauf fermer, rechercher, retour, lecture, pause et volume. Le lecteur d'écran lit toujours un nom. → lint
- **ICO-004** : à 16 px, 8 personnes sur 10 DOIVENT donner le sens de chaque icône employée sans mot, et distinguer les autres entre elles. → mesure
- **ICO-005** : aucune icône d'un autre jeu NE DOIT être mêlée à celles-ci dans une surface ABIB. → revue
- **ICO-006** : aucun dessin NE DOIT sortir du cadre de 16. → lint

## Ce qui a été essayé

Trois passages à l'aveugle : Codex reçoit la planche mélangée, sans aucun nom, et dit ce qu'il voit.

| Passage | Reconnues, environ | Appris |
|---|---|---|
| 1 | 50 sur 71 | `pause` lue « volet », `retour` lu « volume » : redessinées |
| 2 | 61 sur 71 | `heure`, `reseau`, `cable` ratées : redessinées |
| 3 | 60 sur 71 | les trois sont reconnues ; d'autres hésitations apparaissent |

Les six icônes sans mot sont reconnues aux passages 2 et 3. **C'est l'œil d'une machine, pas celui de gens** : ICO-004 reste à faire avec des personnes.

Toujours ambiguës, donc jamais sans leur mot : `langue`, `echeance`, `secours`, `capture`, `version`, `copier`, `sauvegarde`, `calendrier`, `telephone`, `impression-absente`, `wifi-coupe`.

## Refusés

Engrenage, nuage, bouclier, étincelle, baguette magique, robot, fusée, ampoule, œil et sablier : des dessins vagues, faux, ou vus partout. Bluetooth garde sa marque officielle, selon ses règles, ou s'écrit en toutes lettres.
