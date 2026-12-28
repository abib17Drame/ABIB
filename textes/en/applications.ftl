# SPDX-License-Identifier: GPL-3.0-or-later

# Titre d'une partie. 40.
ouvertes = Open now

# Aucune. 60.
ouvertes-aucune = No application is open.

# Titre d'une partie. 40.
installees = Installed

# Aucune. 90.
installees-aucune = No application added yet. The store has some.

# Pendant. 30.
lecture = Reading…

# Refus. 90.
illisibles = The list of applications cannot be read. Restart, then try again.

# Sous un nom. 60.
attend-accord = New version: waiting for your say

# Sous un nom. 60.
finie = Abandoned by its publisher

# Dans la fiche. 140.
finie-dit = Its publisher no longer updates it. Its flaws will stay open.

# Sous le titre d'une fiche. 60.
fiche-sous = Version { $version }, { $taille }

# Sous le titre d'une fiche. 60.
du-systeme = Part of the system

# Titre d'une partie. 60.
en-plus = The new version also asks to

# Explication. 140.
en-plus-dit = Your current version keeps working until you accept.

# Un accès sans phrase. 90.
acces-technique = A technical access: { $nom }

# La version est arrivée avant l'accord. 140.
en-plus-coupe = This version is already installed. ABIB blocks this access until you accept.

# Bouton. 40.
accepter-acces = Accept this access

# Bouton. 40.
accepter = Accept and update

# Réussite. 60.
acceptee = Updated.

# La demande n'est plus celle qui a été lue. 140.
accepter-change = The app now asks for something else. Read the list again before accepting.

# Refus. 90.
accepter-rate = The update did not arrive. The old version stays.

# Titre d'une partie. 40.
ouverte = Open

# Détail. 60.
ouverte-dit = It uses { $taille } of memory.

# Bouton. 24.
fermer = Force quit

# Avant l'acte. 120.
fermer-dit = Anything not saved in this application will be lost.

# Bouton. 30.
fermer-oui = Quit anyway

# Réussite. 60.
fermee = Application closed.

# Refus. 60.
fermer-rate = It did not close.

# Bouton. 24.
renoncer = Cancel

# Titre d'une partie. 40.
acces = What it can do

# Rien à dire. 90.
acces-aucun = It sees only what you give it, file by file.

# Explication. 160.
acces-dit = A removed access takes effect the next time it opens. Some features may stop working.

# Fiche d'une application du système. 160.
acces-systeme-abib = It ships with ABIB and is tested with it. It has the same rights as you.

# État d'un accès. 20.
permis = Allowed

# État d'un accès. 20.
refuse = Removed

# Réussite. 60.
acces-retire = Access removed.

# Réussite. 60.
acces-rendu = Access given back.

# Refus. 60.
acces-rate = The access did not change.

# Détail d'un accès. 40.
acces-large = Broad access

# Détail d'un accès. 70.
acces-micro-dit = Removing it also mutes the application

# Un accès. 70.
acces-hors-bac = Leave its sandbox and start other programs

# Un accès. 70.
acces-session = Control the other open applications

# Un accès. 70.
acces-systeme = Talk to system services

# Un accès. 70.
acces-tout = { $seul ->
    [oui] Read the whole disk
   *[non] Read and change the whole disk
}

# Un accès. 70.
acces-dossiers = { $seul ->
    [oui] Read all your files
   *[non] Read and change all your files
}

# Un accès. 70.
acces-appareils = Use every plugged-in device, camera included

# Un accès. 70.
acces-manettes = Read plugged-in controllers and keyboards

# Un accès. 70.
acces-x11 = Watch other older applications

# Un accès. 70.
acces-micro = Use the microphone without asking

# Un accès. 70.
acces-mots-de-passe = Ask for saved passwords

# Un accès. 70.
acces-documents = { $seul ->
    [oui] Read your documents
   *[non] Read and change your documents
}

# Un accès. 70.
acces-images = { $seul ->
    [oui] Read your pictures
   *[non] Read and change your pictures
}

# Un accès. 70.
acces-telechargements = { $seul ->
    [oui] Read your downloads
   *[non] Read and change your downloads
}

# Un accès. 70.
acces-musique = { $seul ->
    [oui] Read your music
   *[non] Read and change your music
}

# Un accès. 70.
acces-videos = { $seul ->
    [oui] Read your videos
   *[non] Read and change your videos
}

# Un accès. 70.
acces-bureau = { $seul ->
    [oui] Read your desktop
   *[non] Read and change your desktop
}

# Un accès. 70.
acces-cles = { $seul ->
    [oui] Read plugged-in drives
   *[non] Read and change plugged-in drives
}

# Un accès. 70.
acces-autre-dossier = { $seul ->
    [oui] Read another folder
   *[non] Read and change another folder
}

# Un accès. 70.
acces-internet = Reach the internet and the local network

# Un accès. 70.
acces-imprimantes = Print without asking

# Un accès. 70.
acces-ssh = Use your remote login keys

# Titre d'une partie. 40.
retirer-titre = Remove

# Bouton. 40.
retirer = Remove this application

# Pendant. 30.
en-cours = Working…

# Avant l'acte. 160.
retirer-dit = Its settings and data take { $taille }. Keep them to find everything again if you reinstall it.

# Bouton. 40.
retirer-garder = Remove, keep its data

# Bouton. 50.
retirer-effacer = Erase everything, { $taille }

# Réussite. 70.
retiree = { $nom } is removed.

# Refus. 90.
retirer-rate = The application was not removed. Try again in a moment.

# Bouton. 24.
retour = Back

# Titre. 50.
etranger-titre = Made for another system

# Explication. 200.
etranger-deb = This package is made for Debian and Ubuntu. ABIB does not install it: it would change the system unchecked.

# Explication. 200.
etranger-rpm = This package changes the system itself. ABIB does not install it: each version is tested as a whole.

# Explication. 200.
etranger-exe = This file is not recognized. ABIB does not open it.

# Explication. 200.
etranger-apk = This application is made for Android phones. ABIB cannot open it.

# Explication. 200.
etranger-appimage = This file is a program with no sandbox and no updates. Prefer the version in the store.

# Avec un équivalent. 90.
etranger-equivalent = { $nom } is in the store.

# Sans équivalent. 90.
etranger-inconnu = Look for its name in the store: it may be there.

# Bouton. 40.
voir-boutique = See it in the store

# Bouton. 40.
vers-applications = My applications

# Titre d'un avis. 70.
avis-attend = { $nom } asks for more access

# Texte d'un avis. 120.
avis-attend-dit = The new version waits for your say in Settings, Applications.

# Titre de section. 40.
reponses = Your answers to its questions

# Sous le titre. 160.
reponses-dit = Camera, location, picture of the screen: you may have answered already. Forgetting makes each question come back.

# Bouton. 24.
reponses-oublier = Forget my answers

# Après l'oubli. 80.
reponses-oubliees = Forgotten. It will ask again.

# Échec. 80.
reponses-rate = The answers could not be forgotten.

# Fiche d'une application X11 (AFF-006). 160.
floue = This app uses an older display method. When the screen is at 125, 150 or 175%, it may look blurry.

# Titre. 50.
sans-app-titre = Nothing opens it yet

# Explication. $genre : une des lignes « genre- ». 160.
sans-app-dit = This is { $genre }. These free apps can open it. Pick the one you like.

# Sous le nom d'une application. 30.
libre = Free and open source

# Après les choix. 120.
sans-app-apres = Once it is installed, open the file again.

# Un fichier dont on ne sait rien. 160.
sans-app-inconnu = Its content is not recognised. Ask the person who sent it which program made it.

# Après « This is ». 40.
genre-image = a picture

# Après « This is ». 40.
genre-dessin = a drawing

# Après « This is ». 40.
genre-video = a video

# Après « This is ». 40.
genre-son = a sound

# Après « This is ». 40.
genre-pdf = a document to read

# Après « This is ». 40.
genre-bureautique = an office document

# Après « This is ». 40.
genre-livre = an e-book

# Après « This is ». 40.
genre-texte = text

# Après « This is ». 40.
genre-archive = a compressed archive

# Après « This is ». 40.
genre-volume = a three-dimensional object

# Après « This is ». 40.
genre-torrent = a shared download

# Après « This is ». 40.
genre-courrier = a message or a calendar

# Détail dans la liste, et titre dans la fiche. 40.
inutilisee = Not opened for a long time

# Sous ce titre. $jours : un nombre, 90 au moins. 160.
inutilisee-dit = You have not opened it for { $jours } days. It still keeps its access. You can cut it and give it back later.

# Bouton. 30.
inutilisee-couper = Cut its access

# Après ce bouton. 90.
inutilisee-coupee = Its access is cut. Each one can be given back below.

# Fiche d'une application X11 (ISO-007). 160.
ancienne = This app uses an older display method. Apps of this kind can watch each other, including what you type.

# Section title: apps that arrive after installation. 40.
origine-titre = Being installed

# $nom: an app. $rang and $total: numbers. 120.
origine-avance = { $nom } is being installed, { $rang } of { $total }

# Before the first one. $total: a number. 120.
origine-prepare = { $total } apps are on their way

# After a failure. $rang and $total: numbers. 120.
origine-attend = Waiting for internet or space, { $rang } of { $total }. ABIB retries by itself.

# Paused by the person. $rang and $total: numbers. 120.
origine-pause = Paused, { $rang } of { $total }. They resume at the next start.

# All installed, the store catalogue or a codec is missing. 60.
complements-avance = The catalogue and the video codecs are on their way

# Same moment, no network or no space. 70.
complements-attend = Waiting for internet or space. ABIB retries by itself.

# Same moment, paused by the person. 80.
complements-pause = Paused. The catalogue and codecs resume at the next start.

# Button. 24.
origine-arreter = Pause

# Button. 24.
origine-reprendre = Resume

# Under the progress bar. 160.
origine-dit = They come from Flathub. You can work in the meantime, and later remove the ones you do not need.

# The button did nothing. 100.
origine-rate = Not possible for now. Ask whoever manages this computer.

# The name of each original app, at the start of a sentence. $id: the end of its identifier. 40.
origine-nom = { $id ->
    [firefox] Firefox
    [libreoffice] LibreOffice
    [thunderbird] Thunderbird
    [papers] The PDF reader
    [showtime] The video player
    [decibels] The music player
    [loupe] The image viewer
    [calculator] The calculator
    [snapshot] The camera
    [simplescan] The scanner app
    [texteditor] The text editor
   *[autre] { $id }
}
