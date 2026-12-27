# SPDX-License-Identifier: GPL-3.0-or-later

# Détail. 40.
ici = Celle qui sert d'habitude.

# Détail. 40.
choisir = Choisir comme habituelle.

# Aucune. 120.
vide = Aucune imprimante. Celles d'un réseau de confiance apparaissent seules, celles en USB dès qu'on les branche.

# Imprimante sans pilote. 80.
muette = { $modele } ne peut pas imprimer ici

# Détail. 200.
muette-dit = Son langage appartient au fabricant, et aucun pilote libre livré ici ne le parle. Enregistre le document en PDF, puis imprime-le ailleurs.

# Imprimante ancienne, un pilote libre existe. 80.
ancienne = { $modele } peut imprimer

# Détail. 200.
ancienne-dit = Un pilote libre général parle son langage. Il fait du noir et blanc simple, sans agrafage ni réglages du fabricant.

# Bouton. 30.
preparer = Préparer cette imprimante

# Refus. 120.
rate-preparer = L'imprimante n'est pas prête. Rebranche-la, et réessaie avec un compte administrateur.

# Titre d'une partie. 30.
attente = En attente

# État. 60.
avance = { $n ->
    [0] Envoi à l'imprimante.
    [one] { $n } page sortie.
   *[other] { $n } pages sorties.
  }

# Cause. 50.
bourrage = Du papier est coincé.

# Ce qu'on fait. 60.
bourrage-faire = Retire la feuille, puis reprends.

# Cause. 50.
papier = Plus de papier.

# Ce qu'on fait. 60.
papier-faire = Remets des feuilles A4, puis reprends.

# Cause. 50.
encre = Plus d'encre.

# Ce qu'on fait. 60.
encre-faire = Change la cartouche, puis reprends.

# Cause. 50.
capot = Un capot est ouvert.

# Ce qu'on fait. 60.
capot-faire = Ferme-le, puis reprends.

# Cause. 50.
hors-ligne = Elle ne répond pas.

# Ce qu'on fait. 60.
hors-ligne-faire = Vérifie qu'elle est allumée et sur ce réseau.

# Cause. 50.
format = Elle n'a pas compris ce document.

# Ce qu'on fait. 60.
format-faire = Enregistre-le en PDF et réessaie.

# Cause. 50.
arretee = Elle est en pause.

# Ce qu'on fait. 60.
arretee-faire = Reprends quand elle est prête.

# Bouton. 30.
annuler = Annuler ce document

# Bouton. 30.
reprendre = Reprendre

# Bouton. 40.
reprendre-a = Reprendre à la page { $n }

# Titre d'un avis. 50.
autre = Ce n'est pas ton imprimante

# Avis. 160.
autre-dit = Une autre imprimante s'appelle aussi { $nom } sur ce réseau. Choisis-la dans les Réglages si tu veux t'en servir.

# Titre d'une partie. 30.
numeriser = Numériser

# Bouton. 40.
numeriser-ici = Numériser un papier

# Attente. 60.
cherche = Recherche des scanners.

# Attente. 60.
lecture = Lecture de la page.

# Aucun scanner. 120.
sans-scanner = Aucun scanner trouvé. Vérifie qu'il est allumé et relié à cette machine.

# Bouton. 30.
chercher-encore = Chercher encore

# Compte. 40.
lues = { $n ->
    [one] { $n } page prête.
   *[other] { $n } pages prêtes.
  }

# Détail. 60.
poser = Pose la feuille face contre la vitre.

# Bouton. 30.
une-page = Lire la page

# Bouton. 30.
page-suivante = Lire la page suivante

# Bouton. 30.
chargeur = Lire tout le chargeur

# Bouton. 30.
enregistrer = Enregistrer en PDF

# Bouton. 30.
jeter = Jeter ces pages

# Réussite. 100.
fait = { $nom } est dans { $dossier }.

# Bouton. 30.
voir = Ouvrir le dossier

# Nom du fichier, codes de date gardés. 40.
nom-du-fichier = Papier du %Y-%m-%d

# Refus. 80.
rate-choix = Le choix de l'imprimante n'a pas été gardé.

# Refus. 80.
rate-annuler = Le document n'a pas pu être annulé.

# Refus. 100.
rate-reprendre = L'impression n'a pas repris. Annule le document et relance-le.

# Chargeur arrêté en route. 140.
lecture-arretee = La lecture s'est arrêtée avant la fin. Vérifie les pages, puis lis les feuilles qui manquent.

# Refus. 100.
rate-lecture = La page n'a pas été lue. Les pages déjà lues sont gardées.

# Refus. 80.
rate-enregistrer = Le PDF n'a pas été écrit. Les pages sont gardées.
