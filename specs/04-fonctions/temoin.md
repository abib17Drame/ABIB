# TEM : le Témoin

Statut : Proposée · Lot 3 · Dépend de : [Vue système](../01-architecture/systeme.md), [Vie privée](../02-securite/vie-privee.md)

## But
Savoir, sans le chercher, quelle application envoie des données ou capte le son et l'image. Pouvoir couper.

## À l'écran
| État | Barre | Second signe |
|---|---|---|
| Rien ne sort | nom de l'application, encre | aucun |
| Envoi | nom et quantité en cobalt : « Firefox 340 Ko » | flèche sortante |
| Capture | « Micro », « Caméra » ou « Écran » en cobalt, tant que dure la capture | mot |
| Une autre application envoie | son nom, à droite de la première, pendant 5 s | flèche |
| Coupé | nom barré, « réseau coupé » | trait |
| Indisponible | « Témoin arrêté » | texte |

Le Témoin ne bouge pas au rythme des paquets. Il s'allume si une application a envoyé plus de 10 Ko en 5 s et s'éteint après 5 s de silence. Ces seuils sont réglés en test : trop sensible, on ne le regarde plus.

## Fonctionnement
`abib-temoind` attache un programme eBPF à la portée systemd de chaque application et compte les octets sortants. Il relie les adresses aux noms de domaine à partir des résolutions faites par `systemd-resolved`.

## Ce qu'il ne sait pas
Dit dans le détail, en clair :
- quel onglet du navigateur envoie, seulement que c'est le navigateur ;
- le contenu envoyé ;
- le nom de domaine, si l'application utilise son propre DNS chiffré : l'adresse est alors affichée ;
- le trafic d'un service partagé, regroupé sous « Système ».

## Exigences
- **TEM-001** : toute application qui envoie plus de 10 Ko DOIT apparaître en moins d'une seconde. → S1
- **TEM-002** : couper DOIT prendre effet en moins de 500 ms, connexions établies comprises, sans fermer l'application. → S2
- **TEM-003** : la coupure DOIT survivre à la relance de l'application et accepter une échéance. → S2
- **TEM-004** : la captation DOIT rester affichée tant qu'elle dure et NE DOIT PAS pouvoir être masquée par une application, même en plein écran. → S3
- **TEM-005** : si `abib-temoind` s'arrête, le Témoin DOIT le dire. Il NE DOIT jamais afficher « rien ne sort » sans mesure. → S4
- **TEM-011** : une coupure confirmée DOIT tenir quand `abib-temoind` tombe (programme et table eBPF épinglés dans le noyau) et être rétablie au démarrage avant toute application. → S7
- **TEM-006** : l'historique DOIT rester local, 30 jours, par application, domaine et heure. → revue
- **TEM-007** : le surcoût DOIT rester sous 2 % de débit et 1 % d'un cœur à 100 Mbit/s. → mesure
- **TEM-008** : `Super+Échap` DOIT couper réseau, micro et caméra pour tous, et le même geste rétablit les autorisations d'avant, sans lever une coupure plus ancienne. → S5
- **TEM-009** : le programme eBPF DOIT être limité aux droits `CAP_BPF` et `CAP_NET_ADMIN`, sans accès au contenu des paquets au-delà des en-têtes. → revue
- **TEM-010** : un processus DOIT être rattaché à l'application qui l'a lancé, même s'il change de nom. → S6

## Détail
Dans le Tiroir, onglet « Ce qui sort » : une ligne par destination, quantité, dernière fois. Actions : couper l'application, couper maintenant jusqu'à une échéance, ouvrir ses permissions. Pas de carte du monde, pas de graphique décoratif.

Bloquer un domaine seul n'est pas en v1 : facile à contourner, et cela promettrait trop.

## Scénarios
### TEM-S1 : envoi discret
Étant donné un éditeur de texte qui envoie 50 Ko, quand l'envoi part, alors son nom s'affiche en cobalt avec la quantité, à 5 % près.
### TEM-S2 : couper une heure
Étant donné un téléversement en cours, quand on choisit « Couper pendant 1 heure », alors le flux cesse en moins de 500 ms, l'application vit toujours, sa relance reste coupée et le réseau revient à l'heure dite.
### TEM-S3 : micro en plein écran
Étant donné une application en plein écran, quand elle ouvre le micro, alors « Micro » apparaît par-dessus dans une zone qu'elle ne contrôle pas.
### TEM-S4 : service tué
Étant donné `abib-temoind` tué, quand une application envoie, alors la Barre dit « Témoin arrêté » jusqu'à sa reprise.
### TEM-S5 : tout couper
Étant donné une application déjà coupée et une autre en appel, quand on tape deux fois `Super+Échap`, alors réseau, micro et caméra sont de nouveau permis à la seconde, et la première reste coupée. La reprise de l'appel dépend de l'application et du correspondant.
### TEM-S6 : processus déguisé
Étant donné une application qui lance `curl` renommé, quand il envoie, alors le trafic est compté à l'application.
### TEM-S7 : coupure sans gardien
Étant donné une application coupée, quand `abib-temoind` est tué puis la machine redémarrée, alors l'application n'a jamais pu émettre.
