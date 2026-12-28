# Rapport G1 : la matière, mesurée

Machine virtuelle sans carte graphique, 1366 × 768, essais `bureau` 52320012861 et 52327118481 du 28 décembre 2026. Les mesures du fond viennent du second, qui est rouge : l'affichage s'est arrêté plus loin, pendant la panne provoquée de la Barre. La cause n'est pas trouvée. Ce qui vient de l'atelier est dit.

| Essai | Seuil écrit avant | Mesure | Verdict |
|---|---|---|---|
| Barre, calcul en 10 s de repos | 5 centièmes | 3 | tenu |
| Barre, mémoire au repos | 60 Mio (BUR-009) | 18 Mio | tenu |
| Barre, huit ouvertures et fermetures | aucun | 63 images, 71 centièmes de calcul en 6,4 s | noté |
| Recherche, 200 ouvertures | 150 ms | 12 ms au 95e centile, aucune touche perdue | tenu |
| Fond vivant, calcul en 10 s de repos | 0 | 0 | tenu |
| Fond vivant, mémoire au repos | 60 Mio | 85 Mio au premier essai, 12 au second | tenu depuis la correction |
| Fond vivant, images par seconde | 30 | de 49 à 76 | tenu |
| Fond tué quatre fois | une image fixe reste | elle reste | tenu |

Dans l'atelier, sans carte graphique non plus : la vague passe à 34 images par seconde et le logo se monte à 51. La mémoire au repos tombe de 138 à 8 Mio quand la bibliothèque C rend ce qu'elle n'emploie plus.

## Les quatre questions

1. **Contour au processeur** : oui. La Barre et les gouttes se peignent ainsi, avec la même forme partout.
2. **Effet graphique dans libcosmic** : non retenu. Il donnerait deux rendus à tenir d'accord, et rien sans carte graphique.
3. **La Barre qui courbe le fond** : oui, sans flou. Elle devient pleine dès qu'une fenêtre est derrière.
4. **Fenêtre liquide** : la réduction vers l'icône marche sans patch. La naissance depuis la Barre et la déformation demandent un patch du compositeur (ADR-086).

## Ce qui n'a pas marché

- Le premier essai tirait le logo à travers une fenêtre ouverte. Au second, le disque se tire et reste posé.
- COSMIC floutait tout ce qui était derrière la surface de la Barre. Corrigé, pas encore revu en machine virtuelle.
- L'écran de verrouillage était gris depuis le fond vivant. Une première correction n'a rien changé à l'écran. La cause : le verrou laisse voir le fond, mais seulement celui qui le demande au compositeur. Notre fond le demande maintenant. Revu en machine virtuelle dans l'épreuve 52355084067.
- Le fond restait gris pendant qu'il préparait ses images. Le décor s'affiche maintenant d'abord : 0,30 s au lieu de 0,87 s dans l'atelier.
- Une encoche se voyait là où un volet rejoint la Barre devant une fenêtre. Corrigée, vue seulement par un essai de peinture.
- Un vrai trait de carte graphique, un écran à 144 Hz et un ordinateur portable sur batterie : non vérifié.
