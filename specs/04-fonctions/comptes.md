# CPT : comptes, verrouillage, invité

Statut : Proposée · Lot 1 · Dépend de : ADR-012, [Menaces](../02-securite/menaces.md)

## But
Partager une machine sans partager sa vie.

## Exigences
- **CPT-001** : un compte NE DOIT PAS pouvoir lire les fichiers d'un autre. Dossiers personnels en `0700`. → S1
- **CPT-002** : le premier compte administre. Les suivants sont ordinaires par défaut. → revue
- **CPT-003** : le verrouillage DOIT couvrir tous les écrans, et si le programme de verrouillage s'arrête, l'écran DOIT rester opaque. → S2
- **CPT-004** : la machine DOIT se verrouiller à la mise en veille et à la fermeture du capot. → S3
- **CPT-005** : sur l'écran verrouillé, les avis DOIVENT cacher leur contenu par défaut. → revue
- **CPT-006** : la session Invité DOIT vivre en mémoire, être plafonnée à 25 % de celle-ci et disparaître à la fermeture. → S4
- **CPT-007** : l'Invité NE DOIT accéder ni aux réglages système, ni aux autres comptes, ni aux disques internes. Il utilise les réseaux connus sans voir leurs mots de passe. → S4
- **CPT-008** : ouvrir l'Invité depuis l'écran verrouillé DOIT garder la session du propriétaire fermée à clé. → S4
- **CPT-009** : après cinq échecs, un délai croissant s'applique, sans jamais effacer de données. → revue
- **CPT-010** : supprimer un compte DOIT proposer de garder ses fichiers dans une archive et dire leur taille. → S5
- **CPT-011** : empreinte et clé FIDO2 sont possibles pour déverrouiller. Le mot de passe reste nécessaire à la première ouverture. → revue
- **CPT-012** : le trousseau DOIT s'ouvrir avec la session et se fermer avec elle. → revue

- **CPT-013** : à la création d'un deuxième compte, ABIB DOIT dire la limite ci-dessous et proposer une phrase de disque propre à cette personne, révocable avec le compte. → S6

**Limite** : tous les comptes partagent un volume chiffré. Un administrateur peut lire les fichiers des autres. Une personne qui connaît une phrase du disque aussi, en démarrant sur une clé USB. Les droits `0700` protègent dans ABIB, pas en dehors. Un chiffrement par compte (`systemd-homed`) est à étudier après la v1.

L'espace Invité porte des hachures sur la Barre : tout y est provisoire.

## Scénarios
### CPT-S1 : frère curieux
Étant donné deux comptes, quand le second ouvre le dossier du premier, alors l'accès est refusé et l'interface explique comment partager un fichier.
### CPT-S2 : panne du verrou
Étant donné un écran verrouillé, quand son processus est tué, alors aucun contenu n'apparaît et le verrou revient.
### CPT-S3 : réveil
Étant donné une session ouverte, quand le capot se ferme puis s'ouvre, alors la première image affichée est le verrou.
### CPT-S4 : prêter dix minutes
Étant donné une session verrouillée, quand on ouvre l'Invité, télécharge un fichier puis ferme, alors l'ouverture prend moins de 10 s, le propriétaire retrouve tout, et une recherche sur le disque ne trouve pas le fichier.
### CPT-S5 : départ
Étant donné un compte de 12 Go, quand on le supprime en gardant ses fichiers, alors une archive lisible par l'administrateur est vérifiée avant toute suppression.
### CPT-S6 : départ d'un colocataire
Étant donné un second compte avec sa propre phrase de disque, quand le compte est supprimé, alors sa phrase n'ouvre plus le disque et celle du propriétaire marche toujours.
