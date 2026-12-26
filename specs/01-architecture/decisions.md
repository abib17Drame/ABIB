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

## Gabarit

```text
## ADR-0NN : titre
Choix. Raison. Écarté. Coût accepté. On change d'avis si.
```
