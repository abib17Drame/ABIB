# SPDX-License-Identifier: GPL-3.0-or-later

# Titre d'une partie. 40.
titre = Chiffrement du disque

# État. Rien ne permet de le dire. 120.
chiffre-inconnu = On ne sait pas si ce disque est chiffré. Rien ne se change d'ici.

# État. 120.
en-clair = Ce disque n'est pas chiffré. Qui le démonte peut tout lire.

# État. 120.
chiffre-dit = Ta phrase ouvre le disque au démarrage.

# État. 140.
reliee-dit = Un code et la puce de la machine ouvrent le disque. Ta phrase marche toujours.

# Sous l'état, quand la puce est reliée. 220.
reliee-raison = La phrase est redemandée au lieu du code ? Le démarrage a changé, souvent après une mise à jour du micrologiciel. Si tu en as fait une, refais le lien.

# Bouton et titre. 40.
changer = Changer la phrase

# Sous le titre. 80.
changer-sous = Sans réinstaller, et sans toucher à tes fichiers

# Sous les champs. 200.
changer-dit = Note la nouvelle avant de valider. Ta clé de secours continue d'ouvrir le disque.

# Champ secret. 60.
phrase = Ta phrase actuelle, ou la clé de secours

# Champ. 40.
neuve = La nouvelle phrase

# Bouton. 30.
autre-phrase = En tirer une autre

# Bouton. 30.
valider = Changer la phrase

# Bouton et titre. 40.
relier = Ouvrir avec un code court

# Sous le titre. 80.
relier-sous = La puce TPM de cette machine vérifie le code

# Explication. 220.
relier-dit = La puce garde une clé. Elle ne la rend que si le démarrage n'a pas changé, et si le code est bon.

# Limite. 220.
relier-limite = Après une mise à jour du micrologiciel, ta phrase peut être redemandée. Garde-la.

# Champ secret. 50.
code = Un code, six signes au moins

# Bouton. 30.
relier-oui = Relier la puce

# Bouton. 40.
delier = Ne plus utiliser le code

# Bouton et titre. 50.
vendre = Effacer avant de vendre

# Sous le titre. 80.
vendre-sous = Définitif. Tout ce que contient cette machine devient illisible.

# Explication. 200.
vendre-dit = ABIB détruit toutes les clés du disque : ta phrase, celles des autres et la clé de secours.

# Explication. 160.
vendre-copies = Copie d'abord tes fichiers ailleurs, et vérifie qu'ils s'ouvrent.

# Limite. 220.
vendre-limite = Une ancienne copie de l'en-tête du disque, si quelqu'un en a fait une, resterait utilisable avec l'ancienne phrase.

# Bouton. 40.
vendre-suite = Passer à la dernière question

# Titre. 40.
certain = Tout effacer maintenant ?

# Sous le titre. 80.
certain-sous = Personne ne pourra revenir en arrière, ni toi, ni ABIB

# Explication. 160.
certain-dit = Les fichiers de toutes les personnes de cette machine sont perdus.

# Bouton irréversible. 40.
effacer = Détruire les clés du disque

# Titre. 40.
efface = Les clés sont détruites

# Sous le titre. 80.
efface-sous = ABIB a vérifié que ta phrase n'ouvre plus le disque

# Explication. 160.
efface-dit = Les fichiers restent lisibles ici tant que la machine est allumée. Éteins-la avant de la donner.

# Bouton. 20.
eteindre = Éteindre

# Refus. 100.
eteindre-rate = L'arrêt a échoué. Tiens le bouton de la machine appuyé.

# Bouton. 20.
retour = Retour

# Pendant. 60.
attente = Un instant, le disque répond…

# Fin. 120.
fait-changee = Ta phrase a changé. L'ancienne n'ouvre plus le disque.

# Fin. 160.
fait-ajoutee = La nouvelle phrase marche. L'ancienne ouvre encore, car tu as utilisé la clé de secours.

# Fin. 120.
fait-reliee = La puce est reliée. Le code sera demandé au prochain démarrage.

# Fin. 80.
fait-deliee = Le code ne sert plus. Ta phrase ouvre le disque.

# Refus. 80.
refuse = Rien n'a changé : il faut un administrateur.

# Refus. 80.
rate = Ça n'a pas marché. Le disque n'a pas changé.

# Refus. 80.
rate-phrase = Cette phrase n'ouvre pas le disque.

# Refus. 120.
rate-phrase-neuve = La nouvelle phrase est trop courte, ou pareille à l'ancienne. L'ancienne marche toujours.

# Refus. 140.
rate-phrase-signe = Évite les accents et les guillemets : l'écran de démarrage ne sait pas les écrire.

# Refus. 160.
rate-phrase-reste = La nouvelle phrase marche, mais l'ancienne ouvre encore. Recommence avec l'ancienne.

# Refus. 120.
rate-places = Le disque n'a plus de place pour une phrase. Retire un compte, puis réessaie.

# Refus. 100.
rate-entete = L'en-tête du disque ne se lit pas. Rien n'a changé.

# Refus. 80.
rate-sans-chiffre = Ce disque n'est pas chiffré.

# Refus. 80.
rate-code = Le code doit avoir six signes au moins, sans accent.

# Refus. 120.
rate-puce = La puce a refusé. Ta phrase ouvre toujours le disque.

# Refus. 140.
rate-demarrage = La puce est prête, mais le démarrage ne la demande pas encore. Ta phrase marche.

# Refus. 140.
rate-effacement = Le disque n'est pas effacé. Ne donne pas encore cette machine.

# Bouton. 40.
refaire = Choisir un nouveau code
