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

# Titre. 30.
copie-titre = Backup

# Service absent. 90.
copie-arretee = The backup service does not answer. Your existing backups are intact.

# Une autre opération tourne. 80.
copie-occupee = A copy is already running. Wait for it to finish, then try again.

# Travail en cours. 40.
copie-attente = One moment…

# Date qui n'existe pas. 20.
copie-jamais = never

# Aucune destination. 200.
copie-aucune = Your documents exist only here. One external drive is enough to get them back after a theft or a failure.

# Bouton. 40.
copie-commencer = Choose where to back up

# Bouton et titre. 40.
copie-rouvrir = Reopen a backup

# Bouton. 40.
copie-autre = Add a destination

# Bouton. 40.
copie-laisses = What is not backed up

# Lien. 15.
copie-retour = Back

# État sous le nom. 40.
copie-etat-prete = Ready

# État sous le nom. 60.
copie-etat-absente = Not connected. The copy starts by itself on return.

# État sous le nom. 40.
copie-etat-en-cours = Copy in progress

# État sous le nom. 60.
copie-etat-cle-a-confirmer = The key is not copied back yet. Nothing starts before.

# Première date. $terminee : date. 80.
copie-date-terminee = Last backup finished: { $terminee }

# Deuxième date. $echantillon : date. 80.
copie-date-echantillon = Sample read back and compared: { $echantillon }

# Troisième date, la seule qui dise « vérifiée ». $complete : date. 80.
copie-date-complete = Backup verified in full: { $complete }

# Échecs depuis le dernier succès. $n : nombre, $cause : phrase. 180.
copie-echecs = { $n ->
    [one] The last attempt failed.
   *[other] The last { $n } attempts failed.
} { $cause }

# Bouton. 30.
copie-faire = Back up now

# Bouton. 30.
copie-retrouver = Get files back

# Bouton. 30.
copie-verifier = Read everything back

# Bouton. 30.
copie-arreter = Stop the copy

# Étape. $part : nombre de 0 à 100. 60.
copie-etape-copie = Copying your documents, { $part }%

# Étape. $part : nombre de 0 à 100. 60.
copie-etape-relecture = Reading a sample back, { $part }%

# Étape. $part : nombre de 0 à 100. 60.
copie-etape-allegement = Tidying old versions, { $part }%

# Étape. $part : nombre de 0 à 100. 60.
copie-etape-verification = Reading the whole backup back, { $part }%

# Étape. $part : nombre de 0 à 100. 60.
copie-etape-restauration = Bringing your files back, { $part }%

# Fin. 60.
copie-fin-prete = Done. The dates are up to date.

# Fin. 90.
copie-fin-echec = The operation stopped. The cause is written below. Earlier copies are intact.

# Fin. 90.
copie-fin-annulee = Stopped. Earlier copies are intact.

# Fin d'une restauration. $ou : dossier. 160.
copie-reprise-ici = Your files are back in “{ $ou }”.

# Lien. 30.
copie-retirer = Forget

# Avant de retirer. 200.
copie-retirer-dit = The copies already made stay on the drive. Without your written key, nobody can reopen them, not even you.

# Bouton. 30.
copie-garder = Keep this backup

# Bouton. 30.
copie-retirer-oui = I have the key, forget it

# Fait. 60.
copie-retiree = This computer forgot the destination.

# Titre. 40.
copie-choisir-titre = Where to keep the copy

# Sous le titre. 200.
copie-choisir-dit = The copy is encrypted, then read back. Pick a place you keep away from the computer.

# Sous le titre. 200.
copie-rouvrir-dit = Say where the backup from your old computer is. You need its key.

# Sous le nom d'un disque. $taille : taille. 40.
copie-libre = { $taille } free

# Sous le nom d'un partage. 40.
copie-partage = Network share

# Rien de branché. 140.
copie-aucun-disque = Plug in an external drive, or open a share in Files. It will show up here.

# Choix. 40.
copie-service = An online storage

# Sous le choix. 90.
copie-service-detail = S3 compatible, with the provider you choose. It cannot read your files.

# Sous le titre. 160.
copie-service-dit = Your provider gives these three lines. ABIB has no storage of its own.

# Champ. 30.
copie-adresse = Address

# Exemple dans le champ. 60.
copie-adresse-indice = https://server/folder

# Champ. 30.
copie-acces = Access key ID

# Champ. 30.
copie-secret = Secret access key

# Bouton. 40.
copie-service-suite = Use this storage

# Refus. 90.
copie-service-manque = The address starts with https:// and the two other lines are required.

# Champ. 30.
copie-cle = Backup key

# Aide du champ. 60.
copie-cle-indice = Six groups of five characters

# Sous le titre. 160.
copie-lire-dit = Type the key from your paper. Dashes and capitals do not matter.

# Bouton. 40.
copie-ouvrir = Open the backup

# Fait. 80.
copie-rouverte = Backup open. You can get your files back.

# Titre. 40.
copie-cle-titre = Write this key down

# Sous le titre. 200.
copie-cle-dit = It alone opens your backup after a theft. ABIB shows it once. Keep it away from the computer.

# Bouton. 40.
copie-cle-notee = I wrote it down

# Bouton. 40.
copie-imprimer = Print the sheet

# Lien. 30.
copie-copier = Copy the key

# Fait. 90.
copie-copiee = Key copied. Paste it into a password manager, on another device.

# Limite. 140.
copie-cle-perdue = Lost key, lost backup. Nobody can recover it.

# Fin de la feuille imprimée. $cle : clé. 80.
copie-cle-feuille = Key of this backup: { $cle }

# Fait. 80.
copie-imprimee = Sheet sent to the printer. Check that it is readable.

# Échec. 90.
copie-impression-ratee = The printer did not take the sheet. Write the key by hand.

# Titre et bouton. 40.
copie-retaper-titre = Copy the key back

# Sous le titre. 160.
copie-retaper-dit = Type it from your paper. This proves it is written correctly.

# Bouton. 40.
copie-confirmer = Check the key

# Fait. 120.
copie-confirmee = Key checked. The first copy starts on the next pass, or right away if you press.

# Titre. 40.
copie-versions-titre = Which date to go back to

# Liste vide. 60.
copie-versions-vide = No finished copy here.

# Lien. 30.
copie-versions-retour = Other dates

# Sous une date. $n : nombre. 40.
copie-fichiers = { $n ->
    [one] { $n } file
   *[other] { $n } files
}

# Titre. 40.
copie-dossier-titre = Pick what comes back

# Sous un nom. 20.
copie-dossier = Folder

# Liste vide. 40.
copie-dossier-vide = This folder was empty.

# Rangée. 40.
copie-remonter = Folder above

# Bouton. 40.
copie-tout-reprendre = Get everything back

# Bouton. 40.
copie-reprendre-dossier = Get this folder back

# Titre. 40.
copie-facon-titre = Where to put these files

# Choix. 40.
copie-a-cote = In a new folder

# Sous le choix. 90.
copie-a-cote-dit = Nothing is touched. You compare, then keep what you want.

# Choix. 40.
copie-manquants = Only what is missing

# Sous le choix. 90.
copie-manquants-dit = Files already there stay as they are.

# Choix. 40.
copie-remplacer = Replace what is there

# Sous le choix. 120.
copie-remplacer-dit = Today's state is first added to the backup, then overwritten.

# Bouton. 40.
copie-restaurer = Bring these files back

# Titre. 40.
copie-laisses-titre = What is not backed up

# Sous le titre. 160.
copie-laisses-dit = Everything else in your home folder goes into the copy, settings included.

# Raison, sous un chemin. 70.
copie-laisse-caches = Temporary files, rebuilt on their own

# Raison, sous un chemin. 70.
copie-laisse-corbeille = Trash

# Raison, sous un chemin. 70.
copie-laisse-applications = Apps, to install again

# Raison, sous un chemin. 70.
copie-laisse-cle = The key of this backup

# Raison, sous un chemin. 70.
copie-laisse-machine-allumee = Virtual machine running. Shut it down to copy it

# Raison, sous un chemin. 70.
copie-laisse-autre-disque = Another drive is mounted here

# Raison, sous un chemin. 70.
copie-laisse-illisible = File the system could not read

# Titre d'avis : la liste des destinations est perdue. 60.
sauvegarde-avis-registre = The list of your backups was damaged

# Corps du même avis. 120.
sauvegarde-avis-registre-suite = Your copies are intact. Reopen them with their key in Settings, Storage and Thread.

# « Remplacer » toucherait une machine virtuelle allumée. 120.
erreur-sauvegarde-machine = A virtual machine is running. Shut it down first, or restore alongside. Nothing was overwritten.

# « Remplacer » toucherait un fichier qui n'a pas pu être copié avant. 120.
erreur-sauvegarde-ecraserait = One of the files to replace cannot be copied first. Restore alongside. Nothing was overwritten.

# Une sauvegarde existe déjà à cet endroit. 120.
erreur-sauvegarde-deja-la = A backup is already here. Reopen it with its key, or start a new one beside it.

# Troisième date quand des fichiers sont abîmés depuis. $complete : date. 80.
copie-date-saine = Last full read without a fault: { $complete }

# Alerte sous une destination dont des fichiers sont abîmés. 120.
copie-abimee = Some files in this copy are damaged. Start a copy on another disk.

# Bouton. 40.
copie-abimes = See the damaged files

# Titre. 40.
copie-abimes-titre = Damaged files

# Sous le titre. 160.
copie-abimes-dit = These files cannot be read back from the copy. Those in your home folder are not affected.

# Un contrôle partiel a trouvé un dommage. 160.
copie-abimes-inconnus = The quick check found damage. Read everything back to know which files are affected.

# Bouton : une sauvegarde neuve près d'une ancienne. 40.
copie-neuve-a-cote = Start beside it

# Sous les deux boutons. 120.
copie-neuve-a-cote-dit = The old backup stays intact in its folder. The new one will have its own key.
