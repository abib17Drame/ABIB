# Les tâches, dans l'ordre

Coche une tâche dans le commit qui la termine. Une tâche finie a son code, ses essais, ses textes dans les deux langues, et un écran regardé. Les indications « à vérifier » sont des pistes, pas des faits.

## A. Finir l'ISO

- [x] **A0. BLOQUANT : confirmer que le premier compte se crée sur l'image réelle.** Cause trouvée dans l'épreuve [51952138135](https://github.com/abib17Drame/ABIB/actions/runs/51952138135) : SELinux refusait à l'écran d'accueil (`xdm_t`) d'écrire sur `/run/abib-accueil.sock`.
  - Corrigé par `image/racine/usr/share/selinux/abib/abib.cil`, chargé par `image/etapes/selinux.sh`. La règle compile avec la politique d'Ubuntu. Reste à la voir marcher sur Fedora.
  - Vu marcher sur Fedora dans l'épreuve [51980209508](https://github.com/abib17Drame/ABIB/actions/runs/51980209508) : compte créé, session ouverte, 200 ouvertures de la Recherche sans une frappe perdue.
  - Lis la dernière épreuve `bureau` avec `outils/atelier/suivre.sh`. Si un autre refus paraît, ajoute une permission nommée au même fichier, jamais un mode permissif (MEN-004).
- [x] **A1. Installation complète.** Vue réussir dans l'épreuve [52021880460](https://github.com/abib17Drame/ABIB/actions/runs/52021880460) : copie sans réseau en 193 s, phrase tapée, accueil à l'écran. Il manquait `xconfig --startxonboot`.
  - Réussie : l'ISO se télécharge en bas de la page, sous le nom `abib-iso-essai`. Donne le lien au fondateur et rappelle que l'image n'est pas signée.
  - Ratée : le robot lit l'écran et arrive jusqu'à Anaconda. L'essai 7 s'est arrêté là, car `--liveinst` faisait ignorer nos ordres (ADR-047). L'essai 8 est lancé avec la correction. Trouve la cause suivante, corrige, change la dernière ligne de `essais/lancements/installation.txt`.
- [x] **A2. Le Secours.** Vu réussir en entier dans l'épreuve [52071801695](https://github.com/abib17Drame/ABIB/actions/runs/52071801695) : refus sans la phrase, copie, disque intact, ouverture depuis le menu, démarrage réparé avec Windows gardé, réinstallation avec les mêmes documents et les mêmes comptes, puis tout effacer (ADR-068, ADR-069).
- [x] **A3. Installateur, restes.** Santé du disque par SMART avant d'écrire, taille exacte des fichiers NTFS, écrans qui suivent l'affichage de la clé de récupération (INS).
- [x] **A4. Refaire `image` et `bureau`** (vues réussir : [52019084689](https://github.com/abib17Drame/ABIB/actions/runs/52019084689), [52023699865](https://github.com/abib17Drame/ABIB/actions/runs/52023699865)) avec tout ce qui a été ajouté : batterie, USB, impression, son, écrans, famille.

## B. L'Assistant (ASS, lot 5)

Conception décidée, rien n'est écrit. Spec : [assistant](../../specs/04-fonctions/assistant.md). Le service `abib-assistant` existe déjà pour le diagnostic.

- [x] **B1. Niveau 0, sans modèle.** Nouveau fichier `composants/abib-assistant/src/demande.rs`.
  - Un type fermé `Demande`, avec `serde(deny_unknown_fields)` : `regler`, `ouvrir`, `chercher`, `diagnostiquer`, `restaurer`, `couper`, `rappeler`. Rien d'autre n'existe.
  - `comprendre(texte, applications, moment)` : plier le texte (`domaine::plier`), extraire la fin (« jusqu'à 18 h », « pendant 2 heures », « dans 10 minutes », « until 6 pm », « demain à 9 h »), puis le verbe et l'objet. La fin prend la forme du contrat Échéances : `duree:3600`, `heure:18:00`, `session`.
  - « Baisse la lumière » vaut 20 points de moins. Les réglages sont ceux de `abib_machine::Reglage`.
  - Refuser plutôt que deviner (ASS-007) : une négation (« ne baisse pas »), deux verbes, une application inconnue. Attention, « ne me dérange pas » et « je ne trouve plus » sont de vraies demandes.
  - Un validateur séparé contrôle bornes, application existante et droits.
  - Deux méthodes D-Bus : `Comprendre(texte)` rend un numéro, l'effet exact en toutes lettres et « s'annule » ou non. `Faire(numero)` agit. L'interface ne transmet jamais la demande elle-même : elle ne peut donc rien injecter.
  - Effets : `Echeance1.Appliquer` pour un réglage, `Temoin1.Couper(cle, secondes)` pour le réseau. Le Fil n'accepte pas de point venu d'un autre service : ajouter la méthode, ou écrire dans un ADR pourquoi non.
  - Rappels : une liste gardée par `abib-echeance` (`rappels.json`), qui survit au redémarrage. Prévoir la méthode au contrat.
- [x] **B2. Dans la Recherche.** Une nouvelle sorte de résultat dans `trouve.rs`, près du champ : « Couper le réseau de Firefox jusqu'à 18:00 », avec « s'annule » à droite. Entrée confirme, Échap écarte, continuer à taper corrige. Un geste chacun (ASS-012). L'appel est asynchrone et ne retarde aucune lettre (REC-002).
- [x] **B3. Niveau 1, le moteur isolé.** Aucun modèle n'est livré tant que l'épreuve de la spec n'est pas passée. On écrit le bac et le contrat :
  - Un moteur `/usr/libexec/abib-moteur`, qui lit la demande sur son entrée et répond sur sa sortie, selon une grammaire produite depuis `Demande`.
  - Lancé par `systemd-run --user` avec réseau privé, racine vide, seuls `/usr` et les poids montés en lecture, sans D-Bus, mémoire bornée. Une exécution par demande : rien ne reste en mémoire (ASS-001). L'arrêter si `/proc/pressure/memory` monte.
  - Tout texte de `chercher` et `rappeler` doit être fait de mots présents dans la phrase de la personne, sinon rejet (ASS-003).
  - Une fiche JSON par modèle : origine, licence, taille, empreinte, mémoire, langues, échecs (ASS-011). Sous 8 Go, ne pas proposer.
  - Essai ASS-S2 : un faux moteur hostile qui tente réseau, fichiers et D-Bus.
- [x] **B4. Niveau 2, un service choisi.** Hors de `abib-assistant`, qui reste sans réseau. Une page dans la rubrique Assistant des Réglages : adresse, modèle, clé rangée dans le trousseau. Montrer le texte exact et le domaine avant l'envoi. Un document part dans une requête sans historique, et sa réponse n'est que du texte, marqué « généré ». Aucun chemin de cette réponse vers une demande (ASS-005).
- [x] **B5. Le retirer** (ASS-008) : modèles, historique, clé et propositions disparaissent, le diagnostic reste.
- [x] **B6. Les 300 cas d'épreuve** doivent être rédigés par des humains. Prépare le fichier et le programme qui note, pas les cas.

## C. Applications Windows (CMP, lot 5)

- [x] **C1.** Ouvrir un `.exe` ou un `.msi` ne lance rien. `composants/abib-reglages` a déjà un écran `etranger` pour les paquets étrangers : l'étendre. Dire ce que c'est, l'équivalent libre, la version Linux, sinon l'essai avec Bottles en Flatpak.
- [x] **C2.** Un environnement par programme, sans dossier personnel, sauf dossier choisi. `Z:\` ne montre rien d'autre (CMP-S2).
- [x] **C3.** Une base datée en données dans le dépôt. Sans essai connu : « non testé ». Dire que Wine ne protège pas. Annoncer Office récent et les jeux à anti-triche comme non fonctionnels.

## D. Claviers et saisie (SAI)

- [x] **D1. La carte du clavier** (`Super+?`, `Super+,`). Lire l'agencement actif par xkbcommon, le dessiner, changer quand on tient `AltGr`, montrer comment faire `É Ç Œ « » €`. Raccourcis : `image/etapes/raccourcis.ron`.
- [x] **D2.** `Super+Espace` affiche le nom de l'agencement. Le raccourci figure déjà dans la liste : vérifier ce qu'il fait.
- [x] **D3.** L'écran de connexion nomme l'agencement employé (SAI-005). Limiter la phrase du disque aux signes saisissables au démarrage.
- [ ] **D4.** Clavier à l'écran au toucher d'un champ, accents par appui long (SAI-008). Regarder d'abord ce que l'amont offre. Fait : le clavier de COSMIC au toucher (ADR-052). Reste : il n'offre aucun accent par appui long. Son code, relu le 27 décembre 2026, n'envoie que les touches de l'agencement actif, et n'a ni réglage ni greffon pour cela. Il faut le demander à COSMIC : voir « Attend une personne ».
- [x] **D5.** Fcitx dans les Flatpak (SAI-007). Historique du presse-papiers, éteint d'origine (SAI-010).

## E. Captures (AUD-007 à AUD-010)

- [x] **E1.** `Impr` : écran, fenêtre, zone, au clavier. Vers Images et le presse-papiers. Sans la Barre ni les avis.
- [x] **E2.** La vidéo, avec un signe visible et un arrêt depuis la Barre.
- [x] **E3.** Un partage d'écran en cours s'arrête depuis la Barre. Elle sait déjà qu'il existe (`captures.rs`).
- [x] **E4.** Le QR du Wi-Fi, les mots de passe et les avis ne paraissent pas dans une capture.

## F. Périphériques (PER)

- [x] **F1.** Un appareil sans pilote ou sans micrologiciel est nommé : modèle exact, raison, ce qui existe (PER-S1). Lire le journal du noyau et `hwdata`.
- [x] **F2.** Bluetooth : code à comparer, visibilité de 3 min.
- [x] **F3.** Téléphones : fichiers Android et photos d'iPhone après accord. `gvfs` et `mtp` sont à contrôler dans `image/paquets.txt`.
- [x] **F4.** Thunderbolt bloqué quand la session est verrouillée, comme l'USB (`usb.rs`).
- [x] **F5.** Une page d'aide dit la limite de `noexec` (PER-005).

## G. Le quotidien, restes

- [x] **G1. Fichiers.** Copie vérifiée et reprise, conflit de nom avec les deux aperçus, noms refusés par exFAT, partage local fermé d'origine (FIC-001, 002, 010, 011).
- [x] **G2. Écrans.** Lumière chaude le soir avec échéance (AFF-007), mention du flou X11 (AFF-006), nouvelle détection si aucun écran ne répond (AFF-009, SES-003).
- [x] **G3. Réseau.** Compléter le diagnostic (RES-005).
- [x] **G4. Énergie.** Consommation par application, annoncée comme estimation (ENE-008).
- [x] **G5. Applications.** Ouvrir un fichier sans application propose trois choix libres (APP-007). Aucun changement d'application par défaut par une mise à jour (APP-005).
- [x] **G6. Migration.** Conduire vers l'import des navigateurs, sans déchiffrer de mot de passe (MIG-003).
- [x] **G7. Impression.** Aperçu recto verso (IMP-006). Imprimantes à application (IMP-002).
- [x] **G8. Accueil.** Chaque explication en situation une fois au plus, coupée en bloc (ACC-006).
- [x] **G9. Session.** Priorités sous manque de mémoire (SES-005). À la fermeture, nommer l'application qui bloque (SES-007).
- [x] **G10. Entretien.** Vérification Btrfs chaque mois, sur secteur, fichier nommé (STO-004). Rien n'existe encore.
- [x] **G11. Micrologiciels.** `fwupd` est dans l'image. Il manque la page, le secteur et les 30 % exigés (MAJ-012), et le certificat de 2023 (CHI-008).
- [x] **G12. Chiffrement.** Changer la phrase (CHI-009), TPM2 avec code (CHI-007), effacement avant revente (CHI-010).

## H. La Barre

- [x] **H1. Mémoire : 54 Mio mesurés, 60 visés** (BUR-009, épreuve [52023699865](https://github.com/abib17Drame/ABIB/actions/runs/52023699865)). Le noyau nomme la carte virtuelle `virtio-pci` : la Barre croyait avoir une vraie puce et chargeait un moteur 3D. Avec une vraie puce, la mesure reste à faire.
- [x] **H2.** Hachures de la session Invité. Entrées « prêter », « éjecter » et « VPN » dans la Recherche.
- [x] **H3.** Passer les textes de `textes.rs` en Fluent.
- [x] **H4.** Nos icônes dans les fenêtres COSMIC réutilisées. C'est promis au fondateur.
- [x] **H5.** `ecran.rs` montre le premier écran : préférer l'écran interne.

## I. Sécurité et publication

- [x] **I1.** Miniatures et aperçus dans un bac sans réseau (MEN-002).
- [x] **I2.** Portail : aucune réponse avant 500 ms (ISO-008), reste de l'écran assombri (ISO-009).
- [x] **I3.** Liste de confiance et état des versions, signés et datés (PUB-004, 011, 012). Avec des clés d'essai seulement.
- [x] **I4.** Contrôle des dépendances et vulnérabilités à chaque construction (PUB-009, VUL-002).

## J. Écrits

- [x] **J1.** `plans/rapport-f1.md`, mise à jour de `rapport-f2.md`, ADR des listes de mots et du ciel.
- [x] **J2.** Relecture par une IA au contexte vierge, spec par spec. Faite le 27 décembre 2026 : fonctions, sécurité, design, architecture, qualité. Chaque écart bloquant est corrigé, avec un essai quand il ne demande pas un vrai écran. Ce qui demande un vrai écran est dans `a-prouver.md`.

## Attend une personne

- Les accents par appui long du clavier à l'écran (SAI-008, D4) : une demande à déposer chez COSMIC, au nom du projet. L'autre voie serait d'écrire notre propre clavier, que l'ADR-052 écarte.
- La saisie en clair de la phrase du disque (CHI-006) : Plymouth ne sait pas la faire (ADR-065).
- Une vraie carte graphique, un vrai ordinateur, des coupures de courant réelles (TST-006).
- L'avis d'une personne aveugle ou malvoyante, d'une personne à l'aise en anglais.
- Sept sons dessinés par un artiste. Relecture des listes de mots.
- Marque « ABIB », nom de domaine, protection de `main`.
- Les clés de publication, sur support matériel, chez deux personnes (PUB-003).
- Le signalement privé des failles, à activer dans les réglages du dépôt : Settings, Security, « Private vulnerability reporting ». Sans lui, le lien de `SECURITY.md` ne marche que pour le fondateur (VUL-001).
- Avant le 27 janvier 2027 : relire RUSTSEC-2026-0724. Si `accesskit_unix` accepte `zbus` 6.9, monter de version et retirer l'exception de `deny.toml` (ADR-074).
- Audit extérieur de `abib-temoind` et `abib-majd`.
