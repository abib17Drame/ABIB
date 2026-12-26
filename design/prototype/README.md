# Prototype du mouvement

Maquette interactive d'ADR-015. Ce n'est pas le système : c'est ce que le système doit faire ressentir. Ouvrir `index.html` dans un navigateur, ou servir le dossier avec `python3 -m http.server`. `mouvement.js` reprend la formule de `bibliotheques/abib-mouvement`, avec les mêmes ressorts.

## Justification

**Fait.** La personne ouvre son ordinateur pour reprendre un travail. Elle sait où elle s'est arrêtée, pas forcément ce qu'elle a cassé.

**Données d'essai.** Mémoire de droit de 47 pages dont un chapitre a disparu, nom de fichier long, trou daté dans l'historique, envoi en cours, réglage provisoire.

**Réflexes repérés**
1. Fondu et agrandissement à l'ouverture d'une fenêtre : remplacé, la fenêtre sort de son nom dans la Barre.
2. Surbrillance qui saute d'une ligne à l'autre : remplacée par le soufre qui coule, et le texte change d'encre au pixel près sous lui.
3. Flou derrière les panneaux : refusé, coûteux et sans information.
4. Bascule jour et nuit en fondu : remplacée par la pièce « maintenant » qui traverse l'écran.
5. Icône qui tourne pendant l'attente : refusée, la quantité envoyée compte.

**Structures envisagées.** A, chaque surface anime seule sa partie. B, un chef d'orchestre joue des séquences minutées. C, toutes les surfaces sont des objets attachés par des ressorts, et une seule boucle les fait avancer. Retenue : C. A donnait un code plus court, B des enchaînements plus réglés. Aucun des deux ne supporte qu'on change d'avis au milieu.

**Retiré à la relecture.** Traînée derrière les fenêtres lancées, ondes au clic, inclinaison du tiroir.
