# Chaîne de publication

Statut : Proposée. Le modèle de clés suit les principes de The Update Framework. Référence de construction : SLSA, niveau 2 visé pour la bêta, niveau 3 pour la version stable.

## Chaîne

```text
commit signé → revue → construction isolée → tests → provenance
→ signature par humain → canal essai → canal pionnier → canal stable
```

## Exigences

- **PUB-001** : une machine DOIT refuser une image non signée par une clé ABIB, à l'installation comme à la mise à jour. La politique par défaut est le rejet. → S1
- **PUB-002** : une machine DOIT refuser une version plus ancienne proposée par le serveur. Seul l'utilisateur choisit une version conservée localement. → S2
- **PUB-003** : la clé du canal stable DOIT être sur un support matériel, hors de l'intégration continue. Une copie de secours est gardée par une autre personne, dans un autre lieu. → revue
- **PUB-004** : les clés racines et les clés de publication DOIVENT être séparées. Deux clés racines hors ligne, chez deux personnes, signent seulement la liste des clés de publication. Cette liste est numérotée, datée, expire après 6 mois et prime sur toute image. → S3
- **PUB-011** : la liste de confiance DOIT être lue et vérifiée avant toute image, conservée hors de la version, et ne jamais reculer. → S3
- **PUB-012** : l'état des versions DOIT être signé et daté. Sans état frais depuis 21 jours alors que le réseau marche, ABIB le dit : quelqu'un peut retenir les mises à jour. → S4
- **PUB-005** : aucun agent IA NE DOIT avoir accès à un secret de publication ni pouvoir déclencher le canal stable. → revue
- **PUB-006** : les fichiers `specs/`, `essais/acceptation/`, `essais/images/`, `image/verrous/` et la configuration d'intégration DOIVENT exiger une approbation humaine. → lint
- **PUB-007** : chaque image DOIT être accompagnée de sa provenance, de son inventaire et de la révision source exacte. → lint
- **PUB-008** : la signature se fait par clé. La signature sans clé n'est pas adoptée tant que la vérification côté client ne contrôle pas correctement l'identité. → revue
- **PUB-009** : les dépendances DOIVENT être contrôlées à chaque construction : vulnérabilités, licences, crates retirées, nouveaux mainteneurs. → lint
- **PUB-010** : toute personne DOIT pouvoir reconstruire ABIB depuis les sources publiques, avec un guide testé par quelqu'un d'extérieur. → revue

## Incident de clé

1. Geler les canaux. 2. Publier une liste de confiance signée par une clé racine, qui révoque la clé volée. 3. Publier une image signée par la nouvelle clé. 4. Donner la procédure pour les machines qui n'ont pas reçu l'image. 5. Compte rendu public sous 14 jours. L'exercice est joué une fois avant la première version stable.

## Scénarios

### PUB-S1 : image étrangère
Étant donné un registre qui sert une image valide signée par une autre clé,
quand ABIB la prépare,
alors l'opération échoue avant toute écriture de version et le message n'offre aucun contournement.

### PUB-S2 : retour forcé
Étant donné un serveur qui propose la version précédente, bien signée,
quand la machine vérifie,
alors elle refuse et journalise le numéro reçu.

### PUB-S3 : rotation
Étant donné une clé de publication volée qui signe une fausse version de numéro supérieur,
quand la nouvelle liste de confiance est publiée,
alors une machine en retard de deux versions refuse la fausse et accepte la vraie, sans geste manuel.

### PUB-S4 : mises à jour retenues
Étant donné un serveur intermédiaire qui répète un ancien état signé,
quand 21 jours passent,
alors ABIB signale que l'état des versions n'est plus à jour.
