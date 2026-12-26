# ECH : échéances

Statut : Proposée · Lot 3 · Dépend de : [Contrats](../01-architecture/contrats.md), [Composants](../03-design/composants.md)

## But
Changer quelque chose « pour un moment » et ne pas avoir à s'en souvenir. Idée apportée par Codex pendant le [débat](../08-references/debat.md).

## Conditions
| Condition | Exemple |
|---|---|
| Durée | 15 min, 1 h, 3 h |
| Heure | jusqu'à 18:00, jusqu'à demain matin |
| Périphérique | jusqu'au débranchement de l'écran, du casque |
| Lieu réseau | tant que je suis sur « UCAD » |
| Application | jusqu'à la fermeture de Zoom |
| Session | jusqu'à la déconnexion |

## Réglages acceptés en v1
Luminosité, volume et sortie son, ne pas déranger, veille, profil d'énergie, thème, taille du texte, disposition des écrans, clavier, coupure réseau d'une application, suspension du Fil, réseau désactivé.

Exclus : comptes, chiffrement, suppression, installation, permissions accordées.

## Exigences
- **ECH-001** : tout réglage accepté DOIT proposer une échéance par le même geste : clic secondaire, `Maj+Entrée` ou appui long. → S1
- **ECH-002** : plusieurs réglages DOIVENT pouvoir partager une échéance et revenir ensemble. → S1
- **ECH-003** : si l'utilisateur change à la main un réglage provisoire, sa dernière décision gagne et l'échéance de ce réglage s'annule. → S2
- **ECH-004** : une échéance dépassée machine éteinte DOIT être traitée au démarrage suivant, avant l'affichage. → S3
- **ECH-005** : si une valeur ne peut pas être rétablie, l'utilisateur DOIT savoir laquelle et pourquoi. → S4
- **ECH-006** : deux échéances sur un même réglage : la plus récente s'applique, puis on revient à la valeur permanente et non à la valeur provisoire précédente. → S5
- **ECH-007** : la fin DOIT être silencieuse, sauf si elle surprendrait (retour du son, écran qui change). Une fin prévisible est annoncée 1 min avant. Une fin par débranchement ne peut pas l'être : si le retour enverrait du son vers des haut-parleurs, le son DOIT rester coupé jusqu'à un geste. → S7
- **ECH-008** : l'horloge utilisée DOIT résister à un changement d'heure ou de fuseau. Une durée se compte en temps écoulé, une heure se compte en heure locale. → S6

## États
`Permanent → Provisoire → Rétabli`. Depuis `Provisoire` : `Prolongé`, `Gardé` (devient permanent), `Remplacé` (changement manuel), `En échec`.

L'état d'origine est écrit et synchronisé sur le disque **avant** l'application du nouveau.

## À l'écran
La ligne du réglage porte des hachures en marge, sa fin et la valeur qui reviendra. La Barre affiche « ╱╱ 3 » si des échéances courent. `Super+T` les liste : valeur actuelle, valeur qui reviendra, fin, « Garder », « Rétablir maintenant ».

## Scénarios
### ECH-S1 : le cours
Étant donné un vidéoprojecteur branché, quand l'enseignante choisit « Présentation, jusqu'au débranchement » puis débranche, alors avis, veille et luminosité reviennent ensemble en moins de 2 s, et le son revient selon ECH-007.
### ECH-S2 : reprise en main
Étant donné une luminosité à 100 % pour 1 h, quand on la met à 60 % après 10 min, alors elle reste à 60 % après l'heure.
### ECH-S3 : batterie vide
Étant donné « ne pas déranger jusqu'à 18:00 », quand la machine meurt à 17:00 et redémarre à 19:00, alors les avis sont actifs dès l'ouverture.
### ECH-S4 : casque absent
Étant donné une sortie son provisoire dont l'originale a disparu, quand l'échéance tombe, alors la sortie par défaut est utilisée et une ligne l'indique.
### ECH-S5 : empilement
Étant donné une valeur permanente 50, puis 80 pour 2 h, puis 100 pour 1 h, quand la dernière échéance tombe, alors la valeur est 50.
### ECH-S6 : voyage
Étant donné une échéance de 2 h et une autre à 18:00, quand le fuseau avance d'une heure, alors la première dure toujours 2 h et la seconde suit la nouvelle heure locale.
### ECH-S7 : conversation privée
Étant donné « sortie casque jusqu'au débranchement » et un appel en cours, quand le casque est arraché, alors rien ne sort des haut-parleurs et un avis propose de reprendre le son.
