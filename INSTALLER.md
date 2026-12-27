# Essayer ABIB depuis une clé USB

Version d'essai, non signée, installée seulement dans une machine virtuelle. Ne la mets pas sur un ordinateur dont les documents comptent.

## Télécharger

1. Connecte-toi à GitHub, puis ouvre [les essais d'installation](https://github.com/abib17Drame/ABIB/actions/workflows/installation.yml).
2. Choisis l'exécution la plus récente qui propose `abib-iso-essai`, en bas de sa page. Le fichier expire après 30 jours.
3. Décompresse-le. Il contient l'ISO, sa somme de contrôle et ce guide.

## Vérifier la copie

```bash
sha256sum --check SHA256SUMS
```

Cette somme détecte un téléchargement abîmé. Elle ne prouve pas qui a fabriqué le fichier.

## Sans risque : une machine virtuelle

Prends GNOME Boxes ou virt-manager, avec 4 Go de mémoire, 64 Go de disque et un démarrage **UEFI**. Seul le disque virtuel est touché.

## Sur une clé USB

**Tout le contenu de la clé est effacé.** Copie ailleurs ce que tu veux garder.

- Sous Windows : [Rufus](https://rufus.ie), en mode « Image DD » s'il le demande.
- Sous Linux ou macOS : [Fedora Media Writer](https://fedoraproject.org/workstation/download), avec « image personnalisée ».

Redémarre ensuite sur la clé, depuis le menu du fabricant : souvent F12, F10, F9 ou Échap.

## Avant d'installer sur un vrai ordinateur

- Copie tes documents sur un disque externe, puis débranche-le.
- « Tout le disque » efface tout, Windows compris.
- Pour garder Windows, note d'abord sa clé de récupération BitLocker.
- Note la phrase et la clé de secours du disque. Personne ne peut les retrouver à ta place.

## Ce que cette version ne fait pas

- **Elle ne se met pas à jour.** Il n'existe pas encore de canal public. Pour une version plus récente, refais la clé, puis choisis « Réinstaller » dans le Secours.
- Elle contient l'outil du banc d'essai. Il ne démarre que dans la machine virtuelle de ce banc.

## Ce qui n'est pas prouvé

Aucun essai sur un vrai ordinateur. Carte graphique, Wi-Fi, veille, son et empreinte restent à vérifier. Dis ce que tu vois dans les [tickets](https://github.com/abib17Drame/ABIB/issues).
