# SPDX-License-Identifier: GPL-3.0-or-later

# Titre d'une partie. 30.
famille = Famille

# Refus. 80.
rate = Le cadre n'a pas changé. Réessaie.

# Refus. 80.
rate-age = L'âge des applications n'a pas été posé. Rien n'a changé.

# Refus. 80.
refuse = Il faut le mot de passe d'un parent.

# Titre. 40.
mon-cadre = Ton cadre

# Temps restant. 60.
reste = { $n ->
    [0] Le temps d'aujourd'hui est fini.
    [one] Il te reste { $n } minute.
   *[other] Il te reste { $n } minutes.
  }

# Note. 140.
demander-dit = Besoin de finir ? Appelle un parent : il accorde du temps ici, avec son mot de passe.

# Bouton. 30.
accorder = { $n } minutes de plus

# Attente. 60.
attente = En attente du mot de passe d'un parent.

# Horaires. 60.
de-a = De { $debut } à { $fin }.

# Durée. 60.
par-jour = { $duree } par jour.

# Applications. 60.
applis = Applications : { $age }.

# Aucune. 40.
aucune-regle = Aucune limite.

# Heure. 10.
heure = { $h } h { $m }

# Durée. 20.
duree = { $h ->
    [0] { $m } min
   *[other] { $m ->
        [0] { $h } h
       *[other] { $h } h { $m }
    }
  }

# Pas de durée. 20.
sans-limite = Sans limite

# Tous les âges. 20.
tous-ages = Toutes

# Âge. 20.
age = jusqu'à { $n } ans

# Sous le nom. 60.
cadre = Un cadre posé ensemble

# Note. 160.
visible = Ton enfant voit ces règles dans ses réglages. ABIB ne te montre ni ses messages, ni ce qu'il regarde.

# Nom d'un réglage. 40.
horaires = Seulement à certaines heures

# Nom d'un réglage. 40.
debut = À partir de

# Nom d'un réglage. 40.
fin = Jusqu'à

# Nom d'un réglage. 40.
chaque-jour = Temps par jour

# Nom d'un réglage. 40.
applications = Applications à installer

# Détail. 120.
applications-dit = L'âge vient de l'éditeur. Au-dessus, l'installation demande ton mot de passe.

# Note. 260.
web = Pour le web, choisis des noms de domaine filtrés dans Réseau. Ce filtre se contourne. Il ne remplace pas une discussion.

# Bouton. 30.
enregistrer = Enregistrer

# Bouton. 30.
retour = Retour

# Titre d'une partie. 40.
en-plus = Du temps en plus

# Note. 100.
en-plus-dit = La session se rouvre au même point. La règle revient ensuite.

# Titre d'une partie. 40.
fin-du-cadre = Fin du cadre

# Note. 80.
retirer-dit = Toutes les règles partent en une fois. Aucun fichier ne change.

# Bouton. 40.
retirer = Retirer toutes les règles

# Réussite. 60.
accorde = Temps accordé.

# Réussite. 60.
enregistre = Cadre enregistré.

# Réussite. 60.
retire = Il n'y a plus de règles.

# État. 10.
oui = oui

# État. 10.
non = non

# Titre d'un avis. 50.
avis = { $n ->
    [one] Encore { $n } minute
   *[other] Encore { $n } minutes
  }

# Avis. 140.
avis-dit = L'écran se fermera à clé. Tes documents restent ouverts derrière. Enregistre quand même.
