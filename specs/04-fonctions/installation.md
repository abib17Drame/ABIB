# INS : installation

Statut : Validée · Lot 1 · Dépend de : [Stockage](../01-architecture/stockage.md), [Chiffrement](../02-securite/demarrage-chiffrement.md), ADR-010

## But
Passer d'une clé USB à un bureau utilisable, sans aide, sans réseau et sans détruire par surprise.

## Hors périmètre
Réduction d'une partition Windows, installation à distance, BIOS ancien.

## Parcours
1. Langue et clavier, avec zone d'essai. 2. Essayer ou installer. 3. Vérification de la machine. 4. Disque. 5. Chiffrement et clé de récupération. 6. Résumé. 7. Copie. 8. Redémarrage. Le compte se crée au [premier démarrage](accueil.md), ce qui permet de préparer une machine pour quelqu'un d'autre.

## Exigences
- **INS-001** : l'installation DOIT aboutir sans aucun réseau. → S1
- **INS-002** : rien NE DOIT être écrit sur le disque cible avant la validation du résumé. → S2
- **INS-003** : le résumé DOIT nommer le disque par marque, taille et contenu trouvé : « Samsung 256 Go, contient Windows et 84 Go de fichiers ». → S2
- **INS-004** : effacer un disque contenant des données DOIT demander de recopier le nom du disque. → S2
- **INS-005** : le support d'installation et les disques externes NE DOIVENT PAS être proposés par défaut. → S3
- **INS-006** : une installation interrompue DOIT laisser la clé USB capable de recommencer. → S4
- **INS-007** : le mode essai NE DOIT monter aucun disque interne en écriture. → S5
- **INS-008** : l'installateur DOIT vérifier l'intégrité de son support avant de commencer. → S6
- **INS-009** : à côté d'un autre système, ABIB s'installe uniquement dans un espace déjà libre et NE DOIT modifier aucune partition existante, l'ESP exceptée par ajout. → S7
- **INS-010** : la copie DOIT durer moins de 12 min sur la machine de référence depuis une clé USB 3. → mesure
- **INS-011** : BitLocker actif DOIT être détecté, avec rappel de sauvegarder sa clé avant tout changement de démarrage. → S7

## Erreurs
| Situation | Réponse |
|---|---|
| Disque défaillant (SMART) | refuser par défaut, dire pourquoi, permettre à qui insiste |
| Mode RAID ou RST masquant le disque | nommer le réglage du micrologiciel à changer |
| Support corrompu | arrêter avant toute écriture |
| Moins de 40 Go | refuser |

## Scénarios
### INS-S1 : sans réseau
Étant donné une machine vide sans réseau, quand l'installation se termine, alors le bureau s'ouvre avec Firefox et le lecteur PDF, et l'accueil a dit que la bureautique arrive avec internet.
### INS-S2 : disque plein de souvenirs
Étant donné un disque contenant Windows, quand l'utilisateur choisit « Utiliser tout le disque », alors le résumé nomme son contenu, exige le nom du disque, et une annulation à cet instant laisse chaque secteur identique.
### INS-S3 : deux disques
Étant donné un disque interne et un disque externe, quand la liste s'affiche, alors l'externe est séparé, étiqueté et non sélectionné.
### INS-S4 : coupure pendant la copie
Étant donné une copie à 50 %, quand le courant est coupé, alors la clé redémarre l'installateur, qui explique l'état et propose de reprendre à zéro.
### INS-S5 : essai
Étant donné une session d'essai d'une heure, quand on éteint, alors l'empreinte du disque interne est inchangée.
### INS-S6 : clé abîmée
Étant donné un octet modifié sur le support, quand l'installateur démarre, alors il s'arrête et propose de recréer la clé.
### INS-S7 : à côté de Windows
Étant donné Windows chiffré par BitLocker et 60 Go libres, quand ABIB est installé, alors les deux systèmes démarrent et le rappel sur la clé BitLocker a été affiché avant l'écriture.
