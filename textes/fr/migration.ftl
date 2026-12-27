# SPDX-License-Identifier: GPL-3.0-or-later

# Liste avant l'installation, à cocher. 60.
migration-avant-documents = Mes documents sont copiés sur un autre disque

# Même liste. 60.
migration-avant-favoris = Mes favoris sont exportés

# Même liste. 60.
migration-avant-mots-de-passe = Mes mots de passe sont exportés ou synchronisés

# Même liste. 60.
migration-avant-bitlocker = Ma clé BitLocker est notée

# Même liste. 60.
migration-avant-licences = Mes licences de logiciels sont notées

# Fin de l'import. $fichiers : nombre. $taille : poids. 90.
migration-fin = { $fichiers } fichiers copiés et relus, { $taille }. L'ancien disque est intact.

# Titre d'un groupe de fichiers non copiés. 60.
migration-raison-en-ligne = Restés en ligne, à reprendre depuis leur service

# Même endroit. 60.
migration-raison-illisible = Illisibles sur l'ancien disque

# Même endroit. 60.
migration-raison-lien = Raccourcis vers l'ancien système

# Même endroit. 60.
migration-raison-technique = Fichiers d'affichage de l'ancien système

# L'import ne commence pas. 90.
migration-refus-ecriture = L'ancien disque n'est pas en lecture seule. Rien n'a été copié. Rebranche-le.

# L'import ne commence pas. $taille : ce qui manque. 90.
migration-refus-place = Il manque { $taille } ici. Rien n'a été copié. Choisis moins de dossiers.

# Une copie relue diffère. $nom : fichier. 90.
migration-refus-difference = La copie de { $nom } diffère de l'original. Elle a été retirée et l'import est arrêté.

# Écriture refusée ici. 90.
migration-refus-disque = Ce disque n'accepte plus d'écriture. L'import est arrêté. L'ancien disque est intact.

# Titre d'une partie. 50.
reprise-titre = Ancien ordinateur

# Explication. 160.
reprise-dit = Branche son disque. ABIB copie tes dossiers et relit chaque copie. L'ancien disque ne change pas.

# Bouton. 40.
reprise-commencer = Reprendre mes fichiers

# Bouton. 24.
retour = Retour

# Titre. 40.
disques-titre = Quel disque reprendre ?

# Sous le titre. 60.
lecture-seule = L'ancien disque reste en lecture seule

# Pendant. 40.
disques-cherche = Lecture des disques…

# Aucun disque. 120.
disques-aucun = Aucun ancien disque trouvé. Branche-le, puis relis la liste.

# Refus. 100.
disques-absents = Le service des disques ne répond pas. Redémarre, puis réessaie.

# Disque sans étiquette. 30.
sans-nom = Disque sans nom

# Détail d'un disque. 60.
chiffre = Chiffré par BitLocker

# Bouton. 24.
relire = Relire la liste

# Pendant. 40.
ouverture = Ouverture en lecture seule…

# Refus. 160.
disque-refuse = Ce disque ne s'ouvre pas. Si Windows y dort encore, redémarre Windows, éteins-le, puis réessaie.

# Titre. 40.
cle-titre = Clé de récupération

# Explication. 180.
cle-dit = Ce disque est chiffré. Sa clé a 48 chiffres. Elle est souvent dans ton compte Microsoft, ou imprimée.

# Nom du champ. 40.
cle = Clé BitLocker

# Refus. 90.
cle-refusee = Cette clé n'ouvre pas ce disque.

# Bouton. 24.
ouvrir = Ouvrir

# Titre. 40.
comptes-titre = Qui étais-tu ici ?

# Aucun compte. 120.
comptes-aucun = Aucun dossier personnel sur ce disque. Ouvre-le dans Fichiers pour regarder toi-même.

# Titre. 40.
choix-titre = Que veux-tu reprendre ?

# Un dossier. 30.
genre-documents = Documents

# Un dossier. 30.
genre-images = Images

# Un dossier. 30.
genre-bureau = Bureau

# Un dossier. 30.
genre-musique = Musique

# Un dossier. 30.
genre-videos = Vidéos

# Un dossier. 30.
genre-telechargements = Téléchargements

# Détail d'un dossier. 60.
poids = { $n ->
    [one] { $n } fichier
   *[other] { $n } fichiers
}, { $taille }

# Détail d'un dossier dont une partie ne se lit pas. 90.
poids-mal-lu = Une partie ne se lit pas. { $n ->
    [one] { $n } fichier lisible, { $taille }
   *[other] { $n } fichiers lisibles, { $taille }
}

# Détail, avant de savoir. 30.
pesee = Calcul du poids…

# Bouton. 24.
copier = Copier

# Bouton. 30.
copier-tant = Copier { $taille }

# Bouton éteint. 60.
rien-choisi = Choisis au moins un dossier.

# Titre. 40.
copie-titre = Copie en cours

# Avancement. 90.
copie-avance = { $n } fichiers sur { $sur }, { $taille } sur { $total }

# Explication. 140.
copie-dit = Chaque fichier est relu et comparé. Tu peux continuer à travailler. Garde le disque branché.

# Bouton. 24.
arreter = Arrêter

# Après un arrêt. 120.
arretee = Copie arrêtée. Ce qui est copié reste. Recommencer reprend où tu en étais.

# Titre. 40.
fin-titre = Tes fichiers sont là

# Sous le titre. 60.
fin-sous = { $n } fichiers identiques à l'original

# Détail. 90.
fin-deja = { $n } fichiers étaient déjà là.

# Détail. 120.
fin-renommes = { $n } noms étaient pris. Ces copies portent un numéro.

# Titre d'un groupe. 80.
groupe = { $titre } : { $n }

# Titre d'une partie. 40.
fin-suite = Et ensuite

# Bouton. 30.
voir = Ouvrir mes documents

# Bouton. 24.
fini = Terminer

# L'ancien disque a été débranché en route. 140.
migration-refus-partie = L'ancien disque n'est plus là. Tout n'est pas copié. Rebranche-le et relance : ce qui est venu reste.

# Titre quand des fichiers n'ont pas pu être lus. 40.
fin-titre-incomplete = Tout n'est pas venu

# Sous ce titre. $n : fichiers ou dossiers illisibles. 140.
fin-illisibles = { $n ->
    [one] Un fichier ou dossier ne se lit pas.
   *[other] { $n } fichiers ou dossiers ne se lisent pas.
 } N'efface pas encore l'ancien disque.

# Titre, et ligne. 50.
nav-titre = Favoris et mots de passe

# Sous le titre. 70.
nav-sous = Le navigateur les donne, le nouveau les reçoit

# Partie. 40.
nav-ancien = Sur l'ancien ordinateur

# Explication. 160.
nav-ancien-dit = Fais sortir deux fichiers : les favoris et les mots de passe. Pose-les sur une clé.

# Un navigateur et ses gestes. 200.
nav-un = { $nom } : { $gestes }

# Gestes. 160.
nav-chrome = ouvre chrome://bookmarks, puis chrome://password-manager/settings. Choisis Exporter à chaque fois.

# Gestes. 160.
nav-edge = ouvre edge://favorites, puis les mots de passe dans les paramètres. Choisis Exporter à chaque fois.

# Gestes. 160.
nav-firefox = ouvre about:logins, puis le menu Exporter. Pour les favoris, ouvre Gérer les marque-pages.

# Gestes. 160.
nav-brave = ouvre brave://bookmarks, puis brave://password-manager/settings. Choisis Exporter à chaque fois.

# Gestes. 160.
nav-opera = ouvre opera://bookmarks, puis les mots de passe dans les réglages. Choisis Exporter à chaque fois.

# Gestes. 160.
nav-safari = ouvre le menu Fichier, puis Exporter. Coche les signets et les mots de passe.

# Limite. 200.
nav-ferme = Si l'ancien système ne démarre plus, ses mots de passe restent fermés. ABIB ne les ouvre pas, même pour toi.

# Partie. 40.
nav-ici = Ici

# Explication. 160.
nav-ici-dit = Branche la clé. Firefox demande un fichier de favoris, puis un fichier de mots de passe.

# Bouton. 40.
nav-importer = Ouvrir l'import de Firefox

# Refus. 120.
nav-absent = Firefox n'est pas installé. Ajoute-le depuis la boutique, ou utilise l'import de ton navigateur.

# Danger. 160.
nav-clair = Le fichier des mots de passe se lit sans clé. Efface-le partout dès que l'import est fini.
