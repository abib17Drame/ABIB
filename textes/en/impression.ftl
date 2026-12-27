# SPDX-License-Identifier: GPL-3.0-or-later

# Détail. 40.
ici = The one you usually use.

# Détail. 40.
choisir = Make it the usual one.

# Aucune. 120.
vide = No printers. Those on a trusted network appear by themselves, USB ones as soon as you plug them in.

# Imprimante sans pilote. 80.
muette = { $modele } cannot print here

# Détail. 200.
muette-dit = Its language belongs to the maker, and no free driver shipped here speaks it. Save the document as a PDF, then print it elsewhere.

# Imprimante ancienne, un pilote libre existe. 80.
ancienne = { $modele } can print

# Détail. 200.
ancienne-dit = A general free driver speaks its language. It prints plain black and white, without stapling or the maker's settings.

# Bouton. 30.
preparer = Set up this printer

# Refus. 120.
rate-preparer = The printer is not ready. Plug it in again, and retry with an administrator account.

# Titre d'une partie. 30.
attente = Waiting

# État. 60.
avance = { $n ->
    [0] Sending to the printer.
    [one] { $n } page printed.
   *[other] { $n } pages printed.
  }

# Cause. 50.
bourrage = Paper is jammed.

# Ce qu'on fait. 60.
bourrage-faire = Remove the sheet, then resume.

# Cause. 50.
papier = Out of paper.

# Ce qu'on fait. 60.
papier-faire = Add A4 sheets, then resume.

# Cause. 50.
encre = Out of ink.

# Ce qu'on fait. 60.
encre-faire = Replace the cartridge, then resume.

# Cause. 50.
capot = A cover is open.

# Ce qu'on fait. 60.
capot-faire = Close it, then resume.

# Cause. 50.
hors-ligne = It is not responding.

# Ce qu'on fait. 60.
hors-ligne-faire = Check that it is on and on this network.

# Cause. 50.
format = It could not read this document.

# Ce qu'on fait. 60.
format-faire = Save it as a PDF and try again.

# Cause. 50.
arretee = It is paused.

# Ce qu'on fait. 60.
arretee-faire = Resume when it is ready.

# Bouton. 30.
annuler = Cancel this document

# Bouton. 30.
reprendre = Resume

# Bouton. 40.
reprendre-a = Resume at page { $n }

# Titre d'un avis. 50.
autre = This is not your printer

# Avis. 160.
autre-dit = Another printer is also called { $nom } on this network. Choose it in Settings if you want to use it.

# Titre d'une partie. 30.
numeriser = Scan

# Bouton. 40.
numeriser-ici = Scan a document

# Attente. 60.
cherche = Looking for scanners.

# Attente. 60.
lecture = Scanning the page.

# Aucun scanner. 120.
sans-scanner = No scanner found. Check that it is on and connected to this computer.

# Bouton. 30.
chercher-encore = Look again

# Compte. 40.
lues = { $n ->
    [one] { $n } page ready.
   *[other] { $n } pages ready.
  }

# Détail. 60.
poser = Place the sheet face down on the glass.

# Bouton. 30.
une-page = Scan the page

# Bouton. 30.
page-suivante = Scan the next page

# Bouton. 30.
chargeur = Scan the whole feeder

# Bouton. 30.
enregistrer = Save as PDF

# Bouton. 30.
jeter = Discard these pages

# Réussite. 100.
fait = { $nom } is in { $dossier }.

# Bouton. 30.
voir = Open the folder

# Nom du fichier, codes de date gardés. 40.
nom-du-fichier = Scan %Y-%m-%d

# Refus. 80.
rate-choix = The choice of printer was not saved.

# Refus. 80.
rate-annuler = The document could not be cancelled.

# Refus. 100.
rate-reprendre = Printing did not resume. Cancel the document and print it again.

# Chargeur arrêté en route. 140.
lecture-arretee = Scanning stopped before the end. Check the pages, then scan the missing sheets.

# Refus. 100.
rate-lecture = The page was not scanned. Pages already scanned are kept.

# Refus. 80.
rate-enregistrer = The PDF was not written. The pages are kept.
