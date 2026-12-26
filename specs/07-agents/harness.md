# Harness

Statut : Proposée. Les skills et relecteurs sont déjà dans `.claude/`. Les permissions, hooks et commandes ci-dessous sont à créer au lot 0, après validation, puis à déclencher un par un pour prouver qu'ils marchent.

## Les six briques

| Brique | Emplacement | État |
|---|---|---|
| Mémoire | `AGENTS.md`, `CLAUDE.md` | présent |
| Skills | `.claude/skills/` | présent |
| Sous-agents | `.claude/agents/` | présent |
| Permissions | `.claude/settings.json` | lot 0 |
| Hooks | `.claude/hooks/`, `lefthook.yml` | lot 0 |
| Tests | `justfile`, `essais/` | lot 0 |

`AGENTS.md` est la source. Codex et d'autres outils le lisent directement. `CLAUDE.md` l'importe. On ne recopie pas une règle dans les deux.

## Permissions

Autorisé d'avance : `just verifier`, `just controler`, `just rouge`, `just trace`, `just captures`, lectures git. Avec accord : `just image`, réseau, ajout de dépendance. Refusé : `sudo`, `dd`, `mkfs`, `parted`, `cryptsetup`, `bootc switch`, `bootc install`, `git push --force`, lecture de `~/.ssh`, `~/.gnupg` et des clés.

Ces refus protègent le poste de travail. Les commandes de disque s'exécutent uniquement dans la machine virtuelle, par `just image`.

## Hooks

| Hook | Moment | Effet |
|---|---|---|
| `garde-specs` | avant écriture | refuse `specs/` au statut Validée, `essais/acceptation/`, `essais/images/` |
| `garde-secrets` | avant écriture | refuse clé, jeton, mot de passe, sans le recopier |
| `garde-commande` | avant commande | refuse les commandes de disque et `--no-verify` |
| `garde-commit` | avant commit | format et identifiant de scénario |
| `fin-de-tour` | fin de tour | `just verifier` ; bloque une fois, puis avertit |
| `lefthook` | avant commit, pour tous | `just verifier` |

- **HAR-001** : un refus DOIT dire quoi faire, et quoi faire si le hook se trompe : le signaler, pas le contourner. → revue
- **HAR-002** : la logique d'un hook DOIT être testée comme du code. → lint
- **HAR-003** : l'intégration continue DOIT refaire tous les contrôles. Un hook local est un confort, pas une barrière. → revue
- **HAR-004** : la protection des fichiers DOIT exister aussi côté dépôt, par approbation obligatoire. → revue

## Installer
1. Créer les commandes. 2. Créer les hooks et leurs tests. 3. Déclencher chaque hook une fois avec un cas interdit, garder la sortie. 4. Commit `chore: installe le harness`. 5. Seulement ensuite, première tâche.
