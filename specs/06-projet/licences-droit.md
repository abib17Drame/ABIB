# Licences et droit

Statut : Validée. À faire relire par un juriste avant toute diffusion large. Ce n'est pas un avis juridique.

## Code et contenu

| Objet | Licence proposée | Raison |
|---|---|---|
| Composants | GPL-3.0-or-later | les améliorations restent libres |
| Bibliothèques | MPL-2.0 | même licence que libcosmic, réutilisable |
| Specs, aide, textes | CC BY-SA 4.0 | partage |
| Icônes, sons, fonds | CC BY-SA 4.0, auteurs crédités | contrat écrit avec chaque artiste |

`cosmic-comp` et `cosmic-session` sont en GPL-3.0, libcosmic en MPL-2.0.

- **LIC-001** : chaque fichier DOIT porter un identifiant SPDX. → lint
- **LIC-002** : une licence non libre, non commerciale ou inconnue NE DOIT PAS entrer dans l'image. Seule exception : les micrologiciels redistribuables, listés. → lint
- **LIC-003** : l'offre du code source DOIT correspondre exactement à chaque image publiée. → revue
- **LIC-004** : un modèle d'IA est traité comme une dépendance : licence, usage permis, provenance. → revue

## Marques
Une distribution dérivée de Fedora doit retirer les paquets de logos, de version et de notes, et les remplacer par les siens. COSMIC et Pop!_OS sont des marques de System76 : l'interface d'ABIB n'en porte pas le nom, la page de crédits non plus (demande du fondateur, 28 décembre 2026). Les auteurs et leurs licences restent dans `/usr/share/licenses`, comme les licences l'exigent. Vérifier la disponibilité de « ABIB » à l'OAPI et dans les autres zones visées, car « Abib » est aussi un nom courant et a déjà pu être déposé, notamment par une marque de cosmétiques coréenne (de mémoire, non vérifié). Une recherche web du 26 décembre 2026 n'a trouvé aucun système d'exploitation de ce nom. Elle ne remplace pas une recherche dans les registres.

## Formats vidéo et audio
Certains formats restent sous brevets selon les pays. Fedora en exclut une partie. L'image ABIB suit Fedora. Les applications Flatpak apportent leurs propres moteurs. Aucun paquet tiers n'est ajouté sans décision écrite.

## Code produit par IA
L'humain qui publie en est responsable. Une ressemblance forte avec un code existant est vérifiée avant fusion. L'assistance de l'IA est dite une fois, dans le [README](../../README.md) et la [méthode](../07-agents/methode.md). Les commits ne la répètent pas (ADR-014).

## Données et vente
Voir [Vie privée](../02-securite/vie-privee.md) et [Vulnérabilités](../02-securite/vulnerabilites.md). Vendre des machines ou du support change les obligations : garantie, signalement, facturation.
