# Contre l'interface générique

Statut : Validée. À relire avant chaque écran.

## Le mécanisme à combattre

Un modèle produit la réponse la plus probable. Interdire le violet ne crée pas d'originalité : cela pousse vers la deuxième réponse la plus probable. Vérifié pendant l'écriture de ces specs : interrogées séparément, les deux autres IA du projet ont proposé un fond papier crème avec un accent terre cuite ou vert profond, soit exactement ce que les relevés de fin 2026 décrivent comme le nouveau défaut.

La réponse d'ABIB tient en trois parties : une **grammaire positive** à appliquer ([direction](direction.md)), une **procédure** qui interdit de livrer le premier jet, des **contrôles automatiques** pour le reste.

## Procédure d'écran

1. **Le fait.** Écrire en une phrase ce que la personne vient faire et ce qu'elle sait déjà en arrivant.
2. **Le vrai contenu.** Rassembler des données réalistes, dont le cas long, le cas vide, le cas à 400 éléments. Jamais de faux chiffres flatteurs.
3. **Les cinq réflexes.** Noter les cinq choix que n'importe quel modèle ferait ici (grille de cartes, icône au-dessus du titre, interrupteurs alignés à droite…). Pour chacun : le garder avec une raison liée au fait, ou le remplacer.
4. **Trois structures.** Trois schémas en texte, différents par l'organisation et non par le style. En choisir un et dire ce que les deux autres faisaient mieux.
5. **Construire** avec les composants existants.
6. **Regarder.** Capturer l'écran à 1366 × 768 et 1920 × 1080, jour et nuit, en français et en anglais. Ouvrir les captures. Un agent qui n'a pas regardé le rendu n'a pas fini.
7. **Retirer.** Enlever un élément, relire. Continuer jusqu'à ce qu'un retrait fasse perdre une information.
8. **Faire juger** par `relecteur-interface`, sans explication de l'auteur.

Le résultat des étapes 1, 3 et 4 est joint à la revue. Dix lignes suffisent.

## Relevé des signes

### Couleur et matière
1. Dégradé indigo, violet ou bleu. Exception : les ambiances du fondateur, jamais par défaut (ADR-082)
2. Fond crème ou avoine avec accent terre cuite, sauge ou vert forêt. Même exception
3. Fond noir, accent acide, grille décorative
4. Verre dépoli, halo, ombre diffuse
5. Texte en dégradé
6. Gris clair sur blanc, gris moyen sur anthracite
7. Filet de couleur à gauche de chaque encadré

### Typographie
8. Inter, Instrument Sans, Space Grotesk ou Geist par défaut
9. Grand titre à empattements avec un mot en italique
10. Étiquette en capitales espacées au-dessus de chaque titre
11. Chasse fixe pour faire « technique »
12. Titre énorme pour un contenu maigre

### Structure
13. Cartes identiques : icône, titre, deux lignes
14. Carte dans une carte
15. Grille « bento » remplie pour l'équilibre
16. Tout au même rayon
17. Tout centré
18. Rangée de trois ou quatre grands chiffres
19. Numérotation 01, 02, 03 sans ordre réel
20. Pastille ou badge au-dessus du titre
21. Écran de réglages pensé comme une page d'accueil commerciale
22. Mêmes marges partout, donc aucun groupe lisible

### Signes et mouvement
23. Étincelles pour l'IA
24. Émoji à la place d'une icône
25. Point vert qui pulse pour un état permanent
26. Flèche sur chaque bouton
27. Apparition en fondu de chaque bloc
28. Rebond, inclinaison ou lueur au survol
29. Squelette de chargement pour une donnée locale instantanée

### Texte
30. « Libérez », « plongez », « sans couture », « propulsé par », « repensé »
31. « Pas seulement X : Y »
32. Trois adjectifs, trois points
33. « Oups », « Parfait ! », « Tout est prêt ! »
34. Majuscule à chaque mot d'un titre français
35. Bouton « Commencer », « Explorer », « En savoir plus » sans objet
36. Phrase qui explique l'interface au lieu de servir
37. Donnée inventée, `John Doe`, dollars, adresse américaine

### Interaction
38. Clavier oublié
39. Seul l'état idéal est dessiné
40. Confirmation demandée pour tout, annulation possible pour rien

Un signe n'est pas une preuve. Une carte est légitime si elle délimite un objet que l'on déplace. La question est : quelle information perd-on si on l'enlève ?

## Contrôles automatiques

| Contrôle | Règle | Échec |
|---|---|---|
| Types | couleurs, rayons, espaces et styles uniquement depuis `abib-jetons` | compilation |
| Chaînes | texte visible uniquement par `abib-textes` | compilation |
| Lexique | liste noire, émojis, points d'exclamation, majuscules à l'anglaise | lint |
| Action principale | une au plus par fenêtre | test d'arbre |
| Imbrication | aucun cadre dans un cadre | test d'arbre |
| Bleu | tout usage de `sort` est rattaché à un état d'envoi ou de captation | test d'arbre |
| Soufre | un seul élément porte le focus | test d'arbre |
| États | captures vide, chargement, erreur, long, normal présentes | test d'image |
| Longueur | textes allongés de 40 % avec des majuscules accentuées (`ÉÀÇÊ`) | test d'image |
| Animation | durée ou ressort issu des jetons, aucune boucle hors progression | lint |
| Clavier | parcours complet, focus visible, aucun piège | test d'arbre |
| Dérive | écart avec la capture approuvée | test d'image, accord humain |

- **ANT-001** : tous ces contrôles DOIVENT bloquer la fusion. → lint
- **ANT-002** : une image de référence NE DOIT être changée que par un humain. → lint
- **ANT-003** : chaque trimestre, le relevé est mis à jour à partir de captures récentes d'interfaces générées. Les défauts changent, la liste aussi. → revue

Une machine garantit une grammaire. Elle ne garantit pas qu'un écran soit beau ou juste. Ce jugement appartient à une personne, et chaque écran passe devant elle.
