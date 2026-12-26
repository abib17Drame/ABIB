# Lot 0 : faisabilité

Statut : Proposée

Avant tout composant, cinq épreuves peuvent invalider une décision. Leur code est jetable. Chacune rend une page : ce qui a été fait, mesures brutes, verdict. Les seuils sont fixés avant l'épreuve et ne bougent pas après.

| Épreuve | Question | Seuil de réussite | Si échec |
|---|---|---|---|
| **F1 Image** | Peut-on construire, signer, installer, mettre à jour et revenir ? | trois images successives ; 100 interruptions en machine virtuelle ; 30 allers-retours de données ; zéro perte ; image non signée refusée | Fedora Atomic existante, puis Debian avec instantanés |
| **F2 Bureau** | Une barre et une recherche ABIB tiennent-elles sur `cosmic-comp` non modifié ? | 200 ouvertures sans perte de focus ; 50 branchements d'écran ; zéro perte de session ; Recherche en moins de 150 ms ; marche encore après une montée de version de COSMIC | garder `cosmic-panel` avec des applets ABIB |
| **F3 Accès** | Orca lit-il une fenêtre libcosmic ? | liste, champ, bouton, réglage et changement d'état annoncés ; parcours clavier complet ; saisie de la phrase du disque guidée par le son ; avis d'un utilisateur aveugle | Plasma et QML |
| **F4 Disque** | Btrfs et le Fil résistent-ils sur un petit SSD ? | 97 % plein, 100 coupures réelles, zéro volume perdu, connexion possible | ext4 et copies |
| **F5 Témoin** | Peut-on compter et couper par application sans gêner ? | 5 % d'écart, coupure en 500 ms, moins de 2 % de débit | compteur sans coupure |

## Questions à trancher en passant

1. Le mécanisme de STO-009 protège-t-il les identités lors d'un retour automatique ?
2. La politique de signature est-elle appliquée à l'installation comme à la mise à jour ?
3. `greenboot` fonctionne-t-il avec la version de bootc et de GRUB retenue ?
4. Comment livrer les Flatpaks de base dans l'ISO sans réseau ?
5. Les protocoles de `cosmic-comp` sont ouverts aux clients non isolés d'après son code : le confirmer par un essai et surveiller ce point à chaque version.
7. Les préférences de `systemd-oomd` protègent-elles la Barre et la fenêtre active ?
8. Que montre COSMIC Store avant une installation ?
6. Mémoire réelle au repos : les mesures publiées pour COSMIC vont de 500 à 880 Mo selon les sources.

## Moyens

Construire des images demande plusieurs dizaines de gigaoctets libres. Le poste de travail actuel avait 14 Go libres sur 233 le 26 décembre 2026 : prévoir un disque dédié ou construire en intégration continue. Les coupures réelles se font sur un disque sacrifiable, jamais sur ce poste.

## Sortie

Un ADR confirme ou remplace chaque décision concernée. Le lot 1 ne commence qu'avec F1, F2 et F3 tranchées.
