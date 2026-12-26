# RES : réseau

Statut : Proposée · Lot 2 · Dépend de : NetworkManager, [Vie privée](../02-securite/vie-privee.md)

## But
Se connecter partout, comprendre ce qui bloque.

## Exigences
- **RES-001** : un réseau connu DOIT être rejoint en moins de 5 s après la sortie de veille. → mesure
- **RES-002** : un portail captif DOIT être détecté en moins de 5 s et ouvert dans une fenêtre isolée, sans les cookies du navigateur. → S1
- **RES-003** : les réseaux d'entreprise et d'université (802.1X : PEAP, TTLS, TLS) DOIVENT se régler sans terminal, avec autorité de certification, nom du serveur attendu et identité externe anonyme quand la méthode le permet. → S2
- **RES-004** : la vérification du certificat NE DOIT PAS être désactivable par un bouton. → S2
- **RES-005** : en cas d'échec, l'interface DOIT dire à quelle étape : signal, mot de passe, adresse, passerelle, noms, internet. → S3
- **RES-006** : l'adresse MAC DOIT être aléatoire et stable par réseau. → revue
- **RES-007** : WireGuard et OpenVPN DOIVENT s'importer depuis un fichier. Le mode strict bloque tout hors du tunnel, DNS compris. → S4
- **RES-008** : le DNS chiffré est proposé, avec le nom du fournisseur. Il n'est pas imposé, car il change qui voit les requêtes. → revue
- **RES-009** : le pare-feu DOIT bloquer les connexions entrantes. Un réseau peut être déclaré de confiance pour l'impression et le partage. → revue
- **RES-010** : téléphone en USB, modem 4G ou 5G et partage de connexion DOIVENT marcher sans réglage manuel quand l'opérateur est dans la base publique. → revue
- **RES-011** : créer un point d'accès DOIT être possible, avec échéance. → revue
- **RES-012** : un mot de passe Wi-Fi DOIT pouvoir être montré en QR à une personne proche, après authentification. → revue

## Diagnostic
```text
Signal          bon
Mot de passe    accepté
Adresse         reçue
Passerelle      répond
Noms            ne répond pas      ← ici
Internet        non testé
```
Une action par cause. Ici : « Utiliser un autre serveur de noms pendant 1 heure ».

## Scénarios
### RES-S1 : hôtel
Étant donné un Wi-Fi à portail, quand on s'y connecte, alors la page s'ouvre seule, isolée, et se ferme quand internet répond.
### RES-S2 : faux réseau d'université
Étant donné un point d'accès du même nom, avec un certificat d'une autre autorité puis d'un autre nom de serveur, quand la machine le rencontre, alors ni mot de passe ni identité réelle ne partent et le refus est expliqué. Un certificat renouvelé par la bonne autorité est accepté.
### RES-S3 : noms en panne
Étant donné un DNS muet, quand une page ne s'ouvre pas, alors le diagnostic désigne « Noms » en moins de 5 s.
### RES-S4 : tunnel perdu
Étant donné un VPN strict, quand le tunnel tombe, alors une capture ne montre aucun paquet hors du tunnel.
