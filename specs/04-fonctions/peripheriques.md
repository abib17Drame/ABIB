# PER : périphériques

Statut : Proposée · Lot 2 · Dépend de : BlueZ, udev, `fwupd`

## But
Brancher, comprendre, utiliser, retirer sans dommage.

## Exigences
- **PER-001** : un périphérique branché DOIT devenir utilisable ou expliquer pourquoi il ne l'est pas. Le silence est un défaut. → S1
- **PER-002** : un micrologiciel manquant DOIT être nommé. → S1
- **PER-003** : session verrouillée, tout nouveau périphérique USB ou Thunderbolt DOIT rester bloqué jusqu'au déverrouillage. Exceptions : celui qui vient d'être débranché, et un clavier s'il n'en reste aucun ayant les touches A à Z. Les boutons d'alimentation comptent comme claviers pour Linux, pas pour cette règle. → S2
- **PER-004** : aucun contenu de clé ou de carte NE DOIT s'exécuter ou s'ouvrir seul. Montage en `nosuid,nodev,noexec`. → S3
- **PER-005** : l'aide DOIT dire que `noexec` réduit le risque sans l'annuler, car un interpréteur peut lire un script. → revue
- **PER-006** : l'appairage Bluetooth DOIT montrer et comparer le code. La visibilité dure 3 min. → revue
- **PER-007** : un casque ou une souris connus DOIVENT se reconnecter en moins de 5 s après la veille. → mesure
- **PER-008** : un téléphone Android DOIT exposer ses fichiers, un iPhone ses photos, après accord sur le téléphone. → revue
- **PER-009** : manettes, tablettes graphiques et clés FIDO2 DOIVENT marcher dans les applications isolées qui en ont l'accès. → revue
- **PER-010** : la carte graphique dédiée DOIT dormir au repos. Une application peut la demander. → mesure

## Scénarios
### PER-S1 : dongle inconnu
Étant donné un adaptateur Wi-Fi sans micrologiciel libre, quand on le branche, alors ABIB affiche son modèle exact, la raison et ce qui existe.
### PER-S2 : clé piégée
Étant donné une session verrouillée, quand un appareil se déclare clavier et envoie des frappes, alors aucune n'est reçue. Étant donné une carte réseau USB branchée au même moment, alors elle reste inactive. Étant donné un PC de bureau dont l'unique clavier est remplacé, alors le nouveau permet d'ouvrir la session.
### PER-S3 : clé avec lancement automatique
Étant donné une clé avec `autorun.inf` et un exécutable, quand on la branche, alors seul un avis discret apparaît.
