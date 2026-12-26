# Rapport F3 : l'accès

**Question.** Une personne aveugle peut-elle se servir d'ABIB, bâti sur COSMIC ?

**Seuil fixé avant** ([lot 0](../specs/06-projet/lot-0.md)) : liste, champ, bouton, réglage et changement d'état annoncés ; parcours clavier complet ; saisie de la phrase du disque guidée par le son ; avis d'un utilisateur aveugle.

**Matériel et versions.** Machine virtuelle QEMU/KVM, image ABIB signée, at-spi2-core 2.62.2, COSMIC 1.12.0, session en français. Exécution 51909341716, commit `8e8e572`.

**Méthode.** Orca tourne dans la session. On ouvre la Recherche au clavier, on tape, on se déplace, on ferme. Le banc note l'arbre reçu par AT-SPI et chaque phrase dite par Orca. Reproduire : workflow `bureau`.

## Mesures

| Élément | Résultat |
|---|---|
| Champ de la Recherche | dit : « Recherche zone de saisie Que cherches-tu ? » |
| Liste et choix | dits : « Résultats Liste à 3 éléments », « Fichiers COSMIC » |
| Changement après la frappe | dit : « Un résultat, Terminal COSMIC » |
| Boutons de la Barre et leur état | dans l'arbre : « Terminal COSMIC », « ouverte, au premier plan ». Non parcourus par Orca |
| Réglages de COSMIC | **muets** : rien dans l'arbre |
| Fichiers de COSMIC | **muets** : rien dans l'arbre |

## Verdict

**La Barre et la Recherche passent. Les applications de COSMIC échouent.** L'épreuve n'est pas tranchée : il manque la phrase du disque et l'avis d'une personne aveugle.

## Ce que cela change

- at-spi 2.61 a retiré `ScreenReaderEnabled` et ne publie plus que `IsEnabled`. AccessKit le suit depuis `accesskit_unix` 0.22. Un programme bâti avec une version plus ancienne ne dit rien sous Fedora 45. La Barre a été mise à jour.
- Pour les applications de COSMIC, cela ne suffirait pas : libcosmic déclare une fenêtre sans en envoyer le contenu (ADR-017).
- C8 bloque une version dont les Réglages ou les Fichiers sont muets. Trois voies : corriger libcosmic en amont, livrer d'autres applications déjà lisibles, ou écrire ces écrans nous-mêmes, dans la limite des onze composants (C11). **Recommandation** : l'amont d'abord, et mesurer pendant ce temps les applications GTK équivalentes. Ce choix revient au fondateur.

## Pas mesuré

- La phrase du disque guidée par le son (A11-012) : rien n'est écrit.
- La voix elle-même : le banc lit le texte envoyé à la synthèse, il n'écoute pas.
- L'avis d'une personne aveugle ou malvoyante. Aucun agent ne peut le remplacer.
- L'écran de connexion et l'installateur avec Orca.
