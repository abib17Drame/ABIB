# SPDX-License-Identifier: GPL-3.0-or-later

# Dossier créé par une restauration. $date : 2026-12-26 10h30. 40.
sauvegarde-dossier-restaure = Restauré le { $date }

# Titre d'avis : disque branché pour la première fois. $nom : nom du disque. 60.
sauvegarde-avis-disque = « { $nom } » peut garder une copie de tes documents

# Corps du même avis. 120.
sauvegarde-avis-disque-suite = La copie est chiffrée. Pour commencer : Réglages, Stockage et Fil.

# Titre d'avis mensuel : aucune sauvegarde depuis 30 jours. 60.
sauvegarde-avis-ancienne = Pas de sauvegarde depuis plus de 30 jours

# Corps du même avis. 120.
sauvegarde-avis-ancienne-suite = Branche ton disque de sauvegarde. La copie part toute seule.

# Titre d'avis mensuel : la vérification complète est proposée. 60.
sauvegarde-avis-verifier = Ta sauvegarde peut être relue en entier

# Corps du même avis. 120.
sauvegarde-avis-verifier-suite = C'est long, mais c'est la seule preuve que tout se relit. Réglages, Stockage et Fil.

# Titre d'avis important : des fichiers de la sauvegarde sont abîmés. $nom : nom de la destination. 60.
sauvegarde-avis-abimee = La sauvegarde « { $nom } » a des fichiers abîmés

# Corps du même avis. 120.
sauvegarde-avis-abimee-suite = Leur liste est dans Réglages, Stockage et Fil. Commence une copie sur un autre disque.

# Destination débranchée ou partage absent. 90.
erreur-sauvegarde-absente = La destination n'est pas là. Branche le disque ou connecte le partage.

# Débranché pendant le travail. 90.
erreur-sauvegarde-debranchee = La destination est partie pendant la copie. Les sauvegardes d'avant sont intactes.

# Clé refusée par le dépôt. 90.
erreur-sauvegarde-cle = Cette clé n'ouvre pas cette sauvegarde. Vérifie chaque groupe de cinq signes.

# Plus de place sur la destination. 90.
erreur-sauvegarde-place = La destination est pleine. Libère de la place dessus ou choisis-en une autre.

# Plus de place sur cette machine. 90.
erreur-sauvegarde-place-locale = Cette machine n'a plus de place pour préparer la sauvegarde.

# La destination refuse l'écriture. 90.
erreur-sauvegarde-refus = La destination refuse l'écriture. Vérifie ses droits ou son verrou.

# Service en ligne injoignable. 90.
erreur-sauvegarde-reseau = Le service de sauvegarde ne répond pas. La copie reprendra avec le réseau.

# Un autre programme tient le dépôt. 90.
erreur-sauvegarde-occupee = Une autre machine utilise cette sauvegarde. Réessaie quand elle aura fini.

# Aucun dépôt à cet endroit. 90.
erreur-sauvegarde-introuvable = Aucune sauvegarde à cet endroit.

# Contenu altéré. 90.
erreur-sauvegarde-abimee = Des fichiers de cette sauvegarde ne se relisent pas.

# restic manque dans le système. 90.
erreur-sauvegarde-outil-absent = L'outil de sauvegarde manque dans cette version du système.

# Chemin ou version refusés. 90.
erreur-sauvegarde-chemin = Ce chemin sort du dossier personnel. Rien n'a été fait.

# Sauvegarde demandée avant la preuve de la clé. 90.
erreur-sauvegarde-non-confirmee = Retape d'abord la clé écrite sur ton papier. Sans elle, la sauvegarde serait perdue.

# Cause inconnue. 90.
erreur-sauvegarde-inconnue = La sauvegarde a échoué et la cause est inconnue. Le journal garde le détail.

# Feuille à imprimer, et LISEZ-MOI.txt posé à côté du dépôt. $lieu : adresse du dépôt. Une page.
sauvegarde-procedure =
    Relire cette sauvegarde sans ABIB

    Il faut un ordinateur, le logiciel libre restic et la clé écrite sur ton papier.
    restic se télécharge sur restic.net, pour Windows, macOS et Linux.

    1. Ouvre un terminal dans le dossier qui contient ce texte, puis tape :
    restic -r "{ $lieu }" snapshots
    2. Donne la clé, tirets compris. La liste des dates s'affiche.
    3. Pour tout récupérer dans un dossier neuf :
    restic -r "{ $lieu }" restore latest --target Documents-retrouves
    4. Pour relire et contrôler toute la sauvegarde :
    restic -r "{ $lieu }" check --read-data

    Sans la clé, personne ne peut ouvrir ces fichiers, pas même nous.
