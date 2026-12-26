# Mouvement et son

Statut : Validée

## Mouvement

ABIB est vivant (ADR-015). Une surface a une masse, un élan et un point d'attache. On la pousse, elle répond. On change d'avis, elle repart d'où elle est.

Le mouvement reste une explication : d'où vient cette surface, où est partie cette fenêtre, quel état a changé. Il la donne avec du plaisir.

| Mouvement | Usage | Valeur |
|---|---|---|
| aucun | frappe, texte, action irréversible | 0 |
| fondu de couleur | survol, appui, changement de sens d'une couleur | 90 ms, linéaire |
| [ressort](jetons.md#ressorts) `net` | bord avant du soufre, valeur, appui | jeton |
| ressort `souple` | tiroir, menu, avis, ligne, bord arrière du soufre | jeton |
| ressort `vif` | fenêtre, pièce du Cran, objet lancé | jeton |

- **MOU-001** : toute animation DOIT pouvoir être interrompue et inversée depuis sa position **et sa vitesse** actuelles. → lint
- **MOU-002** : une entrée au clavier NE DOIT jamais attendre une animation. → mesure
- **MOU-003** : « Réduire les mouvements » DOIT remplacer tout déplacement par un changement direct. → lint
- **MOU-004** : aucune boucle au repos. Un ressort posé s'arrête, et plus aucune image n'est calculée. → lint
- **MOU-005** : sur la machine Plancher, une animation DOIT perdre moins de 5 % de ses images, sinon elle est désactivée sur ce matériel. → mesure
- **MOU-010** : le mouvement DOIT être le même à 30, 60 ou 144 images par seconde. → lint
- **MOU-011** : tout objet que l'on déplace DOIT suivre le doigt ou le pointeur sans retard, puis garder son élan une fois lâché. → revue

### Trois idées qui n'appartiennent qu'à ABIB

**Le soufre coule.** Il n'y a qu'un soufre par surface, et il ne saute jamais. Son bord avant part vite, son bord arrière suit : il s'étire vers sa nouvelle place, puis se rassemble. On voit d'où l'on vient et où l'on va.

**Le Cran respire.** Les trois pièces du logo sont des objets. Elles s'emboîtent au démarrage, s'ouvrent comme des portes au déverrouillage, balaient l'écran quand le jour devient nuit. La barre centrale ne bouge jamais : c'est elle qui donne le repère. Derrière les fenêtres, les pièces du fond s'écartent très légèrement au passage du pointeur ou d'une fenêtre, et se reposent.

**Le temps se parcourt.** Dans le Fil, descendre d'une ligne transforme le document sous les yeux : les paragraphes disparus se rouvrent, les ajouts se replient. On ne compare pas deux images, on voyage entre deux états.

### Séquences

Les temps partent du geste. Un ressort n'a pas de fin exacte : la table donne l'ordre des événements.

**Démarrage** (900 ms au plus, une fois, muet)

| Temps | Ce qu'on voit |
|---|---|
| 0 | la barre est là, immobile |
| 0 | les deux demi-disques arrivent des bords de l'écran, `vif` |
| au contact | ils s'emboîtent à la même hauteur, puis glissent d'un cran : gauche en haut, droite en bas |
| au repos | celui de droite devient soufre |

Si le démarrage dure plus de 5 s, une phrase dit ce qui se passe. Mouvements réduits : l'image finale, directement.

**Verrou** : à la première touche, la pièce soufre file se couler autour du champ. Mot de passe juste : les deux demi-disques s'écartent comme des portes et le bureau est derrière, déjà utilisable. Mot de passe refusé : le champ recule de 8 px et revient, une fois, avec la phrase d'erreur.

**Fenêtre** : elle naît de son nom dans la Barre et prend sa place, `vif`. Réduite, elle y retourne. Lancée, elle glisse. Près d'un bord, sa place se dessine, puis ses angles deviennent droits en le touchant. La fenêtre reçoit la frappe dès le geste, avant la fin du mouvement.

**Recherche** : le champ est là en 0 ms, on y tape déjà. Les résultats montent en cascade, 18 ms entre deux lignes, six lignes au plus. Un résultat déjà affiché ne change pas de place (REC-003).

**Tiroir** : il monte depuis la Barre, `souple`. `Échap` l'inverse depuis sa position et sa vitesse. Il se tire aussi au doigt.

**Restaurer avec Le Fil** (document fermé)

| Moment | Ce qu'on voit |
|---|---|
| au geste | le bouton devient « Retour à 11:20… », sans délai. Rien d'autre ne bouge |
| au retour du service | le mouvement commence ici, jamais avant |
| ensuite | une ligne « Maintenant, repris de 11:20 » s'ouvre en tête, `souple`. Les autres descendent en cascade |
| au repos | le soufre coule vers la nouvelle ligne |

La ligne de 11:20 reste dans la liste : revenir n'efface rien. En cas d'échec, la phrase d'erreur remplace le bouton et rien n'a bougé.

**Le Témoin** : au premier octet, la flèche jaillit de l'icône, `vif`, et passe au cobalt. La quantité compte sans sauter. Elle reste sortie tant que cela envoie, sans clignoter. Deux secondes après la fin, elle rentre. Coupé : un trait traverse le nom de gauche à droite.

**Échéance** : à la création, les hachures descendent dans la marge comme un store, `souple`. Au retour, elles remontent et la valeur glisse vers celle d'origine.

**Jour et nuit** : le demi-disque « maintenant » traverse l'écran depuis la Barre. Derrière lui, tout a changé.

**Action irréversible** : aucune animation. La fenêtre est là, immobile. Dans un système vivant, l'immobilité avertit.

- **MOU-006** : le démarrage animé NE DOIT PAS allonger le démarrage. Si le bureau est prêt avant, il s'affiche. → mesure
- **MOU-007** : l'affichage d'un état restauré, coupé ou envoyé NE DOIT PAS précéder la confirmation du service. → revue
- **MOU-008** : aucune surface NE DOIT utiliser flou animé, brillance qui passe, clignotement ni texte qui s'écrit lettre à lettre. Un dépassement ne vient que d'un ressort des jetons. → lint
- **MOU-009** : chaque séquence ci-dessus DOIT être comparée à sa table, à vitesse réduite dix fois. → revue
- **MOU-012** : un mouvement déclenché par le pointeur sur le fond NE DOIT PAS dépasser 12 px ni toucher un texte. → lint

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
