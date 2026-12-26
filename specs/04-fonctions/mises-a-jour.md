# MAJ : mises à jour et retour arrière

Statut : Proposée · Lot 1 · Dépend de : [Image](../01-architecture/image.md), [Publication](../02-securite/publication.md)

## But
Changer de version sans peur. C'est la première promesse d'ABIB et la première chose construite.

## Cycle
```text
À jour → Vérification → Téléchargement → Prête → (redémarrage) → À l'essai → Confirmée
                │              │           │                          │
                └── Échec ─────┴── Annulée ┘                          └→ Refusée → version précédente
```
`À l'essai` : la nouvelle version a démarré mais n'est pas confirmée. Elle l'est quand les contrôles de santé réussissent.

## Contrôles de santé au démarrage
1. Systèmes de fichiers montés. 2. Écran de connexion affiché. 3. `abib-majd` répond. 4. Réseau : pile chargée, sans exiger de connexion. Trois démarrages sans confirmation ramènent la version précédente.

Ces contrôles précèdent la connexion. Ils ne prouvent pas qu'une session s'ouvre. Une version a donc deux niveaux : `Démarre` et `Session ouverte`. Le second est atteint quand la Barre, ou son remplaçant, a tenu 60 s.

## Exigences
- **MAJ-001** : la version en cours NE DOIT jamais être modifiée pendant une mise à jour. → S1
- **MAJ-002** : une image DOIT être vérifiée selon PUB-001 et PUB-002 avant d'être préparée. → S2
- **MAJ-003** : trois démarrages non confirmés DOIVENT ramener la version précédente sans intervention. → S3
- **MAJ-004** : après un retour automatique, la version fautive NE DOIT PAS être proposée à nouveau, et l'utilisateur lit ce qui s'est passé. → S3
- **MAJ-005** : ABIB NE DOIT PAS redémarrer de lui-même quand une session est ouverte. Pendant l'essai d'une version, avant toute ouverture de session, trois redémarrages automatiques au plus sont permis. Un noyau figé est relancé par le chien de garde matériel quand il existe. → S3, S4
- **MAJ-006** : éteindre ou redémarrer avec une version prête NE DOIT PAS allonger l'arrêt de plus de 20 s. → mesure
- **MAJ-014** : la dernière version ayant ouvert une session DOIT être conservée tant que la nouvelle n'y est pas parvenue. Après deux échecs d'ouverture, l'écran de connexion et le menu de démarrage proposent d'y revenir. → S6
- **MAJ-007** : la version précédente confirmée DOIT être conservée. Une version peut être épinglée. → S5
- **MAJ-008** : revenir en arrière DOIT dire ce qui ne revient pas : documents, applications et données de `/var`. → S5
- **MAJ-009** : les notes de version DOIVENT dire ce qui change pour l'utilisateur, en cinq lignes au plus, dans sa langue. → revue
- **MAJ-010** : le téléchargement DOIT reprendre après coupure et céder la place au trafic de l'utilisateur. → S1
- **MAJ-011** : sans 10 Go libres, la préparation DOIT s'arrêter avant d'écrire et proposer quoi libérer. → revue
- **MAJ-012** : les micrologiciels DOIVENT exiger le secteur et 30 % de batterie, et ne sont jamais appliqués sans accord. → revue
- **MAJ-013** : les applications se mettent à jour séparément, sans redémarrage, avec retour possible à la version d'avant tant que Flathub la conserve. → revue

## Canaux
| Canal | Public | Rythme |
|---|---|---|
| Essai | équipe, banc | à chaque fusion |
| Pionnier | volontaires | hebdomadaire |
| Stable | tous | après 7 jours sans défaut bloquant en Pionnier |

Sans télémétrie, le canal Pionnier s'appuie sur le bulletin volontaire VIE-006 et sur le banc. La diffusion stable se fait par paliers : 10 %, 50 %, 100 %, avec 24 h entre deux. Le tirage est fait par la machine, sans l'identifier.

**Voie rapide** : pour une faille critique ([Vulnérabilités](../02-securite/vulnerabilites.md)), les 7 jours en Pionnier et les paliers sont remplacés par : tests d'image complets, banc réduit à deux machines, 4 h en Pionnier, puis 100 %. Le fondateur signe et écrit la raison. Les 48 h visent la disponibilité en Stable, pas l'installation sur chaque machine.

## Retour et réglages système
Chaque version garde son propre `/etc`. Un réglage système fait après la mise à jour disparaît donc au retour, sauf les identités et les réseaux, protégés par STO-009. L'utilisateur le lit avant de revenir.

## Scénarios
### MAJ-S1 : coupures
Étant donné une mise à jour en cours, quand l'alimentation est coupée à 100 instants différents, alors chaque redémarrage donne une version complète, l'ancienne ou la nouvelle.
### MAJ-S2 : image refusée
Étant donné une image à la signature fausse, quand elle est proposée, alors elle n'est pas préparée et la machine reste à jour de la précédente.
### MAJ-S3 : version cassée
Étant donné une version dont l'écran de connexion ne s'affiche pas, quand la machine a démarré trois fois, alors la précédente revient et l'on lit « La version 2027.06.2 ne démarrait pas sur cet ordinateur. Tu es revenu à la 2027.06.1. Tes documents n'ont pas changé. »
### MAJ-S4 : longue attente
Étant donné une version prête depuis 20 jours, quand l'utilisateur ne redémarre pas, alors rien ne se ferme et un seul avis par semaine le rappelle.
### MAJ-S5 : retour choisi
Étant donné une version confirmée depuis 3 jours, quand l'utilisateur revient à la précédente, alors il lit ce qui ne reviendra pas, redémarre, et retrouve ses documents récents.
### MAJ-S6 : connexion sans bureau
Étant donné une version dont l'écran de connexion marche mais dont aucune session graphique ne s'ouvre, quand deux ouvertures échouent, alors le retour est proposé à l'écran de connexion et fonctionne.
