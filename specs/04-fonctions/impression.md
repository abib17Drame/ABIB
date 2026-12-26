# IMP : impression et numérisation

Statut : Proposée · Lot 2 · Dépend de : CUPS, `sane-airscan`

## But
Imprimer un mémoire la veille du rendu, sans chercher un pilote.

## Exigences
- **IMP-001** : une imprimante IPP Everywhere ou AirPrint, en réseau ou en USB, DOIT être utilisable en moins de 30 s sans pilote. → S1
- **IMP-002** : pour un modèle ancien, ABIB DOIT dire si un pilote libre existe et l'installer comme application d'impression isolée quand elle existe. → S2
- **IMP-003** : un travail bloqué DOIT nommer la cause : papier, encre, hors ligne, format, avec une action. → S3
- **IMP-004** : annuler un travail DOIT arrêter l'envoi en moins de 5 s. → S3
- **IMP-005** : A4 est le format par défaut. Un document Letter est ajusté, avec mention. → revue
- **IMP-006** : l'aperçu DOIT montrer recto verso, pages par feuille et zones coupées. → revue
- **IMP-007** : une imprimante ajoutée sur un réseau NE DOIT PAS être utilisée sur un autre réseau du même nom sans accord. → revue
- **IMP-008** : numériser plusieurs pages en un seul PDF DOIT demander trois actions au plus, par vitre ou chargeur. → S4
- **IMP-009** : la reconnaissance de texte PEUT être proposée, en local. → revue
- **IMP-010** : le service d'impression NE DOIT PAS écouter sur le réseau. → revue

## Scénarios
### IMP-S1 : imprimante du département
Étant donné une imprimante IPP sur le même réseau, quand on imprime 10 pages recto verso, alors elles sortent sans installation.
### IMP-S2 : vieux modèle USB
Étant donné un modèle sans pilote libre, quand on le branche, alors ABIB le dit clairement et propose le PDF.
### IMP-S3 : bourrage
Étant donné un bourrage à la page 4, quand on ouvre l'état, alors la cause est nommée et l'on peut reprendre à la page 4 ou annuler.
### IMP-S4 : trois pages
Étant donné trois feuilles sur la vitre, quand on les numérise l'une après l'autre, alors un seul PDF de trois pages droites est créé.
