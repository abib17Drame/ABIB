# AVI : avis

Statut : Proposée · Lot 2 · Dépend de : [Interaction](../03-design/interaction.md)

## But
Prévenir au bon moment, se taire le reste du temps.

## Niveaux
| Niveau | Exemple | Affichage |
|---|---|---|
| Discret | fichier téléchargé | liste seulement |
| Normal | message reçu | 6 s, puis liste |
| Important | batterie à 5 %, disque en panne | reste jusqu'à une action |

Une application ne choisit pas « Important » : ce niveau est réservé au système et aux alarmes autorisées.

## Exigences
- **AVI-001** : un avis NE DOIT PAS prendre le focus ni couvrir la zone de frappe. → revue
- **AVI-002** : trois avis de la même application en une minute DOIVENT se regrouper. → S1
- **AVI-003** : un avis avec action DOIT rester dans la liste après sa disparition. → S2
- **AVI-004** : « Ne pas déranger » DOIT accepter une échéance et des exceptions par personne ou application. → revue
- **AVI-005** : pendant une capture, un partage ou une présentation, aucun contenu d'avis NE DOIT être visible sur l'écran partagé. → S3
- **AVI-006** : couper les avis d'une application DOIT être possible depuis l'avis, en deux gestes. → revue
- **AVI-007** : ABIB NE DOIT envoyer aucun avis promotionnel, de bienvenue, de nouveauté ou de satisfaction. → revue
- **AVI-008** : les avis DOIVENT être conservés 7 jours en local, puis effacés. → revue

## Annuler
Une action annulable produit un avis discret avec « Annuler » pendant 10 s. Ensuite, elle reste dans le Fil.

## Scénarios
### AVI-S1 : groupe bavard
Étant donné 20 messages en 1 min, quand ils arrivent, alors un seul avis compte les messages et un seul son est émis.
### AVI-S2 : absence
Étant donné un avis demandant une réponse pendant une absence, quand on revient, alors il est dans la liste et son action fonctionne ou dit qu'elle a expiré.
### AVI-S3 : partage d'écran
Étant donné un écran partagé, quand un message privé arrive, alors la personne distante ne voit rien.
