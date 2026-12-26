# SPDX-License-Identifier: GPL-3.0-or-later

# Dossier créé par une restauration. $date : 2026-12-26 10h30. 40.
sauvegarde-dossier-restaure = Restored on { $date }

# Titre d'avis : disque branché pour la première fois. $nom : nom du disque. 60.
sauvegarde-avis-disque = “{ $nom }” can keep a copy of your documents

# Corps du même avis. 120.
sauvegarde-avis-disque-suite = The copy is encrypted. To start: Settings, Storage and Thread.

# Titre d'avis mensuel : aucune sauvegarde depuis 30 jours. 60.
sauvegarde-avis-ancienne = No backup for more than 30 days

# Corps du même avis. 120.
sauvegarde-avis-ancienne-suite = Plug in your backup disk. The copy starts by itself.

# Titre d'avis mensuel : la vérification complète est proposée. 60.
sauvegarde-avis-verifier = Your backup can be read back in full

# Corps du même avis. 120.
sauvegarde-avis-verifier-suite = It takes long, but it is the only proof that everything reads. Settings, Storage and Thread.

# Titre d'avis important : des fichiers de la sauvegarde sont abîmés. $nom : nom de la destination. 60.
sauvegarde-avis-abimee = The backup “{ $nom }” has damaged files

# Corps du même avis. 120.
sauvegarde-avis-abimee-suite = The list is in Settings, Storage and Thread. Start a copy on another disk.

# Destination débranchée ou partage absent. 90.
erreur-sauvegarde-absente = The destination is not here. Plug in the disk or connect the share.

# Débranché pendant le travail. 90.
erreur-sauvegarde-debranchee = The destination left during the copy. Earlier backups are intact.

# Clé refusée par le dépôt. 90.
erreur-sauvegarde-cle = This key does not open this backup. Check each group of five characters.

# Plus de place sur la destination. 90.
erreur-sauvegarde-place = The destination is full. Free some space on it or choose another.

# Plus de place sur cette machine. 90.
erreur-sauvegarde-place-locale = This computer has no space left to prepare the backup.

# La destination refuse l'écriture. 90.
erreur-sauvegarde-refus = The destination refuses writing. Check its permissions or its lock switch.

# Service en ligne injoignable. 90.
erreur-sauvegarde-reseau = The backup service does not answer. The copy will resume with the network.

# Un autre programme tient le dépôt. 90.
erreur-sauvegarde-occupee = Another computer is using this backup. Try again when it is done.

# Aucun dépôt à cet endroit. 90.
erreur-sauvegarde-introuvable = No backup at this place.

# Contenu altéré. 90.
erreur-sauvegarde-abimee = Some files in this backup cannot be read back.

# restic manque dans le système. 90.
erreur-sauvegarde-outil-absent = The backup tool is missing from this system version.

# Chemin ou version refusés. 90.
erreur-sauvegarde-chemin = This path leaves your home folder. Nothing was done.

# Sauvegarde demandée avant la preuve de la clé. 90.
erreur-sauvegarde-non-confirmee = First type the key written on your paper. Without it, the backup would be lost.

# Cause inconnue. 90.
erreur-sauvegarde-inconnue = The backup failed and the cause is unknown. The log keeps the detail.

# Feuille à imprimer, et LISEZ-MOI.txt posé à côté du dépôt. $lieu : adresse du dépôt. Une page.
sauvegarde-procedure =
    Reading this backup without ABIB

    You need a computer, the free program restic and the key written on your paper.
    restic can be downloaded from restic.net, for Windows, macOS and Linux.

    1. Open a terminal in the folder that holds this text, then type:
    restic -r "{ $lieu }" snapshots
    2. Give the key, dashes included. The list of dates appears.
    3. To get everything back into a new folder:
    restic -r "{ $lieu }" restore latest --target recovered-documents
    4. To read back and check the whole backup:
    restic -r "{ $lieu }" check --read-data

    Without the key, nobody can open these files, not even us.
