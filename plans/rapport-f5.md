# Rapport F5 : le Témoin

**Question.** Peut-on compter et couper par application sans gêner ?

**Seuil fixé avant** ([lot 0](../specs/06-projet/lot-0.md)) : 5 % d'écart, coupure en 500 ms, moins de 2 % de débit perdu.

**Matériel et versions.** Machine virtuelle à 4 cœurs, noyau 6.18.44, `aya` 0.16.0, clang 18.1.3. Pas une machine ABIB : le noyau de l'image et la machine Plancher restent à mesurer.

**Méthode.** Deux espaces réseau reliés par un câble virtuel, sans accès extérieur. Chaque application vit dans son cgroup. La vérité est le compteur de l'interface. Reproduire : `essais/epreuves/f5/mesurer.py`, en administrateur, sur une machine jetable.

## Mesures

| Mesure | Résultat | Seuil |
|---|---|---|
| Écart avec l'interface, de 50 Ko à 200 Mo | 0,03 à 0,22 % | 5 % |
| Écart avec l'interface, 10 Ko | 0,8 % | 5 % |
| Écart avec ce que l'application a écrit | 0,1 à 3,2 %, à cause des en-têtes | 5 % |
| Coupure d'un téléversement, commande comprise | 1,4 à 2,0 ms sur 15 essais | 500 ms |
| Application vivante, relance coupée, reprise après | 15 sur 15 | toutes |
| Échéance d'une seconde | réseau rendu après 1,05 à 1,08 s | aucun |
| Octets d'un processus enfant | comptés à son application | TEM-010 |
| Débit perdu, vers 27 Gbit/s | de 0 à 1 % selon la série, sous la dispersion de 5 % | 2 % |
| Un cœur à 100 Mbit/s | 0,02 % | 1 % (TEM-007) |

Une première série donnait une coupure à 0,0 ms et 3,3 % de perte. Le chronomètre partait après l'ordre et les séries n'alternaient pas. Elle est écartée.

## Verdict

**Réussie sur ce matériel.** Compteur et coupure tiennent dans 75 lignes de programme noyau. Il ne lit que la taille des paquets.

## Ce que cela change

- Le programme s'attache une fois, au-dessus des applications, et range par ancêtre. Pas besoin de surveiller chaque lancement.
- La Barre DOIT lancer chaque application dans sa propre portée systemd, sinon son trafic est compté à la Barre.
- Épinglés, le programme et la table survivent au processus. Après un redémarrage, il faut les reposer avant les applications (TEM-011) : pas encore essayé.
- `code.md` demande un programme eBPF en Rust. L'éditeur de liens `bpf-linker` 0.13 exige LLVM 23, absent ici. L'épreuve utilise du C. Le lot 3 tranche.

## Pas mesuré

UDP et QUIC, paquets bruts (un programme avec `CAP_NET_RAW` peut échapper au compteur), noms de domaine, vraie carte réseau, micro et caméra.
