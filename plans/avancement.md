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
| F1 | Image : construire, signer, installer, mettre à jour, revenir | réussie en machine virtuelle, deux fois | [rapport](rapport-f1.md) |
| F2 | Bureau : barre et recherche jetables sur `cosmic-comp` | seuils tenus par la Barre du produit, une fois ; mémoire deux fois trop grande | [rapport](rapport-f2.md) |
| F3 | Accès : Orca et libcosmic | Barre et Recherche lues, applications de COSMIC muettes | [rapport](rapport-f3.md) |
| F4 | Disque : Btrfs et coupures | partie virtuelle faite, coupures réelles à faire par une personne | [rapport](rapport-f4.md) |
| F5 | Témoin : compter et couper | fait en machine virtuelle | [rapport](rapport-f5.md) |

## Lots 1 à 5

L'état détaillé et la suite sont dans [la reprise](../REPRISE.md) et [les tâches](reprise/taches.md).

| Lot | État | Preuve |
|---|---|---|
| 1 Socle | codé, ISO démarrée, installation complète non prouvée | épreuve `installation` |
| 2 Quotidien | en grande partie codé | `just controler`, `just interface`, [reste à prouver](reprise/a-prouver.md) |
| 3 Signature | codé | épreuves du Témoin et du Fil dans `controler` |
| 4 Confiance | codé, sans relecture indépendante | épreuves de migration et de sauvegarde |
| 5 Ouverture | à coder | |

## Attend une personne

- Vérifier que le nom « ABIB » est libre comme marque ([licences et droit](../specs/06-projet/licences-droit.md)). Le dépôt est public depuis le 26 décembre 2026.
- F3 : que faire des applications de COSMIC, muettes au lecteur d'écran. Trois voies dans le [rapport](rapport-f3.md).
- Activer la protection de la branche `main` avec « Require review from Code Owners » (HAR-004).
- Réserver le nom de domaine, faire chercher « ABIB » et le logo dans les registres de marques.
- Trouver une personne aveugle ou malvoyante pour F3, une personne à l'aise en anglais.
- F4 et la partie matérielle de F2 : banc physique, disque sacrifiable (TST-006). Aucun agent ne les lance.
