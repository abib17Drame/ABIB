# Périmètre

Statut : Proposée

## Dans la v1

- PC `x86_64` avec UEFI, Secure Boot actif sans réglage du micrologiciel, grâce aux composants signés de Fedora (ADR-007).
- Interface en français et en anglais, lecteur d'écran compris.
- Claviers AZERTY et QWERTY. Les autres agencements de Linux restent disponibles.
- Installation, chiffrement, comptes, invité, mises à jour, retour arrière, secours.
- Bureau ABIB : barre, recherche, avis, Fil, Témoin, Échéances, réglages courants.
- Applications par Flatpak, avec permissions écrites en phrases. XWayland présent pour les applications anciennes.
- Sauvegarde chiffrée sur disque externe, diagnostic, famille.
- Matériel courant : Wi-Fi, Bluetooth, son, caméra, écrans, impression, numérisation.
- Assistant facultatif : diagnostic sans IA partout, modèle local si la machine le permet.

## Refusé en v1

| Refus | Raison | Réexamen |
|---|---|---|
| Compositeur ou noyau maison | Des années de travail pour un résultat inférieur | jamais prévu |
| Navigateur, suite bureautique, client mail maison | Firefox, LibreOffice et Thunderbird existent | jamais prévu |
| Format de paquet maison | Fragmentation | jamais prévu |
| ARM, téléphone, tablette seule | Double le banc de test | après la v1 stable |
| BIOS sans UEFI | Double la chaîne de démarrage et de secours | si le parc pilote en contient plus de 15 % |
| Pilote NVIDIA propriétaire dans l'image | Module à signer, reconstruction à chaque noyau | v1.x, image séparée |
| Hibernation | Bloquée par le verrouillage du noyau sous Secure Boot | quand l'amont la rend compatible |
| Double démarrage avec réduction de partition Windows | Premier risque de perte de données | v1.x, voir [INS](../04-fonctions/installation.md) |
| Application Android | Mémoire, noyau, assistance | v1.x, facultatif |
| Synchronisation en ligne ABIB | Serveurs, données, coût, C2 | seulement par des services tiers choisis |
| Entraînement d'un modèle de langage | Hors de portée et hors sujet | non |
| Boutique commerciale | Droit, paiement, modération | non |
| Télémétrie par défaut | C3 | non |

## Règle d'entrée

Une fonction entre dans la v1 si les quatre réponses sont oui :

1. Sert-elle un [parcours](parcours.md) existant ?
2. L'amont ne la fournit-il pas déjà correctement ?
3. Sait-on la tester automatiquement ?
4. Sait-on la retirer sans casser le reste ?

Toute entrée après validation du périmètre fait sortir une fonction de taille comparable, en lignes prévues et en mémoire.

## Plafonds

- Onze composants maison au plus.
- 25 000 lignes de Rust maison en v1, hors tests et code généré. À 20 000, revue obligatoire de ce qui peut disparaître.
- Sur le système installé, aucun service maison permanent avec des droits système en dehors de `abib-temoind` et `abib-majd`. L'installateur et le Secours, qui tournent hors du système installé, ont leurs propres droits.
- Les plafonds comptent tout code exécutable maison, scripts et eBPF compris.
