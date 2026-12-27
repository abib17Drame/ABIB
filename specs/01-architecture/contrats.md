# Contrats

Statut : Validée

## Règles

- **CTR-001** : préfixe de travail `sn.abib`. Le domaine DOIT être réservé avant la première publication, car le préfixe devient ensuite définitif. Il est défini en un seul endroit du code. → revue
- **CTR-002** : une interface D-Bus porte son numéro : `sn.abib.Fil1`. Un changement incompatible crée `Fil2`, et `Fil1` reste servie pendant deux versions majeures. → lint
- **CTR-003** : le XML d'introspection dans `contrats/` fait foi. Le code Rust en est généré ou comparé à chaque construction. → lint
- **CTR-004** : toute méthode DOIT avoir un délai maximal et une erreur documentée. → lint
- **CTR-005** : une opération de plus d'une seconde DOIT rendre un identifiant d'opération, émettre sa progression et accepter l'annulation. → S1
- **CTR-006** : aucune donnée personnelle (nom de fichier, domaine, texte) NE DOIT passer dans un signal diffusé à tous. → revue
- **CTR-007** : un fichier de configuration porte un numéro de schéma. Une valeur inconnue est conservée à la réécriture. → S2

## Interfaces de la v1

| Interface | Bus | Méthodes | Signaux |
|---|---|---|---|
| `sn.abib.Fil1` | session | `Lister(portee, depuis, limite)`, `Apercu(point)`, `Restaurer(point, mode)`, `Suspendre(duree)`, `Oublier(portee)` | `PointAjoute(compte)` |
| `sn.abib.Echeance1` | session | `Appliquer(reglages, condition)`, `Lister()`, `Prolonger(id, condition)`, `Garder(id)`, `Retablir(id)` | `Change(id, etat)` |
| `sn.abib.Temoin1` | système | `Etat(app)`, `Historique(app, depuis)`, `Couper(app)`, `Retablir(app)` | `EtatChange(app, etat)` au seul propriétaire de la session |
| `sn.abib.Maj1` | système | `Verifier()`, `Preparer()`, `Annuler(op)`, `ChoisirDemarrage(version)`, `AccepterRetour()`, `Epingler(oui)`, `Gardes()`, `Etat()` | `Progression(op, etape, valeur)` |
| `sn.abib.Assistant1` | session | `Diagnostiquer(sujet)`, `Interpreter(texte)`, `Arreter()` | `Proposition(demande)` |

## Modèle d'erreur

Une erreur transporte une clé, jamais une phrase :

```text
code         sn.abib.Erreur.Maj.SignatureInvalide
cle          erreur-maj-signature
parametres   { version: "2027.06.1" }
action       reessayer | ouvrir-reglage:<id> | secours | aucune
technique    texte réservé au rapport
```

L'interface traduit la clé selon les règles d'[écriture](../03-design/ecriture.md). Une clé sans texte dans les deux langues fait échouer la construction.

## Types partagés

`AppId` : identifiant Flatpak ou unité systemd. `PointId` : ULID. `Duree` : secondes entières. `Horodatage` : UTC en microsecondes, converti à l'affichage. `Portee` : `app:<AppId>`, `fichier:<chemin>`, `reglage:<cle>`, `systeme`.

## Scénarios

### CTR-S1 : annuler une préparation
Étant donné une mise à jour téléchargée à moitié,
quand l'utilisateur annule,
alors l'opération s'arrête en moins de 2 s et la version courante est intacte.

### CTR-S2 : configuration venue du futur
Étant donné un fichier écrit par la version N+1 avec une clé inconnue,
quand la version N le modifie,
alors la clé inconnue est toujours présente.
