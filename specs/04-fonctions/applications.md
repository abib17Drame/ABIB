# APP : applications

Statut : Validée · Lot 2 · Dépend de : [Isolation](../02-securite/isolation.md), ADR-008

## But
Trouver, comprendre, installer, retirer. La v1 utilise COSMIC Store avec Flathub, sans le modifier. Ce que la boutique ne sait pas faire (accès en plus à une mise à jour, données gardées au retrait, applications abandonnées) vit dans la page « Applications et accès » des Réglages. Les mises à jour d'applications passent par ABIB, qui compare les permissions avant d'appliquer. Ce que COSMIC Store affiche réellement est à relever au lot 0. Si APP-002 n'y est pas tenable, la fiche d'installation devient une page des Réglages.

## Installées d'origine
Dossiers (COSMIC Files), Firefox, LibreOffice, Thunderbird, lecteur PDF, lecteur vidéo et musique, visionneuse d'images, calculatrice, éditeur de texte, terminal, appareil photo, numérisation. Chacune peut être retirée. Aucune n'est placée contre rémunération. Firefox et le lecteur PDF viennent de la clé d'installation, les autres de Flathub avec internet (ADR-080).

## Fiche
Dans l'ordre : nom et éditeur, ce qu'elle fait en une phrase, **ce à quoi elle accède**, taille totale avec dépendances, dernière mise à jour, licence, captures. La mention « vérifiée » n'apparaît que pour un éditeur vérifié par Flathub et dit ce qu'elle garantit : l'identité, pas la sécurité.

## Exigences
- **APP-001** : la taille annoncée DOIT inclure les dépendances, à 10 % près. → S1
- **APP-002** : les accès larges DOIVENT être affichés avant le bouton d'installation (ISO-002). → revue
- **APP-003** : une mise à jour qui demande un nouvel accès DOIT attendre l'accord. → S2
- **APP-004** : retirer une application DOIT proposer de garder ou d'effacer ses données, avec leur taille. → S3
- **APP-005** : une application NE DOIT PAS devenir l'application par défaut sans choix de l'utilisateur, ni une mise à jour changer ce choix. → S4
- **APP-006** : une application abandonnée ou retirée de Flathub DOIT être signalée. → revue
- **APP-007** : ouvrir un fichier sans application adaptée DOIT proposer jusqu'à trois choix libres. → revue
- **APP-008** : ouvrir un `.deb`, `.rpm`, `.exe`, `.apk` ou `.AppImage` DOIT expliquer ce que c'est et ce qui est possible. → S5
- **APP-009** : aucun classement payé, aucune évaluation inventée. → revue

## Scénarios
### APP-S1 : taille honnête
Étant donné une application de 40 Mo demandant 700 Mo de dépendances, quand sa fiche s'ouvre, alors « 740 Mo à télécharger » est affiché.
### APP-S2 : accès en plus
Étant donné une application installée sans réseau, quand sa nouvelle version le demande, alors l'ancienne continue de marcher jusqu'à la réponse.
### APP-S3 : retrait
Étant donné une application avec 2 Go de données, quand on la retire en gardant les données puis la réinstalle, alors elles sont retrouvées.
### APP-S4 : nouveau navigateur
Étant donné Firefox par défaut, quand on installe un autre navigateur, alors les liens s'ouvrent toujours dans Firefox.
### APP-S5 : fichier .deb
Étant donné un `.deb` téléchargé, quand on l'ouvre, alors on lit qu'il est fait pour un autre système et l'application équivalente est proposée si elle existe.
