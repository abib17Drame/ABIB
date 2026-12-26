# Méthode

Statut : Proposée. Elle reprend le guide « Claude Code, en vrai » (Maïmouna Diallo, ESP/UCAD, novembre 2026) et l'adapte à un système d'exploitation.

## Le pipeline

```text
spec Validée → /plan → /tdd-task (une par une) → /converge → humain
                 │          └ /ecran pour une interface
              tu valides                         tu publies
```

| Étape | Produit | Limite |
|---|---|---|
| `/spec-fonction` | spec ou complément | 3 questions au plus, aucune technique cachée |
| `/plan` | `plans/<code>.md` | 6 tâches au plus, un test par scénario |
| `/tdd-task` | un commit par tâche | arrêt après deux échecs |
| `/ecran` | écran, captures, dix lignes de justification | premier jet interdit de livraison |
| `/converge` | verdict du relecteur | deux passages, puis l'humain tranche |

## Pourquoi c'est ainsi

- Le modèle oublie une consigne, pas une contrainte. Tout ce qui compte est vérifié par une machine.
- Le contexte est limité. Une tâche charge la constitution, une spec et ses liens directs. Rien d'autre.
- Un agent juge bien son propre travail. Le relecteur ne reçoit donc pas le résumé de l'auteur.
- La spec est le contrat. L'agent qui code ne peut pas la modifier.

## Plusieurs IA

Une décision difficile est posée séparément à deux IA de familles différentes, avec le même énoncé, sans avis préalable. On leur transmet ensuite la réponse de l'autre. On retient les désaccords : c'est là qu'est l'information. Un accord entre modèles n'est pas une preuve, car ils partagent les mêmes habitudes, comme l'a montré le [débat](../08-references/debat.md) sur la palette.

Données transmises à un service d'IA : jamais de clé, de rapport d'utilisateur ni de faille non publiée.

## Répartition

| Travail | Agent | Contrôle |
|---|---|---|
| Règles et services | codeur | relecteur, tests |
| Écran | codeur avec `/ecran` | relecteur-interface, puis humain |
| Test d'acceptation | un autre agent que le codeur | humain |
| `abib-temoind`, `abib-majd` | codeur | relecteur, seconde IA, humain ligne à ligne |
| Textes français et anglais | IA, puis humain | humain |
| Publication | humain | humain |

## Traçabilité

```text
exigence   MAJ-003
scénario   MAJ-S3
plan       - [ ] T04 [MAJ-S3] retour après trois échecs
test       fn maj_s3_retour_apres_trois_echecs()
commit     feat(maj): T04 revient après trois échecs (MAJ-S3)
```

## Signes qu'un agent dérive

Il ajoute une option non demandée. Il crée une abstraction pour un seul usage. Il attrape une erreur pour la taire. Il change un test et le code ensemble. Il dit « devrait fonctionner ». Il écrit un commentaire qui répète la ligne. Il propose un écran sans l'avoir regardé. Dans tous ces cas : arrêter, revenir au scénario.
