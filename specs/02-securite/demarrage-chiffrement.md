# Démarrage et chiffrement

Statut : Proposée

## Ce qui est vérifié, ce qui ne l'est pas

| Élément | Protection v1 |
|---|---|
| shim, GRUB, noyau | signature, si Secure Boot est actif |
| initramfs, configuration de GRUB | **non signés** |
| Système au repos | chiffrement LUKS2 |
| Image téléchargée | signature vérifiée avant préparation |
| `/usr` en marche | lecture seule ; ce n'est pas une preuve d'intégrité face à root |

L'interface écrit « Secure Boot actif ». Elle n'écrit pas « démarrage vérifié ». La cible est une image noyau unifiée, scellée avec l'empreinte de la racine (ADR-002).

Le certificat UEFI de Microsoft de 2011, qui signait les shims Linux, a expiré en juin 2026. Les nouveaux shims portent la signature 2023, absente du micrologiciel de nombreuses machines d'occasion.

## Exigences

- **CHI-001** : toute installation v1 DOIT être chiffrée. Une seule configuration à tester, à réparer et à effacer. → S1
- **CHI-002** : la phrase de passe DOIT compter 12 caractères au moins. L'installateur propose une phrase de cinq mots tirés au hasard d'une liste relue, dans la langue choisie. → revue
- **CHI-003** : une clé de récupération DOIT être créée et sa saisie vérifiée avant la fin de l'installation. Elle s'imprime ou se note. Elle n'est jamais envoyée ni écrite sur le disque. → S2
- **CHI-004** : Argon2id DOIT être plafonné à 512 Mo de mémoire, et le déverrouillage durer moins de 3 s sur la machine Plancher. → mesure
- **CHI-005** : l'agencement du clavier choisi DOIT être passé au démarrage par paramètre du noyau (`rd.vconsole.keymap`), affiché à l'écran et modifiable. → S3
- **CHI-006** : la saisie en clair DOIT être possible à la demande. → revue
- **CHI-007** : le déverrouillage par TPM2 DOIT exiger un code et conserver la phrase de passe et la clé de récupération. → S4
- **CHI-008** : ABIB DOIT détecter l'absence du certificat 2023 dans le micrologiciel et proposer la mise à jour du fabricant quand elle existe. → S5
- **CHI-009** : changer la phrase de passe NE DOIT PAS exiger de réinstallation ni invalider la clé de récupération sans le dire. → revue
- **CHI-010** : l'effacement avant revente DOIT détruire tous les emplacements de clés LUKS et vérifier que le volume ne s'ouvre plus. L'aide DOIT dire qu'une copie ancienne de l'en-tête LUKS, si quelqu'un en a fait une, reste utilisable avec la phrase de l'époque. → S6

## Scénarios

### CHI-S1 : disque sorti de la machine
Étant donné une installation terminée,
quand le disque est lu depuis un autre ordinateur,
alors seuls l'ESP et `/boot` sont lisibles.

### CHI-S2 : phrase oubliée
Étant donné une machine chiffrée,
quand l'utilisateur saisit la clé de récupération,
alors le système démarre et propose de définir une nouvelle phrase.

### CHI-S3 : mauvais clavier
Étant donné un clavier QWERTY et un réglage AZERTY,
quand l'écran de déverrouillage s'affiche,
alors l'agencement actif est écrit et se change sans redémarrer.

### CHI-S4 : micrologiciel mis à jour
Étant donné un déverrouillage TPM2 avec code,
quand une mise à jour du micrologiciel change les mesures,
alors la phrase de passe est demandée avec la raison, puis le TPM peut être réenregistré.

### CHI-S5 : certificat manquant
Étant donné un micrologiciel sans certificat 2023,
quand une version contient un shim signé uniquement en 2023,
alors ABIB ne prépare pas cette version tant que le démarrage n'est pas assuré, et explique la marche à suivre.

### CHI-S6 : revente
Étant donné la commande d'effacement confirmée deux fois,
quand elle se termine,
alors ni la phrase, ni la clé de récupération, ni le TPM n'ouvrent le volume.
