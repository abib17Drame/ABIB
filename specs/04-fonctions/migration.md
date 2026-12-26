# MIG : venir d'un autre système

Statut : Proposée · Lot 4 · Dépend de : [Fichiers](fichiers.md), [Installation](installation.md)

## But
Arriver avec ses documents et retrouver ses repères.

## Exigences
- **MIG-001** : avant l'installation, ABIB DOIT proposer une liste à cocher : documents, favoris, mots de passe, clé BitLocker, licences. → revue
- **MIG-002** : l'import depuis un disque Windows DOIT lire en lecture seule et copier vers ABIB, jamais déplacer. → S1
- **MIG-003** : favoris et mots de passe des navigateurs passent par les fonctions d'import des navigateurs eux-mêmes. ABIB NE DOIT PAS déchiffrer de mots de passe. → revue
- **MIG-004** : la Recherche DOIT connaître les noms d'ailleurs : « Panneau de configuration », « Gestionnaire des tâches », « Finder ». → S2
- **MIG-005** : `Ctrl+Alt+Suppr`, `Alt+F4`, `Alt+Tab` et `Ctrl+Maj+Échap` DOIVENT avoir l'effet attendu. → S2
- **MIG-006** : les documents Word, Excel et PowerPoint DOIVENT s'ouvrir avec des polices de même encombrement. Les limites connues de LibreOffice sont dites. → S3
- **MIG-007** : revenir en arrière DOIT être documenté : recréer une clé Windows, récupérer ses fichiers. → revue

## Scénarios
### MIG-S1 : ancien disque
Étant donné un disque Windows en USB avec 40 Go de documents, quand on importe, alors le compte et les empreintes concordent et le disque source est inchangé.
### MIG-S2 : vieux réflexes
Étant donné une personne venue de Windows, quand elle tape `Ctrl+Maj+Échap` puis cherche « désinstaller un programme », alors elle arrive aux applications actives, puis à la page de retrait.
### MIG-S3 : mémoire de 60 pages
Étant donné un `.docx` de 60 pages en Calibri, quand on l'ouvre, alors le nombre de pages varie d'une au plus et la table des matières est juste.
