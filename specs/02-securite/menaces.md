# Modèle de menace

Statut : Proposée

## Ce qu'on protège

Documents, mots de passe et sessions ouvertes, identité, micro et caméra, capacité à travailler, clés de publication d'ABIB.

## Contre qui

| Adversaire | Moyens | v1 |
|---|---|---|
| Voleur du portable | accès physique, machine éteinte | couvert |
| Proche ou collègue curieux | machine ouverte ou empruntée | couvert dans ABIB ; pas s'il connaît une phrase du disque |
| Fichier ou clé USB piégés | exécution avec les droits d'une application | réduit |
| Application trop gourmande | permissions accordées, réseau | réduit et rendu visible |
| Réseau hostile | faux Wi-Fi, faux portail | couvert pour le système |
| Contenu qui manipule l'Assistant | texte dans un document ou une page | effet limité, voir [ASS](../04-fonctions/assistant.md) |
| Compromission de la chaîne d'ABIB | vol de clé, dépendance piégée | réduit, voir [Publication](publication.md) |
| Attaquant avec accès physique répété | altération de `/boot`, matériel espion | **non couvert** |
| Adversaire étatique ciblé | failles inconnues, micrologiciel | **non couvert** |

Ce qui n'est pas couvert est écrit dans l'aide, avec des mots simples.

## Frontières de confiance

| Passage | Contrôle |
|---|---|
| Application vers fichiers | portail, choix explicite |
| Application vers réseau | permission Flatpak, Témoin, coupure |
| Session vers système | polkit, une action par opération |
| Système vers serveur de versions | signature et version croissante |
| Contenu externe vers Assistant | marqué non fiable, sans droit d'action |
| Assistant vers système | demande typée, validation, confirmation |
| Agent codeur vers dépôt | fichiers protégés, revue, clés inaccessibles |

## Exigences

- **MEN-001** : chaque spec de fonction manipulant un contenu externe, un privilège ou le réseau DOIT comporter une section « Abus » ou renvoyer à cette page. → revue
- **MEN-002** : tout analyseur de format non fiable (miniatures, aperçus, polices) DOIT tourner dans un bac sans réseau ni accès aux documents. → S1
- **MEN-003** : aucun port NE DOIT écouter sur le réseau après installation, hors découverte strictement nécessaire et documentée. → S2
- **MEN-004** : SELinux DOIT rester en mode strict. Une règle ABIB ajoute une permission nommée et ne met jamais un domaine en mode permissif. → lint
- **MEN-005** : le modèle est relu à chaque version majeure et après chaque incident. → revue

## Scénarios

### MEN-S1 : image piégée
Étant donné un fichier image qui fait planter son décodeur,
quand le dossier s'ouvre,
alors seul le processus de miniature s'arrête, une icône neutre s'affiche et aucun autre fichier n'était lisible par ce processus.

### MEN-S2 : analyse de ports
Étant donné une installation neuve sur un réseau local,
quand une autre machine balaie tous les ports TCP et UDP,
alors aucun service ne répond en dehors de la liste publiée.
