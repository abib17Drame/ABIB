# CMP : applications Windows et Android

Statut : Proposée · Lot 5 · Dépend de : [Applications](applications.md)

## But
Dire la vérité sur ce qui marchera, avant que la personne perde une heure.

## Windows
Bottles en Flatpak, installé sur demande. Ouvrir un `.exe` donne : ce que c'est, l'équivalent libre s'il existe, la version Linux si l'éditeur en publie une, sinon l'essai dans un environnement isolé.

- **CMP-001** : un `.exe` NE DOIT jamais s'exécuter au premier double-clic. → S1
- **CMP-002** : chaque programme DOIT avoir son propre environnement, sans accès au dossier personnel, hors dossier choisi. → S2
- **CMP-003** : l'interface DOIT dire que Wine n'est pas une protection contre un programme malveillant. → revue
- **CMP-004** : une base de compatibilité DOIT afficher la date et la version de l'essai. Sans essai connu : « non testé ». → S1
- **CMP-005** : Microsoft Office récent et les jeux à protection anti-triche DOIVENT être annoncés comme non fonctionnels tant que la preuve contraire manque. → revue

## Android
Hors v1. Waydroid sera étudié pour les machines de 8 Go et plus, à la demande. Les applications bancaires exigent souvent une attestation que Waydroid ne fournit pas : l'interface le dira avant l'installation.

## Scénarios
### CMP-S1 : logiciel de comptabilité
Étant donné un installateur inconnu, quand on l'ouvre, alors on lit « non testé », les choix possibles, et rien ne s'exécute avant une décision.
### CMP-S2 : programme fouineur
Étant donné un programme Windows qui parcourt `Z:\`, quand il s'exécute, alors il ne voit que son environnement et le dossier choisi.
