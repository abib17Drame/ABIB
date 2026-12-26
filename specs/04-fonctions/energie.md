# ENE : énergie

Statut : Proposée · Lot 2 · Dépend de : UPower, logind, noyau

## But
Fermer le capot sans y penser. Savoir ce qui vide la batterie.

## Le choix sur l'hibernation
Le verrouillage du noyau, actif avec Secure Boot, bloque l'hibernation. ABIB garde Secure Boot. À batterie critique, la machine s'éteint proprement après avoir prévenu.

## Exigences
- **ENE-001** : 100 cycles de veille DOIVENT réussir sur chaque machine du banc, avec Wi-Fi, son et Bluetooth au réveil. → S1
- **ENE-002** : la perte en veille DOIT rester sous 1,5 % par heure. Au-dessus, la machine est signalée dans sa fiche. → mesure
- **ENE-003** : le réveil DOIT afficher le verrou en moins de 2 s. → mesure
- **ENE-004** : à 10 %, un avis. À 5 %, un avis important avec « Enregistre ton travail ». À 3 %, extinction annoncée 60 s avant, annulée si le secteur revient. En veille, un réveil programmé contrôle la batterie et éteint proprement avant épuisement. → S2
- **ENE-011** : l'aide et l'avis à 5 % DOIVENT dire que le travail non enregistré est perdu à l'extinction, sauf si l'application garde elle-même un brouillon. → revue
- **ENE-005** : une application qui empêche la veille DOIT être nommée, et l'utilisateur peut passer outre. → S3
- **ENE-006** : la limite de charge à 80 % DOIT être proposée quand le matériel la permet, avec « Charger à 100 % cette fois ». → revue
- **ENE-007** : l'autonomie affichée DOIT être arrondie à 10 min et absente tant que la mesure n'est pas stable. → revue
- **ENE-008** : la consommation par application est une estimation et DOIT être présentée ainsi. → revue
- **ENE-009** : trois profils : économie, équilibré, performance. Le profil économie suspend index, vérifications et téléchargements. → revue
- **ENE-010** : capot fermé dans un sac, la machine NE DOIT PAS se réveiller seule, hors contrôle de batterie de moins de 10 s, écran éteint. → S1

## Scénarios
### ENE-S1 : cent siestes
Étant donné chaque machine du banc, quand elle fait 100 cycles puis passe 8 h capot fermé, alors aucun réveil spontané et tous les périphériques répondent.
### ENE-S2 : fin de batterie
Étant donné 3 % et un document ouvert, quand le compte à rebours commence puis que le secteur revient, alors l'extinction est annulée. Étant donné une veille entamée à 12 %, quand la batterie approche 3 %, alors la machine s'éteint proprement et le système de fichiers est sain.
### ENE-S3 : veille empêchée
Étant donné une vidéo en pause qui bloque la veille, quand le délai passe, alors le lecteur est nommé dans la Barre et « Veille quand même » fonctionne.
