# SPDX-License-Identifier: GPL-3.0-or-later

# Titre du Fil sans document. 40.
fil-titre = Recently changed documents

# Sous le nom du document. 60.
fil-sous = On this computer only, 60 days at most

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

# Raccourci Super+Échap en échec. $quoi : ce qui n'est pas coupé. 60.
tout-echec = Still on: { $quoi }

# Dans la Barre pendant une capture. 12.
capture-micro = Microphone

# Dans la Barre pendant une capture. 12.
capture-camera = Camera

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
page-versions = Updates

# Un résultat de la Recherche. 40.
page-aide = Help and diagnosis

# Un résultat de la Recherche. 40.
page-machine = This computer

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

# Dite une seule fois, au premier état gardé. 50.
idee-fil = The earlier version is kept.

# Sous la phrase d'avant. 60.
idee-fil-dit = Super+Z to go back to it.

# Dite une seule fois, après le nom d'une application. 50.
idee-sort = Data is going out to the internet.

# Sous la phrase d'avant. 60.
idee-sort-dit = The ↗ sign shows it. Touch it to look and cut.

# Dite une seule fois, au premier réglage provisoire. 50.
idee-provisoire = This setting is temporary.

# Sous la phrase d'avant. 60.
idee-provisoire-dit = It goes back by itself. Super+T to keep it.
