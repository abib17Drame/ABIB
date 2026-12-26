# SPDX-License-Identifier: GPL-3.0-or-later

# Durée restante. 90.
autonomie = { $h ->
    [0] Encore { $m } minutes environ.
   *[other] Encore { $h } h { $m } environ.
  }

# Nom d'un réglage. 50.
limite = S'arrêter à 80 % de charge

# Détail. 120.
limite-dit = La batterie vieillit moins vite. L'autonomie est plus courte d'un cinquième.

# Bouton. 40.
une-fois = Charger à 100 % cette fois

# Refus. 60.
limite-rate = La batterie a refusé ce réglage.

# Titre d'une partie. 30.
veille = Veille

# Qui empêche. 60.
empeche = { $qui } empêche la veille

# Personne n'empêche. 60.
personne = Rien n'empêche la veille.

# Bouton. 40.
dormir = Mettre en veille

# Bouton. 40.
quand-meme = Veille quand même

# Refus. 60.
veille-rate = La machine n'a pas pu s'endormir.

# Note. 160.
perte = À 3 %, la machine s'éteint après une minute. Le travail non enregistré est alors perdu.

# État. 10.
oui = oui

# État. 10.
non = non

# Titre d'une partie. 40.
activite = Qui fait travailler la machine

# Sous le titre. Dit que c'est une estimation. 220.
activite-dit = Une estimation, d'après le temps de calcul depuis l'ouverture de cette page. L'écran, le réseau et la carte graphique n'y sont pas comptés.

# En attendant assez de mesures. 80.
activite-attend = Première mesure dans une dizaine de secondes.

# Part d'une application, à droite. 12.
activite-part = environ { $n } %

# Dernière ligne de la liste. 40.
activite-reste = Le système et le reste
