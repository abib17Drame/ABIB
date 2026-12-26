# SAU : sauvegarde

Statut : Proposée · Lot 4 · Dépend de : [Stockage](../01-architecture/stockage.md)

## But
Retrouver ses documents après un vol, une panne ou une erreur. Une sauvegarde jamais restaurée n'est pas une sauvegarde : ABIB teste la restauration.

## Principe
Moteur existant et éprouvé (restic, à confirmer au lot 0). Données chiffrées et dédupliquées. Destinations : disque externe, partage réseau, stockage compatible S3 choisi par l'utilisateur. ABIB ne fournit pas de stockage.

## Exigences
- **SAU-001** : brancher un disque inconnu PEUT proposer la sauvegarde, une seule fois par disque. → revue
- **SAU-002** : le format DOIT être lisible sans ABIB, avec l'outil libre d'origine, et la procédure est imprimable. → S1
- **SAU-003** : la clé de sauvegarde DOIT être différente du mot de passe de session et sa conservation vérifiée. → S1
- **SAU-004** : après chaque sauvegarde, un échantillon DOIT être restauré et comparé. Une vérification complète est proposée chaque mois. → S2
- **SAU-005** : l'interface DOIT distinguer trois dates : sauvegarde terminée, échantillon restauré, intégrité complète vérifiée. Le mot « vérifiée » est réservé à la troisième. → S2, S3
- **SAU-006** : une interruption NE DOIT PAS abîmer les sauvegardes précédentes. → S4
- **SAU-007** : ce qui n'est pas sauvegardé DOIT être listé : caches, corbeille, applications. Une machine virtuelle est sauvegardée éteinte, sinon signalée comme non sauvegardée. → revue
- **SAU-008** : restaurer NE DOIT rien écraser sans choix explicite. → S1
- **SAU-009** : sans sauvegarde depuis 30 jours, un avis discret par mois au plus. → revue

## Scénarios
### SAU-S1 : machine volée
Étant donné un disque de sauvegarde, la clé et une machine neuve, quand on restaure, alors les documents et réglages reviennent et l'empreinte de 1 000 fichiers est identique.
### SAU-S2 : disque menteur
Étant donné une altération hors de l'échantillon, quand seul l'échantillon est contrôlé, alors l'interface n'écrit pas « vérifiée ». Quand la vérification complète passe, alors les fichiers touchés sont nommés et l'avis est important.
### SAU-S3 : échecs répétés
Étant donné trois échecs après un succès le 3, quand on ouvre la page, alors on lit « Dernière sauvegarde terminée : le 3 », la date de la dernière vérification complète et la cause des échecs.
### SAU-S4 : débranché en plein travail
Étant donné une sauvegarde à 40 %, quand le disque est retiré, alors la précédente se restaure et la suivante reprend.
