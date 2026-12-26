# Les tâches, dans l'ordre

Coche une tâche dans le commit qui la termine. Une tâche finie a son code, ses essais, ses textes dans les deux langues, et un écran regardé. Les indications « à vérifier » sont des pistes, pas des faits.

## A. Finir l'ISO

- [ ] **A0. BLOQUANT : le premier compte ne se crée pas sur l'image réelle.** Vu dans l'épreuve `bureau` [51938665037](https://github.com/abib17Drame/ABIB/actions/runs/51938665037). Les cinq questions s'affichent, puis « Le compte n'a pas pu être créé ». Sans compte, l'ISO ne sert à rien.
  - Ce qu'on sait : l'écran parle à `/run/abib-accueil.sock`, qui lance `abib-accueil@.service`. Le journal affiché était vide à cause d'une mauvaise demande à `journalctl`. C'est corrigé, et l'écran note désormais la raison.
  - L’épreuve [51952138135](https://github.com/abib17Drame/ABIB/actions/runs/51952138135) a été relancée avec ces corrections. Lis-la en premier, avec `outils/atelier/suivre.sh`.
  - Pistes, non vérifiées : SELinux refuse à l'écran de connexion d'écrire sur la prise, dont l'étiquette est générale (`ls -lZ` et les refus `avc` sont maintenant dans le journal). Ou la prise n'est pas ouverte. Ou `useradd` manque d'un droit dans l'unité. Si c'est SELinux, ajoute une étiquette ou une règle nommée, jamais un mode permissif (MEN-004).
  - Les prises du Secours et de l'installateur suivent le même modèle : corrige les trois.

- [ ] **A1. Installation complète.** Lis la dernière épreuve `installation` avec `outils/atelier/suivre.sh`.
  - Réussie : l'ISO se télécharge en bas de la page, sous le nom `abib-iso-essai`. Donne le lien au fondateur et rappelle que l'image n'est pas signée.
  - Ratée : deux essais ont échoué avant la première question, car le robot ne lisait pas l'écran. L'ISO (4,70 Go) démarre et montre « Bonjour. Hello. ». Le robot demande maintenant `IsEnabled` seul, l'unique propriété publiée depuis at-spi 2.61. Trouve la cause suivante, corrige, change la dernière ligne de `essais/lancements/installation.txt`.
- [ ] **A2. Le Secours.** `outils/epreuve_secours.py` n'a jamais tourné. Le lancer par `essais/lancements/disque.txt`.
- [ ] **A3. Installateur, restes.** Santé du disque par SMART avant d'écrire, taille exacte des fichiers NTFS, écrans qui suivent l'affichage de la clé de récupération (INS).
- [ ] **A4. Refaire `image` et `bureau`** avec tout ce qui a été ajouté : batterie, USB, impression, son, écrans, famille.

## B. L'Assistant (ASS, lot 5)

Conception décidée, rien n'est écrit. Spec : [assistant](../../specs/04-fonctions/assistant.md). Le service `abib-assistant` existe déjà pour le diagnostic.

- [ ] **B1. Niveau 0, sans modèle.** Nouveau fichier `composants/abib-assistant/src/demande.rs`.
  - Un type fermé `Demande`, avec `serde(deny_unknown_fields)` : `regler`, `ouvrir`, `chercher`, `diagnostiquer`, `restaurer`, `couper`, `rappeler`. Rien d'autre n'existe.
  - `comprendre(texte, applications, moment)` : plier le texte (`domaine::plier`), extraire la fin (« jusqu'à 18 h », « pendant 2 heures », « dans 10 minutes », « until 6 pm », « demain à 9 h »), puis le verbe et l'objet. La fin prend la forme du contrat Échéances : `duree:3600`, `heure:18:00`, `session`.
  - « Baisse la lumière » vaut 20 points de moins. Les réglages sont ceux de `abib_machine::Reglage`.
  - Refuser plutôt que deviner (ASS-007) : une négation (« ne baisse pas »), deux verbes, une application inconnue. Attention, « ne me dérange pas » et « je ne trouve plus » sont de vraies demandes.
  - Un validateur séparé contrôle bornes, application existante et droits.
  - Deux méthodes D-Bus : `Comprendre(texte)` rend un numéro, l'effet exact en toutes lettres et « s'annule » ou non. `Faire(numero)` agit. L'interface ne transmet jamais la demande elle-même : elle ne peut donc rien injecter.
  - Effets : `Echeance1.Appliquer` pour un réglage, `Temoin1.Couper(cle, secondes)` pour le réseau. Le Fil n'accepte pas de point venu d'un autre service : ajouter la méthode, ou écrire dans un ADR pourquoi non.
  - Rappels : une liste gardée par `abib-echeance` (`rappels.json`), qui survit au redémarrage. Prévoir la méthode au contrat.
- [ ] **B2. Dans la Recherche.** Une nouvelle sorte de résultat dans `trouve.rs`, près du champ : « Couper le réseau de Firefox jusqu'à 18:00 », avec « s'annule » à droite. Entrée confirme, Échap écarte, continuer à taper corrige. Un geste chacun (ASS-012). L'appel est asynchrone et ne retarde aucune lettre (REC-002).
- [ ] **B3. Niveau 1, le moteur isolé.** Aucun modèle n'est livré tant que l'épreuve de la spec n'est pas passée. On écrit le bac et le contrat :
  - Un moteur `/usr/libexec/abib-moteur`, qui lit la demande sur son entrée et répond sur sa sortie, selon une grammaire produite depuis `Demande`.
  - Lancé par `systemd-run --user` avec réseau privé, racine vide, seuls `/usr` et les poids montés en lecture, sans D-Bus, mémoire bornée. Une exécution par demande : rien ne reste en mémoire (ASS-001). L'arrêter si `/proc/pressure/memory` monte.
  - Tout texte de `chercher` et `rappeler` doit être fait de mots présents dans la phrase de la personne, sinon rejet (ASS-003).
  - Une fiche JSON par modèle : origine, licence, taille, empreinte, mémoire, langues, échecs (ASS-011). Sous 8 Go, ne pas proposer.
  - Essai ASS-S2 : un faux moteur hostile qui tente réseau, fichiers et D-Bus.
- [ ] **B4. Niveau 2, un service choisi.** Hors de `abib-assistant`, qui reste sans réseau. Une page dans la rubrique Assistant des Réglages : adresse, modèle, clé rangée dans le trousseau. Montrer le texte exact et le domaine avant l'envoi. Un document part dans une requête sans historique, et sa réponse n'est que du texte, marqué « généré ». Aucun chemin de cette réponse vers une demande (ASS-005).
- [ ] **B5. Le retirer** (ASS-008) : modèles, historique, clé et propositions disparaissent, le diagnostic reste.
- [ ] **B6. Les 300 cas d'épreuve** doivent être rédigés par des humains. Prépare le fichier et le programme qui note, pas les cas.

## C. Applications Windows (CMP, lot 5)

- [ ] **C1.** Ouvrir un `.exe` ou un `.msi` ne lance rien. `composants/abib-reglages` a déjà un écran `etranger` pour les paquets étrangers : l'étendre. Dire ce que c'est, l'équivalent libre, la version Linux, sinon l'essai avec Bottles en Flatpak.
- [ ] **C2.** Un environnement par programme, sans dossier personnel, sauf dossier choisi. `Z:\` ne montre rien d'autre (CMP-S2).
- [ ] **C3.** Une base datée en données dans le dépôt. Sans essai connu : « non testé ». Dire que Wine ne protège pas. Annoncer Office récent et les jeux à anti-triche comme non fonctionnels.

## D. Claviers et saisie (SAI)

- [ ] **D1. La carte du clavier** (`Super+?`, `Super+,`). Lire l'agencement actif par xkbcommon, le dessiner, changer quand on tient `AltGr`, montrer comment faire `É Ç Œ « » €`. Raccourcis : `image/etapes/raccourcis.ron`.
- [ ] **D2.** `Super+Espace` affiche le nom de l'agencement. Le raccourci figure déjà dans la liste : vérifier ce qu'il fait.
- [ ] **D3.** L'écran de connexion nomme l'agencement employé (SAI-005). Limiter la phrase du disque aux signes saisissables au démarrage.
- [ ] **D4.** Clavier à l'écran au toucher d'un champ, accents par appui long (SAI-008). Regarder d'abord ce que l'amont offre.
- [ ] **D5.** Fcitx dans les Flatpak (SAI-007). Historique du presse-papiers, éteint d'origine (SAI-010).

## E. Captures (AUD-007 à AUD-010)

- [ ] **E1.** `Impr` : écran, fenêtre, zone, au clavier. Vers Images et le presse-papiers. Sans la Barre ni les avis.
- [ ] **E2.** La vidéo, avec un signe visible et un arrêt depuis la Barre.
- [ ] **E3.** Un partage d'écran en cours s'arrête depuis la Barre. Elle sait déjà qu'il existe (`captures.rs`).
- [ ] **E4.** Le QR du Wi-Fi, les mots de passe et les avis ne paraissent pas dans une capture.

## F. Périphériques (PER)

- [ ] **F1.** Un appareil sans pilote ou sans micrologiciel est nommé : modèle exact, raison, ce qui existe (PER-S1). Lire le journal du noyau et `hwdata`.
- [ ] **F2.** Bluetooth : code à comparer, visibilité de 3 min.
- [ ] **F3.** Téléphones : fichiers Android et photos d'iPhone après accord. `gvfs` et `mtp` sont à contrôler dans `image/paquets.txt`.
- [ ] **F4.** Thunderbolt bloqué quand la session est verrouillée, comme l'USB (`usb.rs`).
- [ ] **F5.** Une page d'aide dit la limite de `noexec` (PER-005).

## G. Le quotidien, restes

- [ ] **G1. Fichiers.** Copie vérifiée et reprise, conflit de nom avec les deux aperçus, noms refusés par exFAT, partage local fermé d'origine (FIC-001, 002, 010, 011).
- [ ] **G2. Écrans.** Lumière chaude le soir avec échéance (AFF-007), mention du flou X11 (AFF-006), nouvelle détection si aucun écran ne répond (AFF-009, SES-003).
- [ ] **G3. Réseau.** Compléter le diagnostic (RES-005).
- [ ] **G4. Énergie.** Consommation par application, annoncée comme estimation (ENE-008).
- [ ] **G5. Applications.** Ouvrir un fichier sans application propose trois choix libres (APP-007). Aucun changement d'application par défaut par une mise à jour (APP-005).
- [ ] **G6. Migration.** Conduire vers l'import des navigateurs, sans déchiffrer de mot de passe (MIG-003).
- [ ] **G7. Impression.** Aperçu recto verso (IMP-006). Imprimantes à application (IMP-002).
- [ ] **G8. Accueil.** Chaque explication en situation une fois au plus, coupée en bloc (ACC-006).
- [ ] **G9. Session.** Priorités sous manque de mémoire (SES-005). À la fermeture, nommer l'application qui bloque (SES-007).
- [ ] **G10. Entretien.** Vérification Btrfs chaque mois, sur secteur, fichier nommé (STO-004). Rien n'existe encore.
- [ ] **G11. Micrologiciels.** `fwupd` est dans l'image. Il manque la page, le secteur et les 30 % exigés (MAJ-012), et le certificat de 2023 (CHI-008).
- [ ] **G12. Chiffrement.** Changer la phrase (CHI-009), TPM2 avec code (CHI-007), effacement avant revente (CHI-010).

## H. La Barre

- [ ] **H1. Mémoire : 122 Mio mesurés, 60 visés** (BUR-009). C'est le plus grand écart de performance connu.
- [ ] **H2.** Hachures de la session Invité. Entrées « prêter », « éjecter » et « VPN » dans la Recherche.
- [ ] **H3.** Passer les textes de `textes.rs` en Fluent.
- [ ] **H4.** Nos icônes dans les fenêtres COSMIC réutilisées. C'est promis au fondateur.
- [ ] **H5.** `ecran.rs` montre le premier écran : préférer l'écran interne.

## I. Sécurité et publication

- [ ] **I1.** Miniatures et aperçus dans un bac sans réseau (MEN-002).
- [ ] **I2.** Portail : aucune réponse avant 500 ms (ISO-008), reste de l'écran assombri (ISO-009).
- [ ] **I3.** Liste de confiance et état des versions, signés et datés (PUB-004, 011, 012). Avec des clés d'essai seulement.
- [ ] **I4.** Contrôle des dépendances et vulnérabilités à chaque construction (PUB-009, VUL-002).

## J. Écrits

- [ ] **J1.** `plans/rapport-f1.md`, mise à jour de `rapport-f2.md`, ADR des listes de mots et du ciel.
- [ ] **J2.** Relecture par une IA au contexte vierge, spec par spec. Aucune n'a encore eu lieu sur les lots 2 à 4.

## Attend une personne

- Une vraie carte graphique, un vrai ordinateur, des coupures de courant réelles (TST-006).
- L'avis d'une personne aveugle ou malvoyante, d'une personne à l'aise en anglais.
- Sept sons dessinés par un artiste. Relecture des listes de mots.
- Marque « ABIB », nom de domaine, protection de `main`.
- Les clés de publication, sur support matériel, chez deux personnes (PUB-003).
- Audit extérieur de `abib-temoind` et `abib-majd`.
