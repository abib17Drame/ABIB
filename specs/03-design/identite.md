# Identité

Statut : Proposée. Le fondateur a dit aimer le logo le 26 décembre 2026. La validation formelle, avec la recherche de marques, reste à faire.

![Le logo, ses tailles et son animation](../../design/reference/0-identite.png)

## Le Cran

Le signe est un « b » et le même « b » retourné, qui partagent une seule barre. Un demi-tour le laisse identique : on peut revenir en arrière et retrouver la même chose. C'est la promesse du système, dessinée.

- **La barre** est ce qui tient : le système.
- **Le demi-disque de gauche**, en haut, est avant.
- **Le demi-disque de droite**, un cran plus bas, est maintenant. Lui seul peut être soufre, car le soufre répond à « où suis-je ? ».

Le mot « abib » est construit avec les mêmes pièces. Il ne s'écrit jamais avec une police.

## Construction

Grille de 24. Trois pièces pleines, aucun trait, aucun arrondi ajouté.

| Pièce | Tracé |
|---|---|
| Avant | `M9 1.5a7.5 7.5 0 0 0 0 15z` |
| Barre | `M10.5 1.5h3v21h-3z` |
| Maintenant | `M15 7.5a7.5 7.5 0 0 1 0 15z` |

Les jours mesurent 1,5, soit exactement 1 px quand le signe est affiché à 16 px. Le décalage entre les deux demi-disques est de 6.

| Fichier | Emploi |
|---|---|
| [cran.svg](../../design/logo/cran.svg) | sur fond clair, une encre |
| [cran-clair.svg](../../design/logo/cran-clair.svg) | fond sombre |
| [cran-24.svg](../../design/logo/cran-24.svg) | Barre, 24 px : tracé recalé sur les pixels entiers |
| [cran-tuile.svg](../../design/logo/cran-tuile.svg) | icône d'application, site, clé USB |
| [mot.svg](../../design/logo/mot.svg) | documents, une encre |
| [mot-clair.svg](../../design/logo/mot-clair.svg) | affiche, écran « Cette machine » |

## Règles

- **IDE-001** : le logo NE DOIT exister qu'en encre, en zinc clair, ou en zinc clair avec la pièce « maintenant » en soufre sur encre. → lint
- **IDE-002** : l'espace vide autour du signe DOIT valoir au moins 6 unités de sa grille. Dans la Barre, 2 suffisent. → revue
- **IDE-003** : le signe NE DOIT PAS descendre sous 16 px, ni le mot sous 20 px de haut. → lint
- **IDE-004** : le logo NE DOIT PAS être incliné, contourné, ombré, mis en dégradé, enfermé dans un cercle ni animé hors du démarrage. → revue
- **IDE-005** : une séance de travail ordinaire NE DOIT montrer le logo reconnaissable qu'une fois, dans la Barre. Le fond d'écran, très agrandi et coupé, ne compte pas. → revue

## Du logo aux icônes

Le demi-disque du logo est la pièce mobile de toute la famille d'[icônes](icones.md). On reconnaît ABIB sans montrer son logo.

## Fonds et grands formats

Le signe, très agrandi et coupé par les bords, sert de fond d'écran par défaut. Il est ton sur ton : deux valeurs de zinc le jour, deux valeurs d'encre la nuit. Sur l'écran verrouillé, la pièce « maintenant » est soufre tant que personne ne tape. À la première touche, le soufre passe au contour du champ et le signe redevient ton sur ton. C'est le seul grand aplat de couleur du système.

## Ce que le signe risque

- On peut y lire « qb », « ф » ou un symbole mathématique. À mesurer auprès de 20 personnes qui ne connaissent pas le projet : première chose vue, puis reconnaissance après une heure.
- Des demi-disques séparés par une barre peuvent exister dans une marque déposée. Aucune recherche par image n'a été faite. Elle précède toute publication, à l'OAPI et dans les autres zones visées.
- Une première version plaçait la barre au-dessus de deux panses symétriques. Rejetée : silhouette équivoque.

## Pistes des trois IA

Codex proposait un « bib » en miroir autour d'un « i » jaune. agy proposait un palindrome en pochoir. Les deux exigeaient cinq ou six masses, trop serrées à 16 px. Le Cran garde leur idée commune, le « b » qui se retourne, avec trois pièces.
