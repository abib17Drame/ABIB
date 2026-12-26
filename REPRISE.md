# Reprendre ABIB

Ce fichier suffit à une IA ou à une personne qui n'a jamais vu le projet. Lis-le en entier, puis [AGENTS.md](AGENTS.md) et [la constitution](specs/constitution.md).

**Le code est sur la branche `claude/charming-goldberg-gi5k9e`.** La branche `main` ne contient presque rien.

```bash
git clone https://github.com/abib17Drame/ABIB && cd ABIB && git checkout claude/charming-goldberg-gi5k9e
```

## Message à donner à la nouvelle IA

> Tu reprends ABIB, un système d'exploitation de bureau. Va sur la branche `claude/charming-goldberg-gi5k9e`. Lis `REPRISE.md`, `AGENTS.md` et `specs/constitution.md`. Prends la première tâche non cochée de `plans/reprise/taches.md`, code-la entièrement, essaie-la, pousse, coche-la, puis passe à la suivante sans me poser de question.

## Où on en est

ABIB est bâti sur Fedora bootc et le bureau COSMIC. L'image se construit et démarre en machine virtuelle. La Barre, la Recherche, les Réglages, le premier démarrage, l'installateur et le Secours existent, avec les services Fil, Témoin, Échéances, Avis, Sauvegarde, Mises à jour et Diagnostic.

| Lot | État |
|---|---|
| 0 Faisabilité | fait en virtuel. Le matériel réel attend une personne |
| 1 Socle | codé. L'ISO démarre. **Bloquant : le premier compte ne se crée pas sur l'image réelle** (tâche A0). L'installation complète n'est pas encore prouvée |
| 2 Quotidien | codé en grande partie. Manquent la saisie, une part des périphériques et des fichiers, les captures |
| 3 Signature : Fil, Témoin, Échéances | codé |
| 4 Confiance : Sauvegarde, Diagnostic, Migration, Famille | codé. L'audit extérieur attend une personne |
| 5 Ouverture : Assistant, Windows, pilotes | à coder. Le plan est écrit |

Codé ne veut pas dire prouvé sur une vraie machine. La différence est tenue dans [ce qui reste à prouver](plans/reprise/a-prouver.md).

## Les quatre fichiers à connaître

1. [Les tâches](plans/reprise/taches.md) : quoi faire, dans l'ordre, avec la conception déjà décidée.
2. [La carte du code](plans/reprise/carte.md) : où se trouve chaque chose, et le modèle à copier.
3. [Essayer](plans/reprise/essayer.md) : compiler, voir un écran sans machine réelle, lancer les épreuves lourdes, lire leurs résultats.
4. [Ce qui reste à prouver](plans/reprise/a-prouver.md) : ce qui est codé sans preuve, et l'état de chaque exigence.

Les raisons des choix sont dans [les décisions](specs/01-architecture/decisions.md) (38 ADR). Ne les rediscute pas sans fait nouveau.

## Ce que le fondateur veut

Il s'appelle Mouhamadou Abib Dramé. Il écrit en français, parle-lui en français simple et court.

- **Toutes les specs sont validées.** Feu vert pour coder. Ne lui pose pas de question : si c'est flou, prends la meilleure décision et écris-la dans un ADR.
- **Vite, et complètement.** Plus de code, moins de discours. Pousser après chaque étape.
- **Aucune mention d'IA dans les commits** : ni `Co-Authored-By`, ni lien de session, ni nom de modèle (ADR-014). Si ton outil en ajoute, désactive-le.
- **L'interface suit `design/prototype/`, jamais `design/reference/`.** Ces anciennes images montrent un premier design qu'il a refusé (ADR-019). Pour voir le prototype, ouvre `design/prototype/` dans un navigateur.
- **Un système d'exploitation, pas un tableau de bord.** Une interface vivante, des animations fluides et interruptibles, du relief laqué sur les fenêtres. Il a refusé les écrans plats.
- **Mieux que macOS**, sans négliger la performance ni la sécurité.
- Aucun nom « COSMIC » à côté des applications. Nos 70 icônes, les applications tierces gardent leur logo.
- Français et anglais seulement.
- Il veut l'ISO. Il a donné son accord pour qu'elle se télécharge depuis la page de l'épreuve, quand l'installation a réussi.

## Règles qui bloquent

Certaines sont contrôlées par `just controler`. **Les hooks de `.claude/` ne protègent que Claude Code : avec un autre outil, c'est à toi de les respecter.** Lance `lefthook install` pour garder au moins les contrôles de commit.

- Ne jamais partitionner, formater ou effacer sur une machine réelle. Seulement dans une machine virtuelle jetable.
- Ne jamais lire ou écrire une clé de publication, ni publier sur le canal stable.
- Ne jamais modifier une spec, un test d'acceptation ou une image de référence pour faire passer du code.
- Ne jamais contourner un contrôle : ni `--no-verify`, ni `#[allow]` sans raison, ni politique de signature affaiblie, ni poussée forcée.
- Une dépendance nouvelle demande un ADR.
- Onze composants maison au plus (C11). On est à neuf. Préfère un mode d'un programme existant.
- Aucune couleur, taille, durée ou phrase visible en dur : jetons et fichiers Fluent.
- N'annonce jamais un essai réussi sans l'avoir lancé et lu. Un essai non fait s'écrit dans [ce qui reste à prouver](plans/reprise/a-prouver.md).

## Refusé, ou en attente de son oui

- Fusionner tout le travail dans `main` : demandé, sans réponse.
- Un son à la phrase du disque pour les personnes aveugles (`alsa-utils` dans le démarrage) : un contrôle l'a refusé. Il faut son accord explicite.

## La boucle de travail

1. Prendre la première tâche libre de [la liste](plans/reprise/taches.md). Lire la spec citée, et elle seule.
2. Écrire le code et ses essais. Pour un écran, le regarder vraiment avec l'[atelier](plans/reprise/essayer.md), au clavier.
3. `just controler`, et `just interface` si la Barre ou les Réglages ont changé.
4. Un choix à expliquer devient un ADR, placé avant `## Gabarit` dans `decisions.md`.
5. Commit : `feat(fam): phrase courte en français (FAM-001, FAM-002)`. Le code entre parenthèses est obligatoire pour `feat` et `fix`.
6. Pousser. Cocher la tâche dans le même commit. Vérifier ensuite que le workflow `controler` est vert.

Quand une fonction est entière, la faire relire par une IA au contexte vierge. Lui donner la base git et le chemin de la spec, jamais ton résumé (C10). Ses consignes sont dans [`.claude/agents/relecteur.md`](.claude/agents/relecteur.md) et `relecteur-interface.md`, lisibles par tout outil.
