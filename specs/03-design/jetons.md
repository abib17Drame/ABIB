# Jetons

Statut : Validée. Ce fichier est la source. `bibliotheques/abib-jetons` en est généré ou comparé à chaque construction.

## Couleurs

| Jeton | Jour | Nuit | Usage |
|---|---|---|---|
| `fond` | `#CBD5DA` | `#0A1217` | bureau, vide |
| `fond-forme` | `#BECACF` | `#101B22` | signe agrandi du fond d'écran |
| `plan` | `#EEF2F4` | `#15212A` | fenêtre, panneau |
| `champ` | `#FFFFFF` | `#0E181F` | saisie, document, liste |
| `encre` | `#0D1B24` | `#E9EFF2` | texte, action principale |
| `encre-2` | `#41525D` | `#A3B3BD` | texte secondaire |
| `trait` | `#5C6D77` | `#667A87` | filets, contours de contrôle |
| `ici` | `#F5C400` | `#F5C400` | sélection, focus, actif |
| `sort` | `#0B4FC4` | `#7DB0FF` | ce qui quitte la machine |
| `irreversible` | `#B3121D` | `#FF8A84` | action sans retour |
| `barre` | `#0D1B24` | `#0D1B24` | fond de la Barre |
| `barre-texte` | `#E9EFF2` | `#E9EFF2` | texte de la Barre |
| `barre-sort` | `#7DB0FF` | `#7DB0FF` | envoi, dans la Barre |
| `barre-forme` | `#1B2D39` | `#1B2D39` | signe agrandi de l'écran verrouillé |
| `sur-ici` | `#0D1B24` | `#0D1B24` | texte sur soufre |

### Contrastes mesurés

Calcul WCAG 2.2 fait à l'écriture de ce fichier, refait à chaque construction.

Chaque case donne le rapport sur `fond`, `plan`, puis `champ`.

| Texte ou filet | Jour | Nuit | Seuil |
|---|---|---|---|
| `encre-2` | 5,4 · 7,2 · 8,1 | 8,8 · 7,6 · 8,3 | 4,5 |
| `sort` | 4,8 · 6,4 · 7,2 | 8,6 · 7,4 · 8,1 | 4,5 |
| `irreversible` | 4,7 · 6,2 · 7,0 | 8,3 · 7,2 · 7,9 | 4,5 |
| `trait` | 3,6 · 4,8 · 5,4 | 4,2 · 3,7 · 4,0 | 3 |

`encre` donne 11,7 sur `fond` et 15,5 sur `plan` le jour, 16,3 et 14,1 la nuit. `sur-ici` sur `ici` : 10,7. `barre-sort` sur `barre` : 7,9.

### Contraste élevé

Mêmes jetons, autres valeurs. Tous passent 7 sur les trois fonds.

| Jeton | Jour | Nuit |
|---|---|---|
| `encre-2` | `#2F3E48` | `#C3D0D8` |
| `sort` | `#07327F` | `#A9CBFF` |
| `irreversible` | `#7D0B13` | `#FFB3AF` |
| `trait` | valeur d'`encre` | valeur d'`encre` |

**Ambiances et couleurs.** Les deux tableaux de [Goutte](../04-fonctions/goutte.md) complètent cette table (ADR-082). Ils entrent dans `abib-jetons` avec le lot qui les livre.

**Piège connu** : `ici` sur `plan` de jour ne donne que 1,5. Le soufre n'est donc jamais seul : un aplat porte du texte encre, un anneau de focus est doublé d'un filet encre.

- **JET-001** : une couleur hors de cette table NE DOIT PAS être constructible hors de `abib-jetons`. → lint
- **JET-002** : `sort` NE DOIT servir qu'à une donnée qui quitte la machine ou à une captation. Un bouton principal n'est jamais bleu. → revue
- **JET-003** : les dégradés, ombres, flous et opacités partielles sur du texte sont interdits. → lint
- **JET-004** : tout signe coloré DOIT avoir un second signe non coloré. → revue
- **JET-005** : le mode contraste élevé DOIT porter tous les textes à 7 au moins et les filets à 2 px. → lint

## Typographie

Noto Sans, instances statiques embarquées. Noto Sans Mono pour le code et les identifiants, jamais pour l'interface courante. Les documents dans une autre écriture s'affichent avec la famille Noto correspondante. Ces familles n'ont souvent pas de version étroite : leur hiérarchie passe par la taille (titre 28, section 20) et la graisse.

| Style | Largeur | Graisse | Taille / ligne | Usage |
|---|---|---|---|---|
| `titre` | 75 % | 700 | 26 / 30 | un par fenêtre au plus |
| `section` | 75 % | 700 | 18 / 24 | groupes |
| `texte` | 100 % | 400 | 15 / 22 | défaut |
| `texte-fort` | 100 % | 600 | 15 / 22 | valeur, élément actif |
| `note` | 100 % | 400 | 13 / 18 | complément ; jamais une information nécessaire |
| `barre` | 87,5 % | 500 | 14 / 20 | Barre |
| `mesure` | 100 % | 500, `tnum` | 15 / 22 | nombres alignés |

Tailles en pixels logiques, multipliées par le réglage de texte de 80 % à 200 %. Pas de capitales forcées, pas d'italique décoratif, pas d'interlettrage ajouté.

## Espace, forme, durée

| Famille | Valeurs |
|---|---|
| Espaces | 2, 4, 8, 12, 16, 24, 40 |
| Hauteurs de contrôle | 32 (souris), 44 (tactile) |
| Barre | 56, et 56 × l'échelle du texte au-dessus de 100 % (ADR-081) |
| Rayons | 0 ancré, 4 contrôle, 10 détachable |
| Filets | 1 normal, 2 focus et contraste élevé |
| Hachures | bandes de 4, pas de 8, à 45°, couleur `trait` ; jamais sous un texte |
| Durées | 0, 90, 160, 220 ms |

### Ressorts

`réponse` : période du ressort sans frottement. `amortissement` : 1 se pose sans dépasser, moins de 1 dépasse un peu. Le dépassement est calculé, pas réglé à la main.

| Ressort | Réponse | Amortissement | Dépassement | Usage |
|---|---|---|---|---|
| `net` | 200 ms | 1,00 | 0 % | bord avant du soufre, valeur, appui |
| `souple` | 340 ms | 0,86 | 0,5 % | tiroir, menu, avis, ligne, bord arrière du soufre |
| `vif` | 440 ms | 0,68 | 5,4 % | fenêtre, pièce du Cran, objet lancé |

Une densité « compacte » retire 4 px aux contrôles à la souris. Elle ne descend jamais sous 28 px.
