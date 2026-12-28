# REG : réglages

Statut : Validée · Lot 2 · Dépend de : [Composants](../03-design/composants.md), ADR-003

## But
Trouver et comprendre un réglage en moins de 20 secondes.

## Découpage v1
`abib-reglages` couvre les réglages courants. Le matériel complexe (profils couleur, disposition fine des écrans) ouvre la page correspondante de `cosmic-settings`, habillée des mêmes jetons. Réécrire ces pages coûterait plus que toute l'interface d'ABIB.

Le Wi-Fi d'entreprise reste dans `abib-reglages`, car RES-004 interdit une case « sans certificat ». REG-003 et REG-006 valent pour les réglages d'`abib-reglages`.

Rubriques : Réseau, Écran, Son, Imprimantes, Clavier et langues, Énergie, Avis, Apparence, Accessibilité, Applications et accès, Comptes, Stockage et Fil, Mises à jour, Assistant, Cette machine.

Apparence réunit Ambiance, Lumière, Ta couleur et Mouvement, avec la taille du texte ([Goutte](goutte.md), ADR-082).

## Exigences
- **REG-001** : chaque réglage DOIT exister à un seul endroit. Les autres écrans y renvoient. → lint
- **REG-002** : chaque réglage DOIT afficher sa valeur sans être ouvert. → revue
- **REG-003** : un réglage modifié DOIT montrer sa valeur d'origine et « Rétablir ». → S1
- **REG-004** : un changement qui peut couper l'accès (écran, clavier, réseau) DOIT revenir seul après 15 s sans confirmation. → S2
- **REG-005** : un réglage imposé par une organisation ou le matériel DOIT dire par qui. → revue
- **REG-006** : les réglages DOIVENT pouvoir être exportés et importés, sans secret. → S3
- **REG-007** : une modification extérieure (terminal, COSMIC) DOIT apparaître en moins de 1 s. → revue
- **REG-008** : une valeur inconnue ou abîmée DOIT revenir au défaut, avec mention, sans empêcher l'ouverture. → S4
- **REG-009** : cinq personnes sur six DOIVENT trouver dix réglages donnés en moins de 20 s chacun : Wi-Fi, luminosité, taille du texte, clavier, sortie son, veille, avis d'une application, imprimante, accès d'une application, version. → revue

## Cette machine
Modèle, mémoire, stockage, batterie (capacité réelle face à celle d'usine), version d'ABIB, version précédente disponible, état de Secure Boot, licences. Un bouton : copier le résumé pour demander de l'aide, sans numéro de série.

## Scénarios
### REG-S1 : qu'ai-je changé
Étant donné sept réglages modifiés, quand on filtre « Modifiés », alors les sept apparaissent avec leur valeur d'origine.
### REG-S2 : écran noir
Étant donné une définition non prise en charge, quand elle est appliquée, alors l'ancienne revient après 15 s sans action.
### REG-S3 : nouvelle machine
Étant donné un export, quand on l'importe ailleurs, alors les réglages compatibles s'appliquent et les autres sont listés.
### REG-S4 : fichier abîmé
Étant donné un fichier de réglages tronqué, quand la session s'ouvre, alors le bureau s'affiche avec les valeurs par défaut et le dernier point valide est proposé.
