# Mouvement et son

Statut : Proposée

## Mouvement

Un mouvement explique une relation : d'où vient cette surface, où est partie cette fenêtre, quel état a changé. Sinon, il disparaît.

| Durée | Usage | Courbe |
|---|---|---|
| 0 | frappe, sélection, défilement clavier, Recherche | aucune |
| 90 ms | survol, appui, changement de valeur | linéaire |
| 160 ms | tiroir, menu, avis | sortie douce `(0.2, 0, 0, 1)` |
| 220 ms | fenêtre qui se range ou se réduit, espace | sortie douce |

- **MOU-001** : toute animation DOIT pouvoir être interrompue et inversée depuis sa position actuelle. → revue
- **MOU-002** : une entrée au clavier NE DOIT jamais attendre une animation. → mesure
- **MOU-003** : « Réduire les mouvements » DOIT remplacer tout déplacement par un changement direct. → lint
- **MOU-004** : aucune boucle au repos. Le filet de progression s'arrête quand le travail s'arrête. → lint
- **MOU-005** : sur la machine Plancher, une animation DOIT perdre moins de 5 % de ses images, sinon elle est désactivée sur ce matériel. → mesure

### Une seule idée : le cran

Dans la vie courante, une pièce glisse le long d'un bord fixe et s'arrête net à sa place. Pas de rebond, pas de zoom, pas de fondu décoratif. La pièce fixe ne bouge jamais : c'est elle qui donne le repère. Le logo, les icônes et les surfaces bougent de la même façon.

### Séquences

Les temps partent du geste. « Sortie douce » désigne la courbe du tableau.

**Démarrage** (440 ms, une fois, muet)

| Temps | Ce qu'on voit |
|---|---|
| 0 à 200 | les trois pièces, déjà en place horizontalement, demi-disques à la même hauteur |
| 200 à 360 | celui de gauche monte de 3, celui de droite descend de 3, sortie douce |
| 360 à 440 | celui de droite devient soufre |

Ensuite, l'image est fixe. Si le démarrage dure plus de 5 s, une phrase dit ce qui se passe. Mouvements réduits : l'image finale, directement.

**Restaurer avec Le Fil** (réservé à cette action, document fermé)

| Moment | Ce qu'on voit |
|---|---|
| au geste | le bouton devient « Retour à 11:20… », sans délai. Rien d'autre ne bouge |
| au retour du service | la durée de 220 ms commence ici, jamais avant |
| 0 à 160 | une ligne « Maintenant, repris de 11:20 » glisse en tête. L'ancien « Maintenant » prend son heure et descend d'un rang |
| 160 à 220 | le soufre passe à la nouvelle ligne |

La ligne de 11:20 reste à sa place : revenir n'efface rien. En cas d'échec, la phrase d'erreur remplace le bouton et rien n'a bougé. Pour un réglage d'ABIB, le nombre passe directement à l'ancienne valeur.

**Le Témoin** : au premier octet, la flèche de l'icône monte de 2 px en 90 ms et passe au cobalt, le nom apparaît sans glisser. Elle reste sortie tant que cela envoie, sans clignoter. Deux secondes après la fin, elle rentre en 160 ms. Un envoi très court reste donc visible.

**Échéance** : à la création, les hachures descendent dans la marge de la ligne en 160 ms, puis ne bougent plus. Au retour, elles remontent en 160 ms et la valeur d'origine est affichée.

**Tiroir** : il monte depuis la Barre en 160 ms, de sa hauteur entière, sans fondu. `Échap` l'inverse depuis sa position actuelle. La Recherche, elle, apparaît en 0 ms : on y tape déjà.

**Fenêtre** : elle s'ouvre à sa place, en 0 ms. Réduite, elle glisse vers son nom dans la Barre en 220 ms. Rangée sur une moitié d'écran, elle suit le bord le plus proche et ses angles deviennent droits en touchant ce bord.

**Action irréversible** : aucune animation. La fenêtre est là, immobile. L'absence de mouvement fait partie de l'avertissement.

- **MOU-006** : le démarrage animé NE DOIT PAS allonger le démarrage. Si le bureau est prêt avant, il s'affiche. → mesure
- **MOU-007** : l'affichage d'un état restauré, coupé ou envoyé NE DOIT PAS précéder la confirmation du service. → revue
- **MOU-008** : aucune surface NE DOIT utiliser rebond, zoom, flou animé, brillance qui passe ni texte qui s'écrit lettre à lettre. → lint
- **MOU-009** : chaque séquence ci-dessus DOIT être comparée image par image à sa table, à vitesse réduite dix fois. → revue

## Son

Sept sons, enregistrés à partir de matières réelles par un artiste sonore : avis, avis important, erreur, branchement, débranchement, capture, batterie faible.

- **SON-001** : aucun son au démarrage, à la connexion, au clic ni à la frappe. → revue
- **SON-002** : tout son DOIT durer moins de 700 ms, avoir une version visuelle et suivre un volume séparé. → mesure
- **SON-003** : aucun son du système pendant un appel, une présentation ou « Ne pas déranger », batterie critique exceptée. → S1

## Scénarios

### SON-S1 : pendant un cours
Étant donné une présentation en cours,
quand un avis et un branchement surviennent,
alors aucun son n'est émis et l'avis attend dans la liste.
