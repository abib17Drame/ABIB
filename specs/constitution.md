# Constitution d'ABIB

Statut : adoptée par délégation du fondateur le 26 décembre 2026. Ces articles priment sur tout autre document. Les modifier demande un ADR validé par le fondateur.

## Vocabulaire normatif

**DOIT** et **NE DOIT PAS** sont obligatoires. **DEVRAIT** admet une exception écrite. **PEUT** est facultatif.

## Articles

**C1. Les données de l'utilisateur passent avant tout.** Entre perdre une fonction et risquer un fichier, on perd la fonction. Une version capable de détruire des données n'est pas publiée, quelle que soit la date.

**C2. Le système tourne sans nous.** Aucun compte ABIB, aucun serveur ABIB nécessaire pour installer, ouvrir une session, travailler ou restaurer. Si le projet s'arrête, les machines continuent.

**C3. Rien ne sort en silence.** Aucun composant ABIB n'émet de données sans que la documentation dise quoi, vers où et pourquoi, et sans qu'un réglage permette de l'arrêter.

**C4. Ce qui peut s'annuler s'annule. Ce qui ne le peut pas prévient.** Une action irréversible est nommée comme telle avant d'être exécutée.

**C5. On réutilise ce qui protège, on crée ce qui se voit.** Noyau, chiffrement, compositeur, pile réseau, audio et impression viennent de l'amont, sans fork permanent. L'originalité va dans l'expérience.

**C6. L'IA propose, un programme décide, l'humain confirme.** Aucun modèle n'exécute de commande libre. Tout le système fonctionne sans IA.

**C7. Le français et l'anglais ont le même soin.** Tout texte visible existe dans les deux langues. Une traduction automatique non relue n'est jamais livrée. Ajouter une langue est une décision du fondateur.

**C8. L'accessibilité bloque une version.** Un parcours essentiel impossible au clavier ou au lecteur d'écran est un défaut bloquant.

**C9. Un chiffre se mesure.** Les budgets des specs sont des objectifs jusqu'à leur mesure sur le banc. Un résultat défavorable se publie aussi.

**C10. Celui qui produit ne valide pas.** Un relecteur au contexte vierge juge le code. L'humain valide le besoin, la spec et la publication.

**C11. On sait refuser.** Chaque composant maison est une charge à vie. La v1 en compte onze au plus : ceux de la [vue système](01-architecture/systeme.md).

**C12. On dit la vérité.** Pas de promesse absolue, ni « inviolable », ni « 100 % sécurisé ». Les limites connues figurent à côté de la fonction.

## Forme d'une exigence

`- **MAJ-004** : phrase vérifiable. → S2`

La flèche indique la vérification : un scénario (`S2`), `mesure`, `lint` ou `revue`. Une exigence sans vérification est refusée par `spec_check.py`.

## Statuts

`Proposée` : écrite, en attente. `Validée` : accord explicite du fondateur, codable. `Implémentée` : tests et revue convergés. `Retirée` : conservée pour l'histoire. Un commentaire n'est pas une validation. Il faut un accord explicite.
