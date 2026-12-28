# SPDX-License-Identifier: GPL-3.0-or-later

# Titre du Fil sans document. 40.
fil-titre = Derniers documents changés

# Sous le nom du document. 60.
fil-sous = Sur cet ordinateur seulement, 60 jours au plus

# Sous le nom d'un document. $ou : son dossier. 90.
fil-sous-ici = Dans { $ou }, 60 jours au plus

# Entrée, quand l'état choisi vient de disparaître. 80.
fil-etat-parti = Cet état est parti. Vérifie celui qui est choisi.

# Liste vide. 70.
fil-vide = Aucun état gardé. Le premier arrive après un enregistrement.

# Le service ne répond pas. 60.
fil-arrete = L'historique est arrêté. Rien n'est gardé en ce moment.

# À droite d'une ligne : le plus ancien état. 24.
fil-depart = état de départ

# À droite d'une ligne : l'état d'avant un retour. 24.
fil-avant = avant un retour

# Une période sans état. $raison : phrase courte. 60.
fil-trou = Aucun état gardé, { $raison }

# Raison d'une période sans état. 24.
fil-raison-arret = service arrêté

# Raison d'une période sans état. 24.
fil-raison-suspendu = suspendu par toi

# Raison d'une période sans état. 24.
fil-raison-sature = trop de changements

# Raison d'une période sans état : des dossiers sans surveillance. 24.
fil-raison-limite = dossiers trop nombreux

# Raison d'une période sans état. 24.
fil-raison-place = disque plein

# Raison d'une période sans état. 24.
fil-raison-coupure = coupure de courant

# Raison d'une période sans état. 24.
fil-raison-echec = lecture impossible

# Nombre d'états d'un document. 24.
fil-etats = { $n ->
    [one] un état
   *[other] { $n } états
}

# Bouton. $quand : heure ou date. 40.
fil-revenir = Revenir à { $quand }

# Bouton. 24.
fil-copie = Copie à côté

# Bouton : efface un état gardé. 24.
fil-oublier = Oublier cet état

# Bouton : ouvre l'histoire d'un document. 24.
fil-voir = Voir ses états

# Le document est ouvert ailleurs. $nom : la copie faite. 80.
fil-ouvert = « { $nom } » est à côté. Pour remplacer l'original, ferme-le.

# Après un retour. 70.
fil-revenu = Le document est revenu à { $quand }. L'état d'avant est gardé.

# Après une copie. $nom : nom du fichier. 80.
fil-copie-faite = « { $nom } » est à côté de l'original.

# Pas assez de place. 80.
fil-place = Le disque est trop plein pour garder l'état actuel. Rien n'a changé.

# Aperçu : aucun écart. 40.
fil-pareil = Identique au document actuel

# Aperçu. $plus et $moins : paragraphes. 60.
fil-ecarts = { $plus } de plus, { $moins } de moins

# Aperçu. $texte : début du premier paragraphe en plus. 60.
fil-ajoute = + « { $texte } »

# Aperçu. $texte : début du premier paragraphe en moins. 60.
fil-retire = − « { $texte } »

# Bouton : redémarre un service arrêté. 24.
relancer = Relancer

# Titre des échéances. 40.
ech-titre = Pour un moment

# Sous le titre des échéances. 60.
ech-sous = Chaque réglage revient seul

# Aucune échéance. 80.
ech-vide = Rien de provisoire. Fais un clic secondaire sur un réglage pour en choisir un.

# Échéance. $valeur : valeur d'origine. 40.
ech-revient = puis { $valeur }

# Bouton : rend le réglage permanent. 24.
ech-garder = Garder

# Bouton. 24.
ech-retablir = Rétablir maintenant

# Bouton. 24.
ech-prolonger = Une heure de plus

# Fin d'une échéance. $quand : heure. 30.
ech-jusqua = jusqu'à { $quand }

# Fin d'une échéance. 30.
ech-debranche = jusqu'au débranchement

# Fin d'une échéance. $nom : réseau. 40.
ech-lieu = tant que je suis sur « { $nom } »

# Fin d'une échéance. $nom : application. 40.
ech-fermeture = jusqu'à la fermeture de { $nom }

# Fin d'une échéance. 30.
ech-session = jusqu'à la déconnexion

# Menu d'un réglage : durée. 30.
ech-15 = Pour 15 minutes

# Menu d'un réglage : durée. 30.
ech-60 = Pour une heure

# Menu d'un réglage : durée. 30.
ech-180 = Pour trois heures

# Menu d'un réglage : durée. 30.
ech-soir = Jusqu'à demain matin

# Une échéance n'a pas pu commencer. 70.
ech-refusee = Ce réglage n'a pas changé. Le service des échéances ne répond pas.

# Nom d'un réglage. 24.
reglage-lumiere = Lumière

# Nom d'un réglage. 24.
reglage-volume = Volume

# Nom d'un réglage. 24.
reglage-muet = Son coupé

# Nom d'un réglage. 24.
reglage-sortie = Sortie du son

# Nom d'un réglage. 24.
reglage-silence = Silence

# Nom d'un réglage. 24.
reglage-nuit = Nuit

# Nom d'un réglage. 24.
reglage-energie = Énergie

# Nom d'un réglage. 24.
reglage-wifi = Wi-Fi

# Nom d'un réglage. 24.
reglage-bluetooth = Bluetooth

# Nom d'un réglage. 24.
reglage-reseau = Réseau

# Nom d'un réglage. 24.
reglage-calme = Mouvement réduit

# État d'un réglage. 12.
oui = activé

# État d'un réglage. 12.
non = coupé

# Titre du Témoin. 40.
sort-titre = Ce qui sort

# Sous le titre du Témoin. 70.
sort-sous = Quantités envoyées. Le contenu n'est jamais lu.

# Le Témoin mesure, rien ne sort. 60.
sort-vide = Aucune application n'a rien envoyé

# Le Témoin ne mesure plus. 80.
sort-arrete = Témoin arrêté. ABIB ne sait pas ce qui sort en ce moment.

# À droite d'une application. 24.
sort-coupe = réseau coupé

# Bouton. 24.
sort-couper = Couper

# Bouton. 24.
sort-couper-heure = Couper une heure

# Bouton. 24.
sort-rendre = Rendre le réseau

# Trafic des services partagés. 24.
sort-systeme = Système

# Raccourci Super+Échap. 60.
tout-coupe = Réseau, micro et caméra coupés

# Raccourci Super+Échap, second appui. 60.
tout-rendu = Réseau, micro et caméra rendus

# Second appui en échec. $quoi : ce qui reste coupé. 60.
tout-tenu = Toujours coupé : { $quoi }

# Raccourci Super+Échap en échec. $quoi : ce qui n'est pas coupé. 60.
tout-echec = Toujours ouvert : { $quoi }

# Dans la Barre pendant une capture. 12.
capture-micro = Micro

# Dans la Barre pendant une capture. 12.
capture-camera = Caméra

# Dans la Barre quand le guet des captures est tombé. 12.
capture-inconnue = Captures ?

# Sous le titre de « Ce qui sort », quand le guet des captures est tombé. 90.
capture-inconnue-dit = Le guet des captures est tombé. Dans le doute, les avis restent cachés.

# Dans la Barre pendant une capture. 12.
capture-ecran = Écran

# Titre de la liste des avis. 24.
avis-titre = Avis

# Sous le titre des avis. 40.
avis-sous = Gardés sept jours

# Aucun avis. 40.
avis-vide = Aucun avis

# Le service des avis ne répond pas. 60.
avis-arrete = Les avis sont arrêtés

# Bouton. 24.
avis-retirer = Retirer

# Bouton. 24.
avis-tout = Tout retirer

# Bouton : ouvre ce dont parle l'avis. 24.
avis-ouvrir = Ouvrir

# Bouton : coupe les avis de cette application. 40.
avis-muet = Ne plus voir ces avis

# L'application est partie. 70.
avis-expire = Cette application est fermée. Ouvre-la pour répondre.

# Dans la Barre, après un point. $n avis à lire. 16.
marque-avis = { $n ->
    [one] { $n } avis
   *[other] { $n } avis
}

# Dans la Barre, après deux traits. $n réglages qui finiront seuls. 20.
marque-echeances = { $n } pour un moment

# Un avis en résume plusieurs. 24.
avis-nombre = { $n } avis

# Titre de la carte des raccourcis. 40.
raccourcis-titre = Raccourcis du clavier

# Sous le titre des raccourcis. 60.
raccourcis-sous = Ils se changent dans les Réglages

# Effet d'un raccourci. 40.
rac-recherche = Recherche

# Effet d'un raccourci. 40.
rac-fil = Le Fil de ce document

# Effet d'un raccourci. 40.
rac-fil-systeme = Le Fil de tous les documents

# Effet d'un raccourci. 40.
rac-echeances = Réglages provisoires

# Effet d'un raccourci. 40.
rac-avis = Avis

# Effet d'un raccourci. 40.
rac-fenetres = Passer d'une fenêtre à l'autre

# Effet d'un raccourci. 40.
rac-placer = Placer la fenêtre

# Effet d'un raccourci. 40.
rac-rang = Application de ce rang dans la Barre

# Effet d'un raccourci. 40.
rac-espace = Espace d'avant, espace d'après

# Effet d'un raccourci. 40.
rac-verrou = Verrouiller

# Effet d'un raccourci. 40.
rac-clavier = Clavier suivant

# Effet d'un raccourci. 40.
rac-capture = Capture de l'écran

# Effet d'un raccourci. 40.
rac-lecteur = Lecteur d'écran

# Effet d'un raccourci. 40.
rac-ecran-noir = Écran noir : le chercher

# Effet d'un raccourci. 40.
rac-couper = Couper réseau, micro et caméra

# Effet d'un raccourci. 40.
rac-fermer = Fermer la fenêtre

# Un service a refusé. $raison : phrase technique courte. 90.
echec = Rien n'a changé. Raison donnée : { $raison }

# Dans la Barre, quand le Témoin ne mesure plus. 20.
sort-arrete-court = Témoin arrêté

# Un résultat de la Recherche. 40.
page-applications = Applications et accès

# Un résultat de la Recherche. 40.
page-reseau = Réseau

# Un résultat de la Recherche. 40.
page-ecran = Écran

# Un résultat de la Recherche. 40.
page-son = Son

# Un résultat de la Recherche. 40.
page-imprimantes = Imprimantes

# Un résultat de la Recherche. 40.
page-clavier = Clavier et langues

# Un résultat de la Recherche. 40.
page-energie = Énergie

# Un résultat de la Recherche. 40.
page-apparence = Apparence

# Un résultat de la Recherche. 40.
page-acces = Accessibilité

# Un résultat de la Recherche. 40.
page-comptes = Comptes

# Un résultat de la Recherche. 40.
page-stockage = Stockage et Fil

# Un résultat de la Recherche. 40.
page-avis = Avis

# Un résultat de la Recherche. 40.
page-versions = Mises à jour

# Un résultat de la Recherche. 40.
page-aide = Aide et diagnostic

# Un résultat de la Recherche. 40.
page-machine = Cette machine

# Un résultat de la Recherche. 40.
page-preter = Prêter l'ordinateur

# Un résultat de la Recherche. 40.
page-ejecter = Éjecter une clé USB

# Un résultat de la Recherche. 40.
page-vpn = VPN

# Lu par le lecteur d'écran, quand l'ordinateur est prêté. 60.
voix-invite = Barre d'ABIB, session Invité

# Un résultat de la Recherche. 40.
panne-lenteur = Chercher pourquoi c'est lent

# Un résultat de la Recherche. 40.
panne-son = Chercher pourquoi il n'y a pas de son

# Un résultat de la Recherche. 40.
panne-internet = Chercher pourquoi internet manque

# Un résultat de la Recherche. 40.
panne-imprimante = Chercher pourquoi rien ne s'imprime

# Un résultat de la Recherche. 40.
panne-ecran = Chercher pourquoi l'écran reste noir

# Une rangée des échéances. 24.
ech-rappel = Rappel

# Bouton : retire un rappel. 24.
ech-oublier = Oublier

# Une proposition acceptée a échoué. 80.
proposition-ratee = Rien n'a changé. Ce geste n'a pas marché, essaie de nouveau.

# Titre avant de connaître le clavier. 40.
carte-titre = Ton clavier

# Sous le nom du clavier. 70.
carte-sous = Tiens AltGr ou Maj : les touches changent

# Sous le nom, clavier américain. 70.
carte-compose = Tape Alt droite, puis les deux touches

# Deux gestes de suite. $un, $deux. 24.
carte-puis = { $un } puis { $deux }

# Un signe que ce clavier n'a pas. 24.
carte-absent = Pas sur ce clavier

# Nom d'un agencement. 30.
clavier-azerty = Français AZERTY

# Nom d'un agencement. 30.
clavier-qwerty = Anglais QWERTY

# Nom d'un agencement. 30.
clavier-accents = QWERTY avec accents

### Les mots de la Barre elle-même, lus une fois dans textes.rs

# Un curseur des réglages rapides. 20.
mot-lumiere = Lumière

# Un curseur des réglages rapides. 20.
mot-son = Son

# À la place du volume, quand il vaut zéro. 12.
mot-muet = coupé

# Une bascule. 16.
mot-wifi = Wi-Fi

# Une bascule : aucun avis ne se montre. 16.
mot-silence = Silence

# Une bascule : le thème sombre. 16.
mot-nuit = Mode nuit

# Trois états de la bascule Énergie, séparés par une espace : économie, équilibre, puissance. 14 chacun.
mot-energie = Économie Équilibre Puissance

# Nature d'un résultat. 16.
mot-application = Application

# Nature d'un résultat. 16.
mot-reglage = Réglage

# Nature d'un résultat. 16.
mot-action = Action

# Nature d'un résultat. 16.
mot-calcul = Calcul

# Menu. 30.
mot-ouvrir = Ouvrir

# Menu. 30.
mot-nouvelle = Nouvelle fenêtre

# Menu. 30.
mot-epingler = Garder dans la Barre

# Menu. 30.
mot-detacher = Retirer de la Barre

# Menu. 30.
mot-reduire = Réduire

# Menu : ferme la seule fenêtre de l'application. 30.
mot-fermer = Fermer

# Menu : ferme toutes les fenêtres de l'application. 30.
mot-fermer-tout = Tout fermer

# Titre du menu de la Barre. 20.
mot-barre = Barre

# Menu. 32.
mot-placer-en-haut = Placer la Barre en haut

# Menu. 32.
mot-placer-en-bas = Placer la Barre en bas

# Dernier résultat. 30.
mot-web = Chercher sur le web

# Nature du résultat du web. 28.
mot-sort = Sort de l'ordinateur

# Nature d'un résultat. 16.
mot-fenetre = Fenêtre

# Avant la demande, entre guillemets, quand rien ne correspond. 16.
mot-rien = Rien pour

# Dans le champ vide de la Recherche. 34.
mot-question = Que cherches-tu ?

# Une bascule. 16.
mot-energie-nom = Énergie

# Une bascule : la quantité de mouvement. 16.
mot-calme = Animations

# Deux états de la bascule Mouvement, séparés par une espace. 14 chacun.
mot-calme-etats = complètes réduites

# État d'une bascule. 14.
mot-active = allumé

# État d'une bascule. 14.
mot-coupe = éteint

# Bouton rond et menu. 32.
mot-reglages = Tous les réglages

# Bouton et résultat. 16.
mot-verrouiller = Verrouiller

# Bouton. 16.
mot-eteindre = Éteindre

# Bouton. 16.
mot-veille = Veille

# Bouton. 16.
mot-redemarrer = Redémarrer

# Sous les boutons d'arrêt. 60.
mot-enregistre = Enregistre tes documents avant d'éteindre.

# Titre dit à voix. 32.
mot-rapides = Réglages rapides

# Titre et résultat. 20.
mot-agenda = Agenda

# Titre et résultat. 32.
mot-arret = Éteindre ou redémarrer

# Bouton dit à voix. 24.
mot-mois-avant = Mois d'avant

# Bouton dit à voix. 24.
mot-mois-apres = Mois d'après

# En bas des réglages rapides, sans batterie. 30.
mot-secteur = Sur secteur

# Après le niveau de la batterie. 16.
mot-charge = en charge

# Avant le niveau de la batterie. 16.
mot-batterie = Batterie

# Sept initiales, du lundi au dimanche, séparées par une espace.
mot-jours = L M M J V S D

# Douze mois, séparés par une espace.
mot-mois = Janvier Février Mars Avril Mai Juin Juillet Août Septembre Octobre Novembre Décembre

# Dit à voix, dans l'agenda. $jour, $mois et $annee d'aujourd'hui. 40.
voix-aujourdhui = Aujourd'hui, { $jour } { $mois } { $annee }

# Dit à voix : la liste. 20.
voix-resultats = Résultats

# Dit à voix. 24.
voix-aucun = Aucun résultat

# Dit à voix. $n résultats, $premier : le meilleur. 60.
voix-compte = { $n ->
    [one] Un résultat, { $premier }
   *[other] { $n } résultats, { $premier } en premier
}

# Dit à voix : le nom du champ. 20.
voix-recherche = Recherche

# Dit à voix : le Cran. 30.
voix-ouvrir-recherche = Ouvrir la Recherche

# Dit à voix, après le nom d'une application. $n fenêtres. 24.
voix-fenetres = { $n ->
    [0] fermée
    [1] ouverte
   *[other] { $n } fenêtres
}

# Dit à voix. $etat : le nombre de fenêtres. 40.
voix-devant = { $etat }, au premier plan

# Dit à voix : les applications qui ne tiennent pas. $n. 40.
voix-suite = { $n ->
    [one] Une application de plus
   *[other] { $n } applications de plus
}

# Dit à voix. 24.
voix-reseau-fil = réseau par câble

# Dit à voix. 24.
voix-reseau-sans = réseau sans fil

# Dit à voix. 24.
voix-reseau-coupe = réseau coupé

### Éteindre et redémarrer (SES-007)

# Titre d'une annonce, pendant que les fenêtres se ferment. 50.
fin-attente-eteindre = Extinction dès que tout est fermé

# Titre d'une annonce, pendant que les fenêtres se ferment. 50.
fin-attente-redemarrer = Redémarrage dès que tout est fermé

# Sous le titre. La croix est à droite de l'annonce. 70.
fin-attente-dit = La machine attend 10 secondes. La croix annule.

# Sous le titre, batterie vide. 70.
fin-attente-urgente = La batterie est vide : extinction dans 10 secondes au plus.

# Titre du menu. $nom : une application ou une fenêtre. 34.
fin-bloque = Encore ouverte : { $nom }

# Titre du menu quand la liste des fenêtres manque. 40.
fin-inconnues = Fenêtres ouvertes : inconnues

# Menu. $nom : une application ou une fenêtre. 34.
fin-montrer = Montrer { $nom }

# Menu. Ce geste ne se rattrape pas. 34.
fin-force-eteindre = Éteindre sans enregistrer

# Menu. Ce geste ne se rattrape pas. 34.
fin-force-redemarrer = Redémarrer sans enregistrer

# Menu. 34.
fin-reste-eteindre = Ne pas éteindre

# Menu. 34.
fin-reste-redemarrer = Ne pas redémarrer

# Après un abandon. 60.
fin-abandon-eteindre = La machine reste allumée

# Après un abandon. 60.
fin-abandon-redemarrer = La machine ne redémarre pas

# Bouton : efface toute l'histoire. 24.
fil-oublier-tout = Oublier ce fichier

# Sous le nom du document, avant d'effacer son histoire. $ou : son dossier. 130.
fil-oubli-sous = Dans { $ou }. Effacer une histoire est définitif. Le document lui-même reste.

# Premier choix. 60.
fil-garder-dit = Garder tous ses états passés

# Bouton. 24.
fil-garder = Garder l'histoire

# Deuxième choix. 60.
fil-oublier-dit = Effacer ses états passés, puis reprendre de zéro

# Troisième choix. 60.
fil-prive-dit = Effacer ses états passés et ne plus jamais le suivre

# Bouton. 24.
fil-prive = Ne plus le suivre

# Après l'effacement. 60.
fil-oublie = Ses états passés sont effacés.

# Après le marquage privé. 80.
fil-prive-fait = Ses états passés sont effacés. Il n'est plus suivi.

### Captures (AUD-007 à AUD-010)

# Titre du menu ouvert par Impr. 34.
prise-titre = Prendre une image

# Titre du menu. La touche se nomme comme sur le clavier. 34.
prise-titre-film = Filmer. Impr arrête.

# Menu. Suit « Prendre une image » ou « Filmer ». 34.
prise-ecran = Tout l'écran

# Menu, quand il y a plusieurs écrans. $nom : celui du câble, HDMI-A-1. 34.
prise-ecran-nom = L'écran { $nom }

# Menu. 34.
prise-zone = Une zone

# Menu. $titre : le titre de la fenêtre. 60.
prise-fenetre = Fenêtre : { $titre }

# Menu : passer aux films. Rien n'est encore filmé. 34.
prise-filmer = Filmer plutôt

# Menu : revenir aux images. 34.
prise-photo = Prendre une image plutôt

# Sous la zone. Les flèches la déplacent. 70.
prise-zone-place = Flèches : déplacer. Tab : agrandir. Entrée : prendre.

# Sous la zone. Les flèches changent sa taille. 70.
prise-zone-taille = Flèches : agrandir. Tab : déplacer. Entrée : prendre.

# Marque de la Barre, pendant un film. La toucher arrête. 20.
prise-arreter = Arrêter le film

# Annonce. 50.
prise-rangee = Image rangée dans Images

# Sous l'annonce. La toucher ouvre l'image. 70.
prise-rangee-dit = Elle est aussi dans le presse-papiers. Touche ici pour l'ouvrir.

# Annonce. 50.
prise-film-range = Film rangé dans Images

# Sous l'annonce. 70.
prise-film-dit = Il est muet. Touche ici pour l'ouvrir.

# Annonce : disque plein, ou fenêtre filmée fermée. 50.
prise-film-coupe = Le film s'est arrêté seul

# Sous l'annonce. 70.
prise-film-coupe-dit = Le début est dans Images. Touche ici pour l'ouvrir.

# Annonce. 50.
prise-ratee = L'écran n'a pas pu être pris

# Sous l'annonce. 70.
prise-ratee-dit = Rien n'est rangé. Réessaie avec Impr.

# Nom de fichier, sans son genre. $quand : 2026-12-26 18.30.12.
prise-fichier = Capture { $quand }

# Nom de fichier, sans son genre. $quand : 2026-12-26 18.30.12.
prise-fichier-film = Film { $quand }

# Une ligne de « Ce qui sort », après le nom de l'application. 40.
partage-ecran = montre ton écran

# Bouton. 20.
partage-arreter = Arrêter

# Ce qui vient de se passer. 60.
partage-fini = Ton écran n'est plus montré

# L'arrêt a échoué. Fermer l'application y met fin. 70.
partage-tenu = Le partage continue. Ferme l'application pour l'arrêter.

### Copies (SAI-010)

# Titre du Tiroir. 34.
copies-titre = Copies

# Sous le titre. 70.
copies-sous = Verrouiller l'écran les efface. Rien n'est écrit sur le disque.

# Sous le titre, historique éteint. 70.
copies-eteint-dit = Les Réglages l'allument, à la page Clavier.

# À la place de la liste. 60.
copies-eteint = L'historique est éteint

# À la place de la liste. 60.
copies-vide = Aucune copie pour l'instant

# Bouton : remettre dans le presse-papiers. 20.
copies-reprendre = Copier

# Bouton : retirer cette copie. 20.
copies-oublier = Oublier

# Bouton : vider la liste. 20.
copies-tout-oublier = Tout oublier

# Ce qui vient de se passer. 60.
copies-reprise = Copié. Ctrl+V le colle.

# Ce qui vient de se passer. 60.
copies-ratee = La copie n'est pas revenue

# Ce qui vient de se passer. 60.
copies-oubliees = Tout est oublié

# Une ligne de la liste des raccourcis. 40.
rac-copies = Ouvrir l'historique des copies

# Dite une seule fois, au premier état gardé. 50.
idee-fil = L'état d'avant est gardé.

# Sous la phrase d'avant. 60.
idee-fil-dit = Super+Z pour y revenir.

# Dite une seule fois, après le nom d'une application. 50.
idee-sort = Des données partent sur internet.

# Sous la phrase d'avant. 60.
idee-sort-dit = Le signe → le montre. Touche-le pour voir et couper.

# Dite une seule fois, au premier réglage provisoire. 50.
idee-provisoire = Ce réglage est provisoire.

# Sous la phrase d'avant. 60.
idee-provisoire-dit = Il revient tout seul. Super+T pour le garder.
