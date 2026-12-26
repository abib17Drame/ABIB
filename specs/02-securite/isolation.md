# Isolation et permissions

Statut : Proposée

## Principe

Une application reçoit ce que l'utilisateur lui donne au moment où elle en a besoin. L'interface parle d'effets (« lire tous tes documents »), pas de mécanismes (« filesystem=home »).

## Exigences

- **ISO-001** : une application graphique DOIT être un Flatpak. Une exception exige un ADR. → lint
- **ISO-002** : les accès larges (`home`, `host`, `--device=all`, `--socket=x11`, bus de session entier) DOIVENT être affichés avant installation, dans l'ordre de gravité. → S1
- **ISO-003** : ABIB DOIT livrer des réductions de permissions pour ses applications préinstallées, testées par usage réel. → S2
- **ISO-004** : pour une application préinstallée, caméra, micro, position et capture d'écran DOIVENT passer par un portail et être révocables pendant l'usage. → S3
- **ISO-010** : une application tierce ayant `--device=all` ou `--socket=pulseaudio` échappe en partie aux portails. Sa fiche DOIT dire « peut utiliser le micro sans demander » ou « peut utiliser la caméra sans demander », et proposer de retirer l'accès. → S5
- **ISO-005** : un accès non utilisé depuis 90 jours DEVRAIT être proposé au retrait, sans retrait silencieux. → revue
- **ISO-006** : les services ABIB DOIVENT déclarer `NoNewPrivileges`, `ProtectSystem=strict`, `PrivateTmp`, la liste de leurs appels système et leurs seuls chemins d'écriture. → lint
- **ISO-007** : une application X11 DOIT être signalée dans ses détails : les applications X11 peuvent s'observer entre elles. → revue
- **ISO-008** : le portail NE DOIT PAS accepter une réponse dans les 500 ms suivant son apparition, pour éviter le clic volé. → S4
- **ISO-009** : une fenêtre de confiance (portail, polkit) DOIT assombrir le reste de l'écran et porter un cadre qu'une application ne peut pas dessiner hors de sa fenêtre. → revue

## Vocabulaire des accès

| Accès technique | Phrase affichée |
|---|---|
| `filesystem=home` | Lire et modifier tous tes fichiers |
| `filesystem=xdg-download` | Lire et modifier tes téléchargements |
| `share=network` | Communiquer avec internet et le réseau local |
| `device=all` | Utiliser tous les appareils branchés, caméra comprise |
| `socket=x11` | Observer les autres applications anciennes |
| `talk-name=org.freedesktop.secrets` | Demander des mots de passe enregistrés |

Limite dite dans l'aide : une application autorisée à lire un dossier et à communiquer peut envoyer ce dossier. Le Témoin le montre et permet de couper. Il ne lit pas le contenu.

## Développement

Les outils vivent dans des conteneurs `toolbox` ou `distrobox`. Un conteneur de ce type partage le dossier personnel : c'est un confort, pas une protection. L'interface ne le présente jamais comme un bac isolé.

## Scénarios

### ISO-S1 : application gourmande
Étant donné une application demandant tout le dossier personnel et le réseau,
quand sa fiche s'ouvre,
alors ces deux accès sont visibles sans défilement, avant le bouton d'installation.

### ISO-S2 : navigateur réduit
Étant donné Firefox avec les réductions ABIB,
quand l'utilisateur envoie, télécharge, imprime et passe un appel vidéo,
alors tout réussit et `~/.ssh` est illisible depuis le bac.

### ISO-S3 : couper la caméra pendant un appel
Étant donné un appel vidéo,
quand l'utilisateur coupe la caméra depuis la Barre,
alors le flux s'arrête en moins de 500 ms sans fermer l'application.

### ISO-S4 : clic volé
Étant donné une application qui provoque un portail sous le pointeur pendant un double-clic,
quand le second clic arrive,
alors rien n'est accordé.

### ISO-S5 : micro sans portail
Étant donné une application tierce avec `--socket=pulseaudio`,
quand elle ouvre le micro,
alors le Témoin affiche « Micro » d'après PipeWire, la coupure du micro système la rend muette, et sa fiche portait l'avertissement.
