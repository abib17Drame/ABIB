# FIC : fichiers

Statut : Proposée · Lot 2 · Dépend de : [Fil](fil.md), [Stockage](../01-architecture/stockage.md)

## But
Ranger, retrouver, déplacer, sans perdre. La v1 utilise COSMIC Files, complété par le Fil et les jetons ABIB. ABIB n'écrit pas de gestionnaire de fichiers en v1.

## Exigences
- **FIC-001** : une copie DOIT être vérifiée, reprendre après une erreur et NE DOIT laisser aucun fichier partiel sous le nom final. → S1
- **FIC-002** : un conflit de nom DOIT montrer taille, date et aperçu des deux fichiers. L'option par défaut garde les deux. → S2
- **FIC-003** : supprimer DOIT envoyer à la corbeille. La suppression définitive nomme le nombre et la taille. → revue
- **FIC-004** : la corbeille DOIT restaurer à l'emplacement d'origine, dossier recréé si besoin. → S3
- **FIC-005** : les fichiers de plus de 30 jours en corbeille NE DOIVENT être effacés que si l'utilisateur l'a demandé. → revue
- **FIC-006** : « Éjecter » DOIT attendre la fin réelle des écritures et afficher ce qui reste. → S4
- **FIC-007** : les fichiers cachés d'une clé USB venue de Windows DOIVENT être signalés, car des dossiers masqués sont un signe fréquent d'infection. → S5
- **FIC-008** : un exécutable ou un script NE DOIT jamais se lancer par double-clic. → S5
- **FIC-009** : exFAT, FAT32, NTFS, ext4 et Btrfs DOIVENT être lus. Un NTFS mal fermé s'ouvre en lecture seule, avec la raison. → S6
- **FIC-010** : les noms refusés par la destination (`: ? *` sur exFAT) DOIVENT être signalés avant la copie. → revue
- **FIC-011** : le partage local direct entre deux appareils DOIT être fermé par défaut, ouvert pour un temps, et demander l'accord du destinataire. → revue
- **FIC-012** : un dossier de 10 000 éléments DOIT s'afficher en moins de 1 s. → mesure

## Scénarios
### FIC-S1 : clé arrachée
Étant donné une copie de 2 Go vers une clé, quand la clé est retirée à 60 %, alors l'original est intact, le fichier partiel est identifié comme tel et la reprise est proposée.
### FIC-S2 : même nom
Étant donné deux « Facture.pdf » différents, quand on copie, alors `Entrée` garde les deux avec des noms distincts.
### FIC-S3 : dossier disparu
Étant donné un fichier supprimé puis son dossier supprimé, quand on restaure le fichier, alors le dossier est recréé.
### FIC-S4 : éjection
Étant donné 500 Mo encore en mémoire, quand on éjecte, alors l'interface indique le reste et annonce la fin seulement une fois écrit.
### FIC-S5 : clé du cybercafé
Étant donné une clé avec dossiers masqués et raccourcis `.lnk` à leur nom, quand on l'ouvre, alors les vrais dossiers sont visibles, les raccourcis sont signalés, rien ne s'exécute et rien n'est supprimé sans accord.
### FIC-S6 : Windows en veille
Étant donné une partition NTFS laissée en démarrage rapide, quand on l'ouvre, alors la lecture marche, l'écriture est refusée et la marche à suivre sous Windows est donnée.
