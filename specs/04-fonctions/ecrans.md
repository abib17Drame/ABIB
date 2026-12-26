# AFF : écrans

Statut : Proposée · Lot 2 · Dépend de : cosmic-comp, [Échéances](echeances.md)

## But
Brancher un écran et travailler.

## Exigences
- **AFF-001** : un écran branché DOIT afficher une image en moins de 3 s, sans action. → S1
- **AFF-002** : la disposition DOIT être retenue pour chaque ensemble d'écrans. → S1
- **AFF-003** : au premier branchement, ABIB demande : étendre, dupliquer ou écran externe seul. Au clavier aussi. → revue
- **AFF-004** : un changement DOIT revenir seul après 15 s sans confirmation (REG-004). → revue
- **AFF-005** : l'échelle de 100 à 200 % par pas de 25 DOIT être possible par écran, sans contrôle coupé. → S2
- **AFF-006** : les applications X11 peuvent être floues à une échelle fractionnaire. Le détail de l'application le dit. → revue
- **AFF-007** : lumière chaude le soir, réglable et avec échéance. Aucune promesse sur le sommeil. → revue
- **AFF-008** : capot fermé avec écran externe et secteur, la session DOIT continuer. → S3
- **AFF-009** : si aucun écran ne répond, une nouvelle détection et un mode d'affichage simple DOIVENT être tentés. Un pilote ne se recharge pas sous une session ouverte. → revue
- **AFF-010** : VGA par adaptateur DOIT être au banc : beaucoup de salles l'utilisent encore. → revue

## Scénarios
### AFF-S1 : la même salle demain
Étant donné un projecteur réglé hier en miroir 1280 × 800, quand on le rebranche, alors le même réglage revient en moins de 3 s.
### AFF-S2 : échelles mêlées
Étant donné un portable à 125 % et un écran à 100 %, quand une fenêtre passe de l'un à l'autre, alors sa taille apparente reste stable et le texte est net.
### AFF-S3 : capot fermé
Étant donné le secteur et un écran externe, quand on ferme le capot, alors aucune fenêtre n'est perdue.
