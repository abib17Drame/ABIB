# Vision

Statut : Proposée

## Le constat

Un ordinateur personnel devrait obéir à la personne qui l'utilise. Les systèmes courants échouent sur des points précis :

| Défaut | Ce que vit l'utilisateur | Réponse d'ABIB |
|---|---|---|
| Une mise à jour casse la machine | Réinstallation, documents perdus, dépendance à un ami « qui s'y connaît » | Images complètes testées, retour à la version précédente |
| On ignore ce qui part sur le réseau | Télémétrie, envois en arrière-plan, publicité | Le Témoin nomme l'application qui émet et peut la couper |
| On n'ose rien toucher | Un réglage changé un soir reste cassé un mois | Le Fil garde l'historique, les Échéances rétablissent seules |
| Un fichier écrasé est perdu | « J'avais enregistré par-dessus » | États antérieurs gardés après les enregistrements, dans une limite d'espace |
| Les messages d'erreur ne disent rien | `0x80070057` | Cause, conséquence, action, en langue claire |
| Une machine encore bonne devient trop lente | Achat forcé | Budgets de mémoire tenus par des tests |
| Un compte est exigé pour ouvrir son propre ordinateur | Dépendance à un fournisseur | Aucun compte en ligne |
| L'assistant IA est imposé et voit tout | Méfiance, désactivation impossible | IA facultative, isolée, supprimable |
| Sous Linux, il faut un terminal | Abandon après une semaine | Aucun parcours essentiel ne demande un terminal |

## La réponse

ABIB est un bureau où l'on essaie sans crainte. C'est l'idée centrale. Le système prend en charge trois choses que l'humain fait mal : se souvenir de l'état d'avant, surveiller ce qui sort, remettre en place ce qui était provisoire.

Trois fonctions portent cette idée, et ce sont elles qui rendent ABIB reconnaissable :

1. **[Le Fil](../04-fonctions/fil.md)** : les états antérieurs du document et des réglages que l'on a sous les yeux, d'un seul raccourci.
2. **[Le Témoin](../04-fonctions/temoin.md)** : ce qui sort de l'application active, et le nom de toute autre application qui envoie en arrière-plan.
3. **[Les Échéances](../04-fonctions/echeances.md)** : tout réglage compatible peut n'être changé que pour un temps.

## Pour qui

D'abord l'étudiant, l'enseignant, la petite entreprise et la famille qui partagent un portable parfois ancien. Ensuite toute personne, partout, qui veut un ordinateur sans surveillance ni peur de casser. L'ancrage sénégalais se voit dans les langues, les parcours et l'exigence. Il ne se réduit pas à un motif en fond d'écran.

## Comment savoir si on a réussi

Avant toute annonce publique, vingt personnes non informaticiennes utilisent ABIB comme système principal pendant huit semaines.

| Mesure | Seuil |
|---|---|
| Personnes encore sur ABIB à la fin | au moins 14 sur 20 |
| Documents perdus par la faute du système | 0 |
| Tâches quotidiennes réussies sans aide ni terminal (10 tâches) | au moins 90 % |
| Personnes réussissant seules l'exercice de récupération avec Le Fil | au moins 16 sur 20 |
| Personnes capables d'expliquer ce que signifie le bleu du Témoin | au moins 16 sur 20 |

Les mesures viennent d'observations et d'un entretien hebdomadaire, sans télémétrie. Si le troisième ou le quatrième seuil échoue, la conception est à revoir avant d'ajouter la moindre fonction.

## Phrase de présentation

> ABIB. Né au Sénégal. Conçu pour le monde.

L'origine du nom est simple et le reste : c'est le prénom du créateur.
