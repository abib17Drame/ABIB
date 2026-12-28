# ABIB

ABIB est un système d'exploitation de bureau libre, fondé sur Linux, né au Sénégal en 2026 et conçu pour le monde. Il porte le prénom de son créateur, Mouhamadou Abib Dramé.

Ce dépôt contient les spécifications et le code. Des agents IA codent à partir de ces fichiers, sous validation humaine. L'état exact du travail est dans [l'avancement](plans/avancement.md).

## Les trois engagements

| Engagement | Ce que l'utilisateur constate | Où c'est spécifié |
|---|---|---|
| Retrouver un système qui marche | Une mise à jour ratée se défait par un redémarrage | [MAJ](specs/04-fonctions/mises-a-jour.md), [SEC](specs/04-fonctions/secours.md) |
| Savoir ce qui sort | Chaque application qui envoie des données est nommée, et peut être coupée | [TEM](specs/04-fonctions/temoin.md) |
| Revenir sur ses décisions | Fichiers et réglages gardent un historique restaurable | [FIL](specs/04-fonctions/fil.md), [ECH](specs/04-fonctions/echeances.md) |

Chaque engagement a des limites, écrites dans sa spec et dites à l'utilisateur.

## Par où commencer

- **Reprendre le projet**, personne ou IA : [REPRISE.md](REPRISE.md).
- **Essayer ABIB** : [préparer la clé et installer](INSTALLER.md).
- **Fondateur** : [vision](specs/00-produit/vision.md), [périmètre](specs/00-produit/perimetre.md), [direction visuelle](specs/03-design/direction.md), puis [les décisions prises](specs/06-projet/a-valider.md).
- **Agent codeur** : [AGENTS.md](AGENTS.md), [constitution](specs/constitution.md), puis uniquement la spec de la tâche et les fichiers qu'elle cite.
- **Relecteur** : [grille](specs/07-agents/grille-relecture.md).

## Carte des spécifications

### Produit
- [Vision](specs/00-produit/vision.md) : pourquoi ABIB existe, pour qui, ce qui le distingue
- [Périmètre](specs/00-produit/perimetre.md) : ce qui entre en v1, ce qui est refusé
- [Personnes et parcours](specs/00-produit/parcours.md) : les situations réelles à réussir
- [Matériel](specs/00-produit/materiel.md) : machines visées et bancs d'essai
- [Glossaire](specs/00-produit/glossaire.md) : un mot, un sens

### Architecture
- [Vue système](specs/01-architecture/systeme.md) : couches, processus, frontières
- [Image et construction](specs/01-architecture/image.md) : du Containerfile à l'ISO
- [Stockage](specs/01-architecture/stockage.md) : partitions, sous-volumes, données persistantes
- [Session et services](specs/01-architecture/session.md) : démarrage du bureau, reprise après panne
- [Contrats](specs/01-architecture/contrats.md) : D-Bus, schémas, erreurs, versions
- [Code](specs/01-architecture/code.md) : dépôt, langages, règles Rust
- [Décisions](specs/01-architecture/decisions.md) : registre des ADR

### Sécurité
- [Modèle de menace](specs/02-securite/menaces.md)
- [Démarrage et chiffrement](specs/02-securite/demarrage-chiffrement.md)
- [Isolation et permissions](specs/02-securite/isolation.md)
- [Chaîne de publication](specs/02-securite/publication.md)
- [Vie privée](specs/02-securite/vie-privee.md)
- [Vulnérabilités](specs/02-securite/vulnerabilites.md)

### Design
- [Direction visuelle](specs/03-design/direction.md)
- [Identité et logo](specs/03-design/identite.md)
- [Icônes](specs/03-design/icones.md)
- [Écrans de référence](specs/03-design/ecrans-reference.md)
- [Jetons](specs/03-design/jetons.md)
- [Contre l'interface générique](specs/03-design/anti-generique.md)
- [Composants](specs/03-design/composants.md)
- [Interaction](specs/03-design/interaction.md)
- [Mouvement et son](specs/03-design/mouvement-son.md)
- [Écriture](specs/03-design/ecriture.md)
- [Accessibilité](specs/03-design/accessibilite.md)
- [Langues](specs/03-design/langues.md)

### Fonctions
| Code | Fonction | Code | Fonction |
|---|---|---|---|
| INS | [Installation](specs/04-fonctions/installation.md) | AUD | [Son, caméra, captures](specs/04-fonctions/son-capture.md) |
| ACC | [Premier démarrage](specs/04-fonctions/accueil.md) | AFF | [Écrans](specs/04-fonctions/ecrans.md) |
| CPT | [Comptes et verrouillage](specs/04-fonctions/comptes.md) | SAI | [Claviers et saisie](specs/04-fonctions/saisie.md) |
| BUR | [Bureau et fenêtres](specs/04-fonctions/bureau.md) | IMP | [Impression et numérisation](specs/04-fonctions/impression.md) |
| REC | [Recherche](specs/04-fonctions/recherche.md) | ENE | [Énergie](specs/04-fonctions/energie.md) |
| FIL | [Le Fil](specs/04-fonctions/fil.md) | PER | [Périphériques](specs/04-fonctions/peripheriques.md) |
| TEM | [Le Témoin](specs/04-fonctions/temoin.md) | FAM | [Famille](specs/04-fonctions/famille.md) |
| ECH | [Échéances](specs/04-fonctions/echeances.md) | ASS | [Assistant](specs/04-fonctions/assistant.md) |
| REG | [Réglages](specs/04-fonctions/reglages.md) | DIA | [Diagnostic et aide](specs/04-fonctions/diagnostic.md) |
| AVI | [Avis](specs/04-fonctions/avis.md) | CMP | [Applications Windows et Android](specs/04-fonctions/compatibilite.md) |
| FIC | [Fichiers](specs/04-fonctions/fichiers.md) | MIG | [Venir d'un autre système](specs/04-fonctions/migration.md) |
| SAU | [Sauvegarde](specs/04-fonctions/sauvegarde.md) | APP | [Applications](specs/04-fonctions/applications.md) |
| MAJ | [Mises à jour](specs/04-fonctions/mises-a-jour.md) | RES | [Réseau](specs/04-fonctions/reseau.md) |
| SEC | [Secours](specs/04-fonctions/secours.md) | GOU | [Goutte](specs/04-fonctions/goutte.md) |

### Qualité, projet, agents
- [Budgets](specs/05-qualite/budgets.md), [tests](specs/05-qualite/tests.md), [publication d'une version](specs/05-qualite/versions.md)
- [Lot 0 : faisabilité](specs/06-projet/lot-0.md), [feuille de route](specs/06-projet/feuille-de-route.md), [risques](specs/06-projet/risques.md), [licences et droit](specs/06-projet/licences-droit.md), [gouvernance](specs/06-projet/gouvernance.md), [décisions prises](specs/06-projet/a-valider.md)
- [Méthode](specs/07-agents/methode.md), [harness](specs/07-agents/harness.md), [gabarits](specs/07-agents/gabarits.md), [grille de relecture](specs/07-agents/grille-relecture.md)
- [Sources](specs/08-references/sources.md), [débat entre IA](specs/08-references/debat.md)

## Vérifier les specs

```bash
python3 tools/spec_check.py
```

Le script contrôle les liens, l'unicité des identifiants et le rattachement de chaque exigence à une vérification.

## Licences

Chaque fichier de code dit sa licence dans ses premières lignes (`SPDX-License-Identifier`). Les textes complets sont dans [LICENSES](LICENSES), et le choix est expliqué dans [Licences et droit](specs/06-projet/licences-droit.md).

| Partie | Licence |
|---|---|
| Composants, outils, image | GPL-3.0-or-later |
| `bibliotheques/` | MPL-2.0 |
| `specs/`, `plans/`, textes, icônes | CC-BY-SA-4.0 |
| Programme noyau de l'épreuve F5 | GPL-2.0-only |
| Polices Noto Sans et Mona Sans | OFL-1.1, texte joint à côté de chaque police |

Le nom ABIB n'est pas couvert par ces licences.
