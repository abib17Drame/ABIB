# SPDX-License-Identifier: GPL-3.0-or-later

# Titre d'une partie. 30.
famille = Family

# Refus. 80.
rate = The limits were not changed. Try again.

# Refus. 80.
rate-age = The application age was not set. Nothing changed.

# Refus. 80.
refuse = A parent's password is needed.

# Titre. 40.
mon-cadre = Your limits

# Temps restant. 60.
reste = { $n ->
    [0] Today's time is over.
    [one] You have { $n } minute left.
   *[other] You have { $n } minutes left.
  }

# Note. 140.
demander-dit = Need to finish? Call a parent: they can give more time here, with their password.

# Bouton. 30.
accorder = { $n } more minutes

# Attente. 60.
attente = Waiting for a parent's password.

# Horaires. 60.
de-a = From { $debut } to { $fin }.

# Durée. 60.
par-jour = { $duree } a day.

# Applications. 60.
applis = Applications: { $age }.

# Aucune. 40.
aucune-regle = No limits.

# Heure. 10.
heure = { $h }:{ $m }

# Durée. 20.
duree = { $h ->
    [0] { $m } min
   *[other] { $m ->
        [0] { $h } h
       *[other] { $h } h { $m } min
    }
  }

# Pas de durée. 20.
sans-limite = No limit

# Tous les âges. 20.
tous-ages = All

# Âge. 20.
age = up to age { $n }

# Sous le nom. 60.
cadre = Limits you agree on together

# Note. 160.
visible = Your child sees these rules in their settings. ABIB does not show you their messages or what they look at.

# Nom d'un réglage. 40.
horaires = Only at certain hours

# Nom d'un réglage. 40.
debut = From

# Nom d'un réglage. 40.
fin = Until

# Nom d'un réglage. 40.
chaque-jour = Time per day

# Nom d'un réglage. 40.
applications = Applications to install

# Détail. 120.
applications-dit = The age comes from the publisher. Above it, installing asks for your password.

# Note. 260.
web = For the web, choose filtered domain names under Network. That filter can be bypassed. It does not replace talking together.

# Bouton. 30.
enregistrer = Save

# Bouton. 30.
retour = Back

# Titre d'une partie. 40.
en-plus = Extra time

# Note. 100.
en-plus-dit = The session reopens at the same point. The rule then comes back.

# Titre d'une partie. 40.
fin-du-cadre = End of the limits

# Note. 80.
retirer-dit = All rules go at once. No file changes.

# Bouton. 40.
retirer = Remove all rules

# Réussite. 60.
accorde = Time given.

# Réussite. 60.
enregistre = Limits saved.

# Réussite. 60.
retire = There are no more rules.

# État. 10.
oui = on

# État. 10.
non = off

# Titre d'un avis. 50.
avis = { $n ->
    [one] { $n } minute left
   *[other] { $n } minutes left
  }

# Avis. 140.
avis-dit = The screen will lock. Your documents stay open behind it. Save anyway.
