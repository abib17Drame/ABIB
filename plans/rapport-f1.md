# Rapport F1 : l'image

**Question.** Peut-on construire, signer, installer, mettre à jour et revenir ?

**Seuil fixé avant** ([lot 0](../specs/06-projet/lot-0.md)) : trois images successives, 100 interruptions en machine virtuelle, 30 allers-retours de données, zéro perte, image non signée refusée.

**Matériel et versions.** Machines virtuelles QEMU/KVM de GitHub, micrologiciel UEFI avec Secure Boot actif, disque virtuel de l'épreuve, sans chiffrement. Image ABIB construite dans la même exécution, signée d'une clé qui naît et meurt avec elle. Partitions de la [spec du stockage](../specs/01-architecture/stockage.md) : `/boot` en ext4, racine en Btrfs.

**Méthode.** `outils/epreuve_image.py` installe l'image depuis un registre signé, la met à jour de A vers B puis C, change des comptes entre deux versions, revient, puis propose une version volontairement cassée. Les coupures arrêtent la machine sans prévenir, à un instant tiré au sort pendant une mise à jour. Au réveil, on contrôle la version, les fichiers et les comptes. Reproduire : workflows `image` et `coupures`. Chiffres du commit `a373fec` (exécutions 51952995374 et 51952996433) et du commit `7497ad6` (51927860622 et 51927860555).

## Mesures

| Mesure | Seuil | `7497ad6` | `a373fec` |
|---|---|---|---|
| Versions successives installées | 3 | 3 | 3 |
| Coupures pendant une mise à jour | 100, zéro perte | **100, aucune faute** | **100, aucune faute** |
| Réveils sur l'ancienne et sur la nouvelle version | les deux sont permis | 56 et 44 | 43 et 57 |
| Allers-retours | 30, zéro perte | **30, aucune faute** | **30, aucune faute** |
| Image sans signature, image signée d'une autre clé | refusées | refusées | refusées |
| Version cassée : démarrages avant le retour | 3 au plus (MAJ-003) | 3, puis retour seul | 3, puis retour seul |
| Compte supprimé et mot de passe changé, après un retour | gardés (STO-009) | gardés | gardés |
| Durée d'une mise à jour, réseau local de l'hôte | aucun | 37 à 224 s | 61 à 256 s |

## Verdict

**Réussie en machine virtuelle, deux fois de suite.** Les cinq seuils du lot 0 sont tenus. Des exécutions antérieures avaient échoué. Les causes trouvées et leurs corrections sont dans le [plan](f1.md).

## Ce que cela change

- ADR-007 et le choix de Fedora bootc sont confirmés. Le repli sur Debian n'est pas nécessaire.
- `/boot` reste en ext4. Dans Btrfs, GRUB n'écrit pas son compteur, et une version cassée redémarre sans fin : 38 fois dans l'exécution 51902342948.
- La question 1 du lot 0 a sa réponse : les identités survivent au retour automatique. La question 2 aussi : la signature est exigée à l'installation comme à la mise à jour. La question 3 aussi : greenboot marche, avec le réglage d'ABIB et `abib-attente-perimee`.

## Résultat défavorable

Avant la correction, une coupure sur cent faisait revenir une version saine à la précédente, sans perte de données (exécution 51896683564). La faute est dans greenboot 0.16.7. ABIB la contourne, et le contournement devra partir quand l'amont publiera la sienne.

## Pas mesuré

- Une vraie coupure de courant. Ici la machine s'arrête, mais l'hôte garde ce qu'un disque aurait encore en mémoire (TST-006).
- Un vrai ordinateur, son micrologiciel et sa carte graphique.
- La mise à jour d'un disque chiffré. L'épreuve `installation` doit la couvrir et n'a pas encore réussi.
- Les commits écrits depuis `a373fec`. L'épreuve sera refaite avant toute publication.
