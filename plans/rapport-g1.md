# Rapport G1 : la matière, mesurée

Machine virtuelle sans carte graphique, 1366 × 768, essai `bureau` 52320012861 du 28 décembre 2026. Ce qui vient de l'atelier est dit.

| Essai | Seuil écrit avant | Mesure | Verdict |
|---|---|---|---|
| Barre, calcul en 10 s de repos | 5 centièmes | 3 | tenu |
| Barre, mémoire au repos | 60 Mio (BUR-009) | 18 Mio | tenu |
| Barre, huit ouvertures et fermetures | aucun | 63 images, 71 centièmes de calcul en 6,4 s | noté |
| Recherche, 200 ouvertures | 150 ms | 12 ms au 95e centile, aucune touche perdue | tenu |
| Fond vivant, calcul en 10 s de repos | 0 | 0 | tenu |
| Fond vivant, mémoire au repos | 60 Mio | 85 Mio | **raté**, corrigé depuis, à remesurer |
| Fond vivant, images par seconde | 30 | l'essai lisait le mauvais journal | **non mesuré** en machine virtuelle |
| Fond tué quatre fois | une image fixe reste | elle reste | tenu |

Dans l'atelier, sans carte graphique non plus : la vague passe à 34 images par seconde et le logo se monte à 51. La mémoire au repos tombe de 138 à 8 Mio quand la bibliothèque C rend ce qu'elle n'emploie plus.

## Les quatre questions

1. **Contour au processeur** : oui. La Barre et les gouttes se peignent ainsi, avec la même forme partout.
2. **Effet graphique dans libcosmic** : non retenu. Il donnerait deux rendus à tenir d'accord, et rien sans carte graphique.
3. **La Barre qui courbe le fond** : oui, sans flou. Elle devient pleine dès qu'une fenêtre est derrière.
4. **Fenêtre liquide** : la réduction vers l'icône marche sans patch. La naissance depuis la Barre et la déformation demandent un patch du compositeur (ADR-086).

## Ce qui n'a pas marché

- L'essai tirait le logo à travers une fenêtre ouverte : le geste n'est pas prouvé en machine virtuelle.
- Le fond restait gris pendant qu'il préparait ses images. Le décor s'affiche maintenant d'abord : 0,30 s au lieu de 0,87 s dans l'atelier.
- Une encoche se voyait là où un volet rejoint la Barre devant une fenêtre. Corrigée, vue seulement par un essai de peinture.
- Un vrai trait de carte graphique, un écran à 144 Hz et un ordinateur portable sur batterie : non vérifié.
