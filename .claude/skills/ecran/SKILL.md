---
name: ecran
description: Conçoit et construit un écran ABIB sans tomber dans l'interface générique. À utiliser pour toute surface visible, nouvelle ou modifiée.
argument-hint: '[écran et code de la spec]'
---
# /ecran : $ARGUMENTS

Le premier jet n'est jamais livré. C'est la réponse moyenne.

1. Lis `specs/03-design/direction.md`, `ecrans-reference.md`, `icones.md`, `anti-generique.md`, `composants.md`, `ecriture.md`, et la spec de la fonction.
2. Suis les huit étapes de la procédure d'écran, dans l'ordre. Écris la justification avec le gabarit **avant** le code.
3. Construis avec `abib-widgets` et `abib-jetons`. Un composant manquant se propose, il ne s'improvise pas.
4. Dessine d'abord l'erreur, le vide et le cas long. L'état idéal vient en dernier.
5. Lance `just captures`, puis **ouvre chaque image avec l'outil de lecture**. Décris ce que tu vois, pas ce que tu voulais faire.
6. Trouve trois défauts dans ta capture et corrige-les. Si tu n'en trouves pas, regarde les alignements, les longueurs dans les deux langues, l'ordre du clavier et ce qui pourrait disparaître.
7. Recommence l'étape 5 une fois.
8. Lance `relecteur-interface` avec seulement les captures et le chemin de la spec.

Fini quand le verdict est `Convergé` et qu'une personne a regardé. Une image de référence ne change qu'avec son accord.
