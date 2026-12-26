# Ce que le prototype montre

Le prototype fait ressentir le bureau. Il ne protège rien et n'écrit rien : tout se passe dans la page. « Montré » veut dire visible et utilisable à la souris et au clavier. Aucune exigence n'est déclarée satisfaite ici : cela se juge sur le système.

| Spec | Montré | Absent ou simplifié |
|---|---|---|
| Bureau | réduire, agrandir, fermer, huit bords, moitiés et quarts, fenêtre voisine, plein écran, vue d'ensemble, Espaces, appel dans la Barre, application figée, 30 fenêtres | plusieurs écrans (BUR-003), mosaïque (BUR-008), Barre en haut (BUR-010) |
| Interaction | tous les raccourcis de la carte, clic secondaire, appui long, touche Menu, Échap | raccourcis modifiables (INT-001) |
| Recherche | applications, réglages changés depuis la liste, calcul, fichiers, fenêtres, noms d'ailleurs, questions simples | index réel, contenu des fichiers (REC-005, REC-006) |
| Réglages | 15 rubriques, valeur visible, valeur d'origine, « Rétablir », retour seul après 15 s | export (REG-006), réglage imposé (REG-005) |
| Échéances | poser, garder, rétablir, décision manuelle qui gagne | échéance partagée (ECH-002), reprise après arrêt (ECH-004) |
| Avis | groupes, niveaux, silence, muet par application, annuler, agenda | exceptions par personne (AVI-004), durée de 7 jours (AVI-008) |
| Fil | trois versions, aperçu, copie à côté, revenir, trou daté, modifications faites sur place | oublier un fichier (FIL-006), espace réglable (FIL-009) |
| Témoin | destinations, couper, échéance, tout couper et rétablir, limite dite | mesure réelle : les chiffres sont des exemples |
| Son et capture | écran, fenêtre, zone, image, vidéo signalée, volume par application | vraie vidéo : une image fixe la représente. La copie dans le presse-papiers aussi est simulée |
| Fichiers | dossiers, renommer, dupliquer, glisser, corbeille, annuler, clé USB, `.exe` expliqué | conflit de noms avec choix, propriétés |
| Applications | fiche avec accès, installer, retirer, données gardées | mises à jour séparées (MAJ-013) |
| Mises à jour | version en service, version gardée, retour expliqué | préparation, essai et retour automatique : voir l'épreuve F1 |
| Accueil | langue, compte, essai du clavier, réseau, taille du texte | reprise après coupure (ACC-007) |
| Secours | six actions, de la plus sûre à la plus grave, effet décrit avant | tout effet réel. Les deux actions qui effacent sont inertes |
| Comptes | verrou, invité, changement de phrase | délai après échecs (CPT-009), plusieurs comptes ouverts |
| Impression, sauvegarde, énergie | cause d'un travail bloqué, trois dates de sauvegarde, profils | aperçu avant impression (IMP-006) |
| Accessibilité | clavier partout, contraste, texte jusqu'à 130 %, moins de mouvement, grand pointeur, clavier à l'écran | texte à 200 %, lecteur d'écran : à juger dans l'épreuve F3 |
| Installation, famille, assistant, compatibilité | rien d'interactif | écrans à concevoir avec `/ecran` au moment de leur lot |

## Vérifier

`node epreuve.js` joue 15 parcours avec une vraie souris et un vrai clavier, puis mesure le temps de script et de mise en page par image, sans le décor.

Dans le conteneur de développement, le 26 décembre 2026, avec cinq fenêtres ouvertes : médiane de 2,1 à 2,6 ms selon le geste, 95 % des images sous 3 ms, aucune image calculée au repos. À 60 images par seconde, une image dispose de 16,7 ms. La peinture et le décor ne sont pas compris : ils dépendent de la carte graphique et restent à mesurer sur la machine Plancher.
