# GOU : Goutte, une seule matière

Statut : Validée le 28 décembre 2026 par le fondateur · Dépend de : BUR, REG, ADR-015, ADR-016, ADR-022, ADR-044, ADR-062, ADR-079, ADR-083, ADR-084

## But
Reconnaître ABIB sans voir son logo, le rendre à soi en trois gestes, et comprendre d'où vient et où va chaque surface.

## L'idée
Le logo est fait d'une matière liquide. La Barre est la surface de cette matière, au bas de l'écran. Tout ce que le système montre en sort et y retourne.

| Surface | Naît de | Repart vers | Particularité |
|---|---|---|---|
| Barre | les trois pièces du logo, au déverrouillage | le logo, au verrouillage | pleine largeur, se soulève sous le pointeur |
| Recherche | le Cran, à gauche | le Cran | prend la hauteur de ses résultats |
| Volet d'états | les états, à droite | les états | son et luminosité sont des niveaux de liquide |
| Avis | la droite de la Barre | la droite de la Barre | un seul à la fois |
| Le Fil | le nom du document | le nom du document | le niveau est le temps |
| Témoin | la Barre | la Barre | le bleu se diffuse comme une encre |
| Fenêtre | son nom dans la Barre | son nom | au lot G5, dans les limites de l'ADR-083 |
| Action sans retour | rien : elle est là | rien : elle disparaît | angles droits, aucun mouvement |

## Réglages, dans Apparence

| Réglage | Choix | Défaut |
|---|---|---|
| Ambiance | ABIB, Huile, Nacre, Braise, Abysse, Mercure, Sahel | ABIB |
| Lumière | Clair, Sombre, Suit l'heure | Clair |
| Ta couleur | sept couleurs | soufre |
| Mouvement | Calme, Normal, Vivant | Normal |

La taille du texte reste où elle est. Aucun autre réglage de matière n'est montré : Goutte en avait une trentaine, c'est trop pour ABIB. « Lumière » réunit les réglages `nuit` et `nuit-auto`. « Mouvement » remplace la bascule `calme`, et Accessibilité y renvoie (REG-001). Une personne qui avait activé `calme` arrive sur Calme.

### Ambiances
`c1` et `c2` sont les deux reflets. `plan` colore Barre, volets et cadres. `fond` est la teinte du décor.

| Ambiance | c1 | c2 | plan nuit | plan jour | fond nuit | fond jour |
|---|---|---|---|---|---|---|
| ABIB | `#6F94A8` | `#B9C9D2` | `#0D1B24` | `#EEF2F4` | `#142530` | `#C6D2D8` |
| Huile | `#2FD6C8` | `#FF9A5C` | `#0B1113` | `#EEF3F2` | `#0D1517` | `#C9D8D6` |
| Nacre | `#E8709F` | `#5B9DF0` | `#1D1A26` | `#F8F4F8` | `#2B2637` | `#E9E2EC` |
| Braise | `#FF5A36` | `#FFB340` | `#1A0F0B` | `#FAF1EA` | `#24110B` | `#ECD3C0` |
| Abysse | `#4D7CFF` | `#38D0E0` | `#091022` | `#EDF2FB` | `#0A1430` | `#C4D3EC` |
| Mercure | `#A9C4E6` | `#E2E8F2` | `#1A1D22` | `#ECEEF1` | `#3A3F47` | `#C9CED5` |
| Sahel | `#E0713A` | `#2F9C86` | `#201711` | `#F8F1E4` | `#38261A` | `#E4D2B4` |

Contrastes calculés selon WCAG 2.2, avec `#EEF2F4` et `#B1BDC5` la nuit, `#0D1B24` et `#46535D` le jour. « Pire » : texte secondaire sur le reflet le plus défavorable.

| Ambiance | Nuit : texte, secondaire, pire | Jour : texte, secondaire, pire |
|---|---|---|
| ABIB | 15,5 · 9,1 · 8,6 | 15,5 · 7,0 · 6,9 |
| Huile | 16,9 · 9,9 · 8,5 | 15,6 · 7,1 · 6,7 |
| Nacre | 15,2 · 8,9 · 7,8 | 16,1 · 7,3 · 6,8 |
| Braise | 16,7 · 9,8 · 8,5 | 15,7 · 7,1 · 6,7 |
| Abysse | 16,8 · 9,9 · 8,5 | 15,6 · 7,0 · 6,5 |
| Mercure | 15,0 · 8,8 · 5,8 | 15,1 · 6,8 · 6,4 |
| Sahel | 15,6 · 9,2 · 8,5 | 15,6 · 7,0 · 6,7 |

Ce calcul ne compte pas la lumière de la tranche ni celle du pointeur. Le contrôle final se fait sur les pixels.

### Couleurs
Encre `#0D1B24` posée dessus : soufre `#F5C400` 10,7 ; orange `#FF8A3C` 7,5 ; vert `#3FD08F` 8,9 ; turquoise `#33CFD6` 9,2 ; rose `#F58AC0` 7,7 ; lilas `#C9B6FF` 9,7 ; zinc `#B4C2CB` 9,6. Sur un plan clair, elles ne donnent que 1,5 à 2,1 : jamais un filet ou un texte seul, toujours un aplat qui porte de l'encre.

## Le style de chaque application

| Élément | Règle |
|---|---|
| Cadre | `plan` de l'ambiance, coins de 20 |
| Titre | police d'interface, étroite et grasse ; plus pâle si la fenêtre n'est pas active |
| Boutons | Réduire puis Fermer, icônes d'ABIB, à droite |
| Zone de travail | `champ`, coins de 13, à 8 du cadre |
| Sélection, onglet actif | aplat de la couleur choisie, texte encre |
| Icônes d'outils | encre, jamais gris pâle |
| Clair ou sombre | celui du système, sans réglage propre à l'application |

Ce qu'on vise, et par quelle voie. **Chaque voie est à vérifier sur la version livrée.**

| Application | Voie | Limite à accepter |
|---|---|---|
| Réglages, Accueil, écrans d'ABIB | `abib-widgets` | aucune |
| Fichiers, Terminal, boutique | thème de COSMIC (ADR-079) | la forme des menus reste celle de COSMIC |
| Lecteur PDF et autres applications GNOME | portail pour clair et sombre, puis feuille de style GTK de l'utilisateur donnée au bac Flatpak | libadwaita ne promet pas la stabilité de ses noms internes |
| LibreOffice | portail, puis réglages d'apparence et jeu d'icônes préposés par l'image | la barre d'outils garde sa disposition |
| Firefox | préférences et thème installés par politique d'entreprise | les pages web gardent leurs couleurs |
| Application installée plus tard | portail et, si elle le permet, cadre dessiné par le compositeur | son intérieur lui appartient |

- Les accès donnés à un bac Flatpak restent en lecture seule et limités au fichier de style.
- Aucune modification du code des applications, aucun fork.
- Garder la vraie icône et le vrai nom de Firefox et de LibreOffice.
- Un document garde ses couleurs à l'export et à l'impression. Assombrir le papier la nuit n'est qu'un affichage, et se désactive.

### Preuves demandées

Pour chaque application d'origine : une capture en clair, une en sombre, une après bascule sans la fermer. Les ouvrir et les regarder. Un fichier de réglage correct n'est pas une preuve.

## Exigences
- **GOU-001** : clair ou sombre DOIT s'appliquer ensemble au fond, à la Barre, aux volets, aux fenêtres et aux applications installées d'origine, en moins de 1 s et sans rouvrir la session. → S1
- **GOU-002** : chaque application installée d'origine DOIT suivre le tableau de style ci-dessous, et ce qui ne peut pas suivre DOIT être écrit dans la documentation. → S2
- **GOU-003** : la Barre, la Recherche, les volets, les avis, le Fil et le Témoin DOIVENT être dessinés par une seule bibliothèque, `abib-matiere`. → revue
- **GOU-004** : la forme DOIT être la même avec et sans carte graphique ; seuls les reflets peuvent disparaître. → S3
- **GOU-005** : au repos, la matière NE DOIT calculer aucune image. → S4
- **GOU-006** : une touche frappée pendant une animation DOIT être prise en compte dans l'ordre, dès la première. → S5
- **GOU-007** : une surface fermée NE DOIT recevoir ni clic, ni focus, ni lecture par le lecteur d'écran, dès le geste de fermeture. → S5
- **GOU-008** : Ambiance, Lumière, Ta couleur et Mouvement DOIVENT s'appliquer aussitôt, se rétablir et s'exporter comme tout réglage (REG-003, REG-006). → S6
- **GOU-009** : tout texte posé sur la matière DOIT garder un contraste de 4,5 au moins dans les 98 combinaisons d'ambiance, de lumière et de couleur. → S7
- **GOU-010** : le bleu et le rouge de la grammaire NE DOIVENT changer avec aucun réglage, et DOIVENT garder leur mot et leur signe. → S8
- **GOU-011** : Calme ou « Réduire les mouvements » DOIT supprimer vague, rebond, traîne et déformation : la surface apparaît à sa place. → S9
- **GOU-012** : en contraste élevé, la matière DOIT être un aplat sans reflet, bordé d'un filet de 2 px. → lint
- **GOU-013** : une fenêtre tirée jusque dans la Barre DOIT se réduire, puis revenir à sa place d'avant le geste ; `Échap` pendant le geste l'annule. → S10
- **GOU-014** : aucune fonction NE DOIT dépendre du seul geste : réduire, chercher et régler se font aussi au clavier et par un bouton. → S10
- **GOU-015** : une action sans retour DOIT s'afficher immobile, à angles droits, avec le double trait rouge. → revue
- **GOU-016** : la Barre DOIT rester dans BUR-009 et la somme des composants dans BUD-003. → mesure
- **GOU-017** : au-delà de 5 % d'images perdues, la matière DOIT retirer d'abord ses reflets, puis ses vagues, sans demander. → mesure
- **GOU-018** : un fond choisi par la personne NE DOIT jamais être remplacé par une ambiance. → S6
- **GOU-019** : cinq personnes sur six DOIVENT changer d'ambiance, de couleur et de lumière sans aide, en moins d'une minute. → revue
- **GOU-020** : les fonds DOIVENT venir d'un script du dépôt, sans image générée par IA, et le disque DOIT prendre la couleur de la personne. → revue
- **GOU-021** : la Barre DOIT courber le fond sur ses bords, sans flou, et redevenir pleine dès qu'une fenêtre est derrière elle. → S11
- **GOU-022** : une seule lumière DOIT éclairer le fond, la Barre, les volets et les icônes d'ABIB ; sa direction et sa chaleur suivent l'heure. → S12
- **GOU-023** : trois moments forts DOIVENT exister : le logo fond et remplit le bas de l'écran au déverrouillage, une vague passe entre clair et sombre, la matière reflue dans Le Fil. → S13
- **GOU-024** : derrière un texte, la matière NE DOIT ni bouger ni briller. → S7
- **GOU-025** : ABIB DOIT choisir seul entre complet, léger et simple, sans jamais le demander. → S3
- **GOU-026** : un patch du compositeur DOIT pouvoir se couper par un réglage, et son échec DOIT rendre l'animation normale sans fermer la session. → S14
- **GOU-027** : le fond d'écran DOIT se laisser prendre pièce par pièce, ne rien calculer quand rien ne bouge, et céder la place à une image fixe s'il tombe. → S15

## Scénarios
### GOU-S1 : la nuit tombe partout
Étant donné Fichiers, Terminal, Firefox, LibreOffice et le lecteur PDF ouverts en clair, quand on choisit Sombre, alors en 1 s le fond, la Barre et les cadres des cinq fenêtres sont sombres. Le retour en clair donne le même résultat.
### GOU-S2 : un air de famille
Étant donné les applications d'origine ouvertes l'une après l'autre, en clair puis en sombre, quand on compare chaque capture au tableau de style, alors aucun texte ni aucune icône n'est illisible et chaque écart est déjà documenté.
### GOU-S3 : sans carte graphique
Étant donné une machine virtuelle sans accélération, quand on ouvre la Recherche, un volet et un avis, alors les contours sont ceux de la version accélérée à 1 px près.
### GOU-S4 : le silence
Étant donné un bureau immobile depuis 3 s, quand on compte les images de la Barre pendant 60 s, alors il n'y en a que pour l'heure.
### GOU-S5 : plus vite que la goutte
Étant donné le bureau, quand on ouvre la Recherche, tape « mémoire » d'une traite puis `Échap` et clique aussitôt là où elle était, alors les sept lettres ont été reçues et le clic atteint la fenêtre dessous.
### GOU-S6 : à moi, puis comme avant
Étant donné un fond personnel, quand on choisit Braise, orange et Vivant puis « Rétablir », alors chaque choix s'est appliqué aussitôt, le défaut revient et le fond personnel n'a pas bougé.
### GOU-S7 : toujours lisible
Étant donné sept ambiances, deux lumières et sept couleurs, quand on mesure les pixels autour des textes de la Barre, de la Recherche et du volet, pointeur posé dessus, alors aucun ne descend sous 4,5.
### GOU-S8 : ça sort
Étant donné l'ambiance Abysse et la couleur turquoise, quand Firefox envoie un fichier, alors le bleu de la grammaire, la flèche et le nom de Firefox apparaissent, distincts de la couleur choisie.
### GOU-S9 : rien ne bouge
Étant donné le mouvement Calme, quand on ouvre et ferme chaque surface, alors aucune position intermédiaire n'est affichée.
### GOU-S10 : avalée, rendue
Étant donné une fenêtre à une place connue, quand on la tire dans la Barre puis clique sur son nom, alors elle revient à cette place. La même réduction se fait au clavier et par le bouton.
### GOU-S11 : la goutte d'eau
Étant donné un bureau vide, quand on compare le fond et le bord de la Barre, alors l'image y est déplacée et reste nette. Une fenêtre agrandie rend aussitôt la Barre pleine.
### GOU-S12 : la même lampe
Étant donné 9 h puis 18 h, quand on compare le fond, la Barre et un volet, alors leur côté clair est le même, et il a changé avec l'heure.
### GOU-S13 : trois moments
Étant donné le mouvement Normal, quand on déverrouille, passe au sombre, puis rembobine Le Fil, alors chaque moment se voit une fois et une touche frappée pendant l'animation agit. Avec Calme, le résultat arrive sans mouvement.
### GOU-S14 : l'effet tombe, pas la session
Étant donné une erreur provoquée dans l'animation des fenêtres, quand on ouvre et réduit une fenêtre, alors l'animation normale prend le relais et aucun programme ne se ferme.
### GOU-S15 : le logo dans la main
Étant donné un bureau vide, quand on tire le disque du fond puis qu'on le lâche, alors il reste là jusqu'au prochain déverrouillage et le programme ne calcule plus rien. Tué trois fois, il laisse une image fixe.
