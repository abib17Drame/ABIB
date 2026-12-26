# Écrans de référence

Statut : Proposée. Ces images sont des maquettes, pas des captures d'un logiciel. Elles fixent la composition, les proportions et le ton. Les valeurs viennent des [jetons](jetons.md) ; en cas d'écart, les jetons gagnent.

Toutes sont dessinées en 1366 × 768, la taille du niveau Plancher. Si un écran tient là, il tient partout.

## 1. Le Fil, de jour

![Tiroir du Fil ouvert sur un mémoire](../../design/reference/1-fil-jour.png)

- Le tiroir sort de la Barre et couvre une partie du document, sans voile gris. On compare en gardant l'original sous les yeux.
- Chaque état dit **ce qui a changé**, en pages et en titres. L'heure seule ne suffit pas à choisir.
- Un trou dans l'historique occupe une ligne, à son heure, au même corps que les autres. Le système ne prétend pas avoir tout gardé.
- Le nombre de pages vient des informations écrites dans le fichier. S'il n'y en a pas, la ligne donne la taille.
- Un seul soufre dans le tiroir : la ligne choisie. La Barre garde le sien.
- Le document est ouvert : le bouton propose donc une copie à côté, jamais un remplacement (FIL-004). Document fermé, le bouton devient « Revenir à 11:20 ».

## 2. La Recherche, de nuit

![Recherche avec un réglage appliqué directement](../../design/reference/2-recherche-nuit.png)

- Le champ est en bas, contre la Barre. Le meilleur résultat touche le champ. Les autres montent, du plus au moins probable. `Flèche haut` les parcourt.
- « lumi 40 » n'ouvre pas une page : la ligne écrit l'effet prévu. L'écran ne change qu'à `Entrée`.
- `Maj+Entrée` propose sur la même ligne « 1 heure », « jusqu'à ce soir » ou « jusqu'à la fermeture ». Une seconde `Entrée` prend le premier.
- La seule ligne qui sort de l'ordinateur est la plus éloignée du champ, séparée par un filet, avec sa flèche et ses mots.

## 3. Les Réglages, avec du provisoire

![Page Avis des Réglages](../../design/reference/3-reglages-jour.png)

- Une ligne, une phrase : le nom, puis la valeur écrite dans un contrôle bordé. On voit ce qui se change. Pas de carte.
- Les hachures, en marge, signalent ce qui va revenir seul. La ligne dit quand, et **à quelle valeur** : « puis non ».
- La Barre montre trois choses rares en même temps : un envoi de Firefox, le micro ouvert, deux réglages provisoires. D'habitude, ces places sont vides.
- Le filet clair au-dessus de la Barre est une progression du système. Il n'est pas soufre : il ne répond pas à « où suis-je ? ».

## 4. L'écran verrouillé

![Au repos](../../design/reference/4-verrou-repos.png)

![Pendant la saisie](../../design/reference/4-verrou-saisie.png)

- L'heure est la plus grande chose que le système dessine. On la lit depuis l'autre bout de la pièce.
- Au repos, le soufre dit seulement « maintenant ». La première touche ouvre le champ **et compte comme premier caractère**. Le soufre passe alors au champ. L'agencement du clavier est écrit, car c'est la première cause d'un mot de passe refusé à tort.
- « Invité » est un bouton, séparé des états. Aucun contenu d'avis, aucune météo, aucune photo du compte.

## Écrans à dessiner avant leur code

Installation (choix du disque et résumé irréversible), clé de récupération, première ouverture, Témoin déplié, création d'une Échéance, action irréversible, avis et liste, réseau, écran externe, mise à jour prête, Secours, page « Cette machine », Assistant. Chacun suit la procédure `/ecran` et rejoint cette page.

## Exigences

- **VUE-001** : aucun écran NE DOIT être codé sans maquette validée ici. → revue
- **VUE-002** : chaque écran DOIT exister en jour, en nuit, avec le texte à 200 % et dans la langue la plus longue. → mesure
- **VUE-003** : une maquette DOIT montrer un cas réel difficile (nom long, erreur, absence de donnée), jamais seulement le cas idéal. → revue

## Ce que ces images ne prouvent pas

Elles n'ont été montrées à personne d'autre que le fondateur. La lisibilité en plein jour, la compréhension des quatre signes et l'effet sur un écran ancien restent à mesurer avec les [épreuves](direction.md#épreuves).
