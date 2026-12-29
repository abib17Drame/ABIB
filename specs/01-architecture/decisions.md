# Registre des décisions

Une décision se remplace, elle ne s'efface pas. ADR-001 à ADR-012 sont **décidées par délégation** : le 26 décembre 2026, le fondateur a demandé aux IA de prendre les meilleures décisions pour le long terme. Il peut revenir sur chacune. Le même jour, il a validé toutes les specs et donné le feu vert pour coder. Les faits sont sourcés dans [Sources](../08-references/sources.md).

## ADR-001 : base Fedora bootc

**Choix.** Image système construite sur Fedora bootc, canal ABIB testé avant diffusion.
**Raison.** La mise à jour devient un remplacement d'image avec retour arrière. L'OS se teste en intégration continue, ce qui convient à des agents.
**Écarté.** Debian 13 modifiable avec instantanés Btrfs : support plus long, mais une transaction APT interrompue peut laisser un état incohérent, et un `/boot` hors instantané peut relancer un noyau sans ses modules. Debian avec bootc : encore expérimental. NixOS : complexité. Arch : pas d'étape de stabilisation.
**Coût accepté.** Migration de version Fedora environ tous les ans, chaîne d'images à maintenir.
**On change d'avis si** le lot 0 échoue à F1, ou si Debian obtient un bootc stable avec COSMIC maintenu.

## ADR-002 : moteur ostree en v1

**Choix.** Moteur bootc par défaut, GRUB, retour automatique par `greenboot`.
**Raison.** Revérifié en décembre 2026 : le moteur composefs est déclaré stable, mais son installation avec systemd-boot laisse `shim` de côté et le comptage de démarrage y manque. Sans eux, pas de Secure Boot simple ni de retour automatique.
**On change d'avis si** composefs, UKI scellée et comptage de démarrage fonctionnent ensemble : c'est la voie vers un démarrage vérifié complet.

## ADR-003 : COSMIC comme socle, interface ABIB par-dessus

**Choix.** `cosmic-comp`, portails et réglages matériels repris sans fork. Barre, recherche, avis, tiroir et accueil écrits par ABIB avec libcosmic.
**Ordre.** On commence par une session COSMIC aux couleurs d'ABIB, avec le Fil. Puis la Barre, la Recherche, les Avis, une surface à la fois. Tant qu'une surface ABIB n'est pas meilleure que celle de COSMIC, celle de COSMIC reste. On préfère les protocoles Wayland communs aux protocoles privés.
**Raison.** Processus séparés : un défaut de la Barre ne tue pas la session. Rust limite une classe d'erreurs fréquente du code généré.
**Écarté.** Plasma personnalisé : le plus mûr, mais une identité forte y demande C++ et QML sur une surface énorme. GNOME : dépend d'extensions cassées à chaque version. Compositeur maison : hors de portée.
**Risques.** L'accessibilité de libcosmic est marquée expérimentale par son projet. L'amélioration du lecteur d'écran figure à la feuille de route « Epoch 2 » de System76. Trop de surfaces maison épuiseraient une petite équipe : d'où l'ordre ci-dessus. Les protocoles privés de COSMIC peuvent changer.
**On change d'avis si** F2 ou F3 échoue. Repli : Plasma avec les mêmes composants ABIB en QML.

## ADR-004 : session ABIB par unités systemd

**Choix.** Ne pas modifier `cosmic-session`, dont la liste de composants est inscrite dans le code. **Raison.** Relance, limites et journaux viennent de systemd. **Long terme.** Proposer en amont une liste de composants réglable. Si elle est acceptée, ABIB abandonne ses propres unités.

## ADR-005 : Btrfs, avec exclusions

**Choix.** Btrfs pour tout le volume, historique sur les seuls documents, copie sur écriture désactivée pour les journaux et les caches seulement.
**Raison.** Sommes de contrôle, clones instantanés nécessaires au Fil.
**Écarté.** ext4 : plus simple, mais sans clone ni somme de contrôle des données.
**On change d'avis si** F4 échoue. Repli : ext4 et historique par copies.

## ADR-006 : LUKS2 par phrase de passe

**Choix.** Chiffrement de toute installation, phrase de passe, clé de récupération. TPM2 avec code en option. Jamais de déverrouillage TPM silencieux par défaut.
**Raison.** Le vol du portable est la première menace. La phrase marche sur tout PC et survit à une mise à jour du micrologiciel.
**Écarté pour l'instant.** TPM2 avec code comme choix par défaut, conseillé par agy et proposé par Ubuntu 26.04 : plus commode, mais une mise à jour du micrologiciel peut exiger la clé de récupération, que beaucoup auront égarée.
**On change d'avis si** le TPM2 avec code tient, sur tout le banc, trois mises à jour de système et une de micrologiciel sans demander la clé. Il devient alors le choix par défaut.

## ADR-007 : démarrage signé par Fedora

**Choix.** Réutiliser shim, GRUB et noyau signés par Fedora. Aucun module hors arbre dans l'image.
**Raison.** Faire signer un shim ABIB demande une entité légale, un certificat EV et une garde de clés documentée. **Limite.** L'initramfs n'est pas couvert : ABIB ne dit pas « démarrage vérifié de bout en bout ».

## ADR-008 : Flatpak pour les applications

**Choix.** Applications graphiques en Flatpak, navigateur et bureautique compris. Outils de développement en conteneurs.
**Écarté.** RPM ajoutés à l'image par l'utilisateur, car chaque ajout sort du système testé. Snap et AppImage comme formats par défaut.
**À trancher au lot 0.** agy juge le bac à sable interne de Firefox plus faible en Flatpak. Comparer `about:support` entre les deux formes. Si une protection manque, le navigateur entre dans l'image.

## ADR-009 : IA facultative, isolée, sans pouvoir

**Choix.** Diagnostic par règles d'abord. Modèle local chargé à la demande dans un bac sans réseau. Il produit des demandes typées. Voir [ASS](../04-fonctions/assistant.md).
**Écarté.** Assistant résident, indexation permanente, captures d'écran périodiques, commandes libres.

## ADR-010 : Anaconda comme moteur d'installation

**Choix.** Anaconda en v1, réglé et habillé. **Raison.** Le partitionnement est l'endroit où un code neuf détruit des données. Interface d'installation ABIB en v2.

## ADR-011 : Noto Sans partout

**Choix.** Une seule famille, avec son axe de largeur. **Raison.** Elle existe en largeur étroite et normale, ce qui porte la hiérarchie de l'interface, et elle couvre assez d'écritures pour que les fichiers et les pages du monde entier s'affichent. **Suite.** Une police ABIB dérivée d'une famille libre, après la v1.

## ADR-012 : écran de connexion et de verrouillage COSMIC

**Choix.** `cosmic-greeter` avec les jetons ABIB. **Raison.** Un défaut y expose la session. On n'y met pas de code neuf en v1. Si `cosmic-greeter` ne permet pas les deux états de l'[écran de référence](../03-design/ecrans-reference.md), on garde son comportement et on n'en change que les couleurs.

## ADR-013 : français et anglais

**Choix.** L'interface existe en français et en anglais. Les textes restent dans des fichiers Fluent, donc une langue peut s'ajouter sans toucher au code.
**Raison.** Décision explicite du fondateur, le 26 décembre 2026. Les premières specs ajoutaient d'autres langues sans qu'il l'ait demandé.
**On change d'avis si** le fondateur le décide.

## ADR-014 : commits sans mention d'outil

**Choix.** Un commit porte le nom du fondateur et aucune ligne d'attribution à une IA. L'assistance de l'IA est écrite dans le README et la méthode.
**Raison.** Décision explicite du fondateur, le 26 décembre 2026. Celui qui publie est responsable du code, quel que soit l'outil. **Coût accepté.** Un lecteur du seul historique ne voit pas quel commit a été assisté.
**On change d'avis si** une licence, une loi ou un projet amont demande cette mention commit par commit.

## ADR-015 : une interface vivante

**Choix.** L'interface bouge comme une matière. Toute surface suit un ressort : elle garde son élan, se retourne en plein vol, s'étire puis se pose. Les durées fixes ne servent plus qu'aux couleurs. Remplace « pas de rebond » et l'ouverture des fenêtres en 0 ms.
**Raison.** Décision explicite du fondateur, le 26 décembre 2026 : « une interface vivante, des animations de malade, fluides ». Un ressort s'interrompt mieux qu'une courbe : l'exigence MOU-001 devient naturelle.
**Ce qui ne bouge pas.** Le clavier n'attend jamais. Rien ne s'anime au repos. L'action irréversible reste immobile. L'affichage ne devance pas le service. « Réduire les mouvements » supprime tout déplacement.
**Coût accepté.** Plus d'images à calculer sur la machine Plancher. MOU-005 mesure et coupe si besoin.
**On change d'avis si** les tests montrent une gêne, une lenteur ressentie, ou plus de 5 % d'images perdues.

## ADR-016 : la lumière et la Barre qui se transforme

**Choix.** L'interface quitte l'aplat gris. Trois idées la portent.

1. **Un décor en relief.** Le Cran est un volume éclairé par un soleil. L'aube, le jour, le soir et la nuit sont quatre positions de la même lumière. Le thème clair ou sombre la suit.
2. **Une seule Barre.** Verrou, applications, Recherche, Fil et réglages sont le même objet flottant qui change de forme. Il ne se ferme pas, il se retransforme.
3. **De vraies matières.** Fenêtres à rayon 18 avec ombre portée, Barre en laque sombre et opaque, icônes d'applications en couleur, texte en Mona Sans (OFL 1.1).

| Valeur ADR-016 | Jour | Nuit |
|---|---|---|
| `plan` | `#F6F9FA` | `#16212A` |
| `champ` | `#FFFFFF` | `#101A22` |
| `encre` | `#0C1820` | `#F0F5F7` |
| `encre-2` | `#4C5D67` | `#A9BAC5` |
| `ici` | `#FFC800` | `#FFC800` |
| `sort` | `#1F66E5` | `#7DB0FF` |
| `barre` | `#0C151C` | `#0C151C` |
| `barre-texte` | `#F2F6F8` | `#F2F6F8` |
| `sur-ici` | `#14130A` | `#14130A` |

| Mesure ADR-016 | Valeur |
|---|---|
| Rayons | 0 ancré, 10 contrôle, 18 fenêtre, 22 barre |
| Barre | 64, à 12 du bord |
| `ample` | 1300 ms, 0,92 |

Les autres valeurs de `jetons.md` restent. Un texte blanc sur `sort` de jour donne 5,1.

**Remplace.** Dans `direction.md` : la Barre pleine largeur, « des mots avant des icônes », « aucune ombre ». Dans `jetons.md` : JET-003 pour les ombres et dégradés de surface, les rayons 4 et 10, Noto Sans comme police d'interface, la hauteur 40 de la Barre. Dans `anti-generique.md` : les signes 1 et 4 pour ces surfaces nommées. Ajoute le ressort `ample` : réponse 1300 ms, amortissement 0,92, réservé à la lumière et au décor.
**Garde.** La grammaire : le soufre dit « tu es ici », le bleu dit « ça sort », les hachures disent « provisoire », le rouge dit « sans retour ». Les contrastes, le clavier, le lecteur d'écran, MOU-004 et le plafond de MOU-005. Pas de flou derrière les surfaces : coûteux, et non vérifié sur `cosmic-comp`. Noto reste la police des autres écritures.
**Raison.** Décision explicite du fondateur, le 26 décembre 2026. Il a refusé le premier prototype, fidèle aux specs : « c'est un système d'exploitation, pas un tableau d'administration ». Il a approuvé le second.
**Coût accepté.** Un décor à calculer, donc dessiné seulement quand il bouge et en image fixe sur la machine Plancher. Des captures de référence à refaire. Les jetons Rust à aligner avant F2.
**On change d'avis si** la mesure MOU-005 échoue sur la machine Plancher, ou si l'épreuve « Grammaire » descend sous son seuil.
**Changé par** l'ADR-081 : la Barre devient une surface pleine largeur, haute de 56, posée au bord. Par l'ADR-082 : le soufre reste la couleur par défaut de « tu es ici », parmi sept. Ces deux changements s'appliquent au lot qui les livre.

## ADR-017 : la Barre parle elle-même au lecteur d'écran

**Choix.** Les surfaces ABIB construisent leur arbre d'accessibilité et l'envoient par `accesskit` et `accesskit_unix` (MIT ou Apache-2.0). La fonction `a11y` de libcosmic reste éteinte chez nous.
**Raison.** Mesuré le 26 décembre 2026 : libcosmic `be7937d` déclare une fenêtre à AT-SPI, mais son moteur n'envoie jamais le contenu des écrans. Un lecteur d'écran y trouve une fenêtre sans nom et vide. La révision `ea55b48` du 23 décembre a le même code. Avec notre arbre, les boutons, le champ, la frappe, les résultats et l'annonce sont lus.
**Écarté.** Corriger libcosmic dans un fork permanent (C5). Attendre l'amont.
**Coût accepté.** Chaque surface maison décrit deux fois ce qu'elle montre : en pixels et en mots. Un test vérifie que tout élément annoncé existe et porte un nom.
**Limite.** Les applications COSMIC restent dépendantes de l'amont. L'épreuve F3 mesure lesquelles sont lisibles et décide si le socle tient (C8).
**On change d'avis si** libcosmic envoie son arbre et passe les mêmes tests.

## ADR-018 : une réserve de place, rendue quand le disque est plein

**Choix.** L'installation pose un fichier de réserve sur le volume Btrfs, déjà alloué. Au démarrage, si une petite écriture est refusée faute de place, le système supprime la réserve avant d'ouvrir la session, puis purge les points (STO-002) et la repose. `ENOSPC` déclenche la purge au même titre que le seuil de STO-002.
**Raison.** Mesuré le 26 décembre 2026 ([rapport F4](../../plans/rapport-f4.md)) : disque plein à 100 %, 100 connexions sur 100 échouent sans réserve. Avec 128 Mo sur 3 Gio, 100 sur 100 passent.
**Écarté.** Les quotas Btrfs : coût en écriture, non mesuré ici. Se fier à `statvfs` : il a annoncé de la place alors que Btrfs refusait.
**Coût accepté.** Une place invisible à expliquer dans les réglages du stockage. Sa taille sur un vrai disque reste à fixer au lot 1.
**On change d'avis si** le banc physique montre une réserve rendue sans que la session s'ouvre.

## ADR-019 : le prototype fait référence pour l'interface

**Choix.** Pour la forme, la matière et le mouvement, le [prototype](../../design/prototype/README.md) l'emporte sur les descriptions plus anciennes de l'interface. Les réglages rapides sont donc des curseurs et des bascules en grille, dans la Barre transformée. Ce que le prototype ne montre pas suit les specs, avec la même matière.
**Raison.** Décision explicite du fondateur, le 26 décembre 2026 : « respecter le prototype pour l'interface et mettre bien ce qui n'était pas dans le prototype ».
**Ce qu'il remplace.** « Des lignes de réglage, pas une grille de tuiles » (BUR) et « carré encre » pour les tuiles d'applications (ICO). Les exigences numérotées ne changent pas.
**Noms.** Les applications venues de COSMIC portent leur nom d'usage et une icône d'ABIB : Fichiers, Terminal, Réglages, Applications. Leur origine est dite dans les crédits. Leurs fenêtres gardent des mentions internes de COSMIC tant que l'amont ne permet pas de les changer.
**Coût accepté.** Une bascule s'explique moins bien qu'une ligne : chacune porte donc son état en toutes lettres.
**On change d'avis si** l'épreuve « Grammaire » échoue ou si REG-009 n'est pas tenue.
**Changé par** l'ADR-081 : la maquette Goutte du fondateur fait référence pour les surfaces de la spec GOU. Le prototype garde le reste.

## ADR-020 : dépendances des services

**Choix.** `zbus` (D-Bus, MIT), `serde` et `serde_json` (fichiers d'état, MIT ou Apache-2.0), `chrono` (heure locale, MIT ou Apache-2.0), `rusqlite` avec SQLite inclus (base du Fil et du Témoin, MIT et domaine public), `miniz_oxide` (lire le texte d’un ODT ou DOCX, MIT, Zlib ou Apache-2.0), `fluent-bundle` et `unic-langid` (textes Fluent, Mozilla, MIT ou Apache-2.0), `rustix` (clone Btrfs, échange de fichiers, `inotify`, MIT ou Apache-2.0).
**Raison.** Toutes sauf SQLite sont déjà dans la Barre par libcosmic : elles n'ajoutent rien à auditer. `rustix` évite tout `unsafe` chez nous (COD-004). SQLite est la base la plus éprouvée contre les coupures, et le Fil en dépend.
**Taille.** Mesurée à la construction de l'image. Non vérifiée ici.
**Écarté.** Écrire notre propre D-Bus ou notre propre base : contraire à C5.
**Retrait.** `chrono` peut laisser place à `jiff`. `serde_json` ne sert qu'à `abib-etat`. SQLite se lit avec n'importe quel outil.
**On change d'avis si** une de ces bibliothèques n'est plus maintenue pendant six mois avec une faille ouverte.

## ADR-021 : les points du Fil vivent hors du dossier personnel

**Choix.** `/var/lib/abib/fil/<uid>`, dossier en mode 0700 créé par le service de chaque compte dans un dossier commun collant. Le service refuse un dossier qui n'est pas à lui.
**Raison.** Un Flatpak à qui l'on donne le dossier personnel verrait des points rangés dedans (FIL-005). Il ne voit pas `/var/lib`. Le clone Btrfs reste possible : c'est le même système de fichiers.
**Écarté.** `~/.local/share` avec un nom discret : cacher n'est pas interdire.
**À prouver.** FIL-S4 sur l'image, avec un vrai Flatpak. Le clone entre sous-volumes aussi. Non vérifiés.

## ADR-022 : une seule surface pour la Barre, la Recherche et le Tiroir

**Choix.** `abib-recherche` et `abib-tiroir` sont des volets de `abib-barre`, dans le même programme. `abib-avis` est un service sans fenêtre : il reçoit, regroupe et garde les avis ; la Barre les montre. `abib-accueil` et `abib-reglages` partagent un programme à deux entrées.
**Raison.** Le prototype montre une matière qui se transforme : deux programmes ne peuvent pas partager une surface. Chaque programme libcosmic coûte aussi sa propre bibliothèque et ses polices en mémoire, sur une machine Plancher qui n'a que 4 Go (BUR-009). Un avis reçu pendant que la Barre redémarre n'est pas perdu : il est dans le service.
**Coût accepté.** Une panne de la Barre emporte la Recherche avec elle. La relance en 200 ms et la barre de secours y répondent (SES-002).
**Écarté.** Trois programmes avec des surfaces superposées. Non essayé. L'épreuve F2 a montré que cosmic-comp ne donne le clavier qu'à une surface née exclusive : chaque volet devrait donc naître à l'ouverture, pendant l'animation.
**On change d'avis si** la Barre dépasse son budget de mémoire à cause de ces volets.

## ADR-023 : le programme noyau du Témoin est en C, chargé par `aya`

**Choix.** Un seul fichier C de moins de 150 lignes, compilé par `clang -target bpf` pendant la construction. Le service, en Rust, le charge avec `aya` (MIT ou Apache-2.0). `aya` parle au noyau sans `libbpf` ni compilateur sur la machine de la personne.
**Raison.** L'éditeur de liens `bpf-linker` 0.13 demande LLVM 23, absent des machines de construction (rapport F5). Le programme n'alloue rien et ne suit aucun pointeur du paquet : le vérificateur du noyau prouve ses accès, dans les deux langages.
**Écarté.** Rust pour le noyau : une chaîne LLVM à part pour 100 lignes. `nftables` : il coupe par cgroup, mais ne sait pas qu'une application relancée est la même.
**Coût accepté.** Un langage de plus, tenu dans un fichier. La construction demande `clang` et les en-têtes de `libbpf`.
**On change d'avis si** `bpf-linker` accepte le LLVM de Fedora.

## ADR-024 : une seule description par fenêtre, d'après le prototype

**Choix.** Les fenêtres maison se décrivent en pièces (`bibliotheques/abib-widgets`). Le dessin, le clavier, le lecteur d'écran et le mouvement se déduisent de cette description. La forme suit le prototype : nom à gauche, valeur à droite, pastilles, soufre qui coule entre les rubriques. Un style s'ajoute à la table : `page` : 34 / 40, graisse 600.
Deux surfaces portent la lumière du bureau dans la fenêtre. La colonne des rubriques est de la laque de la Barre, de jour comme de nuit. En tête de page, un bandeau de 172 montre le Cran en relief, très agrandi et coupé, sous le ciel de l'heure : aube, jour, soir, nuit. La caméra vole d'une page à l'autre. Sur le bandeau, une ligne dit ce qui est vrai maintenant : « Connecté à UCAD », « Batterie à 82 % ». Il se replie sous la poignée quand on fait défiler. Contraste élevé : mur nu. Moins de mouvement : la caméra saute.
**Raison.** Les réglages, l'accueil, le diagnostic, la sauvegarde, la migration et l'installateur ont les mêmes besoins. Une pièce visible mais muette pour un lecteur d'écran devient impossible (C8, CMO-003). Une première version, blanche et à plat, a été refusée par le fondateur le 26 décembre 2026 : elle ressemblait à un formulaire.
**Remplace.** La ligne de réglage bordée de `composants.md` et les images de `design/reference/`, qui montrent le premier design refusé. Les exigences numérotées ne changent pas.
**Écarté.** Les composants de libcosmic : ils portent le dessin de COSMIC et n'envoient rien au lecteur d'écran (ADR-017).
**Coût accepté.** La saisie de texte est à nous : pas encore de méthode d'entrée pour les écritures composées comme le chinois.
**On change d'avis si** libcosmic envoie son arbre et accepte nos jetons.
## ADR-025 : restic, conduit par une seconde entrée de `abib-fil`

**Choix.** Le moteur de sauvegarde est restic (BSD-2-Clause), paquet de Fedora, 0.17 au moins. `abib-fil sauvegarde` le conduit dans son propre processus et sert `sn.abib.Sauvegarde1`. Aucun douzième composant (C11).
**Raison.** SAU demandait de confirmer le moteur. Essayé le 26 décembre 2026 avec restic 0.18.1 (`outils/epreuve_sauvegarde.py`) : 1 000 fichiers identiques sur une seconde machine, reprise après un retrait à 40 %, altération trouvée et fichier nommé. Garder les états passés, ici ou ailleurs, est le même métier que le Fil. Deux processus : une copie lente ou tuée n'arrête pas le Fil.
**Clé.** Trente signes tirés par le noyau, sans lettre ambiguë, montrés une fois. La personne les retape avant la première copie. Une copie de la clé reste dans le compte, en 0600, pour que la sauvegarde parte seule. Elle est exclue de la sauvegarde.
**Écarté.** Borg : pas de S3. Écrire notre format : contraire à C5 et SAU-002. Le trousseau de session : absent à l'ouverture automatique, et une sauvegarde bloquée par une fenêtre ne se fait pas.
**Coût accepté.** Qui lit le compte lit la clé, mais il lit déjà les documents. restic demande plusieurs centaines de Mo pour un très gros dépôt : non mesuré.
**On change d'avis si** une version de restic perd des données, ou si la mesure sur 200 Go dépasse la mémoire de la machine Plancher.

## ADR-026 : le diagnostic est un fichier de règles, servi par `abib-assistant`

**Choix.** `abib-assistant` sert `sn.abib.Assistant1`. Les vingt pannes sont dans `pannes.json` : mesures, seuils, action, réversibilité. Les conclusions et l'aide sont incluses dans le programme. D-Bus le démarre à la première question.
**Raison.** Un seuil se relit et se corrige sans lire du Rust. Une mesure impossible à prendre reste absente et ne prouve rien (DIA-002). `Interpreter` et le signal `Proposition` arrivent avec le lot 5, sans changer les méthodes d'ici.
**Actions.** Cinq verbes, liste fermée : ouvrir une page, lire l'aide, régler, relancer, fermer. Aucun texte ne devient une commande (C6).
**Vérification du réseau.** Le seul nom demandé est celui que NetworkManager interroge déjà. Aucune destination de plus (C3).
**Écarté.** Lancer le diagnostic à chaque session : de la mémoire pour rien. Scripts par panne : non testables ensemble.
**On change d'avis si** le banc cite la mauvaise cause dans plus de deux pannes sur vingt (DIA-S1).

## ADR-027 : l'import est une bibliothèque, et le noyau garde la source

**Choix.** `bibliotheques/abib-migration` lit l'ancien disque. L'Accueil et les Réglages l'appellent. Pas de service, pas de composant de plus (C11). Elle refuse de commencer si `/proc/self/mountinfo` ne dit pas la source en lecture seule.
**Raison.** MIG-002 : une promesse dans notre code peut avoir un défaut, un montage `ro` non. udisks2 monte et ouvre BitLocker avec les droits de la personne, sans programme privilégié à nous.
**Preuve.** Chaque copie est synchronisée, retirée de la mémoire, relue et comparée octet par octet avant de prendre son nom. Rien n'est écrasé : un nom pris donne « nom (2) ».
**Nuage.** Un fichier OneDrive resté en ligne a une taille et aucun bloc. Il est nommé dans le bilan, jamais copié en zéros.
**Écarté.** `rsync` : ne voit pas ces fichiers vides, et son bilan ne nomme pas les raisons. Lire les mots de passe des navigateurs : interdit par MIG-003.
**On change d'avis si** ntfs3 abîme ou lit mal un disque du banc.

## ADR-028 : la porte avant le premier compte

**Choix.** Tant qu'aucune personne n'a de compte, l'écran de connexion laisse sa place à l'accueil. L'accueil tourne sous le compte de service de l'écran de connexion. Un seul programme en root, `abib-accueil`, crée le compte ou installe le système. systemd l'ouvre par une prise réservée à cet écran, et il refuse toute demande dès qu'un compte existe. L'accueil ouvre ensuite la session par `greetd`, avec le mot de passe : le trousseau s'ouvre comme à chaque connexion.
**Raison.** Le compte est entier ou absent (ACC-007) : une marque sur le disque précède sa création et part après la dernière synchronisation. Aucune connexion sans mot de passe n'existe, même une seule fois.
**Écarté.** L'assistant de COSMIC : il propose une visite et ne reprend pas après une coupure. `accountsservice` : le compte et son mot de passe s'y créent en deux ordres, une coupure entre les deux laisse un compte ouvert à tous.
**Coût accepté.** Un programme en root de plus, court, dont chaque entrée est vérifiée et testée.

## ADR-029 : nos écrans, le moteur d'Anaconda

**Choix.** Complète l'ADR-010. L'installateur est une fenêtre d'ABIB. Il montre les disques, demande, vérifie, puis écrit un fichier de réponses. Anaconda partitionne, chiffre et copie. Le programme en root relit les disques et refuse si le disque visé n'est plus exactement celui du résumé.
**Raison.** Le code neuf ne touche jamais une table de partitions. La personne ne voit pas une interface d'administration au premier contact, et le fondateur demande l'aspect du prototype partout. L'analyseur de Fedora vérifie nos réponses à chaque contrôle.
**Écarté.** L'interface d'Anaconda habillée : elle ne nomme pas le contenu du disque (INS-003) et ne demande pas de recopier son nom (INS-004). Notre propre partitionnement : c'est l'endroit où un défaut détruit des données.
**Coût accepté.** La clé tourne avec SELinux en mode permissif, comme l'installateur de Fedora. Le système installé l'applique.

## ADR-030 : le Secours est la dernière version saine, ouverte sans rien écrire

**Choix.** Après chaque démarrage réussi, le système inscrit sa propre version dans le menu sous le nom « Secours ABIB ». Elle démarre alors autrement : chaque disque verrouillé par le noyau dès l'initramfs, LUKS et Btrfs en lecture seule, journal non rejoué, tout le reste en mémoire vive. La même fenêtre existe sur la clé d'installation. Un seul programme en root, `abib-accueil secours`, rouvre en écriture la partition qu'il change, et elle seule.
**Raison.** Une version qui n'a jamais démarré ne devient pas le Secours (SEC-006). Aucun second système à télécharger : un système à part pèserait plusieurs centaines de Mo à chaque mise à jour, sur des connexions payées au volume. Le menu passe de une à deux secondes.
**Limite dite.** Si la racine de Btrfs ne se monte plus, ce Secours-là ne démarre pas non plus. Il faut la clé d'installation. Réinstaller demande aussi la clé : elle porte le système neuf.
**Copie.** Un fichier abîmé vient avec des zéros à la place des trous, et il est nommé. Les sommes de contrôle de Btrfs restent exigées : un contenu faux ne passe pas pour bon. Si l'arborescence ne se monte plus, `btrfs restore` prend la suite.
**Réinstaller.** Anaconda écrit dans des sous-volumes neufs. `home` est gardé. Une empreinte de tout son contenu, droits et contextes compris, est comparée avant et après. L'ancien système ne part qu'après cette comparaison.
**Écarté.** Remettre des comptes neufs : leurs numéros changeraient, et avec eux le propriétaire des fichiers.
**Coût accepté.** SELinux est permissif dans le Secours. `efibootmgr` et `smartmontools` entrent dans l'image.
**On change d'avis si** l'épreuve montre un octet écrit pendant l'inspection (SEC-S1).

## ADR-031 : garder une copie de la base de Fedora

**Choix.** Verrouiller copie la base du jour dans le registre du projet, `ghcr.io/abib17drame/abib-base`, sans changer son empreinte. Les images se construisent depuis cette copie.
**Raison.** Constaté le 26 décembre 2026 : Fedora efface l'ancienne base le lendemain. Une empreinte figée ne se retrouvait plus, et une version publiée ne se serait plus reconstruite (IMG-001).
**Limite dite.** La confiance reste celle de Fedora au jour de la copie. Le registre appartient à GitHub : s'il ferme, il faut une autre copie.
**Écarté.** Suivre l'étiquette `45` : deux constructions du même commit différeraient.
**On change d'avis si** Fedora garde ses bases un an.

## ADR-032 : les applications d'origine viennent de Flathub à la première connexion

**Choix.** L'image contient l'adresse de Flathub et sa clé publique, pas les applications. Un service les installe une par une dès qu'internet répond. La liste est courte et lisible : `/usr/share/abib/applications-origine`.
**Raison.** Dans l'image, elles pèseraient plusieurs Go, on ne pourrait pas les retirer, et leurs failles attendraient notre prochaine version.
**Limite dite.** Sans internet, le bureau arrive sans navigateur ni bureautique. L'accueil le dit.
**Retirer.** Une application retirée est notée comme faite : elle ne revient pas.
**On change d'avis si** les essais auprès de personnes sans connexion montrent un blocage. La clé d'installation pourrait alors les porter. Fait en partie : ADR-080.

## ADR-033 : le réseau s'appuie sur firewalld, WebKitGTK et `qrcodegen`

**Pare-feu.** firewalld, avec trois zones à nous : tout refusé, réseau de confiance, VPN. Le mode strict est une règle de sortie déjà présente, que les Réglages activent. Aucun programme maison en root : polkit demande un administrateur.
**Portail d'hôtel.** Une fenêtre WebKitGTK de cent lignes, sans cookies ni dossier personnel. Firefox arrive avec internet : il ne peut pas ouvrir la page qui donne internet.
**Carré à scanner.** La bibliothèque `qrcodegen` (MIT, sans dépendance). La norme est longue et une erreur ne se voit pas à l'œil.
**Coût accepté.** WebKitGTK pèse lourd dans l'image. Sa taille exacte est à lire à la prochaine construction.
**Limite dite.** En mode strict, le VPN est joint par son adresse. Si elle change, il faut ajouter le fichier de nouveau.
**On change d'avis si** COSMIC ouvre lui-même ces pages.

## ADR-034 : comptes par `pkexec`, Invité sur l'écran 5

**Comptes.** `abib-accueil comptes` crée et retire les comptes. `pkexec` le lance après l'accord d'un administrateur, pour une demande, puis il s'arrête : aucun service root de plus.
**Phrase de disque.** Un jeton dans l'en-tête LUKS2 dit à quel compte appartient chaque phrase. Il suit le disque, même si `/var` est perdu. La dernière phrase du disque ne part jamais.
**Invité.** Un compte système sans mot de passe, dont le dossier est un `tmpfs`. logind ouvre sa session quand l'écran 5 passe devant, donc aussi depuis l'écran verrouillé, sans modifier celui-ci.
**Limite dite.** L'écran verrouillé, repris de COSMIC, n'a pas de bouton Invité : le raccourci est écrit dans les Réglages.
**On change d'avis si** l'écran verrouillé accepte un bouton de plus.

## ADR-035 : la batterie et les prises, sans nouveau composant

Date : 26 décembre 2026. Statut : décidé par délégation.

- **Fin de batterie** (ENE-004) : `abib-echeance` prévient à 10 %, à 5 % et à 3 %, puis éteint après 60 s. Il parle dans la langue de la session. UPower garde un filet à 2 %, pour une machine sans session ouverte.
- **Veille sur batterie** (ENE-010) : le réveil passe par l'horloge matérielle, toutes les 4 h au-dessus de 40 %, toutes les heures jusqu'à 12 %, puis toutes les 20 min. Un réveil fait par une personne laisse la machine debout.
- **Prises USB** (PER-003) : écran verrouillé, le noyau n'autorise plus d'appareil neuf (`authorized_default`). `abib-accueil usb` décide des deux exceptions. USBGuard fait plus, mais demande une liste d'appareils à tenir. Limite : un clavier neuf est lu pendant 1,2 s au plus quand il n'en reste aucun, le temps de vérifier qu'il n'est que cela.
- **Limite connue** : Thunderbolt n'est pas couvert ici. L'accès direct à la mémoire dépend de l'IOMMU et de `bolt`. Non vérifié sur une vraie prise.

## ADR-036 : l'impression sans pilote, et Avahi

Date : 26 décembre 2026. Statut : décidé par délégation.

- **Avahi est demandé et activé.** La base de Fedora l'apportait, sans que rien ne le garantisse. Sans lui, aucune imprimante du réseau n'apparaît (IMP-001). Il ouvre le port 5353 en UDP. Le pare-feu ne le laisse parler que dans la zone de confiance : MEN-003 tient ailleurs.
- **CUPS n'écoute que sa prise locale** (IMP-010). Un document bloqué attend : il ne disparaît pas.
- **La cause vient du protocole** : les Réglages lisent les mots d'IPP par la prise de CUPS, sans bibliothèque de plus.
- **Numériser** : `scanimage` lit, les Réglages écrivent le PDF. Une application de moins à livrer.
- **Limite dite** : aucun pilote ancien n'est livré, et l'installation d'une application d'impression isolée (IMP-002) reste à faire. ABIB nomme le modèle et propose le PDF.
- **Limite dite** : l'aperçu (IMP-006) est celui de chaque application. La page 4 se reprend si l'imprimante compte ses pages.

## ADR-037 : le son et les écrans, avec les outils de l'amont

Date : 26 décembre 2026. Statut : décidé par délégation.

- **Casque arraché** (AUD-001) : WirePlumber coupe les haut-parleurs et met les lecteurs en pause. Un réglage de l'amont, aucun code maison.
- **Au-delà de 100 %** (AUD-005) : un bouton séparé, une seule marche à 125 %, et l'avertissement reste affiché.
- **Nouvel ensemble d'écrans** (AFF-003) : `abib-echeance` reconnaît la plaque de chaque écran. Jamais vu, il ouvre la page Écran. Le compositeur remet les ensembles connus (AFF-002).
- **Toujours un écran allumé** : une disposition allume avant d'éteindre, et revient seule après 15 s (AFF-004). Fermer les Réglages pendant l'essai garde la disposition.
- **Limite dite** : la lumière chaude (AFF-007) attend un réglage de couleur dans `cosmic-comp`. Non vérifié dans la version livrée.

## ADR-038 : la famille, sans surveillance et sans service de plus

Date : 26 décembre 2026. Statut : décidé par délégation.

- **Un mode d'un programme existant** : `abib-accueil famille-garde` ne tourne que si une règle existe. Un accord passe par polkit, avec le mot de passe d'un parent à chaque fois.
- **Le temps ne recule pas** (FAM-002) : la dernière heure vue est gardée sur le disque. Une avance brusque n'est crue que si le réseau la confirme.
- **L'écran se ferme à clé, rien d'autre** (FAM-003). Rouvert, il laisse une minute toutes les cinq minutes pour demander du temps.
- **L'âge des applications** (FAM-004) vient de `malcontent`, que Flatpak lit lui-même. Notre table d'âges est prudente, ce n'est pas une norme.
- **Limites dites** : machine éteinte et sans réseau, avancer l'horloge dans le menu du fabricant change de jour. Un mot de passe sur ce menu l'empêche. Le verrou dépend de `LockedHint`, à prouver avec l'écran verrouillé réel.

## ADR-039 : l'Assistant sans modèle, une grammaire fermée

Date : 26 décembre 2026. Statut : décidé par délégation.

- **Un mot inconnu, pas de proposition** (ASS-007). Le niveau 0 lit une grammaire stricte. Une phrase qu'il ne lit pas entièrement reste une recherche.
- **L'interface ne transmet qu'un numéro.** Le service garde la demande, la contrôle une seconde fois, puis agit. Un numéro ne sert qu'une fois.
- **La proposition s'ajoute après les résultats locaux.** REC-003 interdit de déplacer une ligne affichée, il l'emporte sur la note « près du champ » de la tâche. La ligne du web attend la réponse, une seconde au plus.
- **Le Fil ne reçoit aucun point d'un autre service.** Le lui permettre laisserait un programme écrire l'histoire de la personne. Un réglage provisoire se défait dans Échéances, une coupure dans « Ce qui sort », un rappel dans Échéances.
- **« Restaurer » ouvre le Fil, sans restaurer.** La personne choisit le moment, l'Assistant ne le devine pas.
- **Les rappels vivent dans `abib-echeance`**, qui survit déjà au redémarrage. Un rappel ne quitte la liste qu'une fois l'avis reçu.
- **Limite dite** : la grammaire connaît peu de tournures. Les autres phrases donnent une recherche normale.

## ADR-040 : le modèle local, un processus par demande, enfermé par l'amont

Date : 26 décembre 2026. Statut : décidé par délégation.

- **systemd borne, `bwrap` isole.** La tâche demandait `systemd-run` seul. Il fixe la mémoire, la durée et le nombre de fils. `bwrap`, l'outil d'isolement de Flatpak, retire réseau, fichiers, D-Bus et variables. Le bac s'essaie ainsi partout, et aucune dépendance n'entre dans l'image.
- **Le moteur viendra de l'amont.** `/usr/libexec/abib-moteur` n'existe pas encore : ce n'est pas un composant maison. Sans lui, sans fiche complète ou sous 8 Go, le niveau 1 n'existe pas.
- **Un processus par demande** (ASS-001). La mémoire est rendue à la réponse. Le délai de 60 s devient une durée maximale.
- **Le schéma aide, `relire` décide** (ASS-003). La réponse est une seule demande, sans rien autour. Un texte à chercher ou à rappeler ne contient que des mots de la phrase tapée.
- **La phrase attend un geste.** `Approfondir` répond par un signal. La Recherche ne l'appelle pas : elle le fera quand un modèle aura passé l'épreuve.
- **Limites dites** : le seuil de pression (20 % sur 10 s) est choisi, pas mesuré. Une faille du noyau traverse le bac.

## ADR-041 : le service en ligne, dans les Réglages, montré avant chaque envoi

Date : 26 décembre 2026. Statut : décidé par délégation.

- **Hors de l'Assistant.** `abib-assistant` reste sans réseau. La page Assistant des Réglages appelle `curl`, déjà dans l'image, sans ouvrir de lien ni suivre de redirection.
- **Toujours montrer** (ASS-006). La spec demande de montrer au premier envoi, puis dès qu'un document ou le presse-papiers est présent. ABIB ne sait pas si un texte a été collé. Il montre donc le texte exact et le domaine à chaque fois.
- **Une requête seule.** Ni historique, ni consigne cachée : ce qui est montré est tout ce qui part.
- **Le domaine ne trompe pas.** L'adresse n'accepte que des lettres sans accent, en `https`. Le clair n'est permis que vers cette machine.
- **La clé vit dans le trousseau.** Changer de service l'efface. Elle ne paraît dans aucun fichier ni aucune liste de processus.
- **La réponse est un texte** (ASS-005). Rien dans ce code ne connaît le type `Demande`.
- **Retirer** (ASS-008) efface clé, adresse et modèle local, et éteint les propositions. Le diagnostic reste.
- **Limites dites** : textes et PDF jusqu'à 20 000 signes. Un trousseau fermé demande de rouvrir la session.

## ADR-042 : un vrai bac par programme Windows, avec Wine plutôt que Bottles

Date : 26 décembre 2026. Statut : décidé par délégation.

- **Wine de Flathub, pas Bottles.** La spec cite Bottles. Il range tous ses environnements dans un même bac : un programme y lit ceux des autres par `Z:\`, ce que CMP-002 interdit. `org.winehq.Wine` contient tout et ne télécharge rien ensuite.
- **`flatpak run --sandbox`** retire tous les droits de Wine, même son dossier de données. ABIB rend le bac du programme, l'installateur en lecture, et le dossier choisi.
- **Fermés d'origine** : internet, son et micro. Un interrupteur chacun.
- **Wayland seul.** Avec X11, un programme lirait le clavier des autres. Certains vieux programmes s'afficheront mal.
- **La base ne promet rien** (CMP-004). « Marche » exige une date et une version de Wine, un essai du dépôt le contrôle. Aucun programme n'est encore dans ce cas.
- **Limites dites** : un installateur en plusieurs fichiers demande de montrer son dossier. Une faille du noyau traverse le bac.

## Gabarit

```text
## ADR-043 : la carte du clavier vient du compositeur, et `fr(oss)` par défaut

Date : 26 décembre 2026. Statut : décidé par délégation.

- **`xkbcommon` devient une dépendance directe** de la Barre. Elle est déjà dans l'image et dans `smithay-client-toolkit`. La carte se calcule depuis le clavier actif reçu du compositeur, jamais depuis un tableau écrit à la main.
- **`fr(oss)` par défaut** (SAI-001). ABIB posait `fr`, qui ne sait pas écrire É, À, Ç ni Œ. La spec demandait déjà `fr(oss)`.
- **Un second clavier au choix**, avec `Super+Espace`. Sans choix, un seul clavier.
- **Limite dite** : le changement de groupe n'a été vu qu'avec un compositeur d'essai.

## ADR-044 : tout clair ou tout sombre, et des couleurs d'une même famille

Date : 26 décembre 2026. Statut : décidé par le fondateur pour l'unité du thème, par délégation pour les valeurs.

**Choix.** Le thème choisi vaut pour toutes les surfaces : fenêtres, colonne, Barre, volets, panneaux. Une colonne noire dans une fenêtre claire mélangeait deux thèmes.

| Valeur ADR-044 | Jour | Nuit |
|---|---|---|
| `barre` | `#E6EDF0` | `#0C151C` |
| `barre-texte` | `#0C1820` | `#F2F6F8` |
| `barre-sort` | `#1A57C9` | `#7DB0FF` |
| `barre-forme` | `#FFFFFF` | `#1B2D39` |
| `ombre` | `#061018` | `#061018` |

| Contraste élevé ADR-044 | Jour | Nuit |
|---|---|---|
| `barre-sort` | `#07327F` | `#7DB0FF` |

- **Le décor change de matière.** L'aube, le jour, le soir et la nuit sont la même ardoise sous quatre lumières. Le turquoise, le saumon et le rouge vif partent : ils se battaient avec le soufre.
- **Le soufre reste seul de sa famille.** Dans une fenêtre, le disque du décor est ardoise. Il ne garde le soufre que sur le bureau.
- **Une progression est encre, des hachures sont `trait`.** Le soufre ne dit que « tu es ici ».
- **Rien ne saute.** Le thème change en 220 ms, le survol en 90 ms. Un texte sous le soufre qui glisse change avec lui. « Réduire les mouvements » coupe tout cela.
- **Sur un plein écran**, le panneau suit le ciel : sombre la nuit, clair quand le jour se lève.

**Remplace.** Dans `direction.md` : « La Barre est encre, de jour comme de nuit ». Dans l'ADR-016 : la laque toujours sombre et les couleurs du décor.

**Changé par** l'ADR-082 : le ton ardoise devient l'ambiance ABIB, une parmi sept, chacune claire ou sombre.

## ADR-045 : la souris d'ABIB

Date : 26 décembre 2026. Statut : décidé par le fondateur pour le principe, par délégation pour le dessin.

- **Une forme à nous.** Une lame d'encre bordée de clair, et le demi-disque soufre du Cran dans son encoche. Le bord clair la garde visible sur tout fond : le thème ne la change pas.
- **Le mouvement dit quelque chose.** Le demi-disque tourne quand une application s'ouvre. Le Cran s'ouvre et se referme quand il faut attendre.
- **Un dessin, un programme.** Les formes vivent dans `design/curseurs/formes.js`. `outils/curseurs.js` écrit le thème Xcursor, sans dépendance de plus dans l'image. Une forme absente vient d'Adwaita.
- **Coût accepté.** 6 Mo dans l'image, pour six tailles nettes de 100 à 300 %.
- **Limite dite.** Le format anime même avec « Réduire les mouvements ».

## ADR-0NN : titre
Choix. Raison. Écarté. Coût accepté. On change d'avis si.
```

## ADR-046 : les signes permis dans la phrase du disque

Date : 26 décembre 2026. Statut : décidé par délégation.

SAI-005 limite la phrase aux signes que l'écran de démarrage sait saisir. Une phrase neuve n'accepte que l'ASCII visible et l'espace, sans `'`, `"`, `^`, `~` ni accent grave. Ces cinq-là sont des touches mortes sur le QWERTY avec accents. La règle est la même pour tous les agencements : on peut changer de clavier après l'installation, pas de phrase sans la connaître. Le refus nomme le signe. Une phrase déjà posée continue de servir.

Le nom de l'agencement n'a pas demandé de code : l'écran de connexion de COSMIC 1.12 l'affiche en permanence. Celui de Plymouth reste à voir en machine virtuelle.

## ADR-047 : Anaconda lit nos ordres, et ne redémarre jamais la machine

Date : 26 décembre 2026. Statut : décidé par délégation.

Avec `--liveinst`, Anaconda 45.30 ignore `--kickstart` : `find_kickstart`, dans `pyanaconda/startup_utils.py`. L'épreuve d'installation s'est arrêtée là, avant toute écriture. ABIB le lance donc sans cette option. Anaconda se croit alors seul maître de la machine, et la redémarre en sortant, même après une erreur. Un `systemctl` placé devant lui, sur la clé seulement, refuse ces ordres-là et passe les autres. La personne lit la fin, puis redémarre elle-même.

## ADR-048 : sept paquets de Fedora de plus

Date : 26 décembre 2026. Statut : décidé par délégation.

`pipewire-utils` manquait : sans `pw-dump`, la Barre ne pouvait pas dire qui écoute (TEM-004). Les captures ont besoin de `wl-clipboard`, et la vidéo de `pipewire-gstreamer` et `gstreamer1-plugins-good`, en VP8 et WebM, sans brevet à payer (AUD-012). Les téléphones ont besoin de `gvfs-mtp` et `gvfs-gphoto2` (PER-008). `dracut` n'embarque la puce TPM2 qu'avec `tpm2-tools` (CHI-007).

Écarté : écrire ces fonctions nous-mêmes, à cause de C5 et C11. Coût accepté : quelques mégaoctets, à mesurer dans la prochaine image. On change d'avis si l'un d'eux entraîne un paquet au code fermé.

## ADR-049 : un chargeur de démarrage que la machine ne connaît pas n'est pas posé

Date : 26 décembre 2026. Statut : décidé par délégation.

CHI-S5 interdit de préparer une version dont le shim n'est signé que par le certificat de 2023, quand le micrologiciel ne le connaît pas. Préparer une version ne touche pas au shim : seul `bootloader-update.service` le remplace, au démarrage suivant. La garde est donc là. `abib-chargeur-sur` lit les certificats du micrologiciel et ceux du shim neuf. Il refuse la pose si aucun ne correspond et si Secure Boot est actif. La version s'installe, l'ancien shim continue de démarrer, et la page « Mises à jour » dit quoi faire.

Écarté : refuser toute la version, ce qui priverait la machine de ses correctifs de sécurité. Coût accepté : une révocation de l'ancien shim par le fabricant arrêterait le démarrage. Le Secours reste alors la sortie.

## ADR-050 : qui part quand la mémoire manque, et comment la machine s'éteint

Date : 26 décembre 2026. Statut : décidé par délégation.

**Mémoire (SES-005).** `systemd-oomd` était allumé sans rien surveiller. Il surveille maintenant `app.slice` du compte, à 60 % de pression. Le compositeur et la Barre sont dans `session.slice`, donc jamais candidats. La Barre pose `ManagedOOMPreference=avoid` sur l'unité de l'application de devant, et `none` sur l'ancienne. D'après `man systemd.resource-control`, oomd ne suit ce souhait que si l'unité et son ancêtre surveillé ont le même propriétaire. C'est le cas ici, et c'est pourquoi la tranche surveillée est celle du compte. Le souhait n'est pas suivi quand oomd agit parce que l'espace d'échange est plein.

**Arrêt (SES-007).** Éteindre ou redémarrer prie chaque fenêtre de se fermer. La machine finit dès qu'il n'en reste aucune. Après 10 s, la Barre nomme ce qui reste : montrer, éteindre sans enregistrer, ne pas éteindre. Fermer le menu, ou prendre une autre fenêtre, vaut « ne pas éteindre ». La demande est alors oubliée, et une phrase le dit.

- **Batterie vide.** « Échéances » demande à la Barre de fermer les fenêtres, puis éteint 10 s plus tard sans rien demander.
- **Après la décision.** Une application a 10 s pour finir, la session entière 15 s. Systemd en laissait 90 et 120.

Écarté : attendre sans fin la fenêtre qui demande d'enregistrer. Une machine rangée dans un sac doit s'éteindre, ou dire pourquoi elle ne le fait pas. Coût accepté : une demande abandonnée se refait. On change d'avis si une application courante met plus de 10 s à écrire un document sain.

## ADR-051 : la Barre prend l'écran, le portail le lit, GStreamer l'écrit

Date : 26 décembre 2026. Statut : décidé par délégation.

`Impr` ouvre un menu de la Barre : écran, zone, fenêtre, image ou film. L'outil de COSMIC ne convenait pas. Il fige l'écran avant d'ouvrir son dialogue, donc avec la Barre et les avis dedans (AUD-008). Sa zone ne se règle pas au clavier, et il ne filme pas (AUD-007).

**Lecture.** La Barre demande la source au portail de COSMIC, par l'interface `org.freedesktop.impl.portal.ScreenCast`. Elle lui rend un choix déjà fait, donc sans dialogue. Le geste de la personne est `Impr`, puis Entrée. Une application isolée n'a pas cette voie : elle passe par le portail public, qui demande.

**Écriture.** `gst-launch-1.0` range une image PNG, ou un film VP8 dans WebM (AUD-012). Le film tourne dans son unité, `abib-film.service`, avec sa propre limite de mémoire. Il est muet.

**La Barre se cache** 250 ms avant, et pendant tout un film de l'écran ou d'une zone. `Impr` arrête le film. La souris au bord de l'écran fait revenir la Barre, qui porte « Arrêter le film » : c'est la demande que prévoit AUD-008. Pour une fenêtre filmée, la Barre reste et porte la marque.

**Partages.** L'onglet « Ce qui sort » lit les sessions ouvertes chez le portail et nomme l'application. « Arrêter » ferme la session. Le portail oublie alors la session, mais son flux continue : vu le 26 décembre 2026, 156 images de plus en sept secondes. La Barre retire donc le flux de PipeWire, puis vérifie qu'il est parti avant de dire « Ton écran n'est plus montré ». Rien ne relie un flux à sa session. Si deux partages tournent et que le portail en laisse un de trop, « Arrêter » les arrête tous les deux.

**Secrets (AUD-010).** Un fichier de `$XDG_RUNTIME_DIR` existe tant que l'écran est pris, filmé ou partagé. Les Réglages retirent alors le mot de passe du Wi-Fi et son carré, en 100 ms au plus. Limite : quand une autre application commence un partage, les premières images peuvent encore les contenir. Une image prise par une application, avec l'accord de la personne, aussi.

Écarté : écrire un outil de capture entier (C5, C11). Coût accepté : la Barre dépend du format privé de `restore_data`, « COSMIC » version 1. S'il change, le dialogue du portail s'ouvre à la place. On change d'avis si COSMIC sait cacher ses surfaces au moment de prendre l'écran.

## ADR-052 : le clavier à l'écran est celui de COSMIC, avec ses limites

**Choix.** `cosmic-osk` 1.12 est installé (SAI-008). Une unité le lance si la machine a un écran tactile, ou si la personne le demande dans les Réglages. Un seul réglage d'origine change : il apparaît quand un champ attend du texte.

**Limites connues.** Il apparaît à l'arrivée dans un champ, que ce soit au doigt, à la souris ou au clavier. Il ne connaît pas l'appui long : les accents viennent des touches de l'agencement choisi, d'AltGr et des touches mortes. Une touche tenue ne se répète pas. La partie « accents par appui long » de SAI-008 n'est donc pas tenue.

Écarté : écrire un clavier à l'écran (C5, C11). On change d'avis si l'amont refuse l'appui long, ou si un essai sur une vraie tablette montre que l'on ne peut pas écrire le français.

## ADR-053 : l'historique des copies vit dans la Barre, et la saisie complexe dans Fcitx

**Historique (SAI-010).** Il est éteint d'origine. Allumé, la Barre garde les vingt derniers textes copiés, en mémoire seulement. `wl-paste --watch` les lui donne. Ce qu'un gestionnaire de mots de passe marque comme secret, par `x-kde-passwordManagerHint` ou l'état `sensitive` de `wl-paste`, n'entre jamais. Tout s'efface au verrouillage, à l'extinction du réglage et à la fin de la session.

**Limite.** Un gestionnaire qui ne marque pas ses copies n'est pas reconnu : son mot de passe entre dans la liste. « Oublier » le retire.

**Saisie complexe (SAI-007).** Fcitx 5 avec Mozc et Pinyin entre dans l'image, éteint d'origine. Il parle au compositeur, qui parle aux applications par `text-input-v3`. Une application Flatpak n'a donc rien à régler. Une application qui ignore ce protocole, comme beaucoup d'applications X11, ne reçoit pas les signes composés.

**Dépendances.** `fcitx5`, `fcitx5-chinese-addons` et `fcitx5-mozc`, de Fedora. Écarté : IBus, que COSMIC ne pilote pas par `input-method-v2` (non vérifié sur l'image).

## ADR-055 : la lumière chaude attend l'amont, et le soir s'assombrit

Date : 26 décembre 2026. Statut : décidé par délégation.

AFF-007 demande une lumière chaude. `cosmic-comp` 1.12, lu dans son code, ne sait pas la faire : il n'offre aucun protocole de gamma, il remet `GAMMA_LUT` à zéro sur chaque écran, et ses filtres de couleur sont quatre, tous d'accessibilité. Lui seul tient la carte graphique, donc aucun autre programme ne peut la régler.

**Choix.** La page Écran le dit, et offre ce qui marche : le thème sombre et une lumière basse, ensemble, jusqu'à 7 h. Une seule échéance les ramène. Rien n'est promis sur le sommeil.

**Écarté.** Un voile orangé posé sur tout l'écran : il éclaircit les noirs, donc baisse le contraste, il teinte les captures et les partages, et il oblige la carte à tout recomposer. Un `cosmic-comp` modifié par nous : C5 l'interdit.

**On change d'avis si** l'amont ajoute un réglage de température. L'échéance est déjà là, il suffira d'un réglage de plus dans `abib-machine`.

**Écran noir (AFF-009).** `Super+Ctrl+Maj+B` interroge de nouveau les prises. Une seconde pression en moins de 30 s pose une définition courante. Le même secours part seul quand le compositeur n'a plus aucun écran allumé. La détection demande les droits de l'administrateur : une unité système ne fait que cela, et polkit la permet à la personne assise devant.

## ADR-056 : qui ouvre quoi ne change pas tout seul

Date : 26 décembre 2026. Statut : décidé par délégation.

Quand personne n'a choisi, le système donne un fichier à la première application dans l'alphabet. Une application installée ou mise à jour ce matin peut donc prendre la place de celle d'hier. APP-005 l'interdit.

**Choix.** ABIB note qui ouvre chaque type de fichier dans `~/.local/state/abib/partage`, un dossier que la session met en tête de `XDG_DATA_DIRS`. Les choix de la personne vivent dans `~/.config` et passent devant. Une nouvelle application ne reçoit que les types que rien n'ouvrait. Les applications d'origine ont leur liste, `applications-par-defaut` : l'ordre d'installation ne donne pas les PDF à LibreOffice.

**Un fichier que rien n'ouvre** arrive à une entrée d'ABIB, qui propose deux ou trois applications libres (APP-007). Rien ne s'installe d'ici : la boutique montre d'abord ce que l'application demande. Dès qu'une vraie application sait ouvrir le fichier, l'entrée s'efface.

**Écarté.** Écrire dans `~/.config/mimeapps.list` : on ne saurait plus ce que la personne a choisi. `~/.local/share/applications/mimeapps.list` : Fichiers de COSMIC 1.12 ne le lit pas.

**Coût accepté.** Un type ajouté par une application mais absent de notre liste retombe sur le comportement du système.

## ADR-057 : une copie sûre dans le menu de Fichiers, et des aperçus dans un bac

Date : 26 décembre 2026. Statut : décidé par délégation.

Fichiers de COSMIC 1.12 écrit une copie directement sous son nom final, sans la relire et sans reprise. FIC-001 et FIC-002 demandent plus. Son menu contextuel accepte une action de plus, réglée par un fichier : aucun fork n'est nécessaire.

**Choix.** « Copier et vérifier… » ouvre une fenêtre des Réglages. Elle regarde tout avant d'écrire : la place, les noms refusés, les conflits avec leurs deux aperçus. Un fichier en cours s'appelle `.nom.abib-partiel`. Il est relu depuis le disque, comparé, puis nommé. Une clé retirée laisse ce fichier : la reprise repart du dernier morceau identique.

**Aperçus.** Le décodage se fait dans `bwrap`, sans réseau, sans dossier personnel, sans fichier : l'image entre par un tuyau, des points en sortent, et leurs nombres sont vérifiés (MEN-002). La bibliothèque `image`, déjà compilée par libcosmic, devient une dépendance directe des Réglages, en PNG et JPEG seulement.

**Miniatures.** Fichiers demande les siennes à des fiches `.thumbnailer`. L'image n'en garde que deux, qui passent par le bac. `thumb_cfg` lui interdit de décoder lui-même au-delà de 1 Mo. En dessous, il décode toujours, et aucun réglage ne l'arrête. Les images des dossiers personnels reçoivent donc leur miniature dès leur arrivée, dans la réserve commune que Fichiers lit d'abord. Une image qui ne se décode pas reçoit une icône neutre. `png`, `url`, `gif` et `resvg` deviennent des dépendances directes, à la version que libcosmic compile déjà.

**Limite dite (MEN-002).** Une image de moins de 1 Mo, sur une clé ou ouverte dans la seconde de son arrivée, est encore décodée dans Fichiers. Il lit aussi l'en-tête de chaque image. Ses décodeurs sont en Rust, ce qui écarte les fautes de mémoire courantes, pas toutes les fautes. Les polices sont lues par chaque application. Un fork réglerait la première, C5 l'interdit : la demande va à l'amont.

**Limite dite.** Copier et coller dans Fichiers garde le comportement de COSMIC. Proposer nos garanties à l'amont reste à faire.

**Partage local (FIC-011).** ABIB 1 n'a pas de partage entre appareils : aucun service n'écoute, et le pare-feu refuse les entrées. Un test tient cette porte fermée. Écrire notre protocole serait un composant de plus, exposé au réseau : C11 dit non. On change d'avis avec un outil libre, audité, qui sait s'ouvrir pour un temps et demander l'accord du destinataire.

## ADR-058 : l'aperçu d'impression est à nous, les pilotes anciens sont ceux de CUPS

Date : 26 décembre 2026. Statut : décidé par délégation.

Chaque application montre son propre aperçu, ou aucun. Les zones que l'imprimante ne touche pas n'y sont presque jamais (IMP-006). Lever les limites écrites dans l'ADR-036 demandait une fenêtre commune.

**Choix.** « Aperçu et impression… », dans le menu de Fichiers, ouvre un PDF, un PNG ou un JPEG. La feuille A4 montre le recto à gauche et le verso à droite, une, deux ou quatre pages par face. En taille réelle, les bords perdus sont rayés. Les marges viennent de l'imprimante par IPP. Si elle se tait, la fenêtre dit qu'elle les suppose. `pdftoppm` et `pdfinfo` dessinent dans le bac de l'ADR-057. `lp` imprime : ni protocole ni filtre de plus.

**Reliure.** On choisit « comme un livre » ou « comme un bloc-notes ». Le bord long ou court s'en déduit, selon le sens de la feuille.

**Modèles anciens (IMP-002).** L'imprimante annonce ses langages par USB. PostScript et PCL ont un pilote libre général, livré avec CUPS : un bouton l'installe. Pour un langage de fabricant, ABIB dit qu'aucun pilote livré ne le parle, et propose le PDF.

**Limite dite.** IMP-002 demande une application d'impression isolée « quand elle existe ». Celles d'OpenPrinting sont publiées en Snap et en conteneurs, deux formats qu'ABIB n'installe pas. Non vérifié : une version en Flatpak ou dans Fedora. Le pilote général tourne sous le compte `lp`, dans le service CUPS.

**Limite dite.** Une application qui imprime elle-même garde son aperçu. Le rendu final appartient à l'imprimante : la correspondance se vérifie sur du papier.

**On change d'avis si** Fedora livre ces applications d'impression.

## ADR-059 : ce qui entre est contrôlé, ce qui sort est signé et daté

Date : 26 décembre 2026. Statut : décidé par délégation.

**Ce qui entre (PUB-009).** `cargo-deny` juge chaque construction : failles connues, licences permises, crates retirées, sources permises. C'est l'outil courant de l'écosystème, sous licence MIT ou Apache-2.0. Il ne part pas dans l'image. Il ne dit rien d'un changement de main : `image/verrous/editeurs.txt` note donc qui a publié chaque version. Un éditeur nouveau pour une crate connue arrête la construction tant qu'une personne n'a pas regardé.

**L'image (VUL-002).** Chaque jour, l'inventaire de la dernière version est comparé aux avis de sécurité de Fedora. Une faille critique ou élevée fait échouer l'exécution, et GitHub écrit à la personne qui suit le dépôt.

**Écarté.** `cargo-vet`, qui demande de relire six cents crates à la main : trop pour une petite équipe. OSV pour l'image : sa liste d'écosystèmes, lue ce jour, ne contient pas Fedora.

**Limite dite.** Un avis de Fedora naît avec son correctif. Une faille connue mais pas encore corrigée par Fedora ne se voit pas ici. Les applications Flatpak et la clé d'installation ne sont pas dans cette comparaison. Le premier verrou des éditeurs accepte tout le monde : il sert de point de départ, pas de preuve.

**Trouvé au premier passage.** SQLite 3.50 inclus dans le Fil et le Témoin avait une faille ouverte (CVE-2026-119375) : `rusqlite` passe en 0.41. Cette montée amène `hashlink` 0.12, publiée par un autre éditeur que la 0.10 : le fondateur l'a accepté le 26 décembre 2026. `chrono` n'est plus suivi, sans faille connue : ADR-020 prévoyait `jiff`, le remplacement est à faire avant la version stable.

**Ce qui sort (PUB-004, 011, 012).** Deux petits textes signés en Ed25519, vérifiés par OpenSSL, déjà dans l'image. La **liste de confiance** nomme les clés de publication : les deux racines la signent, et elle vit six mois au plus. L'**état des versions** dit la version et l'empreinte de chaque canal. `abib-majd` les lit avant toute image et les garde dans `/var`. Un numéro plus petit, ou le même numéro avec un autre texte, est refusé. De la liste, il tire la politique que `bootc` applique : une clé retirée ne signe plus rien, même si l'on tape la commande à la main. Sans liste valable, tout est refusé.

**Deux rôles.** Une clé signe les images, une autre signe l'état. L'état doit être refait au moins toutes les trois semaines : la clé matérielle du canal stable n'a pas à sortir pour cela. Volée, la clé d'état peut retarder une version, pas en fabriquer une.

**Une bonne signature ne suffit pas.** La version reçue doit porter l'empreinte annoncée, et ne pas être plus ancienne que la nôtre (PUB-S2). Le serveur ne peut donc pas rejouer une vieille version, ni taire la nouvelle.

**Contradiction signalée.** PUB-004 fait signer la liste par deux racines, « Incident de clé » dit « une clé racine ». La règle la plus stricte est codée : deux. Une racine perdue se remplace par une image ordinaire, tant que la liste vaut encore.

**Écarté.** Une bibliothèque complète de The Update Framework : quatre rôles et des dépendances pour deux fichiers. La signature de Sigstore sans clé : PUB-008 la refuse.

**Limite dite.** Aucune clé racine n'existe encore. Sans elle, le service se tait et la politique livrée refuse tout. `outils/confiance.py` écrit et signe, sur la machine de chaque personne. Il faut publier l'image puis l'état aussitôt : entre les deux, une machine lit « le serveur ne donne pas la version annoncée ». La lecture passe par github.com, qui voit l'adresse IP, comme pour le registre. `/etc/abib/maj-manuelle` arrête la vérification quotidienne.

## ADR-060 : ABIB pose lui-même la question des portails

**Date.** 26 décembre 2026.

**Problème.** ISO-008 refuse toute réponse dans les 500 ms après l'apparition d'une question, ISO-009 exige un écran assombri et un cadre. Le portail de COSMIC 1.12 n'a ni délai ni voile (`src/access.rs`). Le corriger demanderait un fork, que C5 refuse.

**Choix.** `portals.conf` choisit un programme par interface. ABIB prend la seule interface `Access` : caméra, position, image de l'écran, fond d'écran, activité sans fenêtre. Le programme est un mode de `abib-reglages`, pas un composant de plus. Il s'arrête une minute après la dernière question. La question vit sur la couche `overlay`, que `cosmic-comp` n'offre pas aux applications isolées. Le refus est tenu d'avance. Une question fermée, ratée ou retirée vaut un refus.

**Coût accepté.** Le partage d'écran et le choix de fichier gardent la fenêtre de COSMIC, sans délai ni voile. Partager y demande déjà deux gestes : choisir, puis partager. La question de mot de passe d'administration reste aussi celle de COSMIC : un clic volé n'y suffit pas. Seul l'écran actif est assombri. Un programme hors du bac pourrait imiter la question, comme il peut déjà tout lire.

## ADR-061 : les mots de la phrase du disque

**Date.** 26 décembre 2026. Décidé par délégation.

**Choix.** Les mots proposés viennent des listes française et anglaise de BIP 39 (paquet `bip39` 3.1.2, licence ISC). On garde les mots de quatre à huit lettres sans accent : 1 682 en français, 1 945 en anglais. Une phrase proposée a cinq mots tirés par le hasard du noyau, soit environ 53 bits en français et 54 en anglais.

**Raison.** La phrase se tape au démarrage, parfois sur le mauvais clavier : un accent y serait un piège. Ces listes évitent les mots trop proches, et beaucoup de gens les ont lues.

**Écarté.** Une liste écrite par nous, sans relecture. Une liste différente par langue et par auteur : deux relectures au lieu d'une. Quatre mots : environ 43 bits, trop peu si le disque est volé.

**Coût accepté.** La liste est moins longue que l'originale : un quart de bit perdu par mot en français. Aucune personne du projet ne l'a relue (CHI-002).

**On change d'avis si** cette relecture trouve des mots blessants ou ambigus au Sénégal ou ailleurs.

## ADR-062 : le ciel du bureau

**Date.** 26 décembre 2026. Décidé par délégation.

**Choix.** Le fond d'écran est une des quatre images livrées : aube, jour, soir, nuit. Le thème commande, l'heure nuance. Thème clair : aube de 5 à 9 heures, puis jour. Thème sombre : soir de 17 à 21 heures, puis nuit. `abib-ciel` s'éveille à ces heures et au changement de thème, puis s'arrête.

**Raison.** Un fond sombre derrière une Barre claire mélange deux thèmes, ce que l'ADR-044 refuse. Quatre réveils par jour ne coûtent rien. Un programme qui dessinerait le ciel en continu empêcherait le processeur de dormir.

**Écarté.** Suivre le lever du soleil : il faudrait la position. Un fond animé : énergie, et gêne pour qui réduit les mouvements.

**Coût accepté.** À Dakar ou à Montréal, les heures sont les mêmes toute l'année. Le changement est franc, sans fondu. Un fond choisi par la personne n'est jamais remplacé.

**Précision, 28 décembre 2026.** `cosmic-bg` 1.12 garde un fond pour le clair et un pour le sombre, et passe seul de l'un à l'autre. `abib-ciel` écrit les deux et ne s'éveille plus qu'aux heures. Il écrivait l'ancien réglage, lu une seule fois : le fond restait clair la nuit. Le choix ne change pas.

**Changé par** l'ADR-082 : quatre images par ambiance, toujours fixes, toujours sans écraser un fond personnel. **Remplacé par** l'ADR-085.

## ADR-063 : la clé d'installation porte la signature

**Date.** 26 décembre 2026. Décidé par délégation.

**Problème.** L'essai d'installation n° 9 s'est arrêté sur notre propre politique : l'image de la clé, au format `oci`, est refusée. Ce format ne sait pas porter de signature.

**Choix.** L'image est rangée au format `dir`, avec sa signature au nom du dépôt. La politique accepte ce dossier seulement signé par la clé d'ABIB. Une clé USB altérée est donc refusée par la machine elle-même (PUB-001). `iso.py` refuse de fabriquer une clé sans signature.

**Écarté.** Accepter tout ce qui est sur la clé : la politique du système installé serait la même, donc affaiblie pour toujours.

**Coût accepté.** La règle vise le chemin réel `/run/initramfs/live/abib`, car la politique ne suit pas les liens. Une vraie clé ne peut être fabriquée qu'après la signature humaine de la version. L'image refuse tout tant que les clés racines d'ABIB n'y sont pas.

**Précision, acceptée par le fondateur le 26 décembre 2026.** La clé lance `abib-majd cle` avant de se relire. Ce programme vérifie la liste signée de l'image et accepte ce seul dossier. Le système installé ne porte jamais cette règle. Sur la clé, la liste vaut sans limite de date : une vieille clé doit installer sans réseau (C2). Elle peut donc poser un système signé par une clé retirée depuis. La machine relit la liste avant sa première mise à jour.

## ADR-054 : la Barre n'ouvre que les polices de secours

**Constat.** La Barre écrit en Mona Sans, qu'elle porte en elle. Au démarrage, sa bibliothèque de texte ouvre pourtant chaque police de la machine. Le noyau en lit le début de chacune, et le compte à la Barre. Sur l'atelier, avec 119 polices, cela fait 20 Mio sur 62 au départ.

**Choix.** Son unité pose `FONTCONFIG_FILE` sur une liste réduite, écrite à la construction de l'image : Noto Sans, arabe, chinois, japonais, coréen, à chasse fixe pour les flèches, et les images de texte. Les applications lancées depuis la Barre naissent chez systemd et ne reçoivent pas cette variable.

**Limite.** Une police ajoutée par la personne ne sert pas dans la Barre. Une écriture que Noto Sans ne couvre pas, comme le thaï, y montre des cases vides.

**Mesure.** Atelier, 1366 × 768, rendu au processeur, `pw-dump` compris, après cent ouvertures de la Recherche : **71 Mio avant, 45 après**. L'atelier n'a pas les polices de Fedora : la liste réduite y tenait deux grandes polices à la place. La machine virtuelle du banc en comptait 129, dont 49 en propre contre 10 ici : cet écart n'est pas expliqué. L'épreuve `bureau` nomme désormais ce qui pèse. BUR-009 reste ouvert tant qu'elle n'a pas rendu 60 ou moins.

## ADR-064 : une installation à côté coupée se reprend sans toucher au reste

Date : 26 décembre 2026. Statut : décidé par délégation.

**Constat.** Une installation « à côté » coupée a déjà pris toute la place libre. L'écran ne proposait plus alors que d'effacer le disque entier, Windows compris (INS-006, C1).

**Choix.** L'installateur reconnaît ses deux partitions et ne refait qu'elles. Il exige ceci : `/boot` porte le nom d'un ABIB inachevé et sa taille exacte. Le coffre le suit sans espace. C'est la seule grande partition chiffrée ou non formatée du disque. Il ne reste nulle part la place d'un ABIB.

**Limite dite.** Au moindre doute, la reprise n'est pas proposée. C'est le cas à côté d'un autre système chiffré. La personne supprime alors elle-même les partitions laissées, ou choisit le disque entier en recopiant son nom.

## ADR-065 : l'écran de la phrase du disque a l'allure d'ABIB

Date : 27 décembre 2026. Statut : décidé par délégation.

**Constat.** L'essai d'installation n° 13 montre un écran noir, une phrase en anglais et l'identifiant du disque. C'est le premier écran que la personne voit chaque jour.

**Choix.** Un thème Plymouth pour le module `two-step`, déjà dans l'image : aucun paquet de plus. Le titre est dans les deux langues, car la langue de la personne est encore derrière le chiffrement (C7). `outils/demarrage.js` dessine tout, avec les couleurs de `jetons.md` et les textes de `demarrage.ftl`. L'écran est sombre dans les deux ambiances, comme l'écran verrouillé.

**Écarté.** Le module `script` dessine librement, mais il ne sait pas montrer l'agencement du clavier. CHI-005 l'exige.

**Limites dites.** La ligne de systemd reste sous le champ, en anglais : elle distingue une phrase d'un code de puce, et elle ne se traduit pas. Plymouth 26.134 ne sait ni afficher la saisie en clair (CHI-006) ni changer d'agencement à cet écran (CHI-005). Ces deux points restent ouverts. Si le thème ne se charge pas, Plymouth revient à son écran de texte et le disque s'ouvre quand même. Non vérifié en machine virtuelle.

## ADR-066 : le bac des services, et ceux qui n'y entrent pas

Date : 27 décembre 2026. Statut : décidé par délégation.

**Constat.** ISO-006 demande quatre bornes à chaque service. Aucun ne déclarait ses appels système, et rien ne le contrôlait.

**Choix.** Un service du système tient les quatre : `NoNewPrivileges`, `ProtectSystem=strict`, `PrivateTmp` et `SystemCallFilter=@system-service`. Un service de la session tient `NoNewPrivileges` et `SystemCallFilter`. Il n'a pas le droit d'écrire dans le système, avec ou sans `ProtectSystem`. Les deux autres bornes lui imposeraient un espace de noms à part, sans rien fermer de plus. Un appel refusé rend une erreur : le service ne meurt pas.

**Exceptions.** `SANS_BAC`, dans `outils/regles.py`, les nomme avec leur raison. Quatre raisons reviennent : un programme de l'amont, une fenêtre, un programme qui en lance d'autres, un outil qui monte ou change de domaine SELinux. Un nouveau service tient le bac ou s'ajoute à cette liste.

**Coût accepté.** La liste est longue, car beaucoup de services lancent des programmes. ISO-006 n'est donc tenue que pour les services qui travaillent seuls. On change d'avis pour chacun quand un essai montre qu'il tient avec sa liste d'appels.

## ADR-067 : la Barre grandit avec le texte, et une question attend un silence

Date : 27 décembre 2026. Statut : décidé par délégation.

**Constat.** La relecture du design a trouvé deux écarts. La Barre ignorait la taille du texte et le contraste élevé. La question d'un portail prenait le clavier au milieu d'une phrase (INT-006).

**La Barre.** Elle grandit tout entière, comme les fenêtres : aucun texte ne se coupe. Sa hauteur ouverte tient toujours dans l'écran. À 200 %, elle s'arrête donc à 167 % sur un écran de 768 lignes. En contraste élevé elle est unie, bordée de 2 px, et son texte pâle monte à 85 %. Les couleurs de l'ADR-044 ne changent pas.

**La question.** Elle s'affiche tout de suite, et répond à la souris. Elle prend le clavier après 1,2 s sans aucun geste, dites par le protocole `ext-idle-notify` du compositeur. ISO-008 repart alors de zéro : la première demi-seconde ne compte pas. Sans ce protocole, elle attend le même temps, puis prend le clavier : elle doit rester accessible sans souris (C8).

**Coût accepté.** Une personne qui tape sans arrêt voit la question sans pouvoir y répondre au clavier. Le silence n'a pas été vu sous `cosmic-comp` : la ligne est dans `a-prouver.md`.

## ADR-068 : ouvrir le Secours n'écrit rien, même au menu

Date : 27 décembre 2026. Statut : décidé par délégation. Complète l'ADR-030, qui demandait de changer d'avis si l'épreuve montrait un octet écrit.

**Constat.** L'épreuve en a montré un. Le noyau n'écrivait rien, mais le menu de démarrage notait « démarrage pas encore réussi » à chaque passage, avant même le choix du Secours. Cette note vient de `greenboot`.

**Choix.** Le menu ne l'écrit plus que si un compte d'essais est en cours, juste après une mise à jour qui échoue. C'est le seul cas où GRUB la relit : le retour automatique (MAJ-003) ne change pas. Chaque démarrage normal écrit aussi une fois de moins.

**Limite dite.** Pendant ce compte d'essais, passer au menu écrit encore une ligne dans `grubenv`, sur la partition de démarrage. Les documents n'y sont pas.

**Réinstaller.** La clé se relit en entier avant toute écriture (INS-008), ce qui dure quelques minutes. Le Secours attend cette relecture au lieu de refuser. Il distingue « pas de clé » et « clé abîmée ».

## ADR-069 : réinstaller, en donnant la phrase à Anaconda par son interface

Date : 27 décembre 2026. Statut : décidé par délégation. Complète les ADR-029 et ADR-030.

**Constat.** L'épreuve a vu la réinstallation échouer avant toute écriture sur la cible. Anaconda referme le disque chiffré quand il commence. Ses ordres écrits savent créer un disque chiffré, mais pas en ouvrir un qui existe.

**Choix.** Un script `%pre` appelle `UnlockDevice`, comme la fenêtre d'Anaconda le fait quand une personne tape sa phrase. La phrase vient d'un fichier en mémoire vive, jamais des ordres ni d'une ligne de commande. Anaconda ouvre donc le coffre sous le nom que le système neuf attendra au démarrage.

**Une ligne retirée à blivet, sur la clé seulement.** blivet 3.14.2 oublie la phrase à chaque nouvelle lecture des disques, contre sa documentation. L'amont fait encore de même. `image/cle/blivet.sh` retire cette ligne. L'étape échoue si le texte change : on ne livre pas un correctif qui ne corrige plus rien. À proposer à l'amont (C5).

**`/var/home` protégé dans le profil d'Anaconda.** Il conseille de reformater ce qui est sous `/var`, et sa vérification s'arrêtait sur ce dossier. Son réglage `reformat_blocklist` existe pour cela.

**Le menu de démarrage jamais régénéré.** ostree cherche un `grub.cfg` dans les dossiers de la partition EFI. Il prend celui d'avant, ou celui d'Ubuntu, pour le nôtre, et lance `grub2-mkconfig`, qui échoue. `sysroot.bootloader=none` est posé avant lui, comme `bootc` le fait. Cela vaut pour les quatre façons d'installer.

**À côté d'un Fedora ou d'un autre ABIB : refusé.** Le chargeur signé vit dans `EFI/fedora` : le nôtre remplacerait le leur (INS-009). Le menu qui s'y trouve nomme son disque. Tous ses disques disparus, ce dossier n'est qu'un reste et n'empêche rien. Un disque débranché compte comme disparu : c'est une limite connue. Le Secours fait la même vérification avant de réparer ou de réinstaller.

**La partition `/boot` reconnue, jamais devinée.** Un voisin chiffré a souvent la sienne, du même nom. Le `fstab` du système dit laquelle est la nôtre. Avant de la refaire, le Secours note son `PARTUUID` dans le coffre : une pose coupée la retrouve ainsi. La note garde aussi les `UUID` donnés à cette partition. Elle ne vaut que si la partition est vide, porte le nom provisoire `abib-refaite`, ou l'un de ces `UUID`, et elle part avec la fin de la pose. Un menu illisible dans le dossier commun fait refuser, réparation comprise. Sans `fstab` ni note, elle n'est admise que seule avec le coffre sur le disque. Sinon, le Secours refuse (C1).

**Écarté.** Poser le système nous-mêmes : c'est l'endroit où un défaut détruit des données.

## ADR-070 : une version sûre est une version où une session a tenu

Date : 27 décembre 2026. Statut : décidé par délégation. Précise MAJ-007 et MAJ-014.

**Constat.** `greenboot` juge une version sur son écran de connexion. Une version peut l'afficher et ne jamais ouvrir de bureau.

**Choix.** `abib-majd` suit les sessions graphiques par `logind`. Quand la Barre, ou ce qui la remplace, a tenu 60 s, la version est notée sûre et ce guet s'arrête. Chaque ouverture compte pour un essai raté, écrit aussitôt, et effacé quand la Barre a tenu : un écran noir se quitte au bouton d'alimentation, sans que rien ne le dise. Au deuxième, l'écran de connexion propose la version d'avant et le menu de démarrage attend 30 s au lieu de 2.

**La version sûre se garde.** Tant que la version en cours n'a ouvert aucune session, aucune autre ne se prépare : la poser effacerait la dernière où l'on peut travailler.

**Sans mot de passe, dans ce seul cas.** Aucune session ne s'ouvre, donc personne ne peut s'identifier. Le service vérifie lui-même les deux échecs, et n'accepte que le compte de l'écran de connexion. Revenir ne change pas les documents (MAJ-008).

**L'ancienne choisie au menu.** Le service la remet par défaut, et la version fautive n'est plus proposée.

**Limite dite.** Fermer sa session ou éteindre deux fois en moins d'une minute, juste après une mise à jour, montre la proposition à tort. « Réessayer » passe outre.

**Épingler.** Les Réglages appellent `ostree admin pin`. Il faut être administrateur : plusieurs versions gardées peuvent remplir `/boot`. La version reste au menu de démarrage tant qu'elle est gardée.

## ADR-071 : réductions d'accès livrées, et accès d'une application oubliée

Date : 27 décembre 2026. Statut : décidé par délégation. Précise ISO-003 et ISO-005.

**Réductions.** Une fiche par application, dans `/usr/share/abib/acces`, liée dans les règles système de Flatpak avant l'installation. LibreOffice et Loupe ne voient plus tout le disque, Papers perd le micro, Thunderbird perd X11. La personne garde le dernier mot dans la fiche de l'application.

**Firefox n'est pas réduit.** Il demande tous les appareils pour les clés de sécurité et les manettes. Le lui retirer casserait une connexion protégée. Cela reste à essayer sur du matériel, avec ISO-S2.

**Oubliée.** Linux ne dit pas quel accès sert, ni quand. ABIB retient donc le dernier jour où chaque application a été ouverte : une marque vide par application, sur la machine, sans heure ni durée. Après 90 jours, la fiche propose de couper ses accès. Rien ne se coupe seul.

**Écarté.** Surveiller chaque fichier ouvert : ce serait un journal de la vie de la personne, pour un gain faible.

## ADR-072 : le pays et le fuseau se choisissent à part

Date : 27 décembre 2026. Statut : décidé par délégation. Précise LNG-003 et LNG-004.

**Deux réglages.** « Pays » règle dates, papier, mesures et monnaie des applications. « Fuseau horaire » règle l'heure de la machine. Aucun ne touche à la langue ni au clavier. L'accueil propose le Sénégal, et la personne le change sur le même écran que le clavier. Il pose alors aussi le fuseau du pays.

**Le franc CFA.** glibc n'a aucun format français du Sénégal. En fabriquer un casserait les applications Flatpak : elles ne le trouveraient pas dans leur bac et perdraient leur traduction entière. Les programmes ordinaires ne reçoivent donc aucun symbole de monnaie. LibreOffice connaît `fr-SN` : ABIB l'inscrit dans son profil, et n'y revient plus si la personne choisit autre chose.

**L'anglais.** Hors des États-Unis et du Canada, les dates anglaises suivent l'usage britannique : lundi en tête, 24 heures.

**La Barre.** Elle garde lundi et 24 heures partout. Une option de plus ne vaut pas son entretien aujourd'hui.

**Sans mot de passe.** Un compte qui administre change le fuseau directement. Un compte d'enfant, non : ses horaires en dépendent.

## ADR-073 : l'écran de verrouillage est lancé par la session, pas par systemd

Date : 27 décembre 2026. Statut : décidé par délégation. Sert CPT-003 et CPT-004.

**Constat.** `cosmic-greeter` demande à logind la session de son parent. Lancé par une unité, son parent est le gestionnaire systemd de la personne, qui a sa propre session, sans écran. L'ordre de verrouiller n'arrivait donc jamais. L'épreuve du bureau l'a montré : `loginctl lock-session` laissait le bureau ouvert.

**Choix.** `abib-session` lance `abib-verrou`, qui tient `cosmic-greeter` et le relance s'il tombe. Le compositeur garde l'écran fermé entre-temps.

**Limite dite.** Ce programme n'a plus de plafond de mémoire à lui. L'Invité ne se verrouille pas : il n'a pas de mot de passe pour revenir.

## ADR-074 : une faille de `zbus` tolérée dans la liaison au lecteur d'écran

Date : 27 décembre 2026. Statut : décidé par délégation. Exception au sens de VER-002. Responsable : le fondateur. Échéance : 27 janvier 2027.

**Constat.** RUSTSEC-2026-0724, publiée le 26 décembre 2026 : un message mal formé suffit à couper un programme de D-Bus. Rien n'est lu ni modifié. `zbus` 6.9 corrige. Aucune version 5 corrigée n'existe.

**Choix.** Tous nos services passent à `zbus` 6.9. `accesskit_unix` 0.24.2, la dernière version, demande encore `zbus` 5. On l'accepte là, et là seulement : `deny.toml` interdit les versions 6 fautives.

**Risque accepté.** Un programme déjà lancé dans la session peut rendre la Barre et les Réglages muets pour le lecteur d'écran, jusqu'à leur relance.

**Écarté.** Retirer `accesskit_unix` priverait une personne aveugle de tout le bureau (C8). Porter nous-mêmes le correctif sur la version 5 serait un fork (C5).

**On change d'avis dès que** `accesskit_unix` accepte `zbus` 6.9.

## ADR-075 : une installation se reprend sur une preuve écrite, jamais sur une ressemblance

Date : 27 décembre 2026. Statut : décidé par délégation. Complète l'ADR-064.

**Constat.** L'ADR-064 reconnaît le coffre à sa place et à sa taille. Un coffre plus ancien peut avoir les mêmes (C1).

**Choix.** Avant la première copie, l'installation donne au coffre une étiquette LUKS2 qui porte le `PARTUUID` de sa partition de démarrage. Sans cette étiquette, aucune reprise n'est proposée. Les critères de l'ADR-064 restent, en second avis. Un disque dont une partition ne dit pas où elle commence est refusé en entier.

**Limite dite.** Coupée entre la création des partitions et cette étiquette, l'installation à côté ne se reprend plus seule. La personne supprime alors les partitions laissées. Durée de ce moment : non mesurée.

## ADR-076 : l'ancien système ne part qu'après trois preuves

Date : 27 décembre 2026. Statut : décidé par délégation.

**Constat.** Une réinstallation marquait le système neuf comme définitif avant d'avoir relu les documents et rendu les comptes. `/boot` était refaite sans copie : une pose ratée laissait l'ancien système incapable de démarrer (SEC-004, C1).

**Choix.** L'ancien système part quand ces trois points sont vrais : le neuf est posé, les documents sont prouvés identiques, les comptes sont relus sur place. `/boot` est copiée dans le coffre avant d'être refaite. Si la pose échoue, elle est refaite avec son ancien `UUID` et son contenu, puis vérifiée. L'écran distingue « l'ancien système est revenu » de « il peut ne plus démarrer ».

**Limite dite.** Une coupure de courant pendant la pose laisse l'ancien système de côté. La machine ne démarre alors qu'avec la clé, et la réinstallation se relance. Un `/boot` déjà abîmé avant de commencer n'est pas copié : si la pose échoue, l'écran dit que la machine peut ne plus démarrer. Sans la place pour la copie, la réinstallation refuse et retire ce qu'elle a commencé. Coupée avant la preuve des documents, mais le neuf déjà utilisé, la reprise garde le neuf : l'ancien système part sans cette preuve. Les documents n'en faisaient pas partie.

## ADR-077 : le système pose le dossier du Fil, pas le compte

Date : 27 décembre 2026. Statut : décidé par délégation. Remplace le dossier commun collant de l'ADR-021.

**Constat.** Dans un dossier ouvert à tous, un compte peut prendre le nom d'un autre avant lui. Le Fil de cet autre refuse alors de s'ouvrir, pour toujours.

**Choix.** `/var/lib/abib/fil` n'est plus inscriptible que par le système. Avant chaque session, `abib-dossier-fil` crée le dossier du compte, sans suivre de lien et sans changer le propriétaire d'un dossier déjà à quelqu'un.

**Limite dite.** Une place prise avant cette version le reste. Un administrateur doit l'ôter.

## ADR-078 : la clé d'installation reste permissive, et l'essai ferme ses portes

Date : 27 décembre 2026. Statut : décidé par délégation.

**Constat.** La clé démarre avec SELinux permissif, comme le support d'installation de Fedora : ses fichiers sont rangés sans étiquettes, et Anaconda étiquette lui-même le disque neuf. Le mode essai tourne sur cette clé. Son compte administrait la machine sans mot de passe, et la prise qui installe lui répondait encore.

**Choix.** Le compte de la clé n'administre plus rien. Choisir « Essayer ABIB » ferme l'installation et le Secours avant d'ouvrir le bureau, jusqu'au redémarrage. Si elles ne se ferment pas, le bureau ne s'ouvre pas. Aucune application ne se télécharge en mémoire pendant l'essai. Le système installé reste strict : l'épreuve `image` relit `getenforce`.

**Limite dite.** Pendant l'essai, SELinux note et ne bloque pas. Installer après un essai demande de redémarrer sur la clé. Une application ne s'installe pas pendant l'essai : personne n'y administre.

**On change d'avis dès que** l'image de la clé porte ses étiquettes et qu'une installation complète passe en mode strict.

## ADR-079 : les applications de COSMIC portent le thème d'ABIB

Date : 27 décembre 2026. Statut : décidé par délégation.

**Constat.** Fichiers, le Terminal et la boutique gardaient les gris, l'accent, les coins et la police de COSMIC : trois fenêtres d'un autre système. Le thème de COSMIC 1.12 a changé de format, et nos icônes, posées dans l'ancien, n'étaient plus lues. Dans un essai réel, le Terminal a montré du texte de jour sur un fond de nuit.

**Choix.** L'image traduit les fichiers de thème livrés par COSMIC : chaque gris devient le ton d'ABIB de même clarté, l'accent devient encre le jour et soufre la nuit. Les coins, les polices et les icônes sont les nôtres. Le Terminal reçoit deux jeux de couleurs qui portent chacun leur fond : le texte et le fond ne se séparent plus. Aucun code de COSMIC n'est modifié (C5).

**Garde.** La construction refuse un format inconnu et tout couple texte et fond sous 4,5. Les tons entre deux jetons sont un mélange de ces deux jetons.

**Limite dite.** La forme des fenêtres, des menus et des barres d'outils reste celle de COSMIC. Les verts et les oranges d'état aussi.

## ADR-080 : la clé porte Firefox et le lecteur PDF

Date : 27 décembre 2026. Statut : accord explicite du fondateur, « Firefox et PDF ».

**Constat.** INS-S1 promettait Firefox, LibreOffice et le lecteur PDF sans réseau. ADR-032 les fait venir de Flathub. Dans un essai réel, le bureau arrivait sans navigateur.

**Choix.** La clé contient Firefox et Papers, posés par Flatpak dans `/var/lib/flatpak`. Le mode essai les ouvre tels quels, et l'installation recopie ce dossier sur le disque neuf. Une seule copie sert aux deux. LibreOffice et les autres viennent toujours de Flathub. INS-S1 change en ce sens.

**Garde.** Flathub signe chaque morceau. `image/verrous/applications-cle.txt` fige sa version, et la clé ne se construit pas si une seule diffère (IMG-001). Une application retirée ne revient pas.

**Écarté.** OpenH264, `codecs-extra`, `ffmpeg-full` et la variante « extra » de Mesa ne sont pas sur la clé : leurs brevets ou leur licence ne nous permettent pas de les distribuer sans avis. Flathub les ajoute à la première connexion.

**Coût accepté.** Une clé plus lourde et une copie plus longue. Les deux sont mesurées par l'épreuve `installation`.

**Limite dite.** Sans internet, une vidéo en H.264 ne se lit pas dans Firefox. Flathub efface ses anciennes versions : un vieux verrou peut cesser de se télécharger, et se refait alors avec `applications_cle.py verrouiller`.

**On change d'avis si** la clé dépasse 8 Go, ou si des personnes sans connexion restent bloquées par l'absence de LibreOffice.

## ADR-081 : une seule matière

Date : 28 décembre 2026. Statut : décidé par le fondateur.

**Choix.** Les surfaces du système sont les formes d'une même matière liquide, venue du projet Goutte du fondateur. Une bibliothèque, `abib-matiere`, calcule leur contour au processeur. Une puce graphique ajoute les reflets.

| Mesure ADR-081 | Valeur |
|---|---|
| Barre | 56, au bord |
| Rayons | 33 Recherche, 26 volet, 24 avis |
| Écart | 8 sous une goutte posée |

**Raison.** Décision du fondateur, le 28 décembre 2026 : un « truc unique », et Goutte comme « moteur complet de tout le système ». La machine virtuelle d'essai n'a pas de carte graphique : la forme ne peut pas en dépendre.
**Écarté.** Un effet seulement graphique. Un fork du compositeur. Un flou derrière les surfaces.
**Coût accepté.** Une bibliothèque de plus à entretenir. Ce n'est pas un composant au sens de C11 : aucun nouveau service, aucun nouveau programme.
**On change d'avis si** BUR-009, BUD-003 ou BUD-008 ne sont pas tenus après retrait des reflets et des vagues.
**Remplace.** ADR-016 : la Barre flottante, à 12 du bord, de rayon 22. ADR-019 : la référence pour les surfaces de la spec GOU.
**Ne change pas.** La constitution, ADR-003, ADR-012, ADR-022, MOU-001 à MOU-012, la grammaire bleue, rouge et hachurée, BUD-002 à BUD-008.
**Licence.** Le 28 décembre 2026, le fondateur, auteur de Goutte, a accepté que son code entre dans ABIB sous la licence du dépôt, GPL-3.0-or-later. À cette date, aucun fichier de Goutte n'y est repris : la matière d'ABIB est écrite à part.

## ADR-082 : des ambiances et une couleur

Date : 28 décembre 2026. Statut : décidé par le fondateur.

**Choix.** Quatre réglages : Ambiance, Lumière, Ta couleur, Mouvement. Des choix fermés et contrôlés, pas de sélecteur libre.
**Raison.** Demande du fondateur : personnaliser vraiment, et rester « très facile à utiliser ». Une couleur libre pourrait rendre un texte illisible ou imiter le bleu et le rouge de la grammaire.
**Coût accepté.** 98 combinaisons à contrôler, donc par une machine.
**On change d'avis si** GOU-019 échoue ou si l'épreuve « Grammaire » descend sous son seuil.
**Remplace.** ADR-016 et ADR-044 : le soufre seul, et le ton ardoise unique. ADR-062 : quatre images de fond en tout. `anti-generique.md` : les signes 1 et 2, pour ces ambiances seulement, jamais par défaut.

## ADR-083 : des patchs limités sur le compositeur

Date : 28 décembre 2026. Statut : décidé par le fondateur. **Exception à l'article C5**, pour `cosmic-comp` seulement.

**Choix.** ABIB peut porter de petits patchs sur `cosmic-comp`, pour l'animation des fenêtres et rien d'autre : naître de la Barre, y retourner, se déformer un peu quand on les tire.
**Conditions.** Toutes sont obligatoires.
- Seulement au lot G5, et seulement si les essais de G1 montrent que la Barre seule n'y suffit pas.
- Des patchs séparés, dans `patchs/cosmic-comp/`, sur une version figée. Aucune copie du projet dans le dépôt.
- Un réglage coupe l'effet. Une erreur dans l'effet rend l'animation normale. Elle ne ferme jamais la session.
- Chaque nouvelle version de COSMIC s'essaie avec et sans les patchs.
- Si un patch gêne une correction de sécurité, le patch part. La correction reste.
- Les patchs se préparent pour l'équipe de COSMIC. Le fondateur donne son accord avant tout envoi.
- Aucun patch sur Firefox, LibreOffice ou une autre application : leurs thèmes et leurs réglages seulement.
**Raison.** Décision du fondateur, le 28 décembre 2026. Un programme ordinaire ne peut pas déformer une fenêtre qu'il ne dessine pas.
**Écarté.** Un fork complet, qui retarderait chaque correction de sécurité.
**Coût accepté.** Le paquet se reconstruit chez nous, et chaque version de COSMIC demande deux essais.
**On change d'avis si** COSMIC accepte les patchs, ou si une version ne s'essaie pas dans les deux formes.
**Remplace.** Le refus de tout patch dans ADR-003 et ADR-081, pour ce seul usage.

## ADR-084 : une seule lumière, et des fonds en volume

Date : 28 décembre 2026. Statut : décidé par le fondateur.

**Choix.** Les fonds sont calculés à l'avance avec Blender, par un script du dépôt : sept ambiances, quatre moments. La Barre courbe le fond sur ses bords, comme une goutte d'eau. Une seule lumière éclaire le fond, la Barre, les volets et les icônes d'ABIB : sa direction et sa chaleur suivent l'heure.
**Raison.** Demande du fondateur : une vraie matière, reconnaissable sans le logo.
**Trois niveaux, choisis par la machine.** Complet : reflets, courbure et mouvements. Léger : sans reflets mobiles. Simple : formes et aplats éclairés, sans carte graphique. Le niveau simple doit déjà être beau.
**Limites.** Aucune image générée par IA. Aucun calcul de fond en continu : la couleur de la personne se pose une fois, au changement. Une fenêtre derrière la Barre rend une matière pleine. Aucun flou.
**Outil.** Blender (`bpy`, GPL) ne sert qu'à fabriquer les images. Il n'est ni dans l'image livrée, ni dans sa construction : les images et leur script sont dans le dépôt.
**Coût accepté.** Vingt-huit images à peser et à regarder une par une. Deux calculs ne donnent pas des octets identiques d'une version de Blender à l'autre.
**On change d'avis si** BUD-008 ou BUD-010 n'est pas tenu.
**Change.** ADR-016 : la Barre n'est plus opaque sur ses bords, quand seul le fond est derrière. ADR-062 et ADR-082 : l'origine des images.

## ADR-085 : un fond d'écran vivant

Date : 28 décembre 2026. Statut : demandé par le fondateur, sous réserve de l'essai G1.

**Choix.** `abib-fond` remplace `cosmic-bg` et `abib-ciel`. Il lit des couches calculées par Blender : l'image finale, le bain sans le logo, la part de chaque pièce. Au repos, l'écran montre l'image finale. Une pièce se tire, s'écarte un peu du pointeur et des fenêtres qui passent, et le logo se remonte au déverrouillage. Entre clair et sombre, une vague passe.
**Raison.** Demande du fondateur : un fond en volume, que l'on touche. `cosmic-bg` n'affiche que des fichiers.
**Limite de composants.** C11 en admet onze. ABIB en avait neuf, celui-ci est le dixième. `abib-ciel` part.
**Le dessin se fait au processeur**, dans une image partagée avec le compositeur. Même résultat avec et sans carte graphique. Il n'y a d'image nouvelle que si quelque chose a changé, et une seule en attente. Douze secondes après le dernier geste, les couches quittent la mémoire.
**Les heures** restent celles de l'ADR-062, avec un passage de quarante minutes, par pas de cinq.
**Un fond choisi par la personne n'est jamais remplacé.** Le programme s'efface alors devant `cosmic-bg`, qu'il lance.
**L'écran de verrouillage** lit la même image, écrite avec la couleur de la personne dans `~/.local/state/abib/fond`.
**Bibliothèques.** `smithay-client-toolkit` et `cosmic-client-toolkit`, déjà là par la Barre. `image`, déjà là par libcosmic.
**Essai G1, seuils fixés avant la mesure.** Dans la machine virtuelle sans carte graphique : 30 images par seconde au moins, aucun calcul en 10 s de repos, 60 Mio au plus à lui seul au repos.
**Écarté.** Un rendu 3D en continu : énergie, et rien sans carte graphique. Un patch de `cosmic-bg` : l'ADR-083 le réserve au compositeur.
**Coût accepté.** Un programme de plus à tenir, et environ dix mégaoctets d'images.
**On change d'avis si** un seuil de G1 n'est pas tenu : `cosmic-bg` revient, avec les mêmes images fixes.
**Remplace.** ADR-062.

## ADR-086 : Goutte, ce que les essais ont décidé

Date : 28 décembre 2026. Statut : pris par délégation, à relire par le fondateur. Mesures dans [le rapport G1](../../plans/rapport-g1.md).

**Aucun patch sur le compositeur pour l'instant.** La Barre dit au compositeur où est chaque icône. Une fenêtre réduite rentre alors dans la sienne et en ressort, avec l'animation d'origine de COSMIC. L'ADR-083 n'autorise un patch que si la Barre n'y suffit pas : pour ce geste, elle suffit. Restent la naissance d'une fenêtre neuve depuis la Barre et la déformation pendant qu'on la tire. Elles demandent de reconstruire le programme qui tient l'écran et le verrou. Le fondateur tranche en connaissance du coût.
**Tirer une fenêtre dans la Barre n'est pas fait** (GOU-013, GOU-S10). Pendant ce geste, le compositeur garde le pointeur pour lui, et aucun protocole ne laisse la Barre rendre la fenêtre à sa place d'avant. Il faut le même patch. Réduire se fait par le bouton, au clavier et par un clic dans la Barre.
**Lumière garde deux boutons.** GOU-008 nomme Clair, Sombre et Suit l'heure. « Fenêtres sombres » et « Sombres le soir, claires le matin » donnent les trois. La première porte déjà l'échéance « jusqu'à ce soir » (ECH-001), et les anciens exports la nomment : la fondre dans un choix à trois valeurs casserait les deux.
**Mouvement garde l'accessibilité à part.** « Moins de mouvement » reste dans Accessibilité et passe avant tout : c'est Calme. « Mouvement » offre Normal et Vivant, qui ne changent que la hauteur des vagues et l'écart des pièces.
**La Barre se vide derrière le verrou**, seulement quand l'écran de verrouillage a posé sa marque. Elle se remplit quand la marque part, au premier passage du pointeur, ou dès qu'une surface s'ouvre. Elle répond aux gestes même vide.
**La couleur choisie va aussi aux applications de COSMIC, la nuit.** Le jour, leur accent reste l'encre : les couleurs vives ne ressortent pas assez sur un plan clair. Un ton réglé à la main par la personne n'est pas remplacé.
**On change d'avis si** le fondateur demande les fenêtres liquides, ou si GOU-019 montre que deux boutons gênent.

## ADR-087 : le nom de COSMIC ôté des textes

Date : 28 décembre 2026. Statut : demandé par le fondateur : « on doit jamais voir le mot COSMIC », sauf si c'est impossible.

**Choix.** Pendant la construction de l'image, `image/etapes/marque.py` remplace les phrases qui portent ce nom dans les programmes de COSMIC. Chaque phrase garde sa longueur. Aucune instruction n'est touchée, et aucune source n'est copiée.
**Raison.** C'est une marque de System76, et les règles d'ABIB disent déjà de ne pas la montrer. Le nom restait dans « À propos », dans les titres de fenêtre et dans la boutique.
**Écarté.** Reconstruire chaque application avec d'autres textes : une charge à chaque version, contre l'esprit de C5.
**Limites connues.** Le nom reste là où un programme s'en sert comme repère : les deux jeux de couleurs du Terminal, une ligne de commande, le nom des dossiers de réglages. Il reste aussi sur les applications que d'autres publient dans la boutique. Les auteurs et leurs licences restent dans `/usr/share/licenses`.
**Coût accepté.** `rpm -V` signale ces programmes comme modifiés. Le script qui les modifie est public, dans ce dépôt.
**À noter.** La spec des applications dit « COSMIC Store, sans le modifier ». Cette décision l'emporte pour ses seuls textes. Son code reste celui de l'amont.
**On change d'avis si** une version range ses textes autrement : la construction s'arrête alors et le dit.

## ADR-088 : l'écran de verrouillage est rafraîchi quand le clavier ou les couleurs changent

Date : 28 décembre 2026. Statut : adopté par délégation du fondateur.

**Constat.** Dans trois épreuves de suite, la carte du verrou restait claire sur un bureau sombre. Relancée, elle était sombre. Le code de cosmic-greeter 1.12 lit le clavier une seule fois, en naissant. Pourquoi les couleurs ne suivent pas : non trouvé.
**Choix.** Quand un de ces réglages change, `abib-verrou` lance un second cosmic-greeter, attend que logind sache qu'il écoute, puis arrête l'ancien. S'il n'écoute pas en trente secondes, l'ancien reste. Verrouillé, il ne touche à rien avant l'ouverture.
**Raison.** Arrêter puis relancer laisserait un instant sans verrou, où un ordre de verrouiller se perdrait.
**Écarté.** Corriger cosmic-greeter : un fork, contre C5. Le relancer à chaque verrouillage : l'ordre arriverait trop tard.
**Limite connue.** Pendant quelques secondes, les anciennes couleurs peuvent encore paraître. Les deux programmes ensemble prennent plus de mémoire pendant ce relais, non mesurée.
**On change d'avis si** cosmic-greeter suit lui-même ces réglages.

## ADR-089 : trois outils de plus pour les épreuves, jamais dans l'image

Date : 28 décembre 2026. Statut : adopté par délégation du fondateur.

**Choix.** Les épreuves emploient `rclone` (un serveur S3), `swtpm` (une puce imitée) et `wireguard-tools` (un serveur VPN). Ils ne vont que sur la machine jetable du banc. La version de `rclone` est figée par son empreinte. Les deux autres viennent d'Ubuntu.
**Raison.** Un réglage de sécurité qui ne fait rien est pire que pas de réglage. Un faux serveur écrit par nous aurait les mêmes erreurs que notre code. `rclone` a fait voir deux défauts dès sa première épreuve : un accès refusé se disait « abîmé », et un serveur absent faisait attendre un quart d'heure.
**Limite connue.** Une puce imitée ne prouve rien sur une vraie. Un vrai service S3 peut répondre autrement que `rclone`.
**On change d'avis si** un outil déjà présent dans l'image suffit.

## ADR-090 : ce que les écrans disent mieux, et ce qui reste à l'amont

Date : 28 décembre 2026. Statut : adopté par délégation du fondateur.

**Choix.** Le champ de la Recherche prend les lettres de ses résultats, en plus grand. `recherche` : 20 / 28, graisse 500. Quatre réglages rapides se rangent en carré. Les réglages disent « Mode nuit », « Animations », « allumé » et « éteint ». Un disque vide s'annonce comme effacé, car il l'est. « Effacer tous mes documents » porte le contour rouge avant qu'on y touche.
**Raison.** Les lettres étroites du champ juraient avec la liste. « Silence arrêt » se lisait à l'envers.
**Ce qui reste.** Trois textes viennent de l'amont. « Password: », à la connexion et au verrou : la bibliothèque PAM ne traduit que pour un programme qui choisit sa langue, et ni greetd ni cosmic-greeter ne le font. La ligne de systemd sous la phrase du disque (ADR-065). Le mot « items » dans Fichiers. Modifier la bibliothèque des mots de passe pour un mot serait un mauvais échange.
Les pages « Panneau » et « Dock » des réglages de l'amont, sans effet tant que la Barre est là : elles sont choisies quand le programme est construit, et servent encore si la barre de secours la remplace.
**Raison du reste.** Les corrections de texte vont à l'amont, avec l'accord du fondateur avant l'envoi.
**On change d'avis si** l'amont tarde plus d'une version de Fedora.

## ADR-091 : qui parle au nom de la personne

Date : 28 décembre 2026. Statut : adopté par délégation du fondateur.

**Choix.** Lire et effacer les avis de tous, lever une coupure du réseau, faire exécuter une proposition de l'Assistant : seule l'interface d'ABIB le demande. Le service lit l'unité systemd de l'appelant. Une unité « app-… », « dbus-… » ou « run-… » dans `app.slice` est une application : refusée, sauf les Réglages. Dans le doute, refusée aussi.
**Raison.** Ces services vérifiaient le compte, et toutes les applications ont le même. Le nom écrit dans un avis ne prouve rien non plus : il ne permet plus de remplacer l'avis d'un autre.
**Limite dite.** Un programme sorti de tout bac à sable a déjà les droits du compte. Il peut lancer un programme hors de son unité, ou lire les mêmes fichiers. Cette garde arrête une application lancée normalement, pas un programme décidé à tromper. Une application Flatpak, elle, n'atteint pas ces services.
**Coût.** Une commande tapée dans le Terminal est refusée aussi : il est une application.
**On change d'avis si** le bus sait un jour donner l'identité signée d'un programme.

## ADR-092 : la machine sait que l'écran est fermé, et le réseau attend le pare-feu

Date : 29 décembre 2026. Statut : adopté par délégation du fondateur.

**Choix.** `abib-verrou-dit` regarde la marque que cosmic-greeter pose dans la session, et le répète à logind (`LockedHint`). Le réseau attend que firewalld ait posé ses règles, vingt secondes au plus.
**Raison.** L'épreuve en machine virtuelle a vu les deux manques. cosmic-greeter ferme l'écran sans le dire à logind : les prises USB et le cadre d'un enfant n'en savaient rien. firewalld se disait prêt avant ses règles : au démarrage, des paquets partaient à côté d'un VPN strict.
**Limite dite.** Un programme de la personne, hors bac à sable, peut dire à logind que l'écran est ouvert. Cette garde vise un appareil branché par quelqu'un d'autre, pas un programme déjà dans la session. Si le pare-feu ne répond pas en vingt secondes, la machine démarre quand même, et le journal le dit.
**Coût.** Un petit guet par session, qui dort tant que rien ne bouge. Le réseau arrive un peu plus tard au démarrage. Le retard reste à mesurer.
**On change d'avis si** cosmic-greeter le dit lui-même, ou si firewalld prévient systemd quand ses règles sont là.
