# Débat entre IA

26 décembre 2026. Participants : Claude (arbitre et rédacteur), Codex (OpenAI), agy (Google). Deux tours. Au premier, même énoncé, réponses séparées, sans l'avis de Claude. Au second, chacun reçoit la réponse de l'autre, la position de Claude à attaquer et une précision du fondateur : l'accès à internet au Sénégal est bon, il ne doit pas être traité comme une contrainte.

## Positions

| Sujet | Codex, tour 1 | agy, tour 1 | Après confrontation | Retenu |
|---|---|---|---|---|
| Base | Debian 13 modifiable | Fedora bootc | accord sur Fedora bootc | ADR-001 |
| Bureau | Plasma personnalisé | COSMIC tel quel | COSMIC et interface maison, sous condition | ADR-003 |
| Disque | Btrfs | ext4 | Btrfs avec exclusions | ADR-005 |
| Chiffrement | LUKS2 par phrase | idem | accord | ADR-006 |
| IA | règles d'abord, modèle facultatif | modèles à la demande | accord | ADR-009 |
| Couleurs | papier crème, vert profond | papier crème, terre cuite | non rediscuté avec eux | **rejeté**, voir plus bas |

## Apports repris

**De Codex** : les réglages à durée de vie, devenus les Échéances ; `/var` partagé entre versions, donc migrations testées dans les deux sens ; tests d'acceptation protégés ; refus des slogans absolus ; licence non commerciale de NLLB.

**D'agy** : le lien entre fenêtre active et historique, à l'origine du Fil et du Témoin ; correctif isolé sur base figée ; clavier faux au déverrouillage du disque ; saturation de Btrfs ; tests par le système de types.

## Corrigé par l'arbitre

| Proposition | Problème | Correction |
|---|---|---|
| Fond crème, accent terre cuite ou vert | défaut actuel des modèles, relevé par deux sources | direction « la couleur informe » |
| Atkinson Hyperlegible Next (agy) | pas de largeur étroite | Noto Sans, ADR-011 |
| Clone après enregistrement (agy) | l'alerte arrive après l'écriture : l'original serait perdu | clone de départ, voir [FIL](../04-fonctions/fil.md) |
| `fanotify` avec privilèges (agy) | service privilégié évitable | `inotify` et `FICLONE` sans privilège |
| Veille puis hibernation (agy) | bloquée sous Secure Boot | extinction propre, voir [ENE](../04-fonctions/energie.md) |
| Domaine affiché en direct (agy) | inconnu si l'application a son DNS chiffré | limite affichée, voir [TEM](../04-fonctions/temoin.md) |
| Accent limité à 8 % des pixels, densité de 35 % (agy) | un nombre facile à satisfaire sans rien améliorer | contrôle du sens de chaque couleur |
| Centre de réglages complet (Claude) | trop de plomberie | partage avec `cosmic-settings` |
| « Rien ne casse, tout s'annule » (Claude) | promesse absolue, attaquée par Codex | trois engagements avec limites |

## Restes de désaccord

agy juge Btrfs risqué sur les SSD d'entrée de gamme. Codex craint les pertes de focus. Les épreuves F4 et F2 du [lot 0](../06-projet/lot-0.md) tranchent, pas un vote.

## Troisième tour : relecture

Codex et agy ont relu les specs dans des sessions neuves, sans le résumé de l'auteur. Codex a lu le dossier entier : 24 constats, presque tous retenus. agy a lu des extraits : 30 constats, dont une partie visait des fichiers qu'il n'avait pas reçus.

**Corrigé grâce à Codex** : compte supprimé qui revenait après un retour arrière ; effacement possible par un voleur depuis le Secours ; chiffrement facultatif impossible à garantir ; clé volée capable de se maintenir ; inspection qui écrivait sur le disque ; restauration en concurrence avec une écriture ; sauvegarde dite « vérifiée » sur un échantillon ; coupure réseau levée par une panne.

**Corrigé grâce à agy** : `œ` écrasé par le clavier ; extinction sur batterie bloquée par une question ; bascule de secours incomplète ; boutons d'alimentation comptés comme claviers ; réglage Wi-Fi délégué à une page trop permissive ; envois en ligne montrés une seule fois.

**Vérifié et écarté** : selon agy, des unités systemd n'auraient pas accès aux protocoles de `cosmic-comp`. Le code montre qu'ils sont ouverts à tout client non isolé.

**Identité** : interrogés séparément sur le logo, les trois ont proposé la même règle de forme, pièce fixe à angles droits et pièce mobile arrondie, et l'idée d'un « b » qui se répond à lui-même. L'accord est encourageant et ne prouve rien. Le dessin retenu est décrit dans [Identité](../03-design/identite.md).

## Quatrième tour : les images

Codex a jugé les maquettes et les textes du design, agy les textes seuls. Changé ensuite : la recherche web n'est plus la ligne la plus proche du champ ; la progression n'est plus jaune ; un trou d'historique occupe sa place dans la liste ; les hachures ne passent plus sous du texte ; un réglage modifiable a un contour ; un retour provisoire annonce la valeur qui reviendra ; le démarrage part de pièces déjà visibles ; cinq icônes redessinées, deux ajoutées ; le jaune de l'écran verrouillé s'efface à la première touche.

Écarté : agy affirme qu'un fichier `.odt` ne contient pas son nombre de pages. Le format prévoit cette information (`meta:page-count`). Gardé malgré la critique : le signe agrandi en fond d'écran, ton sur ton.

Les images corrigées n'ont pas été relues une seconde fois par les deux autres.

## Cinquième tour : icônes et décisions

**Icônes.** Codex a classé les 26 premières : 7 fortes, 9 correctes, 5 banales, 5 obscures. Il a montré que quatre partageaient le même squelette. Les fortes avaient presque toutes un demi-disque : c'est devenu la règle du second jeu. Son idée de décaler toutes les pièces de deux unités a été écartée, car un verrou décalé paraît ouvert. Trois lectures à l'aveugle ont ensuite servi de crible.

**Décisions.** agy a contesté les ADR 003, 004, 006, 007 et 008. Retenu : construire les surfaces une par une, proposer une solution en amont pour la session, écrire à quelle condition le TPM devient le choix par défaut, comparer les deux formes du navigateur. Écarté : ajouter des pilotes hors arbre, qui casseraient la chaîne signée.
