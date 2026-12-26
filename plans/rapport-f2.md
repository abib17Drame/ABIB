# Rapport F2 : le bureau

**Question.** Peut-on poser la Barre et la Recherche d'ABIB sur COSMIC sans modifier COSMIC ?

**Seuil fixé avant** ([lot 0](../specs/06-projet/lot-0.md)) : 200 ouvertures sans perte de focus, 50 branchements d'écran, zéro perte de session, Recherche en moins de 150 ms, marche encore après une montée de version de COSMIC.

**Matériel et versions.** Machine virtuelle QEMU/KVM de GitHub, image ABIB signée et installée par `bootc`, COSMIC 1.12.0 non modifié, écran de 1366 × 768, sans carte graphique. La Barre dessine au processeur.

**Méthode.** La session s'ouvre comme pour une personne. Les touches passent par le clavier de la machine virtuelle. Chaque ouverture attend de 120 à 300 ms, tape une lettre, puis demande à la Barre ce qu'elle a reçu. Le second écran est branché puis débranché par le noyau. Reproduire : workflow `bureau`. Chiffres des exécutions 51899284899 (`64ff1ff`) et 51902650864 (`c1d3f6a`).

## Mesures

| Mesure | Seuil | Résultat |
|---|---|---|
| Ouvertures où la lettre n'arrive pas | 0 sur 200 | **0 sur 200**, deux fois |
| La même mesure, lecteur d'écran actif (51909341716) | 0 sur 200 | **5 sur 200, raté** |
| Pertes de focus | 0 | **0** |
| De l'ordre reçu à la première image | moins de 150 ms | médiane 14 puis 11 ms, 95 % sous 47 puis 27 ms, pire 84 puis 48 ms |
| Branchements du second écran | 50, session gardée | **50, session gardée**, deux fois |
| Temps de processeur au repos, sur 20 s | aucun travail visible | 0 centième de seconde. Les réveils ne sont pas comptés |
| Mémoire de l'unité après 200 ouvertures (BUR-009) | 60 Mio, budget du produit | **121 Mio, deux fois trop** : 47 en propre, 39 d'images partagées, le reste en fichiers lus |

## La Barre du produit

L'épreuve jetable a laissé la place à la vraie Barre. Exécution 51980209508 (`dabfbad`), même banc.

| Mesure | Seuil | Résultat |
|---|---|---|
| Ouvertures où la lettre n'arrive pas | 0 sur 200 | **0 sur 200** |
| Pertes de focus | 0 | **0** |
| De l'ordre reçu à la première image | moins de 150 ms | médiane 28 ms, 95 % sous 46 ms, **pire 145,9 ms** |
| Branchements du second écran | 50, session gardée | **50, session gardée** |
| Processeur au repos, sur 20 s | aucun travail visible | 5 centièmes de seconde |
| Mémoire de l'unité (BUR-009) | 60 Mio | **129 Mio, deux fois trop** : 49 en propre, 75 de fichiers et d'images |

La frappe perdue avec le lecteur d'écran n'est pas revenue dans cette exécution. Une seule exécution ne prouve pas qu'elle ne reviendra pas. Les fenêtres de COSMIC restent muettes au lecteur d'écran.

## Verdict

**Non tranchée.** Les deux premières exécutions tiennent les seuils. La troisième, la première où un lecteur d'écran lit vraiment la Barre, perd cinq frappes. La Barre du produit tient les seuils de l'épreuve une fois, mais pas son budget de mémoire. La montée de version de COSMIC n'est pas essayée, et rien n'a tourné sur une vraie carte graphique.

## Ce que cela change

- Les cinq frappes perdues ont toutes été tapées 120 ms après `Super`, le délai le plus court du banc. Le clavier n'était pas encore à la Recherche, et la lettre est partie à la fenêtre d'avant. REC-001 l'interdit. L'envoi de l'ordre prend 2 ms : le reste est dans COSMIC et dans la création de la surface. La Barre du produit doit recevoir ces frappes, pas seulement s'ouvrir vite.
- Une surface qui demande le clavier après coup ne le reçoit pas quand aucune fenêtre n'est ouverte (`refresh_focus`, cosmic-comp 1.12.0). La première exécution l'a montré : la Recherche s'ouvrait sourde sur un bureau vide. La Barre ouvre donc une surface d'un pixel, née avec le clavier, et la ferme avec la Recherche. À signaler en amont.
- L'assistant de premier démarrage de COSMIC s'ouvre par-dessus le bureau. `abib-accueil` devra le remplacer, pas s'y ajouter.
- La Barre du produit ne pourra pas reprendre ce dessin tel quel : 121 Mio contre 60 permis. Les images partagées de la surface sont la première piste.

## Résultat défavorable

Dans les deux premières exécutions, le lecteur d'écran n'a rien lu de la Barre ni des applications de COSMIC. L'épreuve restait verte quand même. Elle échoue maintenant dans ce cas, et F3 le traite.

## Pas mesuré

- Le placement des fenêtres par `Super+flèches` (BUR-S1).
- Le temps entre la touche et l'ordre : le chiffre commence quand la Barre reçoit l'ordre. Une lettre tapée dans les toutes premières millisecondes va encore à la fenêtre d'avant.
- Le retrait de l'écran qui porte la Barre : seul le second est débranché.
- Carte graphique réelle, écran à haute densité, veille.
