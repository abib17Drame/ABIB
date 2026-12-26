# SAI : claviers et saisie

Statut : Proposée · Lot 1 pour les agencements, lot 2 pour la carte · Dépend de : [Langues](../03-design/langues.md)

## But
Taper juste, du premier écran au dernier, avec les touches gravées sur le clavier.

## Agencements

| Choix | Base Linux | Pour qui |
|---|---|---|
| Français AZERTY | `fr(oss)` | proposé d'abord en français |
| Anglais QWERTY | `us` | proposé d'abord en anglais |
| QWERTY avec accents | `us(altgr-intl)` | écrire en français sur un portable importé |

Ce sont les agencements de Linux, inchangés. Tous les autres restent dans une liste avec recherche. L'installation demande de taper quelques lettres au lieu de faire deviner un nom.

## Exigences
- **SAI-001** : `é è ê ë à ç ù œ « » €` et leurs capitales utiles DOIVENT se taper sur les trois agencements, et la carte du clavier DOIT montrer comment. → S1
- **SAI-002** : ABIB NE DOIT PAS modifier un agencement de l'amont. → lint
- **SAI-003** : l'installateur DOIT faire essayer le clavier avant la création de la phrase du disque. → revue
- **SAI-004** : `Super+?` (sur AZERTY, `Super+,` suffit) DOIT afficher la carte du clavier actif, mise à jour quand on tient `AltGr`. → S1
- **SAI-005** : l'agencement du système DOIT être le même au déverrouillage du disque et à la connexion. Si une personne en choisit un autre pour sa session, les deux premiers écrans nomment celui qu'ils utilisent. La phrase du disque est limitée aux signes que l'écran de démarrage sait saisir. → S2
- **SAI-006** : `Super+Espace` change d'agencement en moins de 100 ms et affiche son nom. → revue
- **SAI-007** : les méthodes de saisie complexes (chinois, japonais) DOIVENT fonctionner dans les Flatpak par IBus ou Fcitx. → S3
- **SAI-008** : le clavier à l'écran DOIT apparaître au toucher d'un champ et proposer les accents par appui long. → revue
- **SAI-009** : pavé tactile : toucher pour cliquer, désactivation pendant la frappe, défilement à deux doigts, inversion au choix. → revue
- **SAI-010** : l'historique du presse-papiers est désactivé par défaut. Activé, il DOIT exclure ce que les gestionnaires de mots de passe marquent et s'effacer au verrouillage. → S4

## Scénarios
### SAI-S1 : du français sur un QWERTY
Étant donné un portable QWERTY avec accents et une personne qui découvre ABIB, quand elle ouvre la carte et recopie « Ça coûte 30 €, cœur léger », alors chaque signe est juste en moins de 2 min.
### SAI-S2 : du disque au bureau
Étant donné l'agencement « Français AZERTY », pour le système, quand on tape la même phrase aux trois écrans, alors les caractères sont identiques. Étant donné une session en QWERTY, alors les deux premiers écrans affichent « Français AZERTY ».
### SAI-S3 : japonais dans Firefox
Étant donné Fcitx actif, quand on compose un mot dans Firefox isolé, alors la composition s'affiche à sa place.
### SAI-S4 : mot de passe copié
Étant donné l'historique activé, quand un gestionnaire copie un mot de passe, alors il n'y figure pas.
