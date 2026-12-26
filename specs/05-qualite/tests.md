# Tests

Statut : Proposée

## Niveaux

| Niveau | Objet | Outil | Durée visée |
|---|---|---|---|
| Règles | `domaine/`, sans entrée-sortie | `cargo test`, `proptest` | 20 s |
| Contrats | D-Bus réel, services simulés | `cargo test`, bus privé | 60 s |
| Interface | arbre, clavier, captures | rendu logiciel sans écran | 3 min, en parallèle |
| Image | démarrage, mise à jour, retour | QEMU | 15 min, en parallèle |
| Matériel | veille, Wi-Fi, écrans, coupures | banc | la nuit |
| Personnes | parcours P01 à P16 | observation | avant chaque version |

## Commandes

À créer au lot 0, avant tout composant.

| Commande | Effet |
|---|---|
| `just verifier` | format, lint, types, règles des fichiers changés |
| `just controler` | tout sauf image et matériel |
| `just rouge <scenario>` | confirme que le test échoue, et pour la raison attendue |
| `just trace` | relie exigences, scénarios, tests et commits |
| `just image` | construit et démarre en machine virtuelle |
| `just captures` | produit les captures à comparer |

## Exigences

- **TST-001** : chaque scénario DOIT avoir un test portant son identifiant : `maj_s3_retour_apres_trois_echecs`. → lint
- **TST-002** : un test DOIT avoir été vu rouge avant le code. La sortie de `just rouge` est jointe à la revue. → revue
- **TST-003** : l'agent qui code NE DOIT PAS modifier `essais/acceptation/` ni `essais/images/`. → lint
- **TST-004** : un test instable est réparé ou retiré sous 48 h. Il n'est jamais relancé jusqu'au succès. → revue
- **TST-005** : tout défaut corrigé DOIT laisser un test qui l'aurait trouvé. → revue
- **TST-006** : un test destructeur automatique DOIT refuser de tourner hors d'une machine virtuelle marquée. Les essais physiques destructeurs (coupures, F4) sont lancés par une personne, sur un banc dédié, avec un disque étiqueté sacrifiable et les autres débranchés. Aucun agent ne les lance. → lint
- **TST-007** : aucun test NE DOIT dépendre d'internet ni de l'heure réelle. → lint
- **TST-008** : les règles critiques (purge, retour, coupure, échéances) DOIVENT passer un test de mutation avec 80 % de mutants détectés. → mesure

La couverture de code est regardée, jamais visée : un agent sait la faire monter sans rien prouver.

## Injection de pannes

Arrêt brutal d'un processus à chaque étape. Coupure électrique par prise commandée. Disque plein. Mémoire pleine. Horloge fausse. Réseau lent, coupé, menteur. Service absent. Réponse D-Bus tardive ou absurde. Fichier de configuration tronqué. Chaque spec de fonction choisit les siennes.
