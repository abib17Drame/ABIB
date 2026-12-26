# Stockage

Statut : Proposée

## Partitions

| Partition | Format | Taille | Contenu |
|---|---|---|---|
| ESP | FAT32 | 1 Go | shim, GRUB |
| `/boot` | ext4 | 2 Go | noyaux et initramfs, non chiffrés |
| Système et données | LUKS2 puis Btrfs | le reste | tout le reste |

`/boot` n'est pas chiffré. Conséquence assumée et écrite dans [Démarrage et chiffrement](../02-securite/demarrage-chiffrement.md).

## Sous-volumes

| Sous-volume | Points du Fil | Copie sur écriture | Raison |
|---|---|---|---|
| racine | non | oui | géré par bootc |
| `var` | non | oui | données des services |
| `var/log` | non | non | écritures fréquentes, reconstructible |
| `var/lib/containers`, `var/lib/libvirt` | non | oui | peut contenir la seule copie d'un travail |
| `var/lib/flatpak` | non | oui | se retélécharge |
| `home` | oui | oui | documents |
| `home/<compte>/.cache` | non | non | jetable |

Désactiver la copie sur écriture supprime aussi les sommes de contrôle : ce n'est accepté que pour des données reconstructibles. Le réglage se fait par attribut de dossier (`chattr +C`), car l'option de montage vaut pour tout le volume.

## Exigences

- **STO-001** : le système DOIT réserver assez d'espace pour ouvrir une session et supprimer des fichiers, même disque plein. → S1
- **STO-002** : les points du Fil DOIVENT être purgés automatiquement, du plus ancien au plus récent, dès que l'espace libre passe sous 10 % ou 10 Go, le plus petit des deux. → S1
- **STO-003** : une coupure de courant NE DOIT PAS altérer un fichier dont l'écriture était confirmée par `fsync`. → S2
- **STO-004** : une vérification Btrfs DOIT tourner chaque mois, sur secteur, machine inactive. Une corruption est nommée par fichier. → S3
- **STO-005** : la mémoire compressée `zram` DOIT être active avec une taille égale à la mémoire physique, plafonnée à 8 Go. → lint
- **STO-006** : aucune mise en échange vers un disque non chiffré n'est permise. → lint
- **STO-007** : `/etc` DOIT rester minimal. Un réglage ABIB vit dans `/usr` par défaut et dans le dossier de l'utilisateur quand il est modifié. → revue

## Migrations de données persistantes

`/var` est partagé entre la version courante et la précédente. Le retour arrière ne la ramène pas en arrière. Règle :

1. Une version ajoute un champ ou une table. Elle ne renomme et ne supprime rien.
2. La version N−1 lit les données écrites par N. Un test le prouve.
3. La suppression attend que N−1 ne soit plus proposée au retour.

- **STO-008** : toute migration DOIT passer le test « N écrit, N−1 lit, N relit ». → S4

Le retour arrière ramène l'ancien `/etc`. Sans précaution, un compte supprimé ou un mot de passe changé redeviendrait valable.

- **STO-009** : comptes, mots de passe, droits d'administration et révocations DOIVENT rester ceux de l'état le plus récent après tout changement de version, dans les deux sens. → S5

Mécanisme envisagé, à prouver au lot 0 : une copie de référence numérotée dans `/var/lib/abib/identites`, lisible par root seul, appliquée au tout début du démarrage si son numéro dépasse celui de `/etc`. Les connexions réseau suivent le même chemin.

Btrfs détecte la corruption. Il ne répare pas les données sans copie saine. Un historique local n'est pas une [sauvegarde](../04-fonctions/sauvegarde.md), et l'interface le dit.

## Scénarios

### STO-S1 : disque plein
Étant donné un SSD rempli à 97 % avec 20 séries de points,
quand l'utilisateur ouvre sa session,
alors le bureau s'affiche, les points anciens sont purgés et la suppression d'un fichier fonctionne.

### STO-S2 : cent coupures
Étant donné le SSD d'entrée de gamme du banc sous écriture continue,
quand l'alimentation est coupée 100 fois,
alors le système monte à chaque fois et aucun fichier confirmé n'est altéré.

### STO-S3 : bloc corrompu
Étant donné un fichier dont un bloc est altéré volontairement,
quand la vérification s'exécute,
alors un avis nomme le fichier et propose le dernier point ou la dernière sauvegarde saine.

### STO-S4 : aller-retour de version
Étant donné des données créées par N−1,
quand N migre, que l'on revient à N−1 puis à N,
alors aucune donnée n'est perdue et les trois démarrages réussissent.

### STO-S5 : compte supprimé
Étant donné un compte créé sous N−1, puis supprimé sous N avec un changement du mot de passe administrateur,
quand la machine revient à N−1, automatiquement ou par choix,
alors le compte n'existe toujours pas et seul le nouveau mot de passe est accepté.
