# Écriture

Statut : Proposée

## La voix

ABIB parle comme une personne compétente et calme. Elle dit ce qui est, ce que cela change, ce qu'on peut faire. Elle tutoie en français, parce que l'ordinateur est personnel. Ce choix est à confirmer par les tests de la bêta. Le réglage « vouvoiement » est étudié pour les écoles et les entreprises.

## Règles

- **ECR-001** : un message d'erreur DOIT donner la cause connue, la conséquence et une action. Si la cause est inconnue, il le dit. → revue
- **ECR-002** : un bouton DOIT porter un verbe et, si besoin, son objet. « OK », « Valider » et « Continuer » seuls sont interdits. → lint
- **ECR-003** : une phrase d'interface DOIT compter moins de 20 mots. → lint
- **ECR-004** : pas d'exclamation, d'émoji, d'excuse automatique ni de félicitation. → lint
- **ECR-005** : majuscule au premier mot seulement, selon l'usage français. → lint
- **ECR-006** : espaces insécables devant `: ; ! ? %` et dans les nombres : `12 500 F CFA`. → lint
- **ECR-007** : un terme DOIT avoir le sens du [glossaire](../00-produit/glossaire.md). → revue
- **ECR-008** : une action irréversible DOIT nommer ce qui est perdu, avec une quantité. → revue
- **ECR-009** : pas de tiret cadratin ni de point-virgule dans l'interface. Deux phrases. → lint

## Avant, après

| À éviter | ABIB écrit |
|---|---|
| Oups, une erreur est survenue. Veuillez réessayer. | Le Wi-Fi « UCAD » refuse le mot de passe. Vérifie les majuscules, ou demande-le à nouveau. |
| Êtes-vous sûr de vouloir continuer ? | Effacer 312 fichiers de la clé « AWA » ? Ils ne pourront pas être récupérés. |
| Paramètres enregistrés avec succès ! | *(rien : la nouvelle valeur est visible)* |
| Votre système est à jour et protégé. | Version 2027.06.1, vérifiée aujourd'hui à 9:40. |
| Cette application requiert des autorisations étendues. | Cette application pourra lire tous tes fichiers. |
| Libérez de l'espace de stockage. | Il reste 3 Go. Les vidéos occupent 41 Go. |
| Une mise à jour critique est disponible. | La version 2027.06.2 corrige une faille de Firefox. Elle s'installera au prochain redémarrage. |
| Mode présentation activé avec succès | ╱╱ Présentation, jusqu'au débranchement |

## Messages interdits

Un code sans explication. « Contactez votre administrateur » sur un ordinateur personnel. « Fonctionnalité indisponible » sans raison. Un message qui attribue la faute à la personne.

## Format des textes

Fichiers Fluent, un par composant. Chaque message porte un commentaire : où il apparaît, longueur maximale, ce que contiennent les variables. Une phrase n'est jamais assemblée par morceaux.

```text
# Tiroir du Fil. $quand : date relative. Longueur maximale : 60.
fil-restaurer = Revenir à { $quand }
```
