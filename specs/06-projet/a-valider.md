# Décisions

Le 26 décembre 2026, le fondateur a demandé aux IA de choisir au mieux pour le long terme. Les décisions ci-dessous sont prises **par délégation**. Il peut en changer une en citant son numéro.

**Feu vert donné le 26 décembre 2026.** Le fondateur a répondu « TOUT EST VALIDÉ, GO, FEU VERT » à la question posée. Toutes les specs passent à `Validée`. L'ordre des lots ne change pas : le lot 1 attend toujours les verdicts F1, F2 et F3.

## Décidé

| N° | Décision | Pourquoi, à long terme | On change si |
|---|---|---|---|
| 1 | Base Fedora bootc | une image testée, remplacée d'un bloc, avec retour | l'essai F1 échoue |
| 2 | COSMIC en socle, surfaces ABIB une par une | une petite équipe ne peut pas tout réécrire d'un coup | l'accessibilité échoue ; repli sur Plasma |
| 3 | Le Fil, le Témoin, Échéances | trois raisons de choisir ABIB | les bêta-testeurs ne s'en servent pas |
| 4 | « La couleur informe » | une grammaire vieillit mieux qu'une mode | l'épreuve « Grammaire » échoue |
| 4 bis | [Logo](../03-design/identite.md), [71 icônes](../03-design/icones.md), [écrans](../03-design/ecrans-reference.md) | même forme du logo à l'icône de 16 px | conflit de marque ou lecture gênante |
| 5 | UEFI, x86-64-v2, 4 Go au minimum | garde les PC d'occasion sans freiner le système | les mesures à 4 Go sont mauvaises : on monte à 8 |
| 6 | Disque toujours chiffré, phrase de passe | un vol de PC ne livre pas les fichiers | TPM avec code prouvé fiable : il devient le choix par défaut |
| 7 | [Constitution](../constitution.md) | dit non à notre place quand on est fatigué | un ADR le décide |
| 8 | Tutoiement en français | simple et direct, comme le reste | la bêta le rejette |
| 9 bis | Interface en français et en anglais seulement (ta décision) | deux langues bien faites | tu le décides |
| 9 ter | Aucune mention d'IA dans les commits (ta décision, ADR-014) | le responsable est celui qui publie | une licence ou une loi l'exige |
| 10 | GPL-3.0-or-later et MPL-2.0 | le travail reste libre | avis d'un juriste |

## Ce que les IA ne peuvent pas faire à ta place

| N° | Action |
|---|---|
| 9 | Réserver le nom de domaine, et faire chercher « ABIB » et le logo dans les registres de marques |
| 11 | Trouver une personne aveugle ou malvoyante pour tester, et une personne à l'aise en anglais pour relire |

## Vérifié et non vérifié

**Vérifié pendant l'écriture** : contrastes de la palette, couverture des lettres dans les polices, liens et identifiants des specs.
**Lu dans une source** : liste dans [Sources](../08-references/sources.md), avec le niveau de confiance.
**Pas encore vérifié** : tous les budgets, la tenue de Btrfs sur petit SSD, l'accessibilité de libcosmic, la conservation des identités après un retour arrière, l'agencement de clavier, la compréhension des quatre signes par de vraies personnes.
