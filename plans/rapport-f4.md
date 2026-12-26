# Rapport F4 : le disque

**Question.** Btrfs et le Fil résistent-ils sur un petit SSD ?

**Seuil fixé avant** ([lot 0](../specs/06-projet/lot-0.md)) : 97 % plein, 100 coupures réelles, zéro volume perdu, connexion possible.

**Matériel et versions.** Machines virtuelles jetables de GitHub, noyaux 7.0.0-1020-azure et 7.0.0-1018-aws. Volume Btrfs de 3 Gio, `noatime,compress=zstd:1`. Aucun SSD réel.

**Méthode.** Le noyau note chaque écriture du disque (`dm-log-writes`). Le volume est rempli, puis 40 documents sont réécrits et clonés par le protocole d'ABIB. Pour chaque coupure, on rejoue le journal jusqu'au dernier vidage confirmé, puis on garde au hasard 60 % des écritures suivantes. On contrôle ensuite `btrfs check`, le montage, la somme de chaque document confirmé, la lecture des points, une écriture de session et une suppression. Reproduire : workflow `disque`, ou `outils/epreuve_disque.py` sur une machine jetable.

## Mesures

| Série, 100 coupures chacune | Rempli à | Volumes perdus | Documents altérés | Connexions impossibles |
|---|---|---|---|---|
| graine 1, sans réserve | 100 % | 0 | 0 | **100** |
| graine 2, sans réserve | 99,6 % | 0 | 0 | 0 |
| graine 1, réserve de 128 Mo | 98,7 % | 0 | 0 | 0 |
| graine 1, réserve | 100 % | 0 | 0 | 0, réserve rendue 98 fois |
| graine 2, réserve | 99,3 % | 0 | 0 | 0 |
| graine 1, réserve, disque menteur ajouté | 97,7 % | 0 | 0 | 0 |
| graine 2, réserve, disque menteur ajouté | 99,4 % | 0 | 0 | 0 |
| graine 1, mêmes réglages, seconde fois | 98,6 % | 0 | 0 | 0 |
| graine 1, script final | 100 % (99,96) | 0 | 0 | 0, réserve rendue 60 fois |
| graine 2, script final | 98,7 % | 0 | 0 | 0 |

Contrôle du banc : un disque simulé qui perd des écritures déjà confirmées est pris 47 fois sur 50. Le banc sait donc voir une perte.

Une huitième série s'est arrêtée pendant le remplissage : Btrfs a refusé une écriture alors que `statvfs` annonçait moins de 97 %. Le script s'arrête maintenant au refus et le note.

Une neuvième série n'a confirmé aucun document : le remplissage n'avait rien laissé, et chaque écriture était refusée proprement. Le script supprime maintenant un fichier dans ce cas, comme le ferait une personne.

## Verdict

**Partie virtuelle réussie, avec une réserve de place. Épreuve non tranchée** : le seuil demande des coupures réelles, qu'aucun agent ne lance (TST-006).

## Ce que cela change

- La place réservée de STO-001 est indispensable. Sans elle, un disque plein interdit d'ouvrir une session. Voir ADR-018.
- `statvfs` ne suffit pas pour décider de purger. Un refus `ENOSPC` compte aussi, même quand il annonce de la place.

## Pas mesuré

SSD réel, son micrologiciel et ses mensonges éventuels. Écriture déchirée à l'intérieur d'un bloc. LUKS sous Btrfs. Noyau de l'image. Montée du bureau complet sur un disque plein : ici, une écriture d'un mégaoctet en tient lieu.
