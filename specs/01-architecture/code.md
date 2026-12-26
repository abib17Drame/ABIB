# Code

Statut : Validée

## Organisation

```text
image/            Containerfile, listes de paquets, verrous, identité
composants/       un dossier par composant maison
bibliotheques/
  abib-jetons/    couleurs, tailles, durées ; seule source autorisée
  abib-widgets/   composants d'interface validés
  abib-contrats/  types et clients D-Bus
  abib-textes/    chargement Fluent, formats de nombres et de dates
contrats/         XML D-Bus, schémas
textes/           fr/  en/
essais/
  acceptation/    scénarios des specs, protégés
  images/         captures de référence, protégées
  materiel/       procédures du banc
outils/           lint, traçabilité, machine virtuelle
plans/            un plan par tranche, avancement, rapports d'épreuve
specs/
```

## Langages

| Usage | Langage |
|---|---|
| Interface et services | Rust stable, version figée |
| Programme eBPF | Rust avec `aya` |
| Interface graphique | libcosmic |
| Construction et essais | Python 3 et shell court |

Un script shell de plus de 50 lignes est réécrit en Python ou en Rust.

## Architecture d'un composant

```text
src/domaine/     règles pures : ni D-Bus, ni fichiers, ni interface
src/ports/       traits décrivant ce dont le domaine a besoin
src/adaptateurs/ D-Bus, Btrfs, NetworkManager, horloge
src/vue/         libcosmic : état, message, mise à jour, vue
src/main.rs      assemblage
```

- **COD-001** : `domaine` NE DOIT dépendre d'aucune bibliothèque d'entrée-sortie ou d'interface. → lint
- **COD-002** : l'horloge, l'aléa et le système de fichiers DOIVENT être injectés. → revue
- **COD-003** : `unwrap`, `expect`, `panic!` et l'indexation directe sont interdits hors tests. → lint
- **COD-004** : `unsafe` est interdit, sauf dans `abib-temoind` avec un commentaire de sûreté et une revue humaine. → lint
- **COD-005** : aucune commande externe NE DOIT être construite par concaténation. Arguments séparés, chemin absolu, environnement vidé. → lint
- **COD-006** : les écritures de fichiers d'état DOIVENT être atomiques : fichier temporaire, `fsync`, renommage, `fsync` du dossier. → S1
- **COD-007** : une nouvelle dépendance exige un ADR avec licence, mainteneurs, taille, alternative et plan de retrait. → revue
- **COD-008** : le code, les noms de tests et les messages de commit sont en français sans accent pour les identifiants du domaine. Les termes de l'amont restent en anglais. → revue

## Style

Noms précis plutôt que commentaires. Un commentaire explique une contrainte, pas la ligne suivante. Pas de `utils`, `helpers`, `manager` ou `handler`. Pas d'abstraction avant le deuxième usage réel. Une fonction qui ne tient pas à l'écran se découpe.

## Journaux

Format structuré vers journald. Niveau `info` : un événement utile au support. Jamais de contenu, de nom de fichier ni de domaine au-dessus de `debug`. `debug` s'éteint seul après 24 h.

## Scénarios

### COD-S1 : coupure pendant l'écriture
Étant donné un fichier d'état valide,
quand le processus est tué à un instant aléatoire de l'écriture, 1 000 fois,
alors le fichier lu ensuite est soit l'ancien, soit le nouveau, jamais un mélange.
