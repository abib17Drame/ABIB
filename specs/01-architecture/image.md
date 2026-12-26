# Image et construction

Statut : Proposée

## Principe

ABIB est livré comme une image système complète. L'image est décrite dans un `Containerfile`, construite en intégration continue, signée, puis installée et mise à jour par `bootc`. Deux machines sur la même version ont le même `/usr`.

La reproductibilité de l'image ne couvre pas tout. L'installateur, le partitionnement, les clés, les migrations et les données persistantes ont leurs propres specs.

## Contenu

| Étape | Contenu |
|---|---|
| 1. Base | `fedora-bootc` de la version retenue, référencée par empreinte `sha256` |
| 2. Matériel | micrologiciels, Mesa, PipeWire, NetworkManager, ModemManager, CUPS, `sane-airscan`, `fwupd` |
| 3. Bureau | COSMIC, portails, polices, thèmes de curseur et d'icônes |
| 4. ABIB | paquets RPM construits depuis ce dépôt |
| 5. Identité | `abib-release`, `abib-logos`, sans marque Fedora |
| 6. Réglages | valeurs par défaut dans `/usr`, jamais dans `/etc` quand l'amont le permet |
| 7. Contrôle | `bootc container lint`, tests d'image, inventaire logiciel |

## Exigences

- **IMG-001** : toute entrée (image de base, RPM, crate, police) DOIT être figée par version et empreinte dans un fichier de verrouillage. → lint
- **IMG-002** : la construction DOIT se faire sans réseau après la phase de téléchargement. → S1
- **IMG-003** : deux constructions de la même révision DEVRAIENT donner le même contenu de `/usr`. Tout écart restant est listé et expliqué. → mesure
- **IMG-004** : l'image DOIT contenir un inventaire SPDX ou CycloneDX consultable hors ligne. → lint
- **IMG-005** : l'image NE DOIT contenir ni secret, ni clé privée, ni identifiant machine. → lint
- **IMG-006** : les paquets `fedora-logos`, `fedora-release` et `fedora-release-notes` DOIVENT être absents. → lint
- **IMG-007** : l'image installée DOIT peser moins de 6 Go hors applications. → mesure
- **IMG-008** : un correctif de sécurité isolé DOIT pouvoir être construit sur la base figée sans emporter les autres mises à jour. → S2
- **IMG-009** : l'image DOIT contenir les agencements de clavier nécessaires dans l'initramfs, car l'initramfs est générique et ne connaît pas la configuration locale. → S3

## Choix de la version Fedora

ABIB suit une version Fedora publiée depuis au moins huit semaines. Fedora 45 est sortie le 3 novembre 2026 et devient la base de travail du lot 0. Une version Fedora est maintenue jusqu'à un mois après la sortie de N+2 : ABIB migre avant cette date, sans exception.

## Moteur bootc

La v1 utilise le moteur `ostree`, celui par défaut. Le moteur `composefs` est annoncé stable par la documentation bootc, avec des UKI scellées, mais sans comptage de démarrage ni passage sur place depuis `ostree`. Le retour automatique est au centre du produit : le moteur qui le permet est retenu. Réexamen à chaque version majeure (ADR-002).

## Sorties

| Artefact | Usage |
|---|---|
| Image OCI signée | mises à jour |
| ISO d'installation | installation sans réseau, Flatpaks de base compris |
| Image disque QEMU | tests automatiques |
| Inventaire, provenance, notes de version | transparence |

## Scénarios

### IMG-S1 : construction hors ligne
Étant donné les entrées téléchargées,
quand le réseau du constructeur est coupé,
alors la construction aboutit.

### IMG-S2 : correctif isolé
Étant donné une base figée depuis 30 jours,
quand on injecte un correctif d'`openssl`,
alors l'inventaire ne change que pour ce paquet et ses dépendances strictes, et la machine virtuelle démarre.

### IMG-S3 : phrase de passe en AZERTY
Étant donné une installation en AZERTY avec une phrase contenant `a`, `q`, `m`, `é`, `!`,
quand la machine redémarre,
alors la même frappe déverrouille le disque.
