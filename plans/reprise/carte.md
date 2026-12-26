# La carte du code

## Les neuf composants

| Dossier | Rôle | Privilèges |
|---|---|---|
| `composants/abib-barre` | Barre, Recherche, Tiroir, réglages rapides, agenda, arrêt | aucun |
| `composants/abib-reglages` | Réglages, premier démarrage, installateur, Secours, page famille | aucun |
| `composants/abib-accueil` | tout geste d'administration : premier compte, comptes, famille, installation, Secours, prises USB | root, par prise locale ou `pkexec` |
| `composants/abib-fil` | états passés des documents, et la sauvegarde restic (`abib-fil sauvegarde`) | aucun |
| `composants/abib-temoind` | ce que chaque application envoie, et la coupure | root, borné |
| `composants/abib-echeance` | réglage pour un moment, batterie, nouvel écran branché | aucun |
| `composants/abib-avis` | les avis | aucun |
| `composants/abib-assistant` | diagnostic par règles, aide | aucun, sans réseau |
| `composants/abib-majd` | versions du système | root, borné |

La plupart ont des modes : `abib-reglages installer`, `abib-accueil famille-garde`. Ils sont listés dans leur `main.rs`. Chaque fichier dit son rôle à sa première ligne `//!`.

## Les bibliothèques

| Nom | Sert à |
|---|---|
| `abib-widgets` | fenêtre, page, clavier, lecteur d'écran, mouvement. Toute fenêtre passe par elle |
| `abib-jetons` | couleurs, tailles, durées. Seule source permise |
| `abib-mouvement` | ressorts interruptibles |
| `abib-textes` | textes Fluent, dates, tailles de fichiers |
| `abib-machine` | lire et changer lumière, son, Wi-Fi, énergie |
| `abib-etat` | écrire un fichier sans jamais le laisser à moitié |
| `abib-disques` | disques, phrases de passe, choix d'installation, sans rien écrire |
| `abib-droits` | qui appelle un service, en a-t-il le droit |
| `abib-migration` | reprendre un ancien disque en lecture seule |

`abib-widgets` est dans `bibliotheques/` et compile avec l'espace de la Barre.

## Le reste

- `image/` : le Containerfile, les paquets et leurs empreintes, et `racine/`, copiée telle quelle dans l'image. Unités systemd, règles polkit, udev et firewalld s'y trouvent.
- `contrats/` : interfaces D-Bus, comparées au code. Pour les réécrire : `python3 outils/contrats.py ecrire`.
- `textes/fr` et `textes/en` : toutes les phrases. `textes/*/aide.md` : les 22 pages d’aide.
- `outils/` : contrôles, construction, épreuves. `outils/atelier/` : regarder un écran.
- `design/prototype/` : la référence visuelle.

## Ajouter une page aux Réglages

Copie `composants/abib-reglages/src/famille.rs`, le plus récent. Une page a :

- `Quoi` : ce qu'on peut toucher. `Reponse` : ce qui revient d'un travail long.
- `page()` dessine, `geste()` réagit, `recevoir()` range la réponse, `annonce()` parle au lecteur d'écran.
- Tout travail long part dans un fil séparé et revient par `voix.dire(Message::…)`. La fenêtre n'attend jamais.
- Dans `reglages.rs`, chercher `famille` : neuf endroits à compléter. Le compilateur signale la plupart.
- `Suite::Tenir(quoi)` donne le clavier à une pièce après un changement de vue.

## Ajouter un geste d'administration

Copie `composants/abib-accueil/src/famille.rs` et `sn.abib.famille.policy`. La demande arrive en une ligne de JSON, jamais en arguments. Le programme root revérifie tout. La page appelle `administrer("mode", &demande)`, dans `comptes.rs`.

## Écrire une phrase

Dans `textes/fr/x.ftl` et `textes/en/x.ftl`, la même clé. Au-dessus, un commentaire dit l'usage et la longueur maximale : `# Bouton. 30.` Le contrôle refuse une phrase de 20 mots ou plus, le tiret long, le point-virgule, et l'espace ordinaire avant `? : ! » %` en français, où il faut une espace insécable. Il refuse aussi un bouton « Continuer » seul.

## Écrire une unité systemd

`MemoryHigh`, `SystemCallArchitectures=native`, `NoNewPrivileges=yes`, et `Restart=` pour un service durable. Une unité de session s'ajoute à `Wants=` dans `abib-session.target`. Une unité du système s'ajoute au préréglage `10-abib.preset`. Le contrôle vérifie.

## Rust, en bref

Ni `unwrap`, ni `expect`, ni indexation, ni `unsafe` hors des essais. Commandes au chemin absolu, environnement vidé. `pub(crate)` dans les programmes. Noms du domaine en français sans accent. Avec zbus 6 : `zbus::Variant`.
