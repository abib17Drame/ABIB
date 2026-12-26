# Accessibilité

Statut : Proposée. Cible : WCAG 2.2 niveau AA, adaptée au bureau, plus les exigences ci-dessous.

## Risque connu

libcosmic qualifie son support d'accessibilité d'expérimental. C'est le premier risque technique d'ABIB après la récupération. L'épreuve F3 du [lot 0](../06-projet/lot-0.md) peut faire changer de socle.

## Exigences

- **A11-001** : l'installation, la connexion, la Barre, la Recherche, les Réglages et le Tiroir DOIVENT être utilisables entièrement au clavier. → S1
- **A11-002** : les mêmes surfaces DOIVENT être annoncées correctement par Orca : nom, rôle, état, changement. → S1
- **A11-013** : chaque surface ABIB DOIT exposer son arbre par AT-SPI, contrôlé à chaque construction. → lint
- **A11-003** : `Super+Alt+S` DOIT lancer le lecteur d'écran partout, écran de connexion et installateur compris. → S2
- **A11-004** : contraste de 4,5 pour le texte, 3 pour les grands textes, contrôles et focus. → lint
- **A11-005** : la taille du texte DOIT aller jusqu'à 200 % sans perte d'information ni défilement horizontal. → S3
- **A11-006** : aucune information NE DOIT reposer sur la seule couleur, le seul son ou le seul mouvement. → revue
- **A11-007** : loupe, filtres de couleur, contraste élevé, pointeur agrandi, touches rémanentes, touches lentes et clavier à l'écran DOIVENT être réglables et activables à la connexion. → revue
- **A11-008** : une cible DOIT mesurer 24 px au minimum absolu ; ABIB vise 32. → lint
- **A11-009** : aucun délai NE DOIT empêcher d'agir : un avis avec action reste dans la liste. → revue
- **A11-010** : le focus NE DOIT jamais être masqué par la Barre ou un tiroir. → lint
- **A11-011** : un testeur aveugle et un testeur malvoyant, rémunérés, DOIVENT valider chaque version majeure. → revue

- **A11-012** : la saisie de la phrase du disque DOIT être possible sans voir : un son annonce que la saisie est attendue, un autre l'échec, et la plage braille est prise en charge si F3 en montre la faisabilité. Aucun lecteur d'écran n'existe à ce stade du démarrage, et l'aide le dit. → S4

## Voix de synthèse

Une voix locale libre en français et une en anglais, fluides sur la machine Plancher.

## Scénarios

### A11-S1 : sans souris ni écran
Étant donné une personne aveugle et un clavier,
quand elle se connecte, trouve un fichier, change le volume et le restaure,
alors elle y parvient sans aide et sans silence de plus d'une seconde après une action.

### A11-S2 : premier démarrage
Étant donné l'installateur affiché,
quand on appuie sur `Super+Alt+S`,
alors la voix commence en moins de 5 s et lit l'étape en cours.

### A11-S3 : texte à 200 %
Étant donné un écran de 1366 × 768 et le texte à 200 %,
quand on ouvre les Réglages,
alors chaque valeur est lisible et chaque action atteignable.

### A11-S4 : démarrage à froid
Étant donné une machine chiffrée éteinte et une personne aveugle,
quand elle démarre, se trompe une fois de phrase, la corrige, se connecte puis revient à la version précédente,
alors elle y parvient seule.
