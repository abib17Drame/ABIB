# SPDX-License-Identifier: GPL-3.0-or-later

# Titre. 24.
titre = Rescue

# Sous le titre. 140.
intro = Your disks are open read-only. Each action says what it changes before it starts.

# Titre des deux actions graves. 40.
sans-retour = Cannot be undone

# Action. 40.
precedente = Start the previous version

# Détail. 100.
precedente-detail = Nothing is erased.

# Avant d'agir. 220.
precedente-avant = At the next start, version { $version } starts instead of the current one. Only once. Nothing is erased.

# Bouton. 30.
precedente-oui = Start that one

# Pendant. 60.
precedente-cours = Writing to the boot menu…

# Après. 180.
precedente-fait = Restart: the previous version will open. You can keep it in Settings, Updates.

# Action. 40.
verifier = Check and explain

# Détail. 100.
verifier-detail = Read-only. No file is changed.

# Action. 40.
copier = Copy my documents to a disk

# Détail. 100.
copier-detail = Reads this disk, writes only to the other one.

# Avant d'agir. 260.
copier-avant = { $nom } stays read-only. The documents go into a new folder, on the disk you choose. The very last changes may be missing.

# Bouton. 30.
copier-oui = Copy the documents

# Titre d'une liste. 30.
copier-qui = Documents of

# Les noms des comptes sont perdus : la copie prend tout. 180.
copier-tous = The accounts can no longer be read. Everything found will be copied, for every person on this computer.

# Aucun compte coché. 60.
copier-personne = Choose at least one account.

# Action. 40.
reparer = Repair startup

# Détail. 100.
reparer-detail = Rewrites the boot partition. Your documents are not touched.

# Avant d'agir. 260.
reparer-avant = ABIB puts its files back on the boot partition and goes first in the firmware. Windows and other systems keep theirs.

# Bouton. 30.
reparer-oui = Repair startup

# Pendant. 60.
reparer-cours = Rewriting startup…

# Après. 180.
reparer-fait = Startup has been rewritten. Restart to check.

# Action. 40.
reinstaller = Reinstall and keep documents

# Détail. 100.
reinstaller-detail = Replaces the system and the apps.

# Avant d'agir. 300.
reinstaller-avant = The system and the apps on { $nom } are replaced. Home folders and accounts stay. Every file is counted and compared, before and after.

# Bouton. 40.
reinstaller-oui = Replace the system

# Après. 180.
reinstaller-fait = The system is new. All personal files are there, identical. Remove the key and restart.

# Action. 40.
effacer = Erase all my documents

# Détail. 100.
effacer-detail = The system goes too. Nobody will be able to find anything.

# Avant d'agir. 260.
effacer-avant = Everything { $nom } holds for ABIB is lost: system, accounts, documents. Nobody will be able to get it back.

# Bouton. 40.
effacer-oui = Erase everything forever

# Pendant. 60.
effacer-cours = Erasing the disk keys…

# Après. 180.
effacer-fait = The disk holds nothing readable any more. To reinstall, start from the installation key.

# Bouton discret. 30.
terminal = Terminal

# Avant d'agir. 220.
terminal-avant = An administration terminal opens in place of this screen. A command there can destroy data. To come back, type exit.

# Bouton. 30.
terminal-oui = Open the terminal

# Passe à l'autre langue, écrit dans cette langue. 24.
autre-langue = Français

# Bouton. 24.
retour = Back

# Bouton. 30.
retour-liste = Back to Rescue

# Bouton. 24.
quitter = Leave

# Bouton. 24.
redemarrer = Restart

# Bouton. 24.
arreter = Stop copying

# Titre. 30.
volume-titre = Which disk?

# Titre. 30.
phrase-titre = Open the disk

# Explication. 160.
phrase-note = Type the disk phrase, or the recovery key. Without it, nobody reads or erases anything here.

# Nom du champ. 40.
phrase = Phrase or recovery key

# Champ vide. 60.
phrase-vide = Type the disk phrase to confirm.

# Bouton. 24.
ouvrir = Open

# Pendant. 60.
ouverture = Opening read-only…

# Nom du champ. 80.
recopie = To erase, copy out: { $nom }

# Titre d'une liste. 30.
vers = Copy to

# Aucun disque externe. 120.
vers-aucun = Plug in a key or an external disk, then read the list again.

# Bouton. 24.
relire = Read the list again

# Disque abîmé. 180.
abime = The way files are organised is damaged. ABIB copies what it finds, without knowing all that is missing.

# Pendant. 60.
verif-disque = The disk itself…

# Pendant. 60.
verif-fichiers = How files are organised…

# Pendant. 60.
verif-demarrage = Startup…

# Titre. 30.
constats-titre = What I see

# Constat. 200.
constat-mourant = The disk announces its own failure. Copy your documents now, before anything else.

# Constat. 200.
constat-arborescence = The way files are organised is damaged. Copy your documents before reinstalling.

# Constat. 200.
constat-demarrage = Files needed to start are missing. Repairing startup may be enough.

# Constat. 200.
constat-plein = The disk is full. Start the previous version, then delete some files.

# Constat. 200.
constat-sain = The disk, the files and startup are in order. The latest version may be at fault.

# Limite de la vérification. 160.
constats-note = The content of each document is only checked when it is copied.

# Bouton et titre. 40.
rapport = Save a report

# Avant d'agir. 200.
rapport-avant = A text file, to show whoever helps you. It holds no account name, no file name and no serial number.

# Bouton. 30.
rapport-oui = Write the report

# Pendant. 60.
rapport-cours = Writing the report…

# Après. 180.
rapport-fait = The report is on the disk you chose. You can remove it.

# Pendant. 60.
copie-cours = Copying documents…

# Pendant, disque très abîmé. 80.
copie-fouille = Looking for what is left. This can take hours…

# Compte en cours. 80.
avance = { $n } files, { $taille }

# Compte en cours. 60.
avance-lus = { $n } files read

# Titre. 40.
copie-finie = The copy is done

# Titre. 40.
copie-pleine = The other disk is full

# Bilan. 200.
copie-bilan = { $n } files, { $taille }, in “{ $dossier }”.

# Tout est venu. 80.
copie-entiere = Everything there was to copy came across.

# Étendue inconnue. 200.
copie-inconnue = The extent of the loss is unknown: the disk can no longer say all it held.

# Titre d'une liste. 60.
copie-perdus = Unreadable or incomplete: { $n }

# Sous le titre. 120.
copie-liste = The full list is next to the documents, in “Fichiers illisibles.txt”.

# Pendant : la clé d'installation se relit en entier avant toute écriture. 60.
support = Reading the key back, a few minutes…

# Pendant. 60.
garder-avant = Fingerprint of every personal file…

# Pendant. 60.
garder-apres = Comparing every personal file…

# Pendant. 60.
copie-disque = Preparing the disk…

# Pendant. 60.
copie-systeme = Copying the system…

# Pendant. 60.
copie-fin = Last checks…

# Titre. 30.
fait-titre = Done

# Refus. 180.
aucun-disque = No ABIB disk can be read here. If its encryption header is destroyed, its documents can no longer be read.

# Refus. 120.
coupe = The action stopped. The disk is read-only again.

# Refus. 100.
rate = That did not work. Try again, or save a report.

# Refus. 120.
rate-verrou = The disk refuses read-only mode. ABIB leaves it alone.

# Refus. 90.
rate-phrase = That is not this disk's phrase.

# Refus. 200.
rate-entete = The encryption header is destroyed. Without it, reading this disk is impossible, even with the phrase.

# Refus. 90.
rate-parti = This disk is gone.

# Refus. 60.
rate-ferme = Open the disk first.

# Refus. 120.
rate-sortie = This external disk does not open for writing. Try another one.

# Refus. 120.
rate-pas-ecrit = The copy is not safe: the external disk did not write all of it. Start again on another one.

# Refus. 120.
rate-pas-rendu = It is done, but the disk was not released. Turn the computer off before you unplug it.

# Refus. 120.
rate-arrete = The copy is stopped. What was already copied stays on the other disk.

# Refus. 120.
rate-rien = No document could be found on this disk.

# Refus. 100.
rate-precedente = There is no previous version on this disk.

# Refus. 120.
rate-ecriture = The disk refuses writing. Copy your documents first of all.

# Refus. 120.
rate-boot = No version can start any more. You need to reinstall.

# Refus. 120.
rate-esp = The startup partition is missing or unreadable. Copy your documents to another disk.

# Refus. 120.
rate-reserve = The system no longer has its startup files. You need to reinstall.

# Refus. 160.
rate-micrologiciel = The files are back, but the firmware refuses the entry. Choose ABIB in its menu.

# Refus. 90.
refus-recopie = That is not this disk's name.

# Refus : la clé d'installation ne se relit pas. 100.
refus-support = This key is damaged: nothing was touched. Make it again, then start over.

# Refus : les deux systèmes partagent `EFI/fedora`. 160.
refus-voisin = Another Fedora shares ABIB's startup and would no longer start. Nothing was touched. Copy your documents, or remove that Fedora first.

# Refus : aucune partition n'est sûrement la nôtre. 160.
refus-boot = ABIB does not recognise its startup partition. Nothing was touched. Copy your documents, then install it again.

# Refus. 100.
refus-cle = Start from the installation key: it carries the new system.

# Refus. 160.
refus-abime = This disk cannot be read in full. Copy the documents first: reinstalling now would put them at risk.

# Refus. 180.
rate-reinstaller = The installation stopped. The old system is back, and the documents were not touched. Start again, or copy them first.

# Refus. 180.
rate-retour = The installation stopped. The documents were not touched. The computer may not start without the key. Start again, or copy them first.

# Alerte. 200.
rate-preuve = Personal files changed during the reinstallation. The old system is kept. Copy the documents before going on.

# Refus. 200.
rate-comptes = The system is new and the documents are there. The accounts could not come back: create them again with the same names.
