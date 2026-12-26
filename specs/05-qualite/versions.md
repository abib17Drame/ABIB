# Publier une version

Statut : Proposée

## Numéros
`2027.06.1` : année, mois, rang. Une version majeure change la base Fedora ou un contrat. Elle est annoncée 30 jours avant.

## Porte de sortie

| Contrôle | Qui |
|---|---|
| Tests d'image, de contrat et d'interface verts | machine |
| Banc matériel : aucune régression | machine et personne |
| Mise à jour depuis N−1 et N−2, retour vers N−1 | machine |
| Budgets bloquants respectés | machine |
| Parcours essentiels joués par quelqu'un qui n'a pas codé | personne |
| Textes français et anglais relus | une personne à l'aise dans chaque langue |
| Vulnérabilités critiques connues : aucune | machine et personne |
| Notes de version lisibles | personne |
| Signature | fondateur |

- **VER-001** : aucune exception NE DOIT porter sur la perte de données, la signature, le retour arrière ou l'accessibilité d'un parcours essentiel (C8). → revue
- **VER-002** : toute autre exception DOIT être écrite, datée, avec un responsable et une échéance. → revue
- **VER-003** : retirer une version du canal stable DOIT prendre moins de 15 min et avoir été répété. → S1
- **VER-004** : une version est définitivement finie quand son guide de reconstruction a été suivi avec succès par une autre personne. → revue

## Après la publication
Paliers de 10, 50, 100 %. Arrêt immédiat si un défaut bloquant est confirmé, même une seule fois, pour la perte de données ou l'échec de démarrage. Un incident donne un compte rendu sans coupable : faits, chronologie, ce qui a manqué dans les contrôles, contrôle ajouté.

## Scénarios
### VER-S1 : retrait
Étant donné une version diffusée à 10 %, quand elle est retirée, alors les machines qui ne l'ont pas préparée ne la voient plus et les autres peuvent revenir à la précédente.
