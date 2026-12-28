# SPDX-License-Identifier: GPL-3.0-or-later

# Titre du Fil sans document. 40.
fil-titre = Recently changed documents

# Sous le nom du document. 60.
fil-sous = On this computer only, 60 days at most

# Sous le nom d'un document. $ou : son dossier. 90.
fil-sous-ici = In { $ou }, 60 days at most

# Entrée, quand l'état choisi vient de disparaître. 80.
fil-etat-parti = That state is gone. Check which one is selected.

# Liste vide. 70.
fil-vide = No state kept yet. The first comes after a save.

# Le service ne répond pas. 60.
fil-arrete = History is stopped. Nothing is being kept.

# À droite d'une ligne : le plus ancien état. 24.
fil-depart = first state

# À droite d'une ligne : l'état d'avant un retour. 24.
fil-avant = before going back

# Une période sans état. $raison : phrase courte. 60.
fil-trou = No state kept, { $raison }

# Raison d'une période sans état. 24.
fil-raison-arret = service stopped

# Raison d'une période sans état. 24.
fil-raison-suspendu = paused by you

# Raison d'une période sans état. 24.
fil-raison-sature = too many changes

# Raison d'une période sans état : des dossiers sans surveillance. 24.
fil-raison-limite = too many folders

# Raison d'une période sans état. 24.
fil-raison-place = disk full

# Raison d'une période sans état. 24.
fil-raison-coupure = power cut

# Raison d'une période sans état. 24.
fil-raison-echec = could not read

# Nombre d'états d'un document. 24.
fil-etats = { $n ->
    [one] one state
   *[other] { $n } states
}

# Bouton. $quand : heure ou date. 40.
fil-revenir = Go back to { $quand }

# Bouton. 24.
fil-copie = Copy beside it

# Bouton : efface un état gardé. 24.
fil-oublier = Forget this state

# Bouton : ouvre l'histoire d'un document. 24.
fil-voir = See its states

# Le document est ouvert ailleurs. $nom : la copie faite. 80.
fil-ouvert = “{ $nom }” is next to it. To replace the original, close it.

# Après un retour. 70.
fil-revenu = The document is back to { $quand }. The state before is kept.

# Après une copie. $nom : nom du fichier. 80.
fil-copie-faite = “{ $nom }” is next to the original.

# Pas assez de place. 80.
fil-place = The disk is too full to keep the current state. Nothing changed.

# Aperçu : aucun écart. 40.
fil-pareil = Same as the current document

# Aperçu. $plus et $moins : paragraphes. 60.
fil-ecarts = { $plus } more, { $moins } fewer

# Aperçu. $texte : début du premier paragraphe en plus. 60.
fil-ajoute = + “{ $texte }”

# Aperçu. $texte : début du premier paragraphe en moins. 60.
fil-retire = − “{ $texte }”

# Bouton : redémarre un service arrêté. 24.
relancer = Restart it

# Titre des échéances. 40.
ech-titre = For a while

# Sous le titre des échéances. 60.
ech-sous = Each setting comes back by itself

# Aucune échéance. 80.
ech-vide = Nothing temporary. Right-click a setting to start one.

# Échéance. $valeur : valeur d'origine. 40.
ech-revient = then { $valeur }

# Bouton : rend le réglage permanent. 24.
ech-garder = Keep it

# Bouton. 24.
ech-retablir = Undo now

# Bouton. 24.
ech-prolonger = One more hour

# Fin d'une échéance. $quand : heure. 30.
ech-jusqua = until { $quand }

# Fin d'une échéance. 30.
ech-debranche = until unplugged

# Fin d'une échéance. $nom : réseau. 40.
ech-lieu = while on “{ $nom }”

# Fin d'une échéance. $nom : application. 40.
ech-fermeture = until { $nom } closes

# Fin d'une échéance. 30.
ech-session = until sign-out

# Menu d'un réglage : durée. 30.
ech-15 = For 15 minutes

# Menu d'un réglage : durée. 30.
ech-60 = For one hour

# Menu d'un réglage : durée. 30.
ech-180 = For three hours

# Menu d'un réglage : durée. 30.
ech-soir = Until tomorrow morning

# Une échéance n'a pas pu commencer. 70.
ech-refusee = This setting did not change. The timer service is not answering.

# Nom d'un réglage. 24.
reglage-lumiere = Brightness

# Nom d'un réglage. 24.
reglage-volume = Volume

# Nom d'un réglage. 24.
reglage-muet = Sound off

# Nom d'un réglage. 24.
reglage-sortie = Sound output

# Nom d'un réglage. 24.
reglage-silence = Quiet

# Nom d'un réglage. 24.
reglage-nuit = Night

# Nom d'un réglage. 24.
reglage-energie = Power

# Nom d'un réglage. 24.
reglage-wifi = Wi-Fi

# Nom d'un réglage. 24.
reglage-bluetooth = Bluetooth

# Nom d'un réglage. 24.
reglage-reseau = Network

# Nom d'un réglage. 24.
reglage-calme = Reduced motion

# État d'un réglage. 12.
oui = on

# État d'un réglage. 12.
non = off

# Titre du Témoin. 40.
sort-titre = What leaves

# Sous le titre du Témoin. 70.
sort-sous = Amounts sent. Contents are never read.

# Le Témoin mesure, rien ne sort. 60.
sort-vide = No application has sent anything

# Le Témoin ne mesure plus. 80.
sort-arrete = Witness stopped. ABIB does not know what is leaving.

# À droite d'une application. 24.
sort-coupe = network cut

# Bouton. 24.
sort-couper = Cut it

# Bouton. 24.
sort-couper-heure = Cut for an hour

# Bouton. 24.
sort-rendre = Give the network back

# Trafic des services partagés. 24.
sort-systeme = System

# Raccourci Super+Échap. 60.
tout-coupe = Network, microphone and camera cut

# Raccourci Super+Échap, second appui. 60.
tout-rendu = Network, microphone and camera back

# Second appui en échec. $quoi : ce qui reste coupé. 60.
tout-tenu = Still cut: { $quoi }

# Raccourci Super+Échap en échec. $quoi : ce qui n'est pas coupé. 60.
tout-echec = Still on: { $quoi }

# Dans la Barre pendant une capture. 12.
capture-micro = Microphone

# Dans la Barre pendant une capture. 12.
capture-camera = Camera

# Dans la Barre quand le guet des captures est tombé. 12.
capture-inconnue = Captures?

# Sous le titre de « Ce qui sort », quand le guet des captures est tombé. 90.
capture-inconnue-dit = The capture watch has stopped. To be safe, notices stay hidden.

# Dans la Barre pendant une capture. 12.
capture-ecran = Screen

# Titre de la liste des avis. 24.
avis-titre = Notices

# Sous le titre des avis. 40.
avis-sous = Kept for seven days

# Aucun avis. 40.
avis-vide = No notices

# Le service des avis ne répond pas. 60.
avis-arrete = Notices are stopped

# Bouton. 24.
avis-retirer = Remove

# Bouton. 24.
avis-tout = Remove all

# Bouton : ouvre ce dont parle l'avis. 24.
avis-ouvrir = Open

# Bouton : coupe les avis de cette application. 40.
avis-muet = Stop these notices

# L'application est partie. 70.
avis-expire = This application is closed. Open it to answer.

# Dans la Barre, après un point. $n avis à lire. 16.
marque-avis = { $n ->
    [one] { $n } notice
   *[other] { $n } notices
}

# Dans la Barre, après deux traits. $n réglages qui finiront seuls. 20.
marque-echeances = { $n } temporary

# Un avis en résume plusieurs. 24.
avis-nombre = { $n } notices

# Titre de la carte des raccourcis. 40.
raccourcis-titre = Keyboard shortcuts

# Sous le titre des raccourcis. 60.
raccourcis-sous = They can be changed in Settings

# Effet d'un raccourci. 40.
rac-recherche = Search

# Effet d'un raccourci. 40.
rac-fil = The Thread of this document

# Effet d'un raccourci. 40.
rac-fil-systeme = The Thread of all documents

# Effet d'un raccourci. 40.
rac-echeances = Temporary settings

# Effet d'un raccourci. 40.
rac-avis = Notices

# Effet d'un raccourci. 40.
rac-fenetres = Switch windows

# Effet d'un raccourci. 40.
rac-placer = Place the window

# Effet d'un raccourci. 40.
rac-rang = Application at this place in the Bar

# Effet d'un raccourci. 40.
rac-espace = Previous or next workspace

# Effet d'un raccourci. 40.
rac-verrou = Lock

# Effet d'un raccourci. 40.
rac-clavier = Next keyboard

# Effet d'un raccourci. 40.
rac-capture = Screen capture

# Effet d'un raccourci. 40.
rac-lecteur = Screen reader

# Effet d'un raccourci. 40.
rac-ecran-noir = Black screen: look for it

# Effet d'un raccourci. 40.
rac-couper = Cut network, microphone and camera

# Effet d'un raccourci. 40.
rac-fermer = Close the window

# Un service a refusé. $raison : phrase technique courte. 90.
echec = Nothing changed. Reason given: { $raison }

# Dans la Barre, quand le Témoin ne mesure plus. 20.
sort-arrete-court = Witness stopped

# Un résultat de la Recherche. 40.
page-applications = Apps and access

# Un résultat de la Recherche. 40.
page-reseau = Network

# Un résultat de la Recherche. 40.
page-ecran = Display

# Un résultat de la Recherche. 40.
page-son = Sound

# Un résultat de la Recherche. 40.
page-imprimantes = Printers

# Un résultat de la Recherche. 40.
page-clavier = Keyboard and languages

# Un résultat de la Recherche. 40.
page-energie = Power

# Un résultat de la Recherche. 40.
page-apparence = Appearance

# Un résultat de la Recherche. 40.
page-acces = Accessibility

# Un résultat de la Recherche. 40.
page-comptes = Accounts

# Un résultat de la Recherche. 40.
page-stockage = Storage and Thread

# Un résultat de la Recherche. 40.
page-avis = Notifications

# Un résultat de la Recherche. 40.
page-versions = Updates

# Un résultat de la Recherche. 40.
page-aide = Help and diagnosis

# Un résultat de la Recherche. 40.
page-machine = This computer

# Un résultat de la Recherche. 40.
page-preter = Lend the computer

# Un résultat de la Recherche. 40.
page-ejecter = Eject a USB drive

# Un résultat de la Recherche. 40.
page-vpn = VPN

# Lu par le lecteur d'écran, quand l'ordinateur est prêté. 60.
voix-invite = ABIB Bar, Guest session

# Un résultat de la Recherche. 40.
panne-lenteur = Find out why it is slow

# Un résultat de la Recherche. 40.
panne-son = Find out why there is no sound

# Un résultat de la Recherche. 40.
panne-internet = Find out why there is no internet

# Un résultat de la Recherche. 40.
panne-imprimante = Find out why nothing prints

# Un résultat de la Recherche. 40.
panne-ecran = Find out why the screen is black

# A row in the timed list. 24.
ech-rappel = Reminder

# Button: removes a reminder. 24.
ech-oublier = Forget

# An accepted suggestion failed. 80.
proposition-ratee = Nothing changed. That did not work, try again.

# Titre avant de connaître le clavier. 40.
carte-titre = Your keyboard

# Sous le nom du clavier. 70.
carte-sous = Hold AltGr or Shift: the keys change

# Sous le nom, clavier américain. 70.
carte-compose = Press right Alt, then the two keys

# Deux gestes de suite. $un, $deux. 24.
carte-puis = { $un } then { $deux }

# Un signe que ce clavier n'a pas. 24.
carte-absent = Not on this keyboard

# Nom d'un agencement. 30.
clavier-azerty = French AZERTY

# Nom d'un agencement. 30.
clavier-qwerty = English QWERTY

# Nom d'un agencement. 30.
clavier-accents = QWERTY with accents

### Les mots de la Barre elle-même, lus une fois dans textes.rs

# Un curseur des réglages rapides. 20.
mot-lumiere = Brightness

# Un curseur des réglages rapides. 20.
mot-son = Sound

# À la place du volume, quand il vaut zéro. 12.
mot-muet = muted

# Une bascule. 16.
mot-wifi = Wi-Fi

# Une bascule : aucun avis ne se montre. 16.
mot-silence = Quiet

# Une bascule : le thème sombre. 16.
mot-nuit = Night mode

# Trois états de la bascule Énergie, séparés par une espace : économie, équilibre, puissance. 14 chacun.
mot-energie = Saver Balanced Performance

# Nature d'un résultat. 16.
mot-application = Application

# Nature d'un résultat. 16.
mot-reglage = Setting

# Nature d'un résultat. 16.
mot-action = Action

# Nature d'un résultat. 16.
mot-calcul = Calculation

# Menu. 30.
mot-ouvrir = Open

# Menu. 30.
mot-nouvelle = New window

# Menu. 30.
mot-epingler = Keep in the Bar

# Menu. 30.
mot-detacher = Remove from the Bar

# Menu. 30.
mot-reduire = Minimize

# Menu : ferme la seule fenêtre de l'application. 30.
mot-fermer = Close

# Menu : ferme toutes les fenêtres de l'application. 30.
mot-fermer-tout = Close all

# Titre du menu de la Barre. 20.
mot-barre = Bar

# Menu. 32.
mot-placer-en-haut = Move the Bar to the top

# Menu. 32.
mot-placer-en-bas = Move the Bar to the bottom

# Dernier résultat. 30.
mot-web = Search the web

# Nature du résultat du web. 28.
mot-sort = Leaves this computer

# Nature d'un résultat. 16.
mot-fenetre = Window

# Avant la demande, entre guillemets, quand rien ne correspond. 16.
mot-rien = Nothing for

# Dans le champ vide de la Recherche. 34.
mot-question = What are you looking for?

# Une bascule. 16.
mot-energie-nom = Power

# Une bascule : la quantité de mouvement. 16.
mot-calme = Animations

# Deux états de la bascule Mouvement, séparés par une espace. 14 chacun.
mot-calme-etats = full reduced

# État d'une bascule. 14.
mot-active = on

# État d'une bascule. 14.
mot-coupe = off

# Bouton rond et menu. 32.
mot-reglages = All settings

# Bouton et résultat. 16.
mot-verrouiller = Lock

# Bouton. 16.
mot-eteindre = Shut down

# Bouton. 16.
mot-veille = Sleep

# Bouton. 16.
mot-redemarrer = Restart

# Sous les boutons d'arrêt. 60.
mot-enregistre = Save your documents before shutting down.

# Titre dit à voix. 32.
mot-rapides = Quick settings

# Titre et résultat. 20.
mot-agenda = Calendar

# Titre et résultat. 32.
mot-arret = Shut down or restart

# Bouton dit à voix. 24.
mot-mois-avant = Previous month

# Bouton dit à voix. 24.
mot-mois-apres = Next month

# En bas des réglages rapides, sans batterie. 30.
mot-secteur = Plugged in

# Après le niveau de la batterie. 16.
mot-charge = charging

# Avant le niveau de la batterie. 16.
mot-batterie = Battery

# Sept initiales, du lundi au dimanche, séparées par une espace.
mot-jours = M T W T F S S

# Douze mois, séparés par une espace.
mot-mois = January February March April May June July August September October November December

# Dit à voix, dans l'agenda. $jour, $mois et $annee d'aujourd'hui. 40.
voix-aujourdhui = Today, { $mois } { $jour }, { $annee }

# Dit à voix : la liste. 20.
voix-resultats = Results

# Dit à voix. 24.
voix-aucun = No results

# Dit à voix. $n résultats, $premier : le meilleur. 60.
voix-compte = { $n ->
    [one] One result, { $premier }
   *[other] { $n } results, { $premier } first
}

# Dit à voix : le nom du champ. 20.
voix-recherche = Search

# Dit à voix : le Cran. 30.
voix-ouvrir-recherche = Open Search

# Dit à voix, après le nom d'une application. $n fenêtres. 24.
voix-fenetres = { $n ->
    [0] closed
    [1] open
   *[other] { $n } windows
}

# Dit à voix. $etat : le nombre de fenêtres. 40.
voix-devant = { $etat }, in front

# Dit à voix : les applications qui ne tiennent pas. $n. 40.
voix-suite = { $n ->
    [one] One more application
   *[other] { $n } more applications
}

# Dit à voix. 24.
voix-reseau-fil = wired network

# Dit à voix. 24.
voix-reseau-sans = wireless network

# Dit à voix. 24.
voix-reseau-coupe = network off

### Éteindre et redémarrer (SES-007)

# Titre d'une annonce, pendant que les fenêtres se ferment. 50.
fin-attente-eteindre = Shutting down once everything is closed

# Titre d'une annonce, pendant que les fenêtres se ferment. 50.
fin-attente-redemarrer = Restarting once everything is closed

# Sous le titre. La croix est à droite de l'annonce. 70.
fin-attente-dit = The machine waits 10 seconds. The cross cancels.

# Sous le titre, batterie vide. 70.
fin-attente-urgente = The battery is empty: shutting down within 10 seconds.

# Titre du menu. $nom : une application ou une fenêtre. 34.
fin-bloque = Still open: { $nom }

# Titre du menu quand la liste des fenêtres manque. 40.
fin-inconnues = Open windows: unknown

# Menu. $nom : une application ou une fenêtre. 34.
fin-montrer = Show { $nom }

# Menu. Ce geste ne se rattrape pas. 34.
fin-force-eteindre = Shut down without saving

# Menu. Ce geste ne se rattrape pas. 34.
fin-force-redemarrer = Restart without saving

# Menu. 34.
fin-reste-eteindre = Do not shut down

# Menu. 34.
fin-reste-redemarrer = Do not restart

# Après un abandon. 60.
fin-abandon-eteindre = The machine stays on

# Après un abandon. 60.
fin-abandon-redemarrer = The machine will not restart

# Bouton : efface toute l'histoire. 24.
fil-oublier-tout = Forget this file

# Sous le nom du document, avant d'effacer son histoire. $ou : son dossier. 130.
fil-oubli-sous = In { $ou }. Erasing a history is permanent. The document itself stays.

# Premier choix. 60.
fil-garder-dit = Keep all its past states

# Bouton. 24.
fil-garder = Keep the history

# Deuxième choix. 60.
fil-oublier-dit = Erase its past states, then start afresh

# Troisième choix. 60.
fil-prive-dit = Erase its past states and never follow it again

# Bouton. 24.
fil-prive = Stop following it

# Après l'effacement. 60.
fil-oublie = Its past states are erased.

# Après le marquage privé. 80.
fil-prive-fait = Its past states are erased. It is no longer followed.

### Captures (AUD-007 à AUD-010)

# Titre du menu ouvert par Impr. 34.
prise-titre = Take a picture

# Titre du menu. La touche se nomme comme sur le clavier. 34.
prise-titre-film = Record. Print Screen stops.

# Menu. Suit « Prendre une image » ou « Filmer ». 34.
prise-ecran = The whole screen

# Menu, quand il y a plusieurs écrans. $nom : celui du câble, HDMI-A-1. 34.
prise-ecran-nom = Screen { $nom }

# Menu. 34.
prise-zone = An area

# Menu. $titre : le titre de la fenêtre. 60.
prise-fenetre = Window: { $titre }

# Menu : passer aux films. Rien n'est encore filmé. 34.
prise-filmer = Record instead

# Menu : revenir aux images. 34.
prise-photo = Take a picture instead

# Sous la zone. Les flèches la déplacent. 70.
prise-zone-place = Arrows: move. Tab: resize. Enter: take.

# Sous la zone. Les flèches changent sa taille. 70.
prise-zone-taille = Arrows: resize. Tab: move. Enter: take.

# Marque de la Barre, pendant un film. La toucher arrête. 20.
prise-arreter = Stop recording

# Annonce. 50.
prise-rangee = Picture saved in Pictures

# Sous l'annonce. La toucher ouvre l'image. 70.
prise-rangee-dit = It is also in the clipboard. Touch here to open it.

# Annonce. 50.
prise-film-range = Recording saved in Pictures

# Sous l'annonce. 70.
prise-film-dit = It has no sound. Touch here to open it.

# Annonce : disque plein, ou fenêtre filmée fermée. 50.
prise-film-coupe = The recording stopped by itself

# Sous l'annonce. 70.
prise-film-coupe-dit = The beginning is in Pictures. Touch here to open it.

# Annonce. 50.
prise-ratee = The screen could not be taken

# Sous l'annonce. 70.
prise-ratee-dit = Nothing was saved. Try again with Print Screen.

# Nom de fichier, sans son genre. $quand : 2026-12-26 18.30.12.
prise-fichier = Screenshot { $quand }

# Nom de fichier, sans son genre. $quand : 2026-12-26 18.30.12.
prise-fichier-film = Recording { $quand }

# Une ligne de « Ce qui sort », après le nom de l'application. 40.
partage-ecran = is showing your screen

# Bouton. 20.
partage-arreter = Stop

# Ce qui vient de se passer. 60.
partage-fini = Your screen is no longer shown

# L'arrêt a échoué. Fermer l'application y met fin. 70.
partage-tenu = Sharing continues. Close the app to stop it.

### Copies (SAI-010)

# Titre du Tiroir. 34.
copies-titre = Copies

# Sous le titre. 70.
copies-sous = Locking the screen erases them. Nothing is written to disk.

# Sous le titre, historique éteint. 70.
copies-eteint-dit = Settings turn it on, on the Keyboard page.

# À la place de la liste. 60.
copies-eteint = History is off

# À la place de la liste. 60.
copies-vide = No copies yet

# Bouton : remettre dans le presse-papiers. 20.
copies-reprendre = Copy

# Bouton : retirer cette copie. 20.
copies-oublier = Forget

# Bouton : vider la liste. 20.
copies-tout-oublier = Forget all

# Ce qui vient de se passer. 60.
copies-reprise = Copied. Ctrl+V pastes it.

# Ce qui vient de se passer. 60.
copies-ratee = The copy did not come back

# Ce qui vient de se passer. 60.
copies-oubliees = Everything is forgotten

# Une ligne de la liste des raccourcis. 40.
rac-copies = Open the copy history

# Dite une seule fois, au premier état gardé. 50.
idee-fil = The earlier version is kept.

# Sous la phrase d'avant. 60.
idee-fil-dit = Super+Z to go back to it.

# Dite une seule fois, après le nom d'une application. 50.
idee-sort = Data is going out to the internet.

# Sous la phrase d'avant. 60.
idee-sort-dit = The → sign shows it. Touch it to look and cut.

# Dite une seule fois, au premier réglage provisoire. 50.
idee-provisoire = This setting is temporary.

# Sous la phrase d'avant. 60.
idee-provisoire-dit = It goes back by itself. Super+T to keep it.
