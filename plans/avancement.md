# Avancement

Une ligne par étape, mise à jour dans le commit qui la termine. Une étape n'est `fait` que si sa preuve existe.

## Lot 0

| Étape | Contenu | État | Preuve |
|---|---|---|---|
| 0.1 | Specs importées, validées, contradictions corrigées | fait | `python3 tools/spec_check.py` |
| 0.2 | Commandes `just`, contrôles et leurs tests | fait, sauf `just captures` (avec F2) | `just controler` |
| 0.3 | Harness : permissions, hooks, déclenchés un par un | fait | [sorties](harness.md) |
| 0.4 | Intégration continue | fait | workflow `controler` |
| 0.5 | `abib-jetons`, comparé à la spec | fait | `cargo test -p abib-jetons` : 9 tests lisent `jetons.md` |
| F1 | Image : construire, signer, installer, mettre à jour, revenir | en cours | workflow `image` |
| F2 | Bureau : barre et recherche jetables sur `cosmic-comp` | seuils tenus en machine virtuelle, montée de version de COSMIC à essayer | [rapport](rapport-f2.md) |
| F3 | Accès : Orca et libcosmic | en cours, avec F2 | ADR-017 |
| F4 | Disque : Btrfs et coupures | partie virtuelle faite, coupures réelles à faire par une personne | [rapport](rapport-f4.md) |
| F5 | Témoin : compter et couper | fait en machine virtuelle | [rapport](rapport-f5.md) |

## Attend une personne

- Activer la protection de la branche `main` avec « Require review from Code Owners » (HAR-004).
- Réserver le nom de domaine, faire chercher « ABIB » et le logo dans les registres de marques.
- Trouver une personne aveugle ou malvoyante pour F3, une personne à l'aise en anglais.
- F4 et la partie matérielle de F2 : banc physique, disque sacrifiable (TST-006). Aucun agent ne les lance.
