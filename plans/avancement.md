# Avancement

Une ligne par étape, mise à jour dans le commit qui la termine. Une étape n'est `fait` que si sa preuve existe.

## Lot 0

| Étape | Contenu | État | Preuve |
|---|---|---|---|
| 0.1 | Specs importées, validées, contradictions corrigées | fait | `python3 tools/spec_check.py` |
| 0.2 | Commandes `just`, contrôles et leurs tests | à faire | |
| 0.3 | Harness : permissions, hooks, déclenchés un par un | à faire | |
| 0.4 | Intégration continue | à faire | |
| 0.5 | `abib-jetons`, comparé à la spec | fait | `cargo test -p abib-jetons` : 9 tests lisent `jetons.md` |
| F1 | Image : construire, signer, installer, mettre à jour, revenir | à faire | |
| F2 | Bureau : barre et recherche jetables sur `cosmic-comp` | à faire | |
| F3 | Accès : Orca et libcosmic | à faire | |
| F4 | Disque : Btrfs et coupures | à faire | |
| F5 | Témoin : compter et couper | à faire | |

## Attend une personne

- Réserver le nom de domaine, faire chercher « ABIB » et le logo dans les registres de marques.
- Trouver une personne aveugle ou malvoyante pour F3, une personne à l'aise en anglais.
- F4 et la partie matérielle de F2 : banc physique, disque sacrifiable (TST-006). Aucun agent ne les lance.
