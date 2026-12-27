# SPDX-License-Identifier: GPL-3.0-or-later

# Titre d'une partie. 40.
titre = Disk encryption

# État. Rien ne permet de le dire. 120.
chiffre-inconnu = Whether this disk is encrypted is unknown. Nothing can change from here.

# État. 120.
en-clair = This disk is not encrypted. Anyone who removes it can read everything.

# État. 120.
chiffre-dit = Your passphrase opens the disk at startup.

# État. 140.
reliee-dit = A code and the computer's chip open the disk. Your passphrase still works.

# Sous l'état, quand la puce est reliée. 220.
reliee-raison = Asked for the passphrase instead of the code? Startup has changed, often after a firmware update. If you made one, link the chip again.

# Bouton et titre. 40.
changer = Change the passphrase

# Sous le titre. 80.
changer-sous = Without reinstalling, and without touching your files

# Sous les champs. 200.
changer-dit = Write the new one down before you confirm. Your recovery key still opens the disk.

# Champ secret. 60.
phrase = Your current passphrase, or the recovery key

# Champ. 40.
neuve = The new passphrase

# Bouton. 30.
autre-phrase = Draw another one

# Bouton. 30.
valider = Change the passphrase

# Bouton et titre. 40.
relier = Open with a short code

# Sous le titre. 80.
relier-sous = This computer's TPM chip checks the code

# Explication. 220.
relier-dit = The chip keeps a key. It gives it back only if startup has not changed, and if the code is right.

# Limite. 220.
relier-limite = After a firmware update, your passphrase may be asked again. Keep it.

# Champ secret. 50.
code = A code, at least six characters

# Bouton. 30.
relier-oui = Link the chip

# Bouton. 40.
delier = Stop using the code

# Bouton et titre. 50.
vendre = Erase before selling

# Sous le titre. 80.
vendre-sous = Permanent. Everything on this computer becomes unreadable.

# Explication. 200.
vendre-dit = ABIB destroys every key of the disk: your passphrase, the others' and the recovery key.

# Explication. 160.
vendre-copies = First copy your files elsewhere, and check that they open.

# Limite. 220.
vendre-limite = An old copy of the disk header, if someone made one, would still work with the old passphrase.

# Bouton. 40.
vendre-suite = Go to the last question

# Titre. 40.
certain = Erase everything now?

# Sous le titre. 80.
certain-sous = No one can go back, neither you nor ABIB

# Explication. 160.
certain-dit = The files of everyone on this computer are lost.

# Bouton irréversible. 40.
effacer = Destroy the disk's keys

# Titre. 40.
efface = The keys are destroyed

# Sous le titre. 80.
efface-sous = ABIB checked that your passphrase no longer opens the disk

# Explication. 160.
efface-dit = Files stay readable here while the computer is on. Shut it down before you hand it over.

# Bouton. 20.
eteindre = Shut down

# Refus. 100.
eteindre-rate = Shutdown failed. Hold the computer's power button.

# Bouton. 20.
retour = Back

# Pendant. 60.
attente = One moment, the disk is answering…

# Fin. 120.
fait-changee = Your passphrase changed. The old one no longer opens the disk.

# Fin. 160.
fait-ajoutee = The new passphrase works. The old one still opens, because you used the recovery key.

# Fin. 120.
fait-reliee = The chip is linked. The code will be asked at the next startup.

# Fin. 80.
fait-deliee = The code is no longer used. Your passphrase opens the disk.

# Refus. 80.
refuse = Nothing changed: an administrator is needed.

# Refus. 80.
rate = It did not work. The disk has not changed.

# Refus. 80.
rate-phrase = This passphrase does not open the disk.

# Refus. 120.
rate-phrase-neuve = The new passphrase is too short, or the same as the old one. The old one still works.

# Refus. 140.
rate-phrase-signe = Avoid accents and quotation marks: the startup screen cannot type them.

# Refus. 160.
rate-phrase-reste = The new passphrase works, but the old one still opens. Try again with the old one.

# Refus. 120.
rate-places = The disk has no room for another passphrase. Remove an account, then try again.

# Refus. 100.
rate-entete = The disk header cannot be read. Nothing changed.

# Refus. 80.
rate-sans-chiffre = This disk is not encrypted.

# Refus. 80.
rate-code = The code needs at least six characters, without accents.

# Refus. 120.
rate-puce = The chip refused. Your passphrase still opens the disk.

# Refus. 140.
rate-demarrage = The chip is ready, but startup does not ask for it yet. Your passphrase works.

# Refus. 140.
rate-effacement = The disk is not erased. Do not hand over this computer yet.

# Bouton. 40.
refaire = Choose a new code
