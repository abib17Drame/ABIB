# Essayer ABIB sans vraie machine

## Compiler

Il y a **deux espaces Cargo**, car libcosmic est long à compiler.

| Où | Contient | Commande |
|---|---|---|
| racine | services et bibliothèques | `cargo build --workspace --locked` |
| `composants/abib-barre` | Barre, Réglages, `abib-widgets` | `cd composants/abib-barre && cargo build --locked` |

Rust est fixé par `rust-toolchain.toml`. Paquets Ubuntu utiles : `clang libbpf-dev libxkbcommon-dev libwayland-dev pkg-config just`. Pour l'atelier : `sway grim wtype dbus python3-pil`.

```bash
just controler
```
```bash
just interface
```

`outils/contrats.py` échoue sur une machine sans service D-Bus installable. Ce n'est pas grave : le workflow `controler` le vérifie à chaque poussée.

## Voir un écran

Un bureau Wayland sans moniteur, des touches envoyées au clavier, des captures.

```bash
export ATELIER=/tmp/abib-atelier
dbus-run-session -- bash outils/atelier/regarder.sh energie Tab Return
```

Les images arrivent dans `$ATELIER/vues/`. Le premier mot est la page : `reseau ecran son imprimantes clavier energie avis apparence acces applications comptes stockage versions aide assistant machine`, ou un écran entier : `accueil installer secours`. `LANGUE=en_US.UTF-8` montre l'anglais, `TAILLE=3840x2160` change la taille.

La machine d'essai n'a ni carte son ni second écran. De faux outils les remplacent, dans un espace de montage privé :

```bash
unshare -m dbus-run-session -- bash outils/atelier/avec-faux.sh "wpctl cosmic-randr" son Tab Tab Left
```

La famille s'essaie de bout en bout, avec de vrais comptes jetables :

```bash
unshare -m dbus-run-session -- bash outils/atelier/famille.sh
```

`outils/atelier/faux/imprimante` est un pilote CUPS qui se bloque à la page 3 puis reprend. Le motif `test` de SANE simule un scanner.

## Lancer une épreuve lourde

Elles tournent chez GitHub, dans une machine virtuelle. **Pour en lancer une, change la dernière ligne de son fichier et pousse.**

| Fichier | Prouve | Durée constatée |
|---|---|---|
| `essais/lancements/image.txt` | construire, démarrer, mettre à jour, revenir | longue |
| `essais/lancements/bureau.txt` | la session, la Barre, les photos d'écran | longue |
| `essais/lancements/installation.txt` | l'ISO, puis installation et premier démarrage | jusqu'à 150 min |
| `essais/lancements/disque.txt` | chiffrement et Secours | longue |
| `essais/lancements/coupures.txt` | coupures de courant pendant une écriture | longue |

Lire le résultat, avec les erreurs et les photos :

```bash
bash outils/atelier/suivre.sh NUMERO_DE_L_EXECUTION
```

Une épreuve ne se relance jamais « pour voir » : trouve d'abord la cause.

## Changer les paquets de l'image

1. Modifier `image/paquets.txt`, avec un commentaire qui dit pourquoi.
2. Pousser : le workflow `verrouiller` calcule les empreintes.
3. Quand il est vert, recopier les listes, relire le diff, pousser :

```bash
python3 outils/atelier/verrous.py NUMERO_DE_L_EXECUTION
```

Sans l'étape 3, l'image ne contient pas le paquet.

## Pièges déjà payés

- La première touche envoyée par `wtype` se perd si aucun clavier virtuel n'existe. `commun.sh` en garde un ouvert.
- Un robot ne lit pas nos fenêtres tant que l'accessibilité n'est pas activée : `ecouter()` dans `outils/epreuve_installation.py`.
- CUPS : régler la plage de pages **avant** de relancer l'imprimante, sinon tout se réimprime. Ordre : `hold`, `-P n-`, `cupsenable`, `resume`.
- Les commandes lancées par nos programmes ont un chemin absolu et un environnement vidé (COD-005).
- La photo prise juste après « abib login: » est collée à cette ligne dans le journal : `photos.py` ne la voit pas.
- Un avis envoyé par un service administrateur n'a pas la langue de la personne. Il part de sa session (voir `montrer` dans `famille.rs`).
- GitHub n'accepte pas une action par `workflow_dispatch` hors de la branche par défaut. D'où les fichiers de lancement.
