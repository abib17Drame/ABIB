# SPDX-License-Identifier: GPL-3.0-or-later

# Titre du Fil sans document. 40.
fil-titre = Derniers documents changés

# Sous le nom du document. 60.
fil-sous = Sur cet ordinateur seulement, 60 jours au plus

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

# Raccourci Super+Échap en échec. $quoi : ce qui n'est pas coupé. 60.
tout-echec = Toujours ouvert : { $quoi }

# Dans la Barre pendant une capture. 12.
capture-micro = Micro

# Dans la Barre pendant une capture. 12.
capture-camera = Caméra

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
page-versions = Mises à jour

# Un résultat de la Recherche. 40.
page-aide = Aide et diagnostic

# Un résultat de la Recherche. 40.
page-machine = Cette machine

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

# Dite une seule fois, au premier état gardé. 50.
idee-fil = L'état d'avant est gardé.

# Sous la phrase d'avant. 60.
idee-fil-dit = Super+Z pour y revenir.

# Dite une seule fois, après le nom d'une application. 50.
idee-sort = Des données partent sur internet.

# Sous la phrase d'avant. 60.
idee-sort-dit = Le signe ↗ le montre. Touche-le pour voir et couper.

# Dite une seule fois, au premier réglage provisoire. 50.
idee-provisoire = Ce réglage est provisoire.

# Sous la phrase d'avant. 60.
idee-provisoire-dit = Il revient tout seul. Super+T pour le garder.
