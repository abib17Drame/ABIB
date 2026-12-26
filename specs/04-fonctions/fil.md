# FIL : le Fil

Statut : Proposée · Lot 3 · Dépend de : [Stockage](../01-architecture/stockage.md), [Contrats](../01-architecture/contrats.md)

## But
Revenir en arrière sans avoir rien préparé. `Super+Z` montre l'histoire de ce que l'on a sous les yeux.

## Ce qui est couvert
| Objet | Moment du point | Limite |
|---|---|---|
| Fichiers des dossiers suivis | peu après chaque enregistrement observé | 200 Mo par fichier, réglable |
| Réglages ABIB et COSMIC | à chaque changement | réglages exposés seulement |
| Déplacement, renommage, suppression dans Dossiers | à l'action | voir [FIC](fichiers.md) |
| Coupure réseau, permission modifiée | à l'action | |

Non couvert, et dit dans le Tiroir : contenu non enregistré, fichiers en ligne, bases internes des applications, clés USB, messages envoyés.

Dossiers suivis par défaut : Documents, Bureau, Images, Téléchargements. Chacun se retire ou s'ajoute.

## Fonctionnement
1. `abib-fil` surveille les dossiers suivis par `inotify`, sans privilège.
2. À la première rencontre d'un fichier, il en crée un clone Btrfs (`FICLONE`). C'est l'état de départ. Sans lui, la première modification serait irrécupérable, car l'alerte arrive après l'écriture.
3. À chaque fermeture en écriture ou renommage par-dessus, il crée un nouveau clone et une ligne en base.
   Deux écritures très rapprochées peuvent ne donner qu'un point. Seul un point confirmé en base existe, et l'interface ne promet que ceux-là.
4. Deux enregistrements à moins de 30 s se regroupent. L'état de départ est toujours gardé.

Un clone ne copie pas les données. L'espace consommé est celui des différences, mesuré et affiché.

## Conservation
Tout pendant 24 h, un point par heure pendant 7 jours, un par jour pendant 60 jours, dans la limite de 10 % du disque. Purge selon STO-002.

## Exigences
- **FIL-001** : restaurer DOIT créer d'abord un point de l'état actuel. Restaurer s'annule donc, et ce point est protégé de la purge pendant 24 h. Sans place pour lui, la restauration sur place est refusée. → S1, S7
- **FIL-002** : `Super+Z` DOIT s'ouvrir sur l'application active et, si le document est identifiable, sur ce document. → S1
- **FIL-003** : le Tiroir DOIT montrer un aperçu avant restauration : texte comparé, image, ou premières pages. → S2
- **FIL-004** : si le fichier est ouvert, le Fil DOIT proposer « Restaurer une copie à côté » et NE DOIT PAS remplacer sous l'application. → S3
- **FIL-011** : restaurer sur place DOIT échanger les deux fichiers en une opération (`renameat2`, `RENAME_EXCHANGE`). Le fichier retiré devient le point « avant ». Une écriture arrivée entre-temps est donc gardée. → S7
- **FIL-005** : les points DOIVENT être lisibles par leur seul propriétaire et inaccessibles aux applications isolées. → S4
- **FIL-006** : « Oublier ce fichier » DOIT supprimer tous ses points. Un fichier marqué privé n'est jamais suivi. → S5
- **FIL-007** : un point manqué (surveillance saturée, service arrêté) DOIT apparaître comme un trou daté. → S6
- **FIL-008** : la capture d'un fichier de 100 Mo DOIT durer moins de 50 ms et ne jamais ralentir l'enregistrement. → mesure
- **FIL-009** : l'espace occupé DOIT être affiché et réglable. → revue
- **FIL-010** : le Fil NE DOIT jamais être appelé « sauvegarde ». Il ne protège ni du vol ni de la panne du disque. → lint

## Tiroir
```text
Mémoire.odt                                       gardé 60 jours
──────────────────────────────────────────────────────────────
Maintenant       48 pages
14:02            47 pages    3 paragraphes de moins
▌11:20           52 pages    + « Chapitre 3 », 5 pages          ← ici
9:10 à 9:25      aucun état gardé, service arrêté
hier 18:40       44 pages
──────────────────────────────────────────────────────────────
Entrée  Revenir à 11:20      C  Copie à côté      Échap  Fermer
```
Document ouvert : `Entrée` ouvre la copie à côté, et la ligne du bas dit « Pour remplacer, ferme-le ». Voir l'[écran de référence](../03-design/ecrans-reference.md).

Clavier : flèches, `Espace` pour l'aperçu, `Entrée`, `C`, `Suppr` pour oublier un point. Souris : clic, double-clic pour l'aperçu. Tactile : mêmes boutons visibles.

## États
`Actif`, `Suspendu` (hachuré, avec fin), `Arrêté` (avec raison), `Espace insuffisant`, `Dossier non pris en charge`.

## Abus
Un clone peut garder un secret que l'on croit supprimé. D'où FIL-006 et une mention lors d'une suppression définitive. L'effacement d'un fichier dans Dossiers propose « et son histoire ».

## Scénarios
### FIL-S1 : le chapitre effacé
Étant donné un document enregistré sans son chapitre 3 à 14:02, quand l'utilisateur tape `Super+Z`, choisit 11:20 et valide, puis restaure « avant la restauration », alors les deux états sont intacts et chaque geste prend moins de 2 s.
### FIL-S2 : comparer
Étant donné deux points d'un document ODT, quand on demande l'aperçu, alors les paragraphes ajoutés et retirés sont visibles sans ouvrir LibreOffice.
### FIL-S3 : document ouvert
Étant donné le document ouvert dans LibreOffice, quand on restaure, alors une copie datée apparaît à côté et l'original n'est pas touché.
### FIL-S4 : application isolée
Étant donné un Flatpak ayant accès à Documents, quand il cherche les points, alors il ne les trouve pas.
### FIL-S5 : oublier
Étant donné un fichier avec 12 points, quand on choisit « Oublier », alors aucun clone ni aperçu ne subsiste.
### FIL-S6 : trou
Étant donné `abib-fil` arrêté pendant 15 min, quand on ouvre le Tiroir, alors l'intervalle est indiqué.
### FIL-S7 : écriture concurrente
Étant donné un programme qui réécrit le fichier sans arrêt, quand on restaure 1 000 fois, alors chaque contenu présent avant l'échange se retrouve dans un point et aucun fichier n'est tronqué.
