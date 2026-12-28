# Session et services

Statut : Validée

## Pourquoi une session ABIB

`cosmic-session` lance une liste de programmes inscrite dans son code source, dont `cosmic-panel`, `cosmic-launcher` et `cosmic-notifications`. Remplacer la barre et la recherche demande donc une session à nous. `abib-session` n'est pas un programme : c'est un ensemble d'unités systemd utilisateur et un court script d'environnement.

## Unités

```text
abib-session.target
├── cosmic-comp.service
├── cosmic-settings-daemon.service, cosmic-osd, cosmic-idle
├── trousseau (org.freedesktop.secrets), agent polkit, verrouillage
├── xdg-desktop-portal-cosmic
├── abib-barre.service          Restart=on-failure
├── abib-avis.service           Restart=on-failure
├── abib-fond.service           Restart=on-failure
├── abib-recherche.service      préchargée
├── abib-fil.service            basse priorité
├── abib-echeance.service       avant abib-barre
└── abib-secours-{barre,avis,recherche,fond}.service   par OnFailure=
```

## Accès aux protocoles du compositeur

Lu dans le code de `cosmic-comp` le 26 décembre 2026 : `wlr-layer-shell`, le verrouillage de session, la liste et la gestion des fenêtres sont offerts à tout client **non isolé**. Les composants ABIB y ont donc accès sans modifier COSMIC. Conséquence de sécurité : un programme lancé hors Flatpak peut lui aussi voir les fenêtres et capturer l'écran. C'est une raison de plus pour ISO-001.

## Exigences

- **SES-001** : chaque composant DOIT être une unité systemd avec limites de mémoire, durcissement et politique de relance déclarés. → lint
- **SES-002** : après trois échecs en 60 s, `abib-barre`, `abib-avis` et `abib-recherche` DOIVENT céder la place à `cosmic-panel`, `cosmic-notifications` et `cosmic-launcher`. Le nom D-Bus des avis est libéré avant. Les autres composants n'ont pas de remplaçant : ils s'arrêtent et le disent. → S1
- **SES-003** : la perte du compositeur termine la session. Le système DOIT ramener l'écran de connexion en moins de 5 s et dire ce qui s'est passé. → S2
- **SES-004** : `abib-echeance` DOIT traiter les réglages expirés avant l'affichage de la Barre. → S3
- **SES-005** : sous manque de mémoire, les applications en arrière-plan DOIVENT être visées d'abord, le compositeur et la Barre protégés. `systemd-oomd` ne connaît pas la fenêtre active et n'honore les préférences d'une unité d'utilisateur que sous condition : la préférence est donc tenue à jour par la Barre et l'effet réel est prouvé au lot 0. → S4
- **SES-006** : chaque application DOIT tourner dans sa propre portée systemd, sans quoi le Témoin et la coupure par application sont impossibles. Tout lancement par ABIB d'un programme hors Flatpak crée cette portée. Un programme lancé dans un terminal compte pour le terminal. → S5
- **SES-007** : la fermeture de session DOIT laisser 10 s aux applications, puis nommer celle qui bloque et laisser le choix. Exception : à batterie critique, l'arrêt n'attend personne au-delà de ces 10 s. → revue

## Reprise de session

En v1, ABIB rouvre les applications listées à la fermeture, sans promettre leur contenu. La restauration de l'état interne dépend de chaque application, et l'interface ne prétend pas le contraire.

## Scénarios

### SES-S1 : Barre défaillante
Étant donné une Barre qui plante à chaque lancement,
quand elle échoue trois fois en 60 s,
alors la barre COSMIC apparaît et un avis propose le rapport et le retour à la version précédente.

### SES-S2 : compositeur perdu
Étant donné une session ouverte,
quand `cosmic-comp` s'arrête,
alors l'écran de connexion revient en moins de 5 s avec une phrase d'explication.

### SES-S3 : échéance dépassée machine éteinte
Étant donné « luminosité à 100 % jusqu'à 18 h » et une machine éteinte à 17 h,
quand elle démarre à 20 h,
alors la luminosité d'origine est en place au premier affichage.

### SES-S4 : mémoire saturée
Étant donné la machine Plancher sous une charge de 5,5 Go,
quand l'utilisateur appuie sur Super,
alors la Recherche répond en moins de 300 ms au 95e centile et la session tient.

### SES-S5 : deux applications distinctes
Étant donné Firefox et LibreOffice ouverts,
quand on lit leurs cgroups,
alors ils sont dans deux portées portant chacune l'identifiant de l'application.
