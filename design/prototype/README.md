# Prototype du bureau vivant

Maquette interactive des décisions ADR-015 et ADR-016. Ce n'est pas le système : c'est ce que le système doit faire ressentir. Servir le dossier avec `python3 -m http.server`, puis ouvrir la page. Tout est dessiné par le code, sans image ni bibliothèque.

| Fichier | Rôle |
|---|---|
| `mouvement.js` | les ressorts, même formule que `bibliotheques/abib-mouvement`, et la boucle qui s'éteint au repos |
| `fond.js` | le Cran en relief et son soleil |
| `prototype.js` | la Barre, les fenêtres, le Fil, la Recherche, le verrou, la démo |

## Justification

**Fait.** La personne ouvre son ordinateur pour reprendre un travail. Elle sait où elle s'est arrêtée, pas forcément ce qu'elle a perdu.

**Réflexes repérés**
1. Un panneau par fonction : remplacé, la Barre se transforme et garde sa place.
2. Surbrillance qui saute : remplacée, le soufre coule d'un élément à l'autre.
3. Verre flou : refusé, coûteux et non vérifié sur `cosmic-comp`.
4. Jour et nuit en fondu : remplacé, le soleil se déplace et les ombres tournent.
5. Liste de versions : remplacée, le temps est une distance et le document change sous les yeux.

**Structures envisagées.** A, un dock et des panneaux. B, un bureau vide piloté par la Recherche. C, un seul objet qui change de forme. Retenue : C. A est plus familier, B plus calme. Aucun des deux ne donne un geste à retenir.

**Premier essai refusé.** Zinc gris, Barre pleine largeur, blocs carrés : fidèle aux specs, jugé laid par le fondateur. Il reste dans les images de `design/reference/`.

## Limites connues

Les pièces du décor n'ont pas été mesurées sur la machine Plancher. Le menu « détails » d'une fenêtre, l'état « 30 fenêtres » (BUR-006) et le lecteur d'écran ne sont pas dessinés ici. Le contenu du mémoire reste en français dans la version anglaise : c'est un document, pas l'interface.
