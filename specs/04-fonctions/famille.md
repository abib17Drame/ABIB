# FAM : famille

Statut : Proposée · Lot 4 · Dépend de : [Comptes](comptes.md), `malcontent`

## But
Aider un parent à poser un cadre, avec l'enfant et non dans son dos.

## Principe
Pas de surveillance cachée. L'enfant voit les règles qui le concernent. ABIB ne donne pas au parent le contenu des messages ni l'historique détaillé.

## Exigences
- **FAM-001** : les règles DOIVENT être visibles par l'enfant dans ses propres réglages. → S1
- **FAM-002** : horaires et durée quotidienne DOIVENT s'appliquer après redémarrage et changement d'heure manuel. → S2
- **FAM-003** : à la fin du temps, 5 min de prévenance, puis verrouillage sans fermer les documents. → S2
- **FAM-004** : l'installation d'applications DOIT suivre l'âge fourni par leurs éditeurs, avec demande au parent sur place. → revue
- **FAM-005** : le filtrage du web repose sur un DNS choisi. L'aide DOIT dire qu'il se contourne et ne remplace pas une discussion. → revue
- **FAM-006** : le parent PEUT accorder du temps en plus avec son mot de passe, comme une [échéance](echeances.md). → S1
- **FAM-007** : à la majorité, ou sur décision du parent, toutes les règles DOIVENT pouvoir être retirées en une fois. → revue

## Scénarios
### FAM-S1 : finir un devoir
Étant donné une limite atteinte, quand le parent accorde 30 min, alors la session se rouvre au même point et la règle normale revient ensuite.
### FAM-S2 : horloge reculée
Étant donné une limite à 21:00, quand l'enfant change l'heure ou redémarre, alors la limite tient.
