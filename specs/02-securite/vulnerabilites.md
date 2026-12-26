# Vulnérabilités

Statut : Proposée

## Délais

| Gravité | Exemple | Correctif dans le canal stable |
|---|---|---|
| Exploitée ou critique à distance | navigateur, noyau, pile réseau | 48 h après disponibilité amont |
| Élevée | élévation de privilèges locale | 7 jours |
| Moyenne | déni de service local | version hebdomadaire suivante |
| Faible | impact théorique | version suivante |

Ces délais sont des objectifs pour une petite équipe. Ils ne deviennent des engagements publics qu'après trois mois tenus.

- **VUL-001** : un fichier `security.txt`, une adresse dédiée et une clé de chiffrement DOIVENT exister avant la bêta publique. → revue
- **VUL-002** : l'inventaire de l'image publiée DOIT être comparé chaque jour aux bases de vulnérabilités. → mesure
- **VUL-003** : un correctif critique passe par la voie rapide décrite dans [MAJ](../04-fonctions/mises-a-jour.md) : base figée, seul le paquet corrigé, tests de démarrage et de retour arrière obligatoires. → revue
- **VUL-004** : un avis public DOIT dire qui est touché, ce qu'un attaquant peut faire, quoi faire maintenant. → revue
- **VUL-005** : une faille trouvée dans un composant amont est signalée à l'amont d'abord. → revue

## Réception d'un signalement

Accusé de réception sous 72 h, évaluation sous 7 jours, date de publication convenue avec la personne, 90 jours au plus sauf accord. Aucune menace juridique contre une recherche de bonne foi.

## Règlement européen

Le Cyber Resilience Act impose depuis le 11 septembre 2026 aux fabricants de signaler les vulnérabilités exploitées. D'après les analyses consultées, les obligations propres aux intendants de logiciels libres commencent le 11 décembre 2027, et un logiciel libre non monétisé est hors champ. Le statut exact d'ABIB est à faire confirmer par un juriste avant toute vente de machine ou de service en Europe.
