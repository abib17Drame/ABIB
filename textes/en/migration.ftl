# SPDX-License-Identifier: GPL-3.0-or-later

# Liste avant l'installation, à cocher. 60.
migration-avant-documents = My documents are copied to another disk

# Même liste. 60.
migration-avant-favoris = My bookmarks are exported

# Même liste. 60.
migration-avant-mots-de-passe = My passwords are exported or synced

# Même liste. 60.
migration-avant-bitlocker = My BitLocker key is written down

# Même liste. 60.
migration-avant-licences = My software licences are written down

# Fin de l'import. $fichiers : nombre. $taille : poids. 90.
migration-fin = { $fichiers } files copied and read back, { $taille }. The old disk is intact.

# Titre d'un groupe de fichiers non copiés. 60.
migration-raison-en-ligne = Still online, to fetch from their service

# Même endroit. 60.
migration-raison-illisible = Unreadable on the old disk

# Même endroit. 60.
migration-raison-lien = Shortcuts to the old system

# Même endroit. 60.
migration-raison-technique = Display files of the old system

# L'import ne commence pas. 90.
migration-refus-ecriture = The old disk is not read-only. Nothing was copied. Plug it in again.

# L'import ne commence pas. $taille : ce qui manque. 90.
migration-refus-place = { $taille } is missing here. Nothing was copied. Choose fewer folders.

# Une copie relue diffère. $nom : fichier. 90.
migration-refus-difference = The copy of { $nom } differs from the original. It was removed and the import stopped.

# Écriture refusée ici. 90.
migration-refus-disque = This disk no longer accepts writing. The import stopped. The old disk is intact.

# Titre d'une partie. 50.
reprise-titre = Old computer

# Explication. 160.
reprise-dit = Plug in its disk. ABIB copies your folders and reads every copy back. The old disk does not change.

# Bouton. 40.
reprise-commencer = Bring over my files

# Bouton. 24.
retour = Back

# Titre. 40.
disques-titre = Which disk?

# Sous le titre. 60.
lecture-seule = The old disk stays read-only

# Pendant. 40.
disques-cherche = Reading disks…

# Aucun disque. 120.
disques-aucun = No old disk found. Plug it in, then read the list again.

# Refus. 100.
disques-absents = The disk service does not answer. Restart, then try again.

# Disque sans étiquette. 30.
sans-nom = Unnamed disk

# Détail d'un disque. 60.
chiffre = Encrypted by BitLocker

# Bouton. 24.
relire = Read the list again

# Pendant. 40.
ouverture = Opening read-only…

# Refus. 160.
disque-refuse = This disk does not open. If Windows is still asleep on it, restart Windows, shut it down, then try again.

# Titre. 40.
cle-titre = Recovery key

# Explication. 180.
cle-dit = This disk is encrypted. Its key has 48 digits. It is often in your Microsoft account, or printed.

# Nom du champ. 40.
cle = BitLocker key

# Refus. 90.
cle-refusee = This key does not open this disk.

# Bouton. 24.
ouvrir = Open

# Titre. 40.
comptes-titre = Who were you here?

# Aucun compte. 120.
comptes-aucun = No personal folder on this disk. Open it in Files to look for yourself.

# Titre. 40.
choix-titre = What do you want to bring over?

# Un dossier. 30.
genre-documents = Documents

# Un dossier. 30.
genre-images = Pictures

# Un dossier. 30.
genre-bureau = Desktop

# Un dossier. 30.
genre-musique = Music

# Un dossier. 30.
genre-videos = Videos

# Un dossier. 30.
genre-telechargements = Downloads

# Détail d'un dossier. 60.
poids = { $n ->
    [one] { $n } file
   *[other] { $n } files
}, { $taille }

# Détail d'un dossier dont une partie ne se lit pas. 90.
poids-mal-lu = Part of it can't be read. { $n ->
    [one] { $n } readable file, { $taille }
   *[other] { $n } readable files, { $taille }
}

# Détail, avant de savoir. 30.
pesee = Working out the size…

# Bouton. 24.
copier = Copy

# Bouton. 30.
copier-tant = Copy { $taille }

# Bouton éteint. 60.
rien-choisi = Choose at least one folder.

# Titre. 40.
copie-titre = Copying

# Avancement. 90.
copie-avance = { $n } of { $sur } files, { $taille } of { $total }

# Explication. 140.
copie-dit = Every file is read back and compared. You can keep working. Leave the disk plugged in.

# Bouton. 24.
arreter = Stop

# Après un arrêt. 120.
arretee = Copy stopped. What was copied stays. Starting again carries on from there.

# Titre. 40.
fin-titre = Your files are here

# Sous le titre. 60.
fin-sous = { $n } files identical to the original

# Détail. 90.
fin-deja = { $n } files were already here.

# Détail. 120.
fin-renommes = { $n } names were taken. Those copies carry a number.

# Titre d'un groupe. 80.
groupe = { $titre }: { $n }

# Titre d'une partie. 40.
fin-suite = What next

# Bouton. 30.
voir = Open my documents

# Bouton. 24.
fini = Finish

# L'ancien disque a été débranché en route. 140.
migration-refus-partie = The old disk is gone. Not everything was copied. Plug it back in and start again: what arrived stays.

# Titre quand des fichiers n'ont pas pu être lus. 40.
fin-titre-incomplete = Not everything came across

# Sous ce titre. $n : fichiers ou dossiers illisibles. 140.
fin-illisibles = { $n ->
    [one] One file or folder cannot be read.
   *[other] { $n } files or folders cannot be read.
 } Do not erase the old disk yet.

# Titre, et ligne. 50.
nav-titre = Bookmarks and passwords

# Sous le titre. 70.
nav-sous = The old browser gives them, the new one receives them

# Partie. 40.
nav-ancien = On the old computer

# Explication. 160.
nav-ancien-dit = Export two files: the bookmarks and the passwords. Put them on a USB drive.

# Un navigateur et ses gestes. 200.
nav-un = { $nom }: { $gestes }

# Gestes. 160.
nav-chrome = open chrome://bookmarks, then chrome://password-manager/settings. Choose Export each time.

# Gestes. 160.
nav-edge = open edge://favorites, then the passwords in the settings. Choose Export each time.

# Gestes. 160.
nav-firefox = open about:logins, then the Export menu. For bookmarks, open Manage bookmarks.

# Gestes. 160.
nav-brave = open brave://bookmarks, then brave://password-manager/settings. Choose Export each time.

# Gestes. 160.
nav-opera = open opera://bookmarks, then the passwords in the settings. Choose Export each time.

# Gestes. 160.
nav-safari = open the File menu, then Export. Tick bookmarks and passwords.

# Limite. 200.
nav-ferme = If the old system no longer starts, its passwords stay locked. ABIB does not open them, even for you.

# Partie. 40.
nav-ici = Here

# Explication. 160.
nav-ici-dit = Connect the drive. Firefox asks for a bookmarks file, then for a passwords file.

# Bouton. 40.
nav-importer = Open the Firefox import

# Refus. 120.
nav-absent = Firefox is not installed. Add it from the store, or use the import of your browser.

# Danger. 160.
nav-clair = The passwords file can be read without a key. Delete it everywhere as soon as the import is done.
