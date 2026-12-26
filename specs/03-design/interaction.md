# Interaction

Statut : Proposée

## Principes

1. **Agir, puis annuler.** L'annulation remplace la confirmation partout où elle est possible.
2. **Un geste, un effet, partout.** `Maj+Entrée` propose toujours une échéance. `Super+Z` ouvre toujours le Fil.
3. **La réponse est immédiate, le résultat est vrai.** L'interface réagit en 100 ms et ne dit « fait » qu'après confirmation du service.
4. **On ne vole jamais le focus.** Une fenêtre qui s'ouvre seule attend dans la Barre.
5. **Le chemin visible existe toujours.** Un raccourci accélère, il ne cache pas la seule façon de faire.

## Délais

| Limite | Signification | Règle ABIB |
|---|---|---|
| 0,1 s | sensation de réponse instantanée | tout appui change quelque chose |
| 1 s | fil de pensée conservé | au-delà, dire ce qui se passe |
| 10 s | limite de l'attention | au-delà, progression et annulation |

Source : Nielsen Norman Group.

## Raccourcis

| Touches | Effet |
|---|---|
| `Super` | Recherche |
| `Super+Z` | Fil de l'application active |
| `Super+Maj+Z` | Fil du système |
| `Super+T` | Échéances en cours |
| `Super+N` | Avis |
| `Super+Tab` | Fenêtres |
| `Super+flèches` | Placer la fenêtre |
| `Super+1…9` | Fenêtre de ce rang |
| `Super+Page haut / bas` | Espace précédent, suivant |
| `Super+L` | Verrouiller |
| `Super+Espace` | Clavier suivant |
| `Super+?` | Carte des raccourcis et du clavier |
| `Impr` | Capture |
| `Super+Alt+S` | Lecteur d'écran |
| `Super+Échap` | Couper réseau, micro et caméra d'un coup |

- **INT-001** : tout raccourci DOIT être modifiable, et un conflit DOIT nommer les deux actions. → S1
- **INT-002** : tout geste de glissement DOIT avoir un équivalent sans glissement. → revue
- **INT-003** : tout geste tactile DOIT avoir un équivalent visible. → revue
- **INT-004** : `Échap` DOIT fermer la surface du dessus et rendre le focus à son origine. → S2
- **INT-005** : le survol seul NE DOIT déclencher aucune action. → revue
- **INT-006** : aucune surface ABIB NE DOIT prendre le focus pendant une frappe. → S3

## Pointeur et tactile

Clic secondaire : menu du contexte, avec les raccourcis affichés. Appui long : même menu. Clic du milieu : jamais nécessaire. Défilement inertiel seulement au pavé tactile et au doigt. Cibles tactiles séparées d'au moins 8 px.

## Fréquence et effort

Une action quotidienne demande un geste. Une action hebdomadaire, deux. Une action annuelle peut en demander cinq si chacun est clair. La fréquence est constatée pendant les tests, pas supposée.

## Scénarios

### INT-S1 : raccourci déjà pris
Étant donné `Super+Z` lié au Fil,
quand l'utilisateur l'attribue à une autre action,
alors il voit les deux noms et choisit laquelle garde le raccourci.

### INT-S2 : fermeture en cascade
Étant donné un menu ouvert dans un tiroir ouvert,
quand l'utilisateur appuie deux fois sur `Échap`,
alors le menu puis le tiroir se ferment et le focus revient dans l'application, à la même place.

### INT-S3 : avis pendant la frappe
Étant donné une phrase en cours de frappe,
quand un avis important arrive,
alors aucun caractère n'est perdu ni redirigé.
