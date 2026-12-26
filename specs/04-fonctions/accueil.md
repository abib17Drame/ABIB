# ACC : premier démarrage

Statut : Proposée · Lot 1 pour langue, compte et bureau, lot 3 pour les explications en situation · Dépend de : [Comptes](comptes.md), [Langues](../03-design/langues.md)

## But
Rendre la machine personnelle en moins de trois minutes, puis se retirer. L'accueil n'est pas une visite commerciale.

## Écrans
1. Langue et clavier, déjà remplis. 2. Nom et mot de passe. 3. Wi-Fi, facultatif. 4. Texte et contraste, avec aperçu réel. 5. Fin : le bureau, directement.

Les trois idées d'ABIB s'apprennent en situation. La première fois qu'un fichier est enregistré, qu'une application envoie des données ou qu'un réglage change, une phrase apparaît près du signe concerné. Une seule fois chacune.

## Exigences
- **ACC-001** : aucun compte en ligne NE DOIT être demandé ni suggéré. → revue
- **ACC-002** : seuls le nom et le mot de passe sont obligatoires. → S1
- **ACC-003** : tout choix de l'accueil DOIT être modifiable ensuite dans les Réglages. → revue
- **ACC-004** : l'accueil DOIT proposer l'essai du clavier avec les lettres é, ç et œ. → revue
- **ACC-005** : l'Assistant NE DOIT PAS être activé ni téléchargé pendant l'accueil. → S1
- **ACC-006** : chaque explication en situation DOIT apparaître une fois au plus et pouvoir être coupée en bloc. → S2
- **ACC-007** : une coupure pendant l'accueil DOIT reprendre à la même étape sans compte à moitié créé. → S3

## Scénarios
### ACC-S1 : le plus court chemin
Étant donné une machine installée, quand la personne donne seulement nom et mot de passe, alors le bureau s'ouvre en moins de 60 s et aucun modèle n'a été téléchargé.
### ACC-S2 : première sauvegarde de fichier
Étant donné un premier document enregistré deux fois, quand le point est confirmé par le Fil, alors une phrase près du Témoin dit « L'état d'avant est gardé. Super+Z pour y revenir. » et ne réapparaît jamais.
### ACC-S3 : coupure
Étant donné le mot de passe saisi, quand la machine s'éteint avant la fin, alors l'accueil reprend et aucun compte incomplet n'existe.
