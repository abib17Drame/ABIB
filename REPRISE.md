# Reprendre ABIB

Ce fichier suffit à une IA ou à une personne qui n'a jamais vu le projet. Lis-le en entier, puis [AGENTS.md](AGENTS.md) et [la constitution](specs/constitution.md).

**Projet arrêté le 29 décembre 2026, à la demande du fondateur.** Le travail le plus récent est sur la branche `claude/adoring-keller-uy5o2t`, qui a 45 commits d'avance sur `main`. Il n'est pas fusionné : lis « Point d'arrêt » plus bas avant de reprendre.

```bash
git clone https://github.com/abib17Drame/ABIB && cd ABIB
```

## Message à donner à la nouvelle IA

> Tu reprends ABIB, un système d'exploitation de bureau. Lis `REPRISE.md`, `AGENTS.md` et `specs/constitution.md`. Prends la première tâche non cochée de `plans/reprise/taches.md`, code-la entièrement, essaie-la, pousse, coche-la, puis passe à la suivante sans me poser de question.

## Où on en est

ABIB est bâti sur Fedora bootc et le bureau COSMIC. L'image se construit et démarre en machine virtuelle. La Barre, la Recherche, les Réglages, le premier démarrage, l'installateur et le Secours existent, avec les services Fil, Témoin, Échéances, Avis, Sauvegarde, Mises à jour et Diagnostic.

| Lot | État |
|---|---|
| 0 Faisabilité | fait en virtuel. Le matériel réel attend une personne |
| 1 Socle | codé. L'installation entière, à côté d'un voisin, le Secours et la réinstallation sont prouvés en machine virtuelle ([essai 30](https://github.com/abib17Drame/ABIB/actions/runs/52095138544)) |
| 2 Quotidien | codé, sauf les accents par appui long du clavier à l'écran, qui attendent COSMIC (D4) |
| 3 Signature : Fil, Témoin, Échéances | codé |
| 4 Confiance : Sauvegarde, Diagnostic, Migration, Famille | codé. L'audit extérieur attend une personne |
| 5 Ouverture : Assistant, Windows, pilotes | codé. À essayer sur du vrai matériel |

## Point d'arrêt, le 29 décembre 2026

Les trois épreuves finales étaient lancées sur `e485117`. Elles ont été annulées à l'arrêt : **la version finale n'est donc pas prouvée**. Voici le dernier résultat lu de chacune, sur des versions un peu plus anciennes.

| Épreuve | Dernier résultat | Ce qui reste |
|---|---|---|
| `controler` | vert sur `e485117` | rien de connu |
| `image` | [verte](https://github.com/abib17Drame/ABIB/actions/runs/52502829715) | la relancer sur la version finale |
| `bureau` | [rouge](https://github.com/abib17Drame/ABIB/actions/runs/52502829897), un seul seuil | pendant la panne du verrou, l'épreuve est restée 0,76 s sans regarder. Rien du bureau n'a paru. Elle refait maintenant l'observation |
| `installation` | [rouge](https://github.com/abib17Drame/ABIB/actions/runs/52496899620), six ratés | la copie du Secours gardait un fichier ouvert : corrigé. Les cinq autres viennent de l'épreuve, corrigée aussi. Rien de cela n'est revu en machine virtuelle |

**Pour reprendre**, dans cet ordre :

1. Ajouter une ligne dans `essais/lancements/bureau.txt`, `image.txt` et `installation.txt`, puis pousser. Lire les trois résultats.
2. Tout est vert : ouvrir une demande de fusion vers `main`. Un rouge : trouver la cause d'abord.

**Écarts d'écran connus, pas corrigés** :

- La Recherche vide montre les applications de la Barre, au lieu des cinq derniers éléments utilisés.
- L'agenda ne montre pas les avis.
- Le verrou dit « Password: » en anglais et n'a pas de bouton « Invité ».
- Quand la puce refuse, l'écran de la phrase ne dit pas pourquoi (CHI-S4).
- Les icônes d'ABIB ont du soufre même quand l'application est fermée.
- Aucune photo d'épreuve en anglais, en 1920 × 1080 ou en grand texte.

**À trancher par le fondateur** : quand le modèle de l'Assistant propose autre chose que la phrase, ASS-S3 demande de le montrer. Faut-il plutôt le refuser ?

Codé ne veut pas dire prouvé sur une vraie machine. La différence est tenue dans [ce qui reste à prouver](plans/reprise/a-prouver.md).

## Les quatre fichiers à connaître

1. [Les tâches](plans/reprise/taches.md) : quoi faire, dans l'ordre, avec la conception déjà décidée.
2. [La carte du code](plans/reprise/carte.md) : où se trouve chaque chose, et le modèle à copier.
3. [Essayer](plans/reprise/essayer.md) : compiler, voir un écran sans machine réelle, lancer les épreuves lourdes, lire leurs résultats.
4. [Ce qui reste à prouver](plans/reprise/a-prouver.md) : ce qui est codé sans preuve, et l'état de chaque exigence.

Les raisons des choix sont dans [les décisions](specs/01-architecture/decisions.md) (92 ADR). Ne les rediscute pas sans fait nouveau.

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

## En attente de son oui

- Un son à la phrase du disque pour les personnes aveugles (`alsa-utils` dans le démarrage) : un contrôle l'a refusé. Il faut son accord explicite.

## La boucle de travail

1. Prendre la première tâche libre de [la liste](plans/reprise/taches.md). Lire la spec citée, et elle seule.
2. Écrire le code et ses essais. Pour un écran, le regarder vraiment avec l'[atelier](plans/reprise/essayer.md), au clavier.
3. `just controler`, et `just interface` si la Barre ou les Réglages ont changé.
4. Un choix à expliquer devient un ADR, placé avant `## Gabarit` dans `decisions.md`.
5. Commit : `feat(fam): phrase courte en français (FAM-001, FAM-002)`. Le code entre parenthèses est obligatoire pour `feat` et `fix`.
6. Pousser. Cocher la tâche dans le même commit. Vérifier ensuite que le workflow `controler` est vert.

Quand une fonction est entière, la faire relire par une IA au contexte vierge. Lui donner la base git et le chemin de la spec, jamais ton résumé (C10). Ses consignes sont dans [`.claude/agents/relecteur.md`](.claude/agents/relecteur.md) et `relecteur-interface.md`, lisibles par tout outil.
