# Budgets

Statut : Proposée. Ce sont des objectifs. Aucun n'a encore été mesuré. Le lot 0 les confirme ou les corrige par écrit.

## Mesure

Machine de référence (Intel 8e génération, 8 Go, SSD) sauf mention. Installation neuve, dix répétitions, première écartée, 95e centile. Mémoire utilisée : `MemTotal − MemAvailable`, 120 s après l'ouverture de session. Le script de mesure est dans `essais/`, son résultat brut est conservé.

| Code | Mesure | Objectif | Bloquant |
|---|---|---|---|
| **BUD-001** | Du chargeur au bureau utilisable, hors saisie | 20 s ; Plancher 35 s | 45 s |
| **BUD-002** | Mémoire au repos | 1,2 Go | 1,5 Go |
| **BUD-003** | Somme des composants maison (PSS) | 200 Mo | 280 Mo |
| **BUD-004** | Ouverture de la Recherche | 100 ms | 200 ms |
| **BUD-005** | Réaction à un appui | 50 ms | 100 ms |
| **BUD-006** | Ouverture du Tiroir du Fil, 1 000 points | 200 ms | 400 ms |
| **BUD-007** | Processeur au repos, composants maison | 0,3 % d'un cœur | 1 % |
| **BUD-008** | Images perdues, animation du bureau | 1 % | 5 % |
| **BUD-009** | Veille vers verrou affiché | 1,5 s | 3 s |
| **BUD-010** | Image système installée | 5 Go | 6 Go |
| **BUD-011** | Consommation au repos, écran à 40 % | pas plus que Fedora COSMIC sur la même machine, +3 % | +10 % |
| **BUD-012** | Préparation d'une version, en fond | aucune baisse de BUD-004 et BUD-005 | +20 % |

- **BUD-020** : une fusion qui dégrade une mesure de plus de 5 % DOIT être refusée ou acceptée par écrit. → mesure
- **BUD-021** : les résultats DOIVENT être publiés à chaque version, y compris les mauvais. → revue

## Fiabilité

| Mesure | Objectif avant stable |
|---|---|
| Installations réussies sur le banc | 50 sur 50 |
| Coupures pendant mise à jour | 100 sur 100 |
| Cycles de veille | 100 par machine |
| Pannes de session, pilotes | moins de 1 pour 200 h |
| Perte de données | 0, sans tolérance |

## Vingt ans d'usage en deux semaines

Avant une version majeure, une machine rejoue en continu : 500 ouvertures de session, 5 000 enregistrements de fichiers, 200 changements d'écran, 50 mises à jour et retours. On cherche les fuites, les bases qui gonflent, les journaux sans limite.
