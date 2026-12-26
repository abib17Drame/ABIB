# AUD : son, caméra, captures

Statut : Proposée · Lot 2 · Dépend de : PipeWire, WirePlumber, [Témoin](temoin.md)

## But
Le son sort au bon endroit. La captation est toujours visible.

## Exigences
- **AUD-001** : brancher un casque DOIT y envoyer le son en moins de 1 s. Le débrancher DOIT couper aussitôt les haut-parleurs, puis mettre en pause les lecteurs qui l'acceptent. Un geste rend le son. → S1
- **AUD-002** : la sortie choisie pour un appareil DOIT être retenue. → revue
- **AUD-003** : un casque Bluetooth DOIT passer en mode appel puis revenir en qualité musique sans intervention. → S2
- **AUD-004** : chaque application DOIT avoir son volume. → revue
- **AUD-005** : le volume DOIT s'arrêter à 100 %. Aller au-delà est un choix séparé, avec l'avertissement sur l'audition. → revue
- **AUD-006** : couper le micro du système DOIT couper toutes les applications, et la touche du clavier le reflète. → revue
- **AUD-007** : `Impr` DOIT permettre écran, fenêtre, zone, image ou vidéo, entièrement au clavier. → S3
- **AUD-008** : une capture va dans Images et dans le presse-papiers. Elle NE DOIT contenir ni la Barre ni les avis, sauf demande. → S3
- **AUD-009** : un partage d'écran DOIT montrer ce qui est partagé, rester signalé et s'arrêter depuis la Barre. → S4
- **AUD-010** : les surfaces sensibles d'ABIB (mots de passe, QR du Wi-Fi, avis) NE DOIVENT PAS apparaître dans une capture. Aucun protocole courant ne permet de le promettre pour les autres applications. → revue
- **AUD-011** : la vidéo 1080p DOIT être décodée par le matériel quand il le peut. Le format et l'état sont visibles dans les détails. → mesure
- **AUD-012** : ABIB NE DOIT pas promettre la lecture d'un format dont les brevets ou la licence ne sont pas réglés. Voir [Licences](../06-projet/licences-droit.md). → revue

## Scénarios
### AUD-S1 : en bibliothèque
Étant donné une vidéo au casque, quand le câble est arraché, alors aucun son ne sort des haut-parleurs.
### AUD-S2 : appel
Étant donné de la musique sur un casque Bluetooth, quand un appel commence puis finit, alors le micro du casque marche et la qualité revient en moins de 3 s.
### AUD-S3 : capture au clavier
Étant donné un avis affiché, quand on capture une zone au clavier, alors l'image contient la zone exacte, sans l'avis.
### AUD-S4 : fin de partage
Étant donné un partage d'écran, quand on l'arrête depuis la Barre, alors l'image distante se fige ou disparaît en moins de 500 ms.
