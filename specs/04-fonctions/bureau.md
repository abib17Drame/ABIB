# BUR : bureau et fenêtres

Statut : Proposée · Lot 2 · Dépend de : [Session](../01-architecture/session.md), [Direction](../03-design/direction.md)

## But
Savoir où l'on est, passer d'une chose à l'autre, voir l'état de la machine sans la surveiller.

## La Barre
Quatre zones, de gauche à droite.

| Zone | Contenu | Clic | Clic secondaire |
|---|---|---|---|
| Témoin | application active et son état | ouvre le [Fil](fil.md) | couper le réseau, permissions |
| Fenêtres | nom de chaque fenêtre ; l'active porte `ici`, un texte plus gras et l'état « active » pour le lecteur d'écran | afficher ou réduire | déplacer, fermer, détails |
| États | seulement ce qui n'est pas normal, plus batterie et réseau | réglage rapide | échéance |
| Heure | heure ; date au survol et au clavier | agenda et avis | formats |

Manque de place : les noms se resserrent, puis les fenêtres d'une même application se groupent avec leur nombre, puis un menu « 6 de plus » apparaît. Les états ne disparaissent jamais.

## Réglages rapides
Un seul tiroir : réseau, son, luminosité, énergie, ne pas déranger, présentation, clavier. Des lignes de réglage, pas une grille de tuiles. Chaque ligne accepte une échéance.

## Fenêtres
- **BUR-001** : une nouvelle fenêtre DOIT s'ouvrir sur l'écran du pointeur, sans couvrir entièrement l'active quand la place existe. → revue
- **BUR-002** : `Super+flèches` DOIT placer par moitiés et quarts, et la fenêtre voisine proposée se choisit au clavier. → S1
- **BUR-003** : débrancher un écran DOIT ramener ses fenêtres. Le rebrancher DOIT les renvoyer à leur place. → S2
- **BUR-004** : une fenêtre qui demande l'attention DOIT être signalée dans la Barre sans passer devant. → S3
- **BUR-005** : une application qui ne répond pas depuis 5 s DOIT être nommée, avec « Attendre » et « Fermer sans enregistrer ». → S4
- **BUR-006** : la Barre DOIT rester accessible quand 30 fenêtres sont ouvertes, à 1366 px. → S5
- **BUR-007** : en plein écran, la Barre se cache. Pousser le bord ou appuyer sur `Super` la ramène. → revue
- **BUR-008** : le mode mosaïque de COSMIC reste disponible, désactivé par défaut. → revue
- **BUR-009** : la Barre DOIT rester sous 60 Mio (`MemoryCurrent` de son unité) et ne se réveiller que pour l'heure ou un changement affiché. Les variations de signal Wi-Fi sont ignorées tant que le tiroir est fermé. → mesure
- **BUR-010** : la Barre DOIT pouvoir se placer en haut. La placer sur un côté est refusé en v1. → revue

## Espaces
Créés à la demande, nommables, supprimés quand ils sont vides. Un Espace peut être épinglé à un écran. Pas d'Espaces fixes imposés.

## Présentation
Quand un écran externe passe en miroir, ABIB propose « Présentation, jusqu'au débranchement » : avis masqués, veille suspendue, aperçus privés cachés, sortie son au choix. C'est une [échéance](echeances.md) comme une autre.

## Scénarios
### BUR-S1 : deux documents côte à côte
Étant donné trois fenêtres, quand on tape `Super+←` puis choisit au clavier, alors deux fenêtres se partagent l'écran sans souris.
### BUR-S2 : départ du vidéoprojecteur
Étant donné trois fenêtres sur l'écran externe, quand le câble est retiré puis remis 50 fois, alors aucune fenêtre n'est perdue, aucune session ne tombe et les places reviennent.
### BUR-S3 : fenêtre insistante
Étant donné une frappe en cours, quand une application demande le premier plan, alors son nom est souligné dans la Barre et la frappe continue.
### BUR-S4 : application figée
Étant donné une application figée, quand 5 s passent, alors le choix s'affiche et le reste du bureau répond toujours.
### BUR-S5 : trente fenêtres
Étant donné 30 fenêtres à 1366 px, quand on cherche la 27e au clavier, alors on l'atteint en quatre actions au plus.
