# SEC : secours

Statut : Proposée · Lot 1 · Dépend de : [Mises à jour](mises-a-jour.md), [Chiffrement](../02-securite/demarrage-chiffrement.md)

## But
Quand rien ne démarre, offrir une issue à une personne seule et inquiète.

## Où
Au menu de démarrage (touche affichée pendant 2 s) et sur la clé d'installation. L'environnement est graphique, au clavier d'abord, en français et en anglais, avec lecteur d'écran.

## Actions, dans cet ordre
1. Démarrer la version précédente. 2. Vérifier et expliquer. 3. Copier mes documents sur un disque. 4. Réparer le démarrage. 5. Réinstaller le système en gardant les documents. 6. Tout effacer.

L'ordre va du plus sûr au plus grave. Les deux dernières portent le signe d'irréversibilité adapté.

## Exigences
- **SEC-001** : aucune action NE DOIT écrire sur le disque avant d'avoir décrit ce qu'elle changera. → S1
- **SEC-009** : l'inspection DOIT verrouiller le périphérique en lecture seule avant de l'ouvrir (`blockdev --setro`, LUKS `--readonly`, Btrfs `ro,rescue=nologreplay`). Un montage `ro` seul rejoue le journal et écrit. L'interface dit que les toutes dernières modifications peuvent alors manquer. → S1
- **SEC-002** : la copie de documents DOIT fonctionner sur un volume endommagé, en lecture seule, et lister les fichiers illisibles. → S2
- **SEC-003** : réparer le démarrage DOIT reconstruire les entrées UEFI et l'ESP sans toucher aux autres systèmes. → S3
- **SEC-004** : réinstaller DOIT conserver le dossier personnel, et le prouver : nombre, empreintes, propriétaires, droits, ACL, liens et contextes SELinux. → S4
- **SEC-005** : le Secours DOIT demander la phrase de passe ou la clé de récupération. Sans elle, il NE DOIT permettre ni lecture ni effacement. → S5
- **SEC-006** : le Secours installé NE DOIT PAS être remplacé par une version qui n'a pas démarré avec succès. → revue
- **SEC-007** : un diagnostic DOIT pouvoir être enregistré sur une clé, sans donnée personnelle. → revue
- **SEC-008** : un terminal est accessible, derrière un choix explicite. → revue

## Scénarios
### SEC-S1 : regarder sans toucher
Étant donné un disque arrêté par une coupure, avec un journal Btrfs en attente, quand on entre au Secours, vérifie et ressort, alors aucun octet n'a changé.
### SEC-S2 : disque mourant
Étant donné des données illisibles mais une arborescence intacte, quand on copie, alors tout le lisible est copié et le reste est listé. Étant donné une arborescence abîmée, alors ce qui est retrouvé est copié et l'interface dit que l'étendue de la perte est inconnue. Étant donné un en-tête LUKS détruit, alors elle dit que la lecture est impossible.
### SEC-S3 : Windows a pris la place
Étant donné un ordre de démarrage écrasé, quand on répare, alors ABIB et Windows démarrent.
### SEC-S4 : réinstaller
Étant donné 8 412 fichiers personnels, quand on réinstalle en gardant les documents, alors 8 412 fichiers sont comptés, leur empreinte est identique, et deux comptes recréés dans l'ordre inverse n'accèdent chacun qu'à leurs fichiers.
### SEC-S5 : voleur
Étant donné une machine volée, quand on ouvre le Secours, alors sans la clé il ne lit ni n'efface rien. Limite dite dans l'aide : personne ne peut empêcher un voleur d'effacer le disque avec sa propre clé USB. Un propriétaire qui a tout oublié passe par la clé d'installation.
