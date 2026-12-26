# Direction visuelle

Statut : Proposée. Nom de travail : **la couleur informe**.

## L'idée

Dans ABIB, une couleur n'est jamais un décor. Elle répond à une question que l'utilisateur se pose.

| Signe | Question | Réponse | Doublé par |
|---|---|---|---|
| **Soufre** (jaune) | Où suis-je ? | sélection, position du clavier, fenêtre active | contour encre de 2 px |
| **Cobalt** (bleu) | Est-ce que ça sort ? | envoi réseau, partage, caméra, micro, capture, lien externe | flèche sortante et mot |
| **Hachures** | Est-ce provisoire ? | réglage avec échéance, session invitée, aperçu ; en marge, jamais sous le texte | durée écrite |
| **Rouge et double trait** | Puis-je revenir en arrière ? | non : action irréversible | verbe exact |

Tout le reste est encre, zinc ou blanc. Un écran calme signifie que rien ne sort, que rien n'est provisoire, que rien n'est en danger. L'état normal ne reçoit ni pastille verte ni coche : il se tait.

Une personne qui a compris ces quatre signes sait lire tout le système. C'est la signature d'ABIB : le logo la résume, la grammaire la fait vivre.

## Ce qu'on voit au premier regard

```text
┌──────────────────────────────────────────────────────────────────────┐
│                                                                      │
│   ┌ Mémoire.odt ───────────────────────────────── ×┐                 │
│   │                                                │   zinc clair,   │
│   │   (fenêtre active : contour encre de 2)      │   aplat         │
│   │                                                │                 │
│   └────────────────────────────────────────────────┘                 │
│                                                                      │
│▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔ progression du système, 2 px ▔▔▔▔                    │
│ LibreOffice      │ Mémoire.odt │ Firefox │ Dossiers │  82 %  UCAD  14:07 │
└──────────────────────────────────────────────────────────────────────┘
  ↑ Témoin          ↑ fenêtres en toutes lettres       ↑ états en mots
```

- **La Barre est encre, de jour comme de nuit.** Masse sombre et pleine, ancrée en bas. La fenêtre active y est un aplat soufre avec texte encre. C'est l'image qu'on retient. À l'intérieur d'une fenêtre, le soufre ne marque que la sélection. La progression, elle, est en zinc clair.
- **Des mots avant des icônes.** Les fenêtres et les états sont écrits. « UCAD », pas trois arcs de cercle.
- **La hiérarchie se fait par la largeur.** Les titres sont étroits et gras, le texte est à largeur normale. Peu de tailles, beaucoup de contraste de chasse.
- **La forme dit ce qui bouge.** Ancré au bord : angle droit. Détachable : rayon de 10. Actionnable : rayon de 4.
- **Aucune ombre.** La profondeur vient des plans de zinc et d'un filet net.

## Pourquoi ces matières

Le zinc et l'encre viennent d'une contrainte : lire en plein jour sur un écran ordinaire, avec des surfaces claires et froides et des écarts de contraste élevés. Le soufre est la couleur la plus visible en vision périphérique, ce qui convient à « où suis-je ». Le cobalt reste distinct du soufre pour les daltonismes courants. Le choix est à confirmer en [test](#épreuves).

## Pistes rejetées

| Piste | Raison |
|---|---|
| Papier crème, accent terre cuite ou vert profond | Proposée par les deux autres IA du débat. Devenue le défaut de deuxième génération des modèles |
| Dégradé violet, verre dépoli, halos | Défaut de première génération, coûteux pour le GPU |
| Fond noir et accent acide | Cliché de l'outil pour développeurs |
| Motifs wax, baobab, drapeau | Folklore : l'origine devient un costume |
| Imitation de macOS ou de Windows | Comparaison perdue d'avance |

## Fond d'écran

Le fond par défaut est le signe d'ABIB très agrandi, ton sur ton ([Identité](identite.md)). Le reste de la collection est commandé à des artistes, photographes et illustrateurs, crédités et payés. Aucune image générée par IA. Aucun fond ne place un détail contrasté dans les 40 px de la Barre.

## Logo, icônes et écrans

- [Identité](identite.md) : le signe, le mot, leurs règles.
- [Icônes](icones.md) : une pièce tient, une pièce bouge.
- [Écrans de référence](ecrans-reference.md) : ce que l'on doit obtenir.

Une seule exception à « jamais un décor » : le soufre du logo et de l'écran verrouillé. Il y désigne « maintenant ». À la première touche, il quitte le signe et passe au champ de saisie.

## Épreuves

| Épreuve | Méthode | Seuil |
|---|---|---|
| Logo masqué | 12 captures dont 3 d'ABIB, sans logo, vues 5 s ; retrouver celles du même système | 8 personnes sur 10 |
| Grammaire | Après 10 min d'usage, dire ce que signifie chacun des quatre signes | 3 signes sur 4 en moyenne |
| Plein jour | Lire 10 libellés sur l'écran de la machine Plancher, dehors | 10 sur 10 |
| Daltonisme | Mêmes tâches avec simulation de trois daltonismes, puis avec des personnes concernées | aucune erreur de sens |
| « Qui a fait ça ? » | Demander d'où vient l'interface, sans mentionner l'IA | aucun « ça ressemble à un modèle tout fait » spontané |

Si « Grammaire » échoue, c'est l'idée qu'il faut revoir, pas sa finition.
