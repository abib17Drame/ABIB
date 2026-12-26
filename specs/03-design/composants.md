# Composants

Statut : Proposée. Un composant absent d'ici s'ajoute par une proposition, pas dans un écran.

## Règles communes

- **CMO-001** : chaque composant DOIT définir : repos, survol, focus, appui, désactivé avec raison, erreur, attente. → lint
- **CMO-002** : un contrôle désactivé DOIT pouvoir dire pourquoi, au survol et au clavier. → revue
- **CMO-003** : un composant DOIT avoir un nom, un rôle et un état accessibles. → lint
- **CMO-004** : zone d'action de 32 px au moins à la souris, 44 px en tactile. → lint

## Actions

**Bouton principal.** Aplat encre, texte plan. Un par fenêtre. Libellé : verbe et objet, « Installer la version ».
**Bouton simple.** Filet trait, texte encre. **Lien.** Texte souligné. En cobalt avec flèche s'il mène hors de la machine.
**Bouton irréversible.** Filet double rouge, texte rouge. Aplat rouge seulement dans la confirmation finale. Jamais focalisé d'office.

## Réglage

La ligne de réglage est le composant le plus utilisé. Elle évite l'interrupteur perdu à 900 px de son libellé.

```text
   Luminosité        ▓▓▓▓▓▓▓░░░  70 %
   Veille            [ après 10 minutes ▾ ]
╱╱ Ne pas déranger   [ oui             ▾ ]   jusqu'à 18:00, puis non   Rétablir
```

La valeur suit le nom, à distance fixe. Elle s'écrit en mots, dans un contrôle bordé : `champ`, filet `trait`, rayon 4. Une valeur sans bordure n'est pas modifiable. Un réglage provisoire porte des hachures en marge, sa fin et la valeur qui reviendra. Clic secondaire ou `Maj+Entrée` : choisir une [échéance](../04-fonctions/echeances.md).

Interrupteur : seulement pour un effet immédiat à deux états. Son état est écrit à côté, « oui » ou « non ».

## Liste

Lignes de 32, 44 ou 56 px, séparées par l'espace et un filet si les lignes sont denses. Sélection : aplat soufre. Sélection multiple avec `Maj` et `Ctrl`. Tri et filtre au clavier. Au-delà de 200 éléments, rendu virtuel. Une liste n'est pas une pile de cartes.

## Champ

Libellé au-dessus, toujours visible. L'exemple n'est jamais le libellé. Erreur sous le champ, avec la correction, après la sortie du champ et non pendant la frappe. Un champ de mot de passe accepte le collage et l'affichage.

## Fenêtre de décision

Réservée aux choix qui bloquent vraiment. Titre : la conséquence. Corps : deux phrases au plus. Boutons : verbes. `Échap` choisit l'issue sans risque. Si l'action peut s'annuler, on n'ouvre pas de fenêtre : on agit et on propose « Annuler » dans un avis.

## Tiroir

Surface ancrée à la Barre, angle droit, largeur 420 à 720 px. Une seule ouverte à la fois. `Échap` rend le focus à l'endroit d'origine.

## Progression

| Durée attendue | Forme |
|---|---|
| moins de 1 s | rien |
| 1 à 10 s | texte de l'étape et filet animé |
| plus de 10 s | étape, quantité faite sur totale, bouton Annuler |
| tâche du système | filet de 2 px au bord haut de la Barre, détail au clic |

Un temps restant ne s'affiche que s'il est stable depuis 5 s. Un pourcentage faux est pire qu'un nom d'étape.

## Vide

Un écran vide dit ce qui apparaîtra ici et comment. Une phrase, une action si elle existe. Pas d'illustration.

## Erreur

Trois lignes : ce qui s'est passé, ce que cela change, ce qu'on peut faire. Le détail technique est replié et copiable.

## Tableau de choix

| Besoin | Composant | Pas |
|---|---|---|
| 2 à 4 choix exclusifs | boutons radio ou segment | menu |
| 5 choix et plus | menu avec recherche | segments |
| Information passagère | avis | fenêtre |
| Comparer des valeurs | tableau | cartes |
| Aide sur un terme | texte à côté | icône « i » |
