# SPDX-License-Identifier: GPL-3.0-or-later

# Conclusion quand aucune règle ne tient. 90.
assistant-rien = Nothing unusual in what was checked. The cause may come and go.

# Bouton sous « rien ». 40.
assistant-observer = Watch for 10 min

# La phrase ne désigne aucune panne connue. 90.
assistant-inconnue = I do not know which problem this is. Choose it from the list.

# Valeur d'un contrôle que cette machine ne permet pas. 30.
assistant-non-mesuree = cannot be measured here

# Marque à côté d'une action. 30.
assistant-definitif = cannot be undone

# Marque à côté d'une action. 30.
assistant-annulable = can be undone

# Première ligne du rapport à partager. 90.
assistant-rapport = ABIB diagnostic report. Read it and delete what you want before sending it.

# Remplace un nom personnel dans le rapport. 20.
assistant-masque = (name removed)

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-lenteur-memoire = Memory is almost full: { $memoire-libre } is left. { $premier-memoire-nom } uses { $premier-memoire }.

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-lenteur-memoire-diffuse = Memory is almost full: { $memoire-libre } is left. No single app explains it.

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-lenteur-place = The disk is almost full: { $place-octets } free, or { $place-libre }. The system has no room to work.

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-lenteur-chaleur = The computer is at { $temperature }. It slows down on purpose to cool.

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-lenteur-processeur = The processor is { $processeur } busy. { $premier-processeur-nom } takes { $premier-processeur }.

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-lenteur-processeur-diffus = The processor is { $processeur } busy. No single open app explains it.

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-lenteur-disque = Apps wait for the disk { $attente-disque } of the time. It is slow, or in heavy use.

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-lenteur-economie = The saving profile is on: { $profil }. It lowers speed to spare the battery.

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-chaleur-ventilateur = The computer is at { $temperature } and the fan is stopped: { $ventilateur }.

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-chaleur-application = The computer is at { $temperature }. { $premier-processeur-nom } takes { $premier-processeur } of the processor.

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-chaleur-performance = The computer is at { $temperature } with the { $profil } profile. That profile trades heat for speed.

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-chaleur-air = The computer is at { $temperature } with no heavy work running. Air probably does not flow well.

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-disque-plein-corbeille = { $place-octets } is left, or { $place-libre }. The trash takes { $corbeille }. Emptying it is final.

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-disque-plein-telechargements = { $place-octets } is left, or { $place-libre }. Downloads take { $telechargements }.

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-disque-plein-place = { $place-octets } is left, or { $place-libre }. See what fills the disk before deleting.

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-disque-use-alerte = The disk itself announces a failure: alert { $disque-alerte }. Back up your documents today.

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-disque-use-erreurs = The disk returned { $disque-erreurs } wrong reads or writes. Back up your documents first.

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-disque-use-usure = The disk is { $disque-usure } worn against its maker's estimate. Plan a backup and a replacement.

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-batterie-faible-chargeur = The charger is plugged in, yet the battery still drains: { $batterie-niveau }. It is too weak or loose.

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-batterie-faible-application = The computer draws { $consommation }. { $premier-processeur-nom } takes { $premier-processeur } of the processor.

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-batterie-faible-usee = The battery now holds { $batterie-sante } of its original charge. This is normal wear.

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-batterie-faible-performance = The { $profil } profile is on. It drains the battery faster.

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-batterie-faible-lumiere = The computer draws { $consommation } and the screen is at { $lumiere } brightness.

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-pas-de-wifi-carte = No Wi-Fi card is visible: card { $wifi-carte }. It is off in the BIOS, or its driver is missing.

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-pas-de-wifi-interrupteur = A switch or a key on the computer turns Wi-Fi off: blocked { $wifi-bloque }.

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-pas-de-wifi-eteint = Wi-Fi is off in Settings: on { $wifi-allume }.

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-pas-de-wifi-aucun = The card works, but it hears { $wifi-reseaux } networks. Move closer to the access point.

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-pas-de-wifi-faible = The signal is at { $wifi-signal }. That is too low for a stable connection.

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-pas-de-wifi-non-choisi = { $wifi-reseaux } networks are in range, but none is chosen.

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-sans-internet-portail = This network waits for you to accept its sign-in page: state { $connectivite }.

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-sans-internet-signal = The Wi-Fi signal is at { $wifi-signal }. Internet is lost before the access point. Move closer.

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-sans-internet-passe = The network refused the password of the last try: refused { $wifi-refus }. Type it again.

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-sans-internet-adresse = The computer is linked ({ $reseau-etat }), but the network gave it no address.

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-sans-internet-passerelle = The router no longer answers: gateway { $passerelle }.

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-sans-internet-noms = The router answers, but site names are { $noms }. The name service is down.

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-sans-internet-debranche = The computer is not linked to any network: state { $reseau-etat }.

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-sans-internet-fournisseur = The router answers, but the internet stops beyond it: state { $connectivite }. The fault is with the provider.

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-portail-portail = This network waits for you to accept its sign-in page: state { $connectivite }.

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-pas-de-son-service = The sound service is stopped: { $son-service }.

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-pas-de-son-aucune = No sound output is visible. The service itself works: { $son-service }.

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-pas-de-son-muet = Sound is muted on { $son-sortie }: muted { $son-muet }.

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-pas-de-son-volume = The volume is at { $volume } on { $son-sortie }.

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-pas-de-son-ailleurs = Sound goes to the external display: { $son-sortie }. Choose the speakers.

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-micro-muet-coupe = “Cut everything” is on: { $tout-coupe }. Microphone and camera are stopped at your request.

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-micro-muet-aucun = No microphone is visible. Plug yours in again, or check the microphone key on the keyboard.

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-micro-muet-muet = { $micro } is muted: muted { $micro-muet }.

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-micro-muet-volume = { $micro } is set to { $micro-volume }. Others can barely hear you.

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-casque-instable-eteint = Bluetooth is off: on { $bluetooth-allume }.

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-casque-instable-batterie = The battery of { $casque } is at { $casque-batterie }. Charge it before looking further.

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-casque-instable-bande = { $casque } shares the 2.4 GHz band with your Wi-Fi ({ $wifi-bande }). Choose a 5 GHz network.

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-casque-instable-absent = No headset is connected. Bluetooth itself is on: { $bluetooth-allume }.

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-imprimante-aucune = This computer knows no printer.

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-imprimante-papier = { $imprimante } is out of paper: { $imprimante-alerte }.

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-imprimante-bourrage = Paper is stuck in { $imprimante }: { $imprimante-alerte }.

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-imprimante-encre = { $imprimante } is out of ink: { $imprimante-alerte }.

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-imprimante-injoignable = { $imprimante } does not answer: { $imprimante-alerte }. It is off, or on another network.

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-imprimante-arretee = { $imprimante } is paused: state { $imprimante-etat }. Documents waiting: { $travaux }.

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-ecran-externe-eteint = Displays plugged in: { $ecrans-branches }. Displays on: { $ecrans-allumes }. It must be turned on.

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-ecran-externe-cable = The computer sees { $ecrans-branches } external displays. The cable, the adapter or the chosen input is at fault.

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-camera-coupee = “Cut everything” is on: { $tout-coupe }. Microphone and camera are stopped at your request.

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-camera-debranchee = USB devices disconnected by the system: { $camera-coupee }. The camera is probably one of them.

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-camera-aucune = The computer sees { $camera } cameras. A shutter, a key or the BIOS can turn it off.

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-camera-occupee = The camera is already used by { $camera-occupee }.

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-application-ferme-memoire = The system closed apps for lack of memory: { $memoire-tuees } since the session started.

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-application-ferme-place = { $place-octets } is left on the disk. The app can no longer write.

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-application-ferme-defaut = Crashes in the last hour: { $arrets }. The latest is { $arret-nom }. The fault is in the app.

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-application-lente-coupee = Apps cut from the network at your request: { $coupures }. A cut app waits for a long time.

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-application-lente-processeur = { $premier-processeur-nom } takes { $premier-processeur } of the processor.

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-application-lente-memoire = { $premier-memoire-nom } uses { $premier-memoire }. { $memoire-libre } of memory is left.

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-maj-bloquee-place = { $place-octets } is left. A version needs 8 GB.

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-maj-bloquee-manuelle = Updates wait for your request: manual setting { $maj-manuelle }.

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-maj-bloquee-prete = The new version is { $maj-etape }. It installs at the next restart.

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-maj-bloquee-erreur = The last attempt stopped: { $maj-erreur }. The current version is intact.

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-veille-impossible-empechee = { $veille-empechee } prevents sleep. Close it, or start sleep from the power menu.

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-veille-impossible-appareil = A device refuses sleep: { $veille-appareil }. Failures since startup: { $veille-echecs }.

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-veille-impossible-echec = Sleep failed. Failures since startup: { $veille-echecs }. The device at fault is unknown.

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-heure-fausse-pile = The computer's own clock is in { $horloge-annee }. Its battery is flat, or it was reset.

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-heure-fausse-manuelle = Automatic time is off: automatic { $heure-auto }.

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-heure-fausse-pas-accordee = The time has not been checked online yet: checked { $heure-accordee }. A network is needed.

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-heure-fausse-fuseau = The time zone is { $fuseau }. Choose your city to get local time.

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-clavier-inattendu-majuscules = Caps Lock is on: { $majuscules }. Press that key once.

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-clavier-inattendu-disposition = The layout is “{ $clavier-disposition }”, but your session is in French.

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-clavier-inattendu-collantes = Sticky keys are on: { $touches-collantes }. Shift stays down after one press.

# Nom d'une mesure dans la liste des contrôles. 40.
mesure-memoire-libre = Free memory

# Nom d'une mesure dans la liste des contrôles. 40.
mesure-processeur = Processor load

# Nom d'une mesure dans la liste des contrôles. 40.
mesure-attente-disque = Disk wait

# Nom d'une mesure dans la liste des contrôles. 40.
mesure-temperature = Temperature

# Nom d'une mesure dans la liste des contrôles. 40.
mesure-ventilateur = Fan

# Nom d'une mesure dans la liste des contrôles. 40.
mesure-place-libre = Free space

# Nom d'une mesure dans la liste des contrôles. 40.
mesure-place-octets = Free space in size

# Nom d'une mesure dans la liste des contrôles. 40.
mesure-profil = Power profile

# Nom d'une mesure dans la liste des contrôles. 40.
mesure-premier-processeur = Share of the busiest app

# Nom d'une mesure dans la liste des contrôles. 40.
mesure-premier-processeur-nom = Busiest app

# Nom d'une mesure dans la liste des contrôles. 40.
mesure-premier-memoire = Memory of the largest app

# Nom d'une mesure dans la liste des contrôles. 40.
mesure-premier-memoire-part = Share of the largest app

# Nom d'une mesure dans la liste des contrôles. 40.
mesure-premier-memoire-nom = Largest app

# Nom d'une mesure dans la liste des contrôles. 40.
mesure-capot = Lid closed

# Nom d'une mesure dans la liste des contrôles. 40.
mesure-corbeille = Trash

# Nom d'une mesure dans la liste des contrôles. 40.
mesure-telechargements = Downloads

# Nom d'une mesure dans la liste des contrôles. 40.
mesure-caches = Data that can be downloaded again

# Nom d'une mesure dans la liste des contrôles. 40.
mesure-points = States kept by the Thread

# Nom d'une mesure dans la liste des contrôles. 40.
mesure-disque-alerte = Disk alert

# Nom d'une mesure dans la liste des contrôles. 40.
mesure-disque-usure = Disk wear

# Nom d'une mesure dans la liste des contrôles. 40.
mesure-disque-erreurs = Disk errors

# Nom d'une mesure dans la liste des contrôles. 40.
mesure-batterie-sante = Battery health

# Nom d'une mesure dans la liste des contrôles. 40.
mesure-batterie-niveau = Battery level

# Nom d'une mesure dans la liste des contrôles. 40.
mesure-batterie-charge = Charging state

# Nom d'une mesure dans la liste des contrôles. 40.
mesure-consommation = Power draw

# Nom d'une mesure dans la liste des contrôles. 40.
mesure-secteur = Charger plugged in

# Nom d'une mesure dans la liste des contrôles. 40.
mesure-lumiere = Screen brightness

# Nom d'une mesure dans la liste des contrôles. 40.
mesure-wifi-carte = Wi-Fi card

# Nom d'une mesure dans la liste des contrôles. 40.
mesure-wifi-bloque = Wi-Fi blocked by the computer

# Nom d'une mesure dans la liste des contrôles. 40.
mesure-wifi-allume = Wi-Fi on

# Nom d'une mesure dans la liste des contrôles. 40.
mesure-wifi-reseaux = Networks in range

# Nom d'une mesure dans la liste des contrôles. 40.
mesure-wifi-signal = Signal

# Nom d'une mesure dans la liste des contrôles. 40.
mesure-wifi-refus = Password refused

# Nom d'une mesure dans la liste des contrôles. 40.
mesure-wifi-bande = Wi-Fi frequency

# Nom d'une mesure dans la liste des contrôles. 40.
mesure-reseau-nom = Current network

# Nom d'une mesure dans la liste des contrôles. 40.
mesure-reseau-etat = Link

# Nom d'une mesure dans la liste des contrôles. 40.
mesure-adresse = Address

# Nom d'une mesure dans la liste des contrôles. 40.
mesure-passerelle = Router

# Nom d'une mesure dans la liste des contrôles. 40.
mesure-noms = Site names

# Nom d'une mesure dans la liste des contrôles. 40.
mesure-connectivite = Internet access

# Nom d'une mesure dans la liste des contrôles. 40.
mesure-son-service = Sound service

# Nom d'une mesure dans la liste des contrôles. 40.
mesure-son-sortie = Sound output

# Nom d'une mesure dans la liste des contrôles. 40.
mesure-son-muet = Sound muted

# Nom d'une mesure dans la liste des contrôles. 40.
mesure-volume = Volume

# Nom d'une mesure dans la liste des contrôles. 40.
mesure-micro = Microphone

# Nom d'une mesure dans la liste des contrôles. 40.
mesure-micro-muet = Microphone muted

# Nom d'une mesure dans la liste des contrôles. 40.
mesure-micro-volume = Microphone level

# Nom d'une mesure dans la liste des contrôles. 40.
mesure-tout-coupe = Cut everything

# Nom d'une mesure dans la liste des contrôles. 40.
mesure-coupures = Apps cut from the network

# Nom d'une mesure dans la liste des contrôles. 40.
mesure-casque = Connected headset

# Nom d'une mesure dans la liste des contrôles. 40.
mesure-casque-batterie = Headset battery

# Nom d'une mesure dans la liste des contrôles. 40.
mesure-bluetooth-allume = Bluetooth on

# Nom d'une mesure dans la liste des contrôles. 40.
mesure-imprimante = Printer

# Nom d'une mesure dans la liste des contrôles. 40.
mesure-imprimante-etat = Printer state

# Nom d'une mesure dans la liste des contrôles. 40.
mesure-imprimante-alerte = Printer alert

# Nom d'une mesure dans la liste des contrôles. 40.
mesure-travaux = Documents waiting

# Nom d'une mesure dans la liste des contrôles. 40.
mesure-ecrans-branches = External displays plugged in

# Nom d'une mesure dans la liste des contrôles. 40.
mesure-ecrans-allumes = External displays on

# Nom d'une mesure dans la liste des contrôles. 40.
mesure-camera = Visible cameras

# Nom d'une mesure dans la liste des contrôles. 40.
mesure-camera-coupee = USB devices disconnected

# Nom d'une mesure dans la liste des contrôles. 40.
mesure-camera-occupee = Camera used by

# Nom d'une mesure dans la liste des contrôles. 40.
mesure-arrets = Crashes in the last hour

# Nom d'une mesure dans la liste des contrôles. 40.
mesure-arret-nom = Latest crash

# Nom d'une mesure dans la liste des contrôles. 40.
mesure-memoire-tuees = Closed for lack of memory

# Nom d'une mesure dans la liste des contrôles. 40.
mesure-maj-etape = Update step

# Nom d'une mesure dans la liste des contrôles. 40.
mesure-maj-erreur = Last error

# Nom d'une mesure dans la liste des contrôles. 40.
mesure-maj-manuelle = Manual update

# Nom d'une mesure dans la liste des contrôles. 40.
mesure-veille-empechee = Sleep prevented by

# Nom d'une mesure dans la liste des contrôles. 40.
mesure-veille-echecs = Failed sleeps

# Nom d'une mesure dans la liste des contrôles. 40.
mesure-veille-appareil = Device at fault

# Nom d'une mesure dans la liste des contrôles. 40.
mesure-heure-auto = Automatic time

# Nom d'une mesure dans la liste des contrôles. 40.
mesure-heure-accordee = Time checked online

# Nom d'une mesure dans la liste des contrôles. 40.
mesure-horloge-annee = Year of the internal clock

# Nom d'une mesure dans la liste des contrôles. 40.
mesure-fuseau = Time zone

# Nom d'une mesure dans la liste des contrôles. 40.
mesure-clavier-disposition = Keyboard layout

# Nom d'une mesure dans la liste des contrôles. 40.
mesure-majuscules = Caps Lock

# Nom d'une mesure dans la liste des contrôles. 40.
mesure-touches-collantes = Sticky keys

# Bouton sous une conclusion. $cible : nom d'une application. 40.
action-aide = Read the help page

# Bouton sous une conclusion. $cible : nom d'une application. 40.
action-fermer = Close { $cible }

# Bouton sous une conclusion. $cible : nom d'une application. 40.
action-regler-energie = Switch to the balanced profile

# Bouton sous une conclusion. $cible : nom d'une application. 40.
action-regler-lumiere = Lower the screen to 50%

# Bouton sous une conclusion. $cible : nom d'une application. 40.
action-regler-wifi = Turn Wi-Fi on

# Bouton sous une conclusion. $cible : nom d'une application. 40.
action-regler-bluetooth = Turn Bluetooth on

# Bouton sous une conclusion. $cible : nom d'une application. 40.
action-regler-muet = Unmute sound

# Bouton sous une conclusion. $cible : nom d'une application. 40.
action-regler-volume = Raise the volume to 40%

# Bouton sous une conclusion. $cible : nom d'une application. 40.
action-relancer-reseau = Restart the connection

# Bouton sous une conclusion. $cible : nom d'une application. 40.
action-relancer-son = Restart sound

# Bouton sous une conclusion. $cible : nom d'une application. 40.
action-relancer-micro = Unmute the microphone

# Bouton sous une conclusion. $cible : nom d'une application. 40.
action-relancer-imprimante = Resume the printer

# Bouton sous une conclusion. $cible : nom d'une application. 40.
action-ouvrir-stockage = See what fills the disk

# Bouton sous une conclusion. $cible : nom d'une application. 40.
action-ouvrir-corbeille = Look at the trash

# Bouton sous une conclusion. $cible : nom d'une application. 40.
action-ouvrir-telechargements = Open downloads

# Bouton sous une conclusion. $cible : nom d'une application. 40.
action-ouvrir-sauvegarde = Back up my documents

# Bouton sous une conclusion. $cible : nom d'une application. 40.
action-ouvrir-reseau = Choose a network

# Bouton sous une conclusion. $cible : nom d'une application. 40.
action-ouvrir-portail = Open the sign-in page

# Bouton sous une conclusion. $cible : nom d'une application. 40.
action-ouvrir-son = Choose the output or microphone

# Bouton sous une conclusion. $cible : nom d'une application. 40.
action-ouvrir-tout-coupe = See what is cut

# Bouton sous une conclusion. $cible : nom d'une application. 40.
action-ouvrir-peripheriques = Connect a device

# Bouton sous une conclusion. $cible : nom d'une application. 40.
action-ouvrir-imprimantes = Add a printer

# Bouton sous une conclusion. $cible : nom d'une application. 40.
action-ouvrir-ecran = Arrange displays

# Bouton sous une conclusion. $cible : nom d'une application. 40.
action-ouvrir-applications = See this app

# Bouton sous une conclusion. $cible : nom d'une application. 40.
action-ouvrir-temoin = See the cuts

# Bouton sous une conclusion. $cible : nom d'une application. 40.
action-ouvrir-mises-a-jour = See updates

# Bouton sous une conclusion. $cible : nom d'une application. 40.
action-ouvrir-redemarrer = Restart now

# Bouton sous une conclusion. $cible : nom d'une application. 40.
action-ouvrir-heure = Set time and time zone

# Bouton sous une conclusion. $cible : nom d'une application. 40.
action-ouvrir-clavier = Choose the layout

# Bouton sous une conclusion. $cible : nom d'une application. 40.
action-ouvrir-accessibilite = See sticky keys

# Valeur lue, dans une phrase. 15.
valeur-oui = yes

# Valeur lue, dans une phrase. 15.
valeur-non = no

# Valeur lue, dans une phrase. 15.
valeur-repond = answering

# Valeur lue, dans une phrase. 15.
valeur-muette = silent

# Valeur lue, dans une phrase. 15.
valeur-repondent = known

# Valeur lue, dans une phrase. 15.
valeur-muets = silent

# Valeur lue, dans une phrase. 15.
valeur-power-saver = saving

# Valeur lue, dans une phrase. 15.
valeur-balanced = balanced

# Valeur lue, dans une phrase. 15.
valeur-performance = performance

# Valeur lue, dans une phrase. 15.
valeur-connected = connected

# Valeur lue, dans une phrase. 15.
valeur-disconnected = not connected

# Valeur lue, dans une phrase. 15.
valeur-full = full

# Valeur lue, dans une phrase. 15.
valeur-limited = limited

# Valeur lue, dans une phrase. 15.
valeur-portal = waiting for approval

# Valeur lue, dans une phrase. 15.
valeur-none = none

# Valeur lue, dans une phrase. 15.
valeur-active = running

# Valeur lue, dans une phrase. 15.
valeur-inactive = stopped

# Valeur lue, dans une phrase. 15.
valeur-failed = failed

# Valeur lue, dans une phrase. 15.
valeur-disabled = paused

# Valeur lue, dans une phrase. 15.
valeur-discharging = draining

# Valeur lue, dans une phrase. 15.
valeur-charging = charging

# Valeur lue, dans une phrase. 15.
valeur-not-charging = on hold

# Valeur lue, dans une phrase. 15.
valeur-a-jour = up to date

# Valeur lue, dans une phrase. 15.
valeur-proposee = offered

# Valeur lue, dans une phrase. 15.
valeur-telechargement = downloading

# Valeur lue, dans une phrase. 15.
valeur-prete = ready

# Valeur lue, dans une phrase. 15.
valeur-retour = back to the previous one

# Valeur lue, dans une phrase. 15.
valeur-erreur-maj-signature = signature refused

# Valeur lue, dans une phrase. 15.
valeur-erreur-maj-place = not enough space

# Valeur lue, dans une phrase. 20.
valeur-erreur-maj-confiance = unknown signature

# Valeur lue, dans une phrase. 20.
valeur-erreur-maj-perimee = list expired

# Valeur lue, dans une phrase. 20.
valeur-erreur-maj-ecart = unexpected version

# Valeur lue, dans une phrase. 20.
valeur-erreur-maj-retenue = no news

# Valeur lue, dans une phrase. 15.
valeur-erreur-maj-reseau = no network

# Valeur lue, dans une phrase. 15.
valeur-erreur-maj-inconnue = unknown cause

# Titre. 40.
aide-titre = Help and diagnosis

# Sous le titre. 60.
aide-sous-titre = Measured on this computer, nothing sent

# Sous le titre. 60.
aide-ici = Measured on this computer

# Champ. 60.
aide-demande = What is happening?

# Exemple dans le champ. 60.
aide-indice = my computer is slow

# Titre de liste. 40.
aide-pannes = Known problems

# Sous un résultat. 40.
aide-genre-panne = Look for the cause

# Sous un résultat. 40.
aide-genre-page = Help page

# Pendant les mesures. 80.
aide-mesure = Measuring. This takes a few seconds.

# Pendant l'observation. 140.
aide-observe = Watching for 10 min at most. Use your computer as usual.

# Bouton. 40.
aide-arreter = Stop measuring

# Lien. 50.
aide-autres = See other possible causes

# Titre de liste. 40.
aide-controles = What was checked

# Au-dessus d'un bouton. 40.
aide-annulable = This can be undone.

# Au-dessus d'un bouton. 60.
aide-definitif = This cannot be undone. Save your work first.

# Bouton. 40.
aide-defaire = Undo this

# Fait. 60.
aide-faite = Done. See whether the problem is gone.

# Fait. 60.
aide-defaite = Undone. Everything is as before.

# Bouton. 40.
aide-lire = Read the help page

# Bouton. 40.
aide-chercher = Look for the cause here

# Bouton. 40.
aide-rapport = Prepare a report

# Titre. 40.
aide-rapport-titre = Report to share

# Sous le titre. 160.
aide-rapport-dit = This is everything in it. Nothing is sent on its own.

# Bouton. 40.
aide-copier = Copy the report

# Fait. 80.
aide-copie = Report copied. Read it again before sending.

# Lien. 15.
aide-retour = Back

# Indication. 90.
aide-redemarrer = Save your work, then restart from the start of the Bar.

# Service absent. 80.
aide-absente = The diagnosis does not answer. Close this window, then open it again.

# Avis sous le titre. Une action n'est plus utile. 100.
aide-changee = Things have changed. Nothing was done: run the check again.

# Avis sous le titre. Une application ne s'est pas fermée. 100.
aide-reste-ouverte = The app is still open. It may be waiting for you to save.
# Avis sous le titre. Annuler n'a rien fait : la personne a changé ce réglage entre-temps. 100.
aide-change-depuis = You changed this setting since then. Your choice is kept.

# Échec. 80.
aide-ratee = That did not work. Nothing changed.

# Suggestion in Search. $reglage: name, $avant and $apres: values. 60.
demande-regler = { $reglage }: { $avant } → { $apres }

# Slider value. $n: number. 6.
demande-pour-cent = { $n }%

# End of a suggestion. $quand: time or date. 30.
demande-jusqua = until { $quand }

# End of a suggestion. 30.
demande-session = until you log out

# Suggestion. $nom: application. 60.
demande-couper = Cut the network of { $nom }

# Suggestion. $nom: application. 60.
demande-ouvrir = Open { $nom }

# Suggestion. $nom: Settings page. 60.
demande-page = Open Settings, { $nom }

# Suggestion. $texte: the person's words. 60.
demande-chercher = Search for “{ $texte }”

# Suggestion. $titre: problem. 80.
demande-diagnostiquer = Find the cause: { $titre }

# Suggestion. $texte: the person's words. 80.
demande-restaurer = Show past states of “{ $texte }”

# Suggestion. $quand: time or date, $texte: the person's words. 80.
demande-rappeler = Reminder, { $quand }: { $texte }

# To the right of a suggestion that only opens. 30.
demande-ouvre = changes nothing

# Setting name in a suggestion. 24.
demande-reglage-lumiere = Brightness

# Setting name in a suggestion. 24.
demande-reglage-volume = Volume

# Setting name in a suggestion. 24.
demande-reglage-muet = Sound off

# Setting name in a suggestion. 24.
demande-reglage-sortie = Sound output

# Setting name in a suggestion. 24.
demande-reglage-silence = Quiet

# Setting name in a suggestion. 24.
demande-reglage-nuit = Night

# Setting name in a suggestion. 24.
demande-reglage-energie = Power

# Setting name in a suggestion. 24.
demande-reglage-wifi = Wi-Fi

# Setting name in a suggestion. 24.
demande-reglage-bluetooth = Bluetooth

# Setting name in a suggestion. 24.
demande-reglage-reseau = Network

# Setting name in a suggestion. 24.
demande-reglage-calme = Reduced motion

# Settings page in a suggestion. 24.
demande-page-reseau = Network

# Settings page in a suggestion. 24.
demande-page-ecran = Display

# Settings page in a suggestion. 24.
demande-page-son = Sound

# Settings page in a suggestion. 24.
demande-page-imprimantes = Printers

# Settings page in a suggestion. 24.
demande-page-clavier = Keyboard

# Settings page in a suggestion. 24.
demande-page-energie = Power

# Settings page in a suggestion. 24.
demande-page-apparence = Appearance

# Settings page in a suggestion. 24.
demande-page-comptes = Accounts

# Settings page in a suggestion. 24.
demande-page-stockage = Storage

# Settings page in a suggestion. 24.
demande-page-applications = Applications
