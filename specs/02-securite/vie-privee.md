# Vie privée

Statut : Proposée

## Règle

Aucune télémétrie. Ce qui part vers internet, sans geste de l'utilisateur, depuis une installation neuve tient dans ce tableau. S'y ajoutent les échanges locaux sans lesquels il n'y a pas de réseau : DHCP, voisinage IPv6, noms demandés au serveur DNS du réseau, découverte d'imprimantes.

| Émission | Destination | Contenu | Arrêt |
|---|---|---|---|
| Recherche de version | registre ABIB | adresse IP, version demandée | Réglages, Mises à jour |
| Catalogue d'applications | Flathub | adresse IP, applications consultées ou installées | Réglages, Applications |
| Heure | serveurs NTP | adresse IP | Réglages, Date |
| Portail captif | adresse ABIB ou Fedora | adresse IP | Réglages, Réseau |
| Micrologiciels | LVFS | adresse IP ; rapport uniquement sur accord | Réglages, Mises à jour |

- **VIE-001** : des captures de 24 h sur trois jours, avec redémarrage et changement de réseau, NE DOIVENT montrer aucune destination internet hors de ce tableau. → S1
- **VIE-002** : aucun identifiant stable de machine ou de personne NE DOIT être envoyé à un service internet par ABIB. Sur le réseau local, l'adresse MAC reste stable par réseau (RES-006). → S1
- **VIE-003** : un rapport de panne DOIT être montré en entier, modifiable, avant tout envoi. L'envoi est toujours un geste. → S2
- **VIE-004** : les données du Témoin, du Fil et de la Recherche DOIVENT rester sur la machine, lisibles par leur seul propriétaire, avec une durée de conservation affichée. → revue
- **VIE-005** : « Tout oublier » DOIT exister pour chaque historique et agir immédiatement. → S3
- **VIE-006** : le canal pionnier PEUT envoyer un bulletin de santé, uniquement après accord, avec cinq champs publiés : version, modèle, démarrage réussi ou non, nombre de pannes de composants, retour arrière. → revue

## Cadre légal

Au Sénégal, la loi n° 2008-12 sur les données personnelles et la CDP s'appliquent. Sa réforme était encore en discussion fin 2026. En Europe, le RGPD. ABIB vise la situation la plus simple : ne pas recevoir de données. Tout service qui en recevrait (forum, bulletin de santé, rapports) demande une analyse avant ouverture. Ce paragraphe n'est pas un avis juridique.

## Scénarios

### VIE-S1 : trois jours d'écoute
Étant donné une installation neuve, sans application ouverte,
quand on capture son trafic trois jours sur deux réseaux,
alors chaque destination internet figure au tableau et aucun identifiant envoyé par ABIB ne se retrouve d'un réseau à l'autre.

### VIE-S2 : rapport contenant un nom
Étant donné un rapport dont une ligne contient un nom de fichier,
quand l'utilisateur l'efface dans l'aperçu,
alors le fichier envoyé ne le contient plus.

### VIE-S3 : tout oublier
Étant donné 30 jours d'historique du Témoin,
quand l'utilisateur choisit « Tout oublier »,
alors la base est vide, y compris ses fichiers temporaires, sans redémarrage.
