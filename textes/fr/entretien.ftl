# SPDX-License-Identifier: GPL-3.0-or-later

# Titre d'une partie. 40.
titre = Santé du disque

# État. 140.
pas-encore = ABIB relit tout le disque chaque mois, quand tu ne travailles pas. Pas encore fait.

# État. 140.
en-cours = Première relecture commencée. Elle avance sur secteur, quand tu ne travailles pas.

# État. $jour : date. 80.
faite = Tout le disque a été relu le { $jour }.

# État. 100.
reparees = { $n ->
    [one] Une erreur a été réparée toute seule.
   *[other] { $n } erreurs ont été réparées toutes seules.
}

# État. 80.
saine = Aucun fichier n'est abîmé.

# État. 180.
ailleurs = Un défaut a été trouvé, mais aucun de tes fichiers n'est touché. Sauvegarde quand même.

# Alerte. 100.
abimes = { $n ->
    [one] Un de tes fichiers est abîmé.
   *[other] { $n } de tes fichiers sont abîmés.
}

# Suite de la liste. 40.
autres = { $n ->
    [one] et un autre
   *[other] et { $n } autres
}

# Conseil. 220.
quoi-faire = Reprends-les depuis ta sauvegarde. L'historique du disque peut partager le même défaut. Si ça revient, change de disque.

# Titre d'un avis. 50.
avis-titre = Un fichier est abîmé

# Avis. $nom : fichier. $n : combien d'autres. 220.
avis = { $n ->
    [0] { $nom } ne se lit plus en entier. Reprends-le depuis ta sauvegarde.
    [one] { $nom } et un autre ne se lisent plus en entier. Reprends-les depuis ta sauvegarde.
   *[other] { $nom } et { $n } autres ne se lisent plus en entier. Reprends-les depuis ta sauvegarde.
}
