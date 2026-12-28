# Vue système

Statut : Validée. Décisions associées : [ADR-001 à ADR-012](decisions.md).

## Couches

```text
┌──────────────────────────────────────────────────────────────┐
│ Applications      Flatpak, isolées, accès par portails       │
├──────────────────────────────────────────────────────────────┤
│ Interface ABIB    abib-barre  abib-recherche  abib-avis      │
│                   abib-tiroir  abib-reglages  abib-accueil   │
│                   abib-fond                                  │
├──────────────────────────────────────────────────────────────┤
│ Services ABIB     abib-fil  abib-echeance  abib-assistant    │ utilisateur
│                   abib-temoind  abib-majd                    │ système
├──────────────────────────────────────────────────────────────┤
│ Socle bureau      cosmic-comp, portails et réglages COSMIC   │
│                   PipeWire, NetworkManager, BlueZ, CUPS      │
├──────────────────────────────────────────────────────────────┤
│ Socle système     Fedora bootc, systemd, SELinux, noyau      │ lecture seule
├──────────────────────────────────────────────────────────────┤
│ Démarrage         UEFI, shim et GRUB signés par Fedora       │
└──────────────────────────────────────────────────────────────┘
```

## Les composants maison

Dix programmes, onze au plus (C11). `abib-recherche` et `abib-tiroir` sont deux vues du programme `abib-barre`.

| Composant | Rôle | Droits | Si on le supprime |
|---|---|---|---|
| `abib-barre` | Barre, fenêtres, états, Témoin affiché | utilisateur | relancé, sinon barre COSMIC de secours |
| `abib-recherche` | Recherche et actions | utilisateur | raccourcis et menu restent |
| `abib-avis` | Affiche et garde les avis | utilisateur | avis perdus, rien d'autre |
| `abib-tiroir` | Vue du Fil, du Témoin et des Échéances | utilisateur | données intactes |
| `abib-fond` | Fond d'écran vivant | utilisateur | `cosmic-bg` montre la même image, immobile |
| `abib-reglages` | Réglages courants | utilisateur, polkit | `cosmic-settings` reste |
| `abib-accueil` | Premier démarrage | utilisateur | système utilisable |
| `abib-fil` | Capture et restaure les points | utilisateur | plus de nouvel historique |
| `abib-echeance` | Applique et rétablit les réglages provisoires | utilisateur | réglages figés, signalés |
| `abib-assistant` | Diagnostic, compréhension, demandes | utilisateur, sans réseau | aucune perte |
| `abib-temoind` | Compte et coupe le trafic par application | `CAP_BPF`, `CAP_NET_ADMIN` | mesure arrêtée et dite ; les coupures décidées tiennent |
| `abib-majd` | Vérifie, télécharge et prépare les versions | système, étroit | plus de mise à jour, machine intacte |

La colonne de droite est une exigence : elle décrit le comportement testé.

## Règles de frontière

- **ARC-001** : un composant NE DOIT PAS lire la base ou les fichiers d'état d'un autre. Il passe par son [contrat](contrats.md). → revue
- **ARC-002** : aucun composant d'interface NE DOIT tourner avec des privilèges. → lint
- **ARC-003** : l'arrêt brutal de n'importe quel composant maison NE DOIT PAS fermer la session ni une application ouverte. → S1
- **ARC-004** : chaque composant DOIT démarrer et rendre un état d'erreur lisible quand ses dépendances sont absentes. → S2
- **ARC-005** : le bureau DOIT rester utilisable quand les composants maison sont désactivés, grâce aux composants COSMIC de l'image. → S3
- **ARC-006** : les appels privilégiés DOIVENT passer par polkit avec une action par opération. Une action générique du type « exécuter » est interdite. → revue

## Trajet d'une action

Exemple : « couper le réseau de cette application ».

1. `abib-barre` appelle `Temoin1.Couper(app_id)` sur le bus système.
2. `abib-temoind` vérifie que l'appelant possède la session active, puis que `app_id` lui appartient.
3. Il écrit la règle dans la table eBPF du cgroup et vérifie qu'elle est active.
4. Il émet `EtatChange`. La Barre change d'état à ce signal, pas avant.
5. `abib-fil` enregistre un point annulable.

L'interface n'affiche jamais un succès supposé.

## Scénarios

### ARC-S1 : la Barre plante
Étant donné une session avec un document non enregistré,
quand `abib-barre` reçoit `SIGKILL`,
alors elle revient en moins de 2 s, l'application n'a rien perdu et le journal contient la cause.

### ARC-S2 : service absent
Étant donné `abib-fil` arrêté et masqué,
quand l'utilisateur ouvre le Tiroir,
alors il lit que l'historique est arrêté, depuis quand, et peut le relancer.

### ARC-S3 : bureau sans ABIB
Étant donné les composants maison désactivés,
quand la session s'ouvre,
alors la barre et le lanceur COSMIC sont présents et le parcours P08 reste possible.
