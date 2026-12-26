# Matériel

Statut : Proposée

## Niveaux

| Niveau | Processeur | Mémoire | Stockage | Écran | Garantie |
|---|---|---|---|---|---|
| Plancher | x86-64-v2, UEFI | 4 Go | SSD 64 Go | 1366 × 768 | tous les parcours essentiels, sans modèle IA |
| Référence | Intel 8e génération ou équivalent | 8 Go | SSD 256 Go | 1920 × 1080 | tous les budgets |
| Confort | 6 cœurs ou plus | 16 Go | NVMe 512 Go | 1440p et plus | modèle local utile |

- **MAT-001** : l'installateur DOIT refuser avant toute écriture si le processeur n'est pas x86-64-v2, si le micrologiciel n'est pas UEFI 64 bits, si `MemTotal` est sous 3 400 Mio ou si le disque fait moins de 58 Go décimaux. Il nomme chaque manque. Ces seuils laissent passer les machines vendues « 4 Go » et « 64 Go ». → mesure
- **MAT-002** : sur disque mécanique ou écran plus petit que 1366 × 768, l'installateur DOIT avertir que les budgets de rapidité ne sont pas garantis et permettre de continuer. → revue
- **MAT-003** : une machine n'est dite « prise en charge » que si tous les tests du banc ont réussi sur ce modèle précis. → revue

## Banc d'essai

Cinq machines physiques au minimum avant la bêta :

1. Portable Intel 2e ou 3e génération (x86-64-v2), 4 Go, SSD SATA d'entrée de gamme, batterie usée.
2. Portable Intel 8e génération, 8 Go : **la machine de référence**.
3. Portable AMD Ryzen, 16 Go.
4. Portable à double carte graphique avec NVIDIA, sans pilote propriétaire : on vérifie l'affichage intégré, la mise en sommeil de la carte dédiée et la veille. Une sortie vidéo câblée sur la carte dédiée et muette est notée « ne marche pas en v1 ».
5. Écran externe de densité différente, vidéoprojecteur, imprimante multifonction, casque Bluetooth, clés USB.

Les machines virtuelles vérifient la logique. Veille, Wi-Fi, batterie, écrans et coupures de courant se vérifient sur du matériel.

## Fiche par modèle

Chaque fiche contient : modèle exact, version du micrologiciel, version d'ABIB, date, résultat par fonction (marche, marche avec réserve, ne marche pas), consommation mesurée, contournement. Une fiche expire après deux versions majeures sans nouveau test.
