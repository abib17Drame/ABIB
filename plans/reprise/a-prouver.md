# Ce qui reste à prouver

## Codé, jamais vu sur le vrai système

Chaque ligne est du code écrit et essayé avec de faux outils, ou pas essayé du tout. La machine virtuelle peut en prouver une grande partie.

| Sujet | Ce qu'il faut voir | Où |
|---|---|---|
| USB | Un clavier branché session verrouillée n'écrit rien, puis marche après l'ouverture. L'épreuve 52496899620 s'est arrêtée avant de le mesurer | `usb.rs` |
| Batterie | Limite de charge, réveil par l'horloge, arrêt à 3 % | `batterie.rs`, `10-abib.conf` d'UPower |
| Écrans | Syntaxe réelle de `cosmic-randr` pour dupliquer et placer | `ecrans.rs` |
| Son | Réglages WirePlumber, casque arraché, casque Bluetooth en appel | `wireplumber.conf.d` |
| Impression | Une vraie imprimante, trouvée par le réseau | `impression.rs` |
| Famille | Flatpak refuse au-dessus de l'âge, l'avis paraît chez l'enfant, trente minutes de plus rouvrent l'écran, une console arrêtée repart | `famille.rs` |
| Comptes | Phrase de disque par personne, session Invité | `comptes.rs`, `abib-invite-fin` |
| VPN strict | Le partage de connexion. Au démarrage, une annonce de groupe IPv6 est sortie vers le réseau local : son genre exact n'est pas vérifié | `connexions.rs` |
| Réseau | DNS chiffré, fenêtre du portail d'hôtel, rejoindre un Wi-Fi | `connexions.rs`, `abib-portail` |
| Clés USB | NTFS et règles udev, éjection sans perte | `cles.rs` |
| Applications | Retrait réel, paquet étranger, fermeture forcée | `applis.rs` |
| Thème | La Barre suit « Fenêtres sombres » sur `cosmic-comp`, même fermée | `affichage.rs` |
| Souris | Le thème ABIB à l'écran de connexion, dans GTK, Qt, Flatpak et XWayland | `abib-session`, `icons/ABIB` |
| Clavier | `Super+Espace` montre le nom du clavier, la carte change avec lui | `clavier.rs`, `carte.rs` |
| Assistant | « Coupe Firefox » coupe vraiment le réseau, un rappel paraît après un redémarrage | `proposition.rs`, `rappels.rs` |
| Journal du bac | Une tentative de réseau du moteur paraît au journal. Une lecture de fichier refusée, elle, n'est pas notée une par une | `epreuve_moteur.sh` |
| Clavier des premiers écrans | Le nom de l'agencement se lit au déverrouillage (Plymouth) et à la connexion (COSMIC l'affiche en haut), même quand la session en emploie un autre | SAI-S2, machine virtuelle |
| Moteur local | `bwrap` présent dans l'image, `Approfondir` avec un vrai moteur, seuil de pression mesuré | `moteur.rs` |
| Service en ligne | Un vrai service en `https`, le choix d'un fichier par le portail, un PDF, la clé après un redémarrage | `enligne.rs`, `trousseau.rs` |
| Épreuve de l'Assistant | 300 cas écrits par des personnes | `essais/assistant` |
| Programmes Windows | Le vrai Wine en Wayland seul, un installateur `.msi`, les raccourcis trouvés, le retrait | `windows.rs` |
| Diagnostic | « Agir » puis « Défaire » sur la vraie machine | `abib-assistant` |
| Secours | Sur une vraie machine. En machine virtuelle : tenu (épreuve 52071801695). La copie, revue depuis, a échoué en 52496899620 au moment de rendre la clé : corrigé, à revoir. Jamais lancé non plus : « démarrer la version précédente » | `epreuve_secours.py` |
| Sauvegarde | Un stockage S3 | `sauvegarde` |
| Affichage | Fenêtre étroite, texte à 200 %, contraste élevé, lecteur d'écran sur chaque page | `abib-widgets` |
| Chiffrement | Une vraie puce. Et l'écran de la phrase dit pourquoi la puce a refusé (CHI-S4) : aujourd'hui il ne le dit pas | `chiffre.rs`, CHI-S4 et CHI-S6 |
| Thunderbolt | Une station d'accueil attend l'ouverture de la session | `usb.rs` |
| Appareil muet | L'avis paraît quand on branche un appareil USB sans pilote, et le compte peut lire le journal du noyau | `materiel.rs`, `82-abib-materiel.rules` |
| Wi-Fi refusé | Le diagnostic distingue la clé fausse du signal trop faible | `services.rs`, `pannes.json` |
| Téléphones | Un Android et un appareil photo paraissent dans Fichiers | `gvfs-mtp`, `gvfs-gphoto2` |
| Santé du disque | Une vérification Btrfs entière, un octet abîmé exprès, le fichier nommé, l'avis chez son propriétaire seulement | `entretien.rs`, STO-S3 |
| Versions | La page des mises à jour avec une vraie version prête | `abib-majd` |
| Essai en échec | Le panneau « L'essai n'a pas pu s'ouvrir » sur une vraie clé, puis la console de texte si même lui ne s'ouvre pas | `abib-porte-cle`, `perte.rs` |
| Applications d'origine | L'avancée, la pause et la reprise pendant un vrai téléchargement, puis un disque plein | `origine.rs`, `54-abib-applications.rules` |
| Boutique | Le temps de la première ouverture, avec et sans internet | COSMIC Store |
| Invité | Une session qui s'ouvre sur un système installé, sans écran noir | `abib-invite-fin` |
| Netteté | Le texte à 125 % et 150 % sur un écran réel | `abib-widgets` |
| Terminal et Fichiers | Le thème d'ABIB après un passage du jour à la nuit, application ouverte | `theme.py`, ADR-079 |
| Permissions | Une vraie application isolée qui propose des choix avec sa question | `accord.rs` |

## Déjà prouvé

Le 29 décembre 2026, en machine virtuelle, sur des versions un peu plus anciennes que la dernière :

- Puce imitée (52496899620) : elle se relie, le code seul ouvre le disque, elle refuse quand Secure Boot change et la phrase ouvre alors. La phrase se change, l'effacement ne laisse aucune clé.
- VPN strict (52496899620) : rien ne sort à côté, tunnel ouvert, serveur tombé, tunnel fermé, ni après un redémarrage.
- Famille (52496899620) : la limite tient malgré l'horloge reculée et le programme relancé, le document reste ouvert, les règles se retirent.
- Verrou (52502829897) : la machine sait que l'écran est fermé, aucune lettre n'arrive au bureau quand son programme tombe, et il revient.
- Mises à jour (52502829715) : signature absente ou étrangère refusée, version cassée essayée trois fois puis retour seul, comptes et mots de passe gardés à jour.
- Capture d'écran sans l'avis affiché (52502829897).

Avant :

- Image construite, démarrée, mise à jour et revenue en arrière, en machine virtuelle.
- Coupures de courant virtuelles : épreuve 51927860555.
- Témoin sur le vrai noyau, import d'un ancien disque, sauvegarde avec le vrai restic : à chaque poussée, dans `controler`.
- L'ISO démarre et montre l'installateur.
- Vus au clavier, avec de faux outils : énergie, bourrage papier et reprise à la page 4, trois pages numérisées en un PDF, plusieurs écrans et retour après 15 s, volumes, comptes, famille.

## État de chaque exigence

Relevé du 26 décembre 2026, d'après les identifiants cités dans le code.

- **Tracée** : le code ou un essai cite l'identifiant. Ce n'est pas une preuve de conformité.
- **Tâche** : à coder, présente dans [les tâches](taches.md).
- **À confirmer** : aucun code ne la cite. Elle est peut-être tenue par COSMIC, par l'image ou par la conception. Lis l'exigence, vérifie, puis cite-la dans le code ou crée une tâche.

| Spec | Tracées | Tâche | À confirmer |
|---|---|---|---|
| [materiel](../../specs/00-produit/materiel.md) | 0 |  | MAT-001, 002, 003 |
| [code](../../specs/01-architecture/code.md) | 5 |  | COD-002, 007, 008 |
| [contrats](../../specs/01-architecture/contrats.md) | 4 |  | CTR-001, 002, 004 |
| [image](../../specs/01-architecture/image.md) | 6 |  | IMG-003, 007, 008 |
| [session](../../specs/01-architecture/session.md) | 3 | SES-003, 005, 007 | SES-004 |
| [stockage](../../specs/01-architecture/stockage.md) | 5 | STO-004 | STO-003, 006, 007 |
| [systeme](../../specs/01-architecture/systeme.md) | 2 |  | ARC-001, 002, 003, 005 |
| [demarrage-chiffrement](../../specs/02-securite/demarrage-chiffrement.md) | 5 | CHI-007, 008, 009, 010 | CHI-001 |
| [isolation](../../specs/02-securite/isolation.md) | 2 | ISO-008, 009 | ISO-001, 003, 004, 005, 006, 007 |
| [menaces](../../specs/02-securite/menaces.md) | 1 | MEN-002 | MEN-001, 004, 005 |
| [publication](../../specs/02-securite/publication.md) | 1 | PUB-003, 004, 009, 011, 012 | PUB-001, 002, 005, 007, 008, 010 |
| [vie-privee](../../specs/02-securite/vie-privee.md) | 2 |  | VIE-001, 002, 004, 006 |
| [vulnerabilites](../../specs/02-securite/vulnerabilites.md) | 0 | VUL-002 | VUL-001, 003, 004, 005 |
| [anti-generique](../../specs/03-design/anti-generique.md) | 0 |  | ANT-001, 002, 003 |
| [composants](../../specs/03-design/composants.md) | 2 |  | CMO-001, 003 |
| [ecrans-reference](../../specs/03-design/ecrans-reference.md) | 1 |  | VUE-001, 003 |
| [ecriture](../../specs/03-design/ecriture.md) | 5 |  | ECR-001, 005, 007, 008 |
| [icones](../../specs/03-design/icones.md) | 0 |  | ICO-001, 002, 003, 004, 005, 006 |
| [identite](../../specs/03-design/identite.md) | 0 |  | IDE-001, 002, 003, 004, 005 |
| [interaction](../../specs/03-design/interaction.md) | 0 |  | INT-001, 002, 003, 004, 005, 006 |
| [jetons](../../specs/03-design/jetons.md) | 4 |  | JET-004 |
| [langues](../../specs/03-design/langues.md) | 1 |  | LNG-001, 002, 003, 004, 005, 006, 008 |
| [mouvement-son](../../specs/03-design/mouvement-son.md) | 5 |  | MOU-002, 005, 006, 008, 009, 010, 012, SON-001, 002, 003 |
| [accueil](../../specs/04-fonctions/accueil.md) | 4 | ACC-006 | ACC-002, 005 |
| [applications](../../specs/04-fonctions/applications.md) | 4 | APP-005, 007 | APP-001, 002, 009 |
| [assistant](../../specs/04-fonctions/assistant.md) | 0 | ASS-001, 002, 003, 004, 005, 006, 007, 008, 009, 010, 011, 012 |  |
| [avis](../../specs/04-fonctions/avis.md) | 6 |  | AVI-002, 007 |
| [bureau](../../specs/04-fonctions/bureau.md) | 2 | BUR-009 | BUR-001, 002, 003, 004, 005, 007, 008 |
| [compatibilite](../../specs/04-fonctions/compatibilite.md) | 0 | CMP-001, 002, 003, 004, 005 |  |
| [comptes](../../specs/04-fonctions/comptes.md) | 8 |  | CPT-003, 004, 005, 009, 011 |
| [diagnostic](../../specs/04-fonctions/diagnostic.md) | 7 |  | DIA-005 |
| [echeances](../../specs/04-fonctions/echeances.md) | 6 |  | ECH-002, 005 |
| [ecrans](../../specs/04-fonctions/ecrans.md) | 5 | AFF-006, 007, 009 | AFF-005, 010 |
| [energie](../../specs/04-fonctions/energie.md) | 8 | ENE-008 | ENE-001, 003 |
| [famille](../../specs/04-fonctions/famille.md) | 6 |  | FAM-007 |
| [fichiers](../../specs/04-fonctions/fichiers.md) | 5 | FIC-001, 002, 010, 011 | FIC-003, 004, 012 |
| [fil](../../specs/04-fonctions/fil.md) | 8 |  | FIL-005, 008, 009 |
| [impression](../../specs/04-fonctions/impression.md) | 5 | IMP-002, 006 | IMP-001, 004, 009 |
| [installation](../../specs/04-fonctions/installation.md) | 7 |  | INS-002, 006, 007, 010 |
| [migration](../../specs/04-fonctions/migration.md) | 6 | MIG-003 |  |
| [mises-a-jour](../../specs/04-fonctions/mises-a-jour.md) | 7 | MAJ-012 | MAJ-006, 014, 007, 008, 009, 013 |
| [peripheriques](../../specs/04-fonctions/peripheriques.md) | 1 | PER-001, 002, 005, 006, 008 | PER-004, 007, 009, 010 |
| [recherche](../../specs/04-fonctions/recherche.md) | 7 | REC-002 | REC-009 |
| [reglages](../../specs/04-fonctions/reglages.md) | 4 |  | REG-002, 003, 005, 006, 009 |
| [reseau](../../specs/04-fonctions/reseau.md) | 10 | RES-005 | RES-001 |
| [saisie](../../specs/04-fonctions/saisie.md) | 0 | SAI-001, 002, 003, 004, 005, 006, 007, 008, 009, 010 |  |
| [sauvegarde](../../specs/04-fonctions/sauvegarde.md) | 9 |  |  |
| [secours](../../specs/04-fonctions/secours.md) | 9 |  |  |
| [son-capture](../../specs/04-fonctions/son-capture.md) | 5 | AUD-007, 008, 009, 010 | AUD-002, 011, 012 |
| [temoin](../../specs/04-fonctions/temoin.md) | 10 |  | TEM-001 |
| [budgets](../../specs/05-qualite/budgets.md) | 0 |  | BUD-020, 021 |
| [tests](../../specs/05-qualite/tests.md) | 3 | TST-006 | TST-004, 005, 007, 008 |
| [versions](../../specs/05-qualite/versions.md) | 0 |  | VER-001, 002, 003, 004 |
| [licences-droit](../../specs/06-projet/licences-droit.md) | 1 |  | LIC-002, 003, 004 |
| Installateur, disque mourant | Un disque dont SMART annonce la panne est nommé, refusé d'office, permis à qui insiste | Vrai disque usé |
| Installateur, taille des fichiers Windows | La taille montrée est celle que Windows affiche, à quelques Mo près. Le format n'a été lu que sur une image fabriquée par le test | Vrai disque Windows |
| Micrologiciels et chargeur | La page liste les mises à jour et le chargeur attend le certificat de 2023 | Vrai ordinateur |
| Icônes d'ABIB dans Fichiers, Terminal et Applications | Les boutons des fenêtres portent nos dessins, en clair et en sombre. Les dossiers et les types de fichiers gardent ceux de COSMIC | Épreuve `bureau` |
| Question du portail | Firefox demande la caméra : la question d'ABIB s'affiche par-dessus tout, au lecteur d'écran aussi. « Oublier mes réponses » la fait revenir | Épreuve `bureau`, avec un Flatpak qui demande la caméra |
| Mémoire de 60 pages (MIG-S3) | Le même `.docx` garde ses pages et ses coupures dans Word et dans LibreOffice | Un ordinateur avec le vrai Word |
| Essai depuis la clé (INS-007) | Un disque interne ext4, Btrfs ou NTFS s'ouvre en lecture seule, son journal n'est pas rejoué, et son empreinte ne change pas | Machine virtuelle avec un second disque |
| Installation coupée (INS-006) | Débranchée en pleine copie, la machine redémarre sur la clé et l'installateur nomme le disque inachevé | Machine virtuelle, puis vrai ordinateur |
| « Essayer ABIB » sur une clé lente (SES-003) | Le bureau s'affiche sans toucher à rien, en moins de 15 s. Cause trouvée du gris vu aux épreuves 35, 37 et 39 : l'écran de l'installateur ne se fermait qu'à la prochaine touche. `abib-montrer` le ferme lui-même ; la lenteur n'y était pour rien | Épreuve installation 40, puis vraie clé USB 2 |
| Touche Super au tout début | Pressée dans les trois secondes avant la Barre, elle est perdue | Vraie clé USB 2 |
| Clé abîmée (INS-008) | Un octet changé sur la clé : l'écran s'arrête avant le choix du disque | Machine virtuelle |
| Mémoire soudée (eMMC) | Elle est rangée avec les disques internes, une carte SD avec les externes | Petit portable |
| Miniatures (I1) | Fichiers prend nos miniatures et les unités surveillent les dossiers. Limite connue : Fichiers décode lui-même une image de moins de 1 Mo sur une clé | Session réelle |
| Avis de sécurité (I4) | `vulnerabilites.yml` lit les avis de Fedora 45 et l'image de base, l'inventaire porte l'époque des paquets | GitHub Actions |
| Versions signées (I3) | bootc accepte la politique écrite, refuse après une rotation, SELinux laisse `abib-majd` l'écrire, `ostree admin undeploy 0` retire une version échangée | Machine virtuelle, registre d'essai |
| Liste de confiance (I3) | Le téléchargement depuis l'adresse prévue. Aucune clé racine n'existe encore | Après la première publication |
| Application par défaut (G5) | Identifiants Flathub, comportement dans Fichiers, liens vers la boutique | Session réelle |
| Copie vérifiée (G1) | Clé retirée en pleine copie, menu dans Fichiers | Vraie clé USB |
| Import des navigateurs (G6) | L'import de Firefox s'ouvre, les menus des anciens navigateurs sont bien nommés | Session réelle |
| Aperçu d'impression (G7) | Papier, marges, pilote USB ancien, bouton « Préparer cette imprimante » | Vraie imprimante |
| Accueil en situation (G8) | La phrase « des données partent » | Vrai Témoin |
| Casque Bluetooth (F2) | Vraie radio, expiration à 3 minutes, casque qui se reconnecte | Machine réelle |
| Mémoire de la Barre (BUR-009) | 60 Mio ou moins, et l'origine des 49 Mio en propre | Épreuve `bureau` |
| Partage d'écran | Firefox en appel, « Arrêter » coupe en moins de 500 ms. Avec deux partages, aucun ne continue | Machine virtuelle |
| Secrets masqués (AUD-010) | Le QR et le mot de passe du Wi-Fi absents d'une capture | Vraie machine avec Wi-Fi |
| Captures et films | La Barre revient au bord pendant un film, un écran tourné donne une image droite, le film arrêté se lit | Machine virtuelle |
| Clavier à l'écran (SAI-008) | Il apparaît au toucher et le français s'écrit | Tablette |
| Japonais et chinois (SAI-007) | La saisie marche dans un Flatpak et en dehors | Machine virtuelle |
| Historique des copies (SAI-010) | KeePassXC et Bitwarden n'y entrent pas, il est vide après la veille et le verrou | Machine virtuelle |
| Session Invité | Les hachures dans la vraie session prêtée, jour et nuit | Machine virtuelle |
| Reprise après le retrait de la clé qui porte l'original | L'écran demande de la rebrancher, puis la copie repart où elle en était | Vraie clé |
| Accents de `fr(oss)` et `us(altgr-intl)` avec le japonais allumé | Les accents directs restent les mêmes | Machine installée |
| Arrêt d'un partage dans Firefox | L'image distante se fige en moins de 500 ms, même quand une autre demande de partage attend | Machine installée avec réseau |
| Chaîne complète des mises à jour signées | Le gardien écrit sa politique avec des clés d'essai, un vrai bootc prend la bonne version, refuse la clé retirée, SELinux allumé | Machine virtuelle |
| Retrait d'une version échangée | `ostree admin undeploy 0` ôte bien la version posée, même quand un retour à la précédente est déjà choisi | Machine virtuelle |
| Poids du Fil sur un vrai Btrfs | Le poids affiché suit `btrfs filesystem du`, et des photos plus grosses que la part ne chassent aucun point | Machine installée |
| Ancien disque Linux mal arrêté | ext4, XFS et Btrfs s'ouvrent, et l'empreinte du disque entier ne change pas | Machine virtuelle |
| Reprendre une installation à côté de Windows, coupée | La reprise est proposée, Windows démarre encore, ABIB aussi | Machine avec Windows, ou machine virtuelle |
| Mémoire de la Barre avec une vraie puce graphique (BUR-009) | `MemoryCurrent` sous 60 Mio, et le moteur choisi | Machine réelle |
| Mémoire saturée (SES-S4) | Sous 5,5 Go de charge, `oomctl` montre qu'une application de derrière part d'abord, la Barre et la sauvegarde restent, la Recherche répond en 300 ms | Machine Plancher |
| Éteindre avec un document ouvert (SES-007) | La fenêtre est nommée, un dialogue qui s'ouvre ne déplace pas le choix, la Barre relancée ne croit pas l'écran vide | `fin.rs`, vraie session |
| Écran de la phrase du disque | Le thème ABIB, le nom du clavier, le verrou des majuscules, puis le retour au texte si le thème est abîmé | Photo de l'essai d'installation |
| Saisie en clair au démarrage (CHI-006) | Plymouth ne sait pas la faire : à demander à l'amont, ou au fondateur de revoir l'exigence | Amont de Plymouth |
| Barre en grand texte et contraste élevé (A11-004, A11-005) | Changer les deux dans les Réglages : la Barre suit aussitôt, les fenêtres maximisées lui laissent sa place. Vu dans l'atelier seulement | `barre.rs`, `catalogue.rs` |
| Annonces de la Barre au lecteur d'écran (A11-002) | Orca lit un avis, un film en cours et la croix quand une autre fenêtre a le clavier | `acces.rs` |
| Question du portail pendant une frappe (INT-S3) | Aucune lettre perdue, puis `Tab` et `Entrée` répondent après un silence | `silence.rs` |
| Réinstallation coupée après la pose (SEC-S4, C1) | Couper pendant « garder-apres », démarrer, recommencer : les comptes et le système actuel restent | `secours/mod.rs` |
| Installation à côté d'un vrai Ubuntu et d'un vrai Fedora (INS-009). Avec un faux voisin chiffré, l'essai 24 l'a prouvé en machine virtuelle | Les deux démarrent encore après l'installation ou le refus | `installation.rs`, `kickstart.rs` |
| Réinstallation avec un second disque chiffré par la même phrase (ADR-069) | Le second disque reste fermé ou intact | `image/cle/blivet.sh` |
| Lettre tapée juste après Super (REC-001) | Essai 52049624189 : 2 lettres absentes sur 200, 120 ms après l'appui. Cause non prouvée. Essai 52055907633 : 0 sur 200, et lancer l'ordre y prend parfois 33 ms. À mesurer sur la machine de référence. L'épreuve dit maintenant où part une lettre manquante | `clavier.rs`, `epreuve_bureau.py` |
| Accès réduits (ISO-003, ISO-S2) | LibreOffice, Loupe, Papers et Thunderbird s'ouvrent, enregistrent et impriment avec leurs accès réduits. Firefox accepte une clé de sécurité | Session réelle |
| Deux sessions qui ne s'ouvrent pas (MAJ-S6) | Après une vraie mise à jour cassée, l'écran de connexion propose la version d'avant | Machine réelle, ou version cassée exprès |
| Machine trop faible (MAT-001, MAT-002) | L'installateur dit ce qui manque et n'écrit rien | Vieil ordinateur |
| Pays et fuseau (LNG-S1) | Un tableur neuf en F CFA sans décimale, un Flatpak dans la bonne langue. Le papier A4 est prouvé avec LibreOffice 24.2 | Session réelle |
| Barre remplacée par celle de COSMIC (SES-S1, ARC-S3) | La barre de secours, la recherche et l'avis se lisent bien | Photos de l'essai du bureau |
| Session figée, puis bouton d'alimentation (MAJ-S6, ADR-070) | Deux fois de suite, puis l'écran de connexion propose la version d'avant. Le menu reprend sa hâte après le retour | Machine réelle, ou version cassée exprès |
| Capot fermé puis ouvert (CPT-S3) | La première image est le verrou | Ordinateur portable |
| Correctif isolé (IMG-S2) | `corriger.yml` avec un vrai avis de Fedora, puis l'épreuve `image` | GitHub Actions |
| Copies suivies sans programme extérieur (TEM-004) | Copier du texte, une image, puis un mot de passe : l'historique montre les deux premiers seulement | Épreuve `bureau`, puis à la main dans la machine virtuelle |
| Copies fermées pendant le verrou (TEM-004) | Verrouiller, déverrouiller : l'historique se rouvre seul | Machine virtuelle |
| Fermer une application depuis l'aide (DIA-004) | Un document non enregistré : elle demande, et rien n'est perdu | Machine virtuelle |
| VPN strict appliqué (RES-S4) | `firewall-cmd --info-policy=abib-strict` rend les mêmes règles avec et sans `--permanent`, dans le même texte | Machine virtuelle, avec un vrai VPN |
| Application de tous changée pendant sa mise à jour (APP-003) | L'accès de plus est coupé, et il attend un oui | Dépôt Flatpak d'essai |
| Fenêtre des Réglages tuée pendant un essai d'écran (REG-004, AFF-004) | Ouverte depuis la Barre, puis `kill -9` : l'ancien affichage revient en moins de 15 s | Machine virtuelle |
| Réseau revenu après une longue attente (ISO-001) | Les applications d'origine reprennent tout de suite, sauf si une pause a été demandée | Machine virtuelle installée sans réseau |
| Bureau d'essai qui tombe en route (INS-007) | L'écran dit « L'essai s'est arrêté », pas qu'il n'a pas pu s'ouvrir | Clé en machine virtuelle |
| Décodeurs ajoutés à la première connexion (ADR-080) | Installée sans réseau, puis reliée : `flatpak list` montre `codecs-extra` et `openh264`, et `/var/lib/abib/applications-a-completer` a disparu | Machine virtuelle installée sans réseau |
| Fond personnel choisi avant le fond vivant (GOU-018) | Sur un compte d'une ancienne version, la photo de la personne reste après la mise à jour | Machine virtuelle mise à jour |
| Première application installée pour une seule personne (BUR-001) | La Barre ne suit que les dossiers Flatpak présents à son départ : celle-ci n'y entre qu'à la session suivante | Machine virtuelle |
| Deux écrans et une pièce posée (GOU-027) | Chaque écran garde son fond, le verrou montre une image sur les deux | Machine réelle à deux écrans |
| Firefox retiré avant la première connexion (APP) | Il ne revient pas quand internet arrive | Machine virtuelle installée sans réseau |
| Lettres tapées juste après Super, machine très chargée (GOU-006) | Deux calculs par cœur : 4 lettres sur 60 sont parties dans la fenêtre d'avant dans l'épreuve 52355084067, 0 dans la précédente. Cause non trouvée | Épreuve `bureau`, ligne « machine occupée » |
| Relais du verrou (ADR-088) | Changer la disposition du clavier, attendre 15 s, verrouiller : la nouvelle disposition ouvre. Mesurer la mémoire des deux programmes pendant le relais | Machine virtuelle |
| Captures en 1920 × 1080 et en anglais (C7) | Les épreuves ne photographient qu'en 1366 × 768 et en français | Épreuve `bureau` |

Total : 207 tracées, 72 en tâche, 164 à confirmer.
