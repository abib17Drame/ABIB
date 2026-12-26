# SPDX-License-Identifier: GPL-3.0-or-later

# Dossier créé par une restauration. $date : 2026-12-26 10h30. 40.
sauvegarde-dossier-restaure = Restauré le { $date }

# Titre d'avis : disque branché pour la première fois. $nom : nom du disque. 60.
sauvegarde-avis-disque = « { $nom } » peut garder une copie de tes documents

# Corps du même avis. 120.
sauvegarde-avis-disque-suite = La copie est chiffrée. Pour commencer : Réglages, Stockage et Fil.

# Titre d'avis mensuel : aucune sauvegarde depuis 30 jours. 60.
sauvegarde-avis-ancienne = Pas de sauvegarde depuis plus de 30 jours

# Corps du même avis. 120.
sauvegarde-avis-ancienne-suite = Branche ton disque de sauvegarde. La copie part toute seule.

# Titre d'avis mensuel : la vérification complète est proposée. 60.
sauvegarde-avis-verifier = Ta sauvegarde peut être relue en entier

# Corps du même avis. 120.
sauvegarde-avis-verifier-suite = C'est long, mais c'est la seule preuve que tout se relit. Réglages, Stockage et Fil.

# Titre d'avis important : des fichiers de la sauvegarde sont abîmés. $nom : nom de la destination. 60.
sauvegarde-avis-abimee = La sauvegarde « { $nom } » a des fichiers abîmés

# Corps du même avis. 120.
sauvegarde-avis-abimee-suite = Leur liste est dans Réglages, Stockage et Fil. Commence une copie sur un autre disque.

# Destination débranchée ou partage absent. 90.
erreur-sauvegarde-absente = La destination n'est pas là. Branche le disque ou connecte le partage.

# Débranché pendant le travail. 90.
erreur-sauvegarde-debranchee = La destination est partie pendant la copie. Les sauvegardes d'avant sont intactes.

# Clé refusée par le dépôt. 90.
erreur-sauvegarde-cle = Cette clé n'ouvre pas cette sauvegarde. Vérifie chaque groupe de cinq signes.

# Plus de place sur la destination. 90.
erreur-sauvegarde-place = La destination est pleine. Libère de la place dessus ou choisis-en une autre.

# Plus de place sur cette machine. 90.
erreur-sauvegarde-place-locale = Cette machine n'a plus de place pour préparer la sauvegarde.

# La destination refuse l'écriture. 90.
erreur-sauvegarde-refus = La destination refuse l'écriture. Vérifie ses droits ou son verrou.

# Service en ligne injoignable. 90.
erreur-sauvegarde-reseau = Le service de sauvegarde ne répond pas. La copie reprendra avec le réseau.

# Un autre programme tient le dépôt. 90.
erreur-sauvegarde-occupee = Une autre machine utilise cette sauvegarde. Réessaie quand elle aura fini.

# Aucun dépôt à cet endroit. 90.
erreur-sauvegarde-introuvable = Aucune sauvegarde à cet endroit.

# Contenu altéré. 90.
erreur-sauvegarde-abimee = Des fichiers de cette sauvegarde ne se relisent pas.

# restic manque dans le système. 90.
erreur-sauvegarde-outil-absent = L'outil de sauvegarde manque dans cette version du système.

# Chemin ou version refusés. 90.
erreur-sauvegarde-chemin = Ce chemin sort du dossier personnel. Rien n'a été fait.

# Sauvegarde demandée avant la preuve de la clé. 90.
erreur-sauvegarde-non-confirmee = Retape d'abord la clé écrite sur ton papier. Sans elle, la sauvegarde serait perdue.

# Cause inconnue. 90.
erreur-sauvegarde-inconnue = La sauvegarde a échoué et la cause est inconnue. Le journal garde le détail.

# Feuille à imprimer, et LISEZ-MOI.txt posé à côté du dépôt. $lieu : adresse du dépôt. Une page.
sauvegarde-procedure =
    Relire cette sauvegarde sans ABIB

    Il faut un ordinateur, le logiciel libre restic et la clé écrite sur ton papier.
    restic se télécharge sur restic.net, pour Windows, macOS et Linux.

    1. Ouvre un terminal dans le dossier qui contient ce texte, puis tape :
    restic -r "{ $lieu }" snapshots
    2. Donne la clé, tirets compris. La liste des dates s'affiche.
    3. Pour tout récupérer dans un dossier neuf :
    restic -r "{ $lieu }" restore latest --target Documents-retrouves
    4. Pour relire et contrôler toute la sauvegarde :
    restic -r "{ $lieu }" check --read-data

    Sans la clé, personne ne peut ouvrir ces fichiers, pas même nous.

# Titre. 30.
copie-titre = Sauvegarde

# Service absent. 90.
copie-arretee = Le service de sauvegarde ne répond pas. Tes sauvegardes existantes sont intactes.

# Une autre opération tourne. 80.
copie-occupee = Une copie est déjà en cours. Attends sa fin, puis réessaie.

# Travail en cours. 40.
copie-attente = Un instant…

# Date qui n'existe pas. 20.
copie-jamais = jamais

# Aucune destination. 200.
copie-aucune = Tes documents n'existent qu'ici. Un disque externe suffit pour les retrouver après un vol ou une panne.

# Bouton. 40.
copie-commencer = Choisir où sauvegarder

# Bouton et titre. 40.
copie-rouvrir = Rouvrir une sauvegarde

# Bouton. 40.
copie-autre = Ajouter une destination

# Bouton. 40.
copie-laisses = Ce qui n'est pas sauvegardé

# Lien. 15.
copie-retour = Retour

# État sous le nom. 40.
copie-etat-prete = Prête

# État sous le nom. 60.
copie-etat-absente = Pas branchée. La copie part toute seule au retour.

# État sous le nom. 40.
copie-etat-en-cours = Copie en cours

# État sous le nom. 60.
copie-etat-cle-a-confirmer = La clé n'est pas encore recopiée. Rien ne part avant.

# Première date. $terminee : date. 80.
copie-date-terminee = Dernière sauvegarde terminée : { $terminee }

# Deuxième date. $echantillon : date. 80.
copie-date-echantillon = Échantillon relu et comparé : { $echantillon }

# Troisième date, la seule qui dise « vérifiée ». $complete : date. 80.
copie-date-complete = Sauvegarde vérifiée en entier : { $complete }

# Échecs depuis le dernier succès. $n : nombre, $cause : phrase. 180.
copie-echecs = { $n ->
    [one] Le dernier essai a échoué.
   *[other] Les { $n } derniers essais ont échoué.
} { $cause }

# Bouton. 30.
copie-faire = Sauvegarder maintenant

# Bouton. 30.
copie-retrouver = Retrouver des fichiers

# Bouton. 30.
copie-verifier = Tout relire

# Bouton. 30.
copie-arreter = Arrêter la copie

# Étape. $part : nombre de 0 à 100. 60.
copie-etape-copie = Copie de tes documents, { $part } %

# Étape. $part : nombre de 0 à 100. 60.
copie-etape-relecture = Relecture d'un échantillon, { $part } %

# Étape. $part : nombre de 0 à 100. 60.
copie-etape-allegement = Rangement des anciennes versions, { $part } %

# Étape. $part : nombre de 0 à 100. 60.
copie-etape-verification = Relecture de toute la sauvegarde, { $part } %

# Étape. $part : nombre de 0 à 100. 60.
copie-etape-restauration = Retour de tes fichiers, { $part } %

# Fin. 60.
copie-fin-prete = C'est fait. Les dates sont à jour.

# Fin. 90.
copie-fin-echec = L'opération s'est arrêtée. La cause est écrite plus bas. Les copies d'avant sont intactes.

# Fin. 90.
copie-fin-annulee = Arrêté. Les copies d'avant sont intactes.

# Fin d'une restauration. $ou : dossier. 160.
copie-reprise-ici = Tes fichiers sont revenus dans « { $ou } ».

# Lien. 30.
copie-retirer = Oublier

# Avant de retirer. 200.
copie-retirer-dit = Les copies déjà faites restent sur le disque. Sans ta clé écrite, personne ne pourra les rouvrir, pas même toi.

# Bouton. 30.
copie-garder = Garder cette sauvegarde

# Bouton. 30.
copie-retirer-oui = J'ai la clé, oublier

# Fait. 60.
copie-retiree = Cette machine a oublié la destination.

# Titre. 40.
copie-choisir-titre = Où garder la copie

# Sous le titre. 200.
copie-choisir-dit = La copie est chiffrée, puis relue. Choisis un endroit que tu ranges ailleurs que l'ordinateur.

# Sous le titre. 200.
copie-rouvrir-dit = Dis où se trouve la sauvegarde faite sur ton ancienne machine. Il te faut sa clé.

# Sous le nom d'un disque. $taille : taille. 40.
copie-libre = { $taille } libres

# Sous le nom d'un partage. 40.
copie-partage = Partage du réseau

# Rien de branché. 140.
copie-aucun-disque = Branche un disque externe, ou ouvre un partage dans Fichiers. Il apparaîtra ici.

# Choix. 40.
copie-service = Un stockage en ligne

# Sous le choix. 90.
copie-service-detail = Compatible S3, chez le fournisseur que tu choisis. Il ne peut pas lire tes fichiers.

# Sous le titre. 160.
copie-service-dit = Ton fournisseur donne ces trois lignes. ABIB n'a pas de stockage à lui.

# Champ. 30.
copie-adresse = Adresse

# Exemple dans le champ. 60.
copie-adresse-indice = https://serveur/dossier

# Champ. 30.
copie-acces = Identifiant d'accès

# Champ. 30.
copie-secret = Clé secrète d'accès

# Bouton. 40.
copie-service-suite = Utiliser ce stockage

# Refus. 90.
copie-service-manque = L'adresse commence par https:// et les deux autres lignes sont nécessaires.

# Champ. 30.
copie-cle = Clé de la sauvegarde

# Aide du champ. 60.
copie-cle-indice = Six groupes de cinq signes

# Sous le titre. 160.
copie-lire-dit = Tape la clé écrite sur ton papier. Les tirets et les majuscules ne comptent pas.

# Bouton. 40.
copie-ouvrir = Ouvrir la sauvegarde

# Fait. 80.
copie-rouverte = Sauvegarde ouverte. Tu peux retrouver tes fichiers.

# Titre. 40.
copie-cle-titre = Écris cette clé

# Sous le titre. 200.
copie-cle-dit = Elle seule ouvre ta sauvegarde après un vol. ABIB la montre une fois. Range-la loin de l'ordinateur.

# Bouton. 40.
copie-cle-notee = Je l'ai écrite

# Bouton. 40.
copie-imprimer = Imprimer la feuille

# Lien. 30.
copie-copier = Copier la clé

# Fait. 90.
copie-copiee = Clé copiée. Colle-la dans un gestionnaire de mots de passe, sur une autre machine.

# Limite. 140.
copie-cle-perdue = Clé perdue, sauvegarde perdue. Personne ne peut la retrouver.

# Fin de la feuille imprimée. $cle : clé. 80.
copie-cle-feuille = Clé de cette sauvegarde : { $cle }

# Fait. 80.
copie-imprimee = Feuille envoyée à l'imprimante. Vérifie qu'elle est lisible.

# Échec. 90.
copie-impression-ratee = L'imprimante n'a pas pris la feuille. Écris la clé à la main.

# Titre et bouton. 40.
copie-retaper-titre = Recopier la clé

# Sous le titre. 160.
copie-retaper-dit = Tape-la depuis ton papier. C'est la preuve qu'elle est bien écrite.

# Bouton. 40.
copie-confirmer = Vérifier la clé

# Fait. 120.
copie-confirmee = Clé vérifiée. La première copie part au prochain passage, ou tout de suite si tu appuies.

# Titre. 40.
copie-versions-titre = À quelle date revenir

# Liste vide. 60.
copie-versions-vide = Aucune copie terminée ici.

# Lien. 30.
copie-versions-retour = Autres dates

# Sous une date. $n : nombre. 40.
copie-fichiers = { $n ->
    [one] { $n } fichier
   *[other] { $n } fichiers
}

# Titre. 40.
copie-dossier-titre = Choisis ce qui revient

# Sous un nom. 20.
copie-dossier = Dossier

# Liste vide. 40.
copie-dossier-vide = Ce dossier était vide.

# Rangée. 40.
copie-remonter = Dossier du dessus

# Bouton. 40.
copie-tout-reprendre = Tout reprendre

# Bouton. 40.
copie-reprendre-dossier = Reprendre ce dossier

# Titre. 40.
copie-facon-titre = Où remettre ces fichiers

# Choix. 40.
copie-a-cote = Dans un dossier neuf

# Sous le choix. 90.
copie-a-cote-dit = Rien n'est touché. Tu compares, puis tu gardes ce que tu veux.

# Choix. 40.
copie-manquants = Seulement ce qui manque

# Sous le choix. 90.
copie-manquants-dit = Les fichiers présents restent comme ils sont.

# Choix. 40.
copie-remplacer = Remplacer ce qui est là

# Sous le choix. 120.
copie-remplacer-dit = L'état d'aujourd'hui est d'abord ajouté à la sauvegarde, puis écrasé.

# Bouton. 40.
copie-restaurer = Remettre ces fichiers

# Titre. 40.
copie-laisses-titre = Ce qui n'est pas sauvegardé

# Sous le titre. 160.
copie-laisses-dit = Tout le reste de ton dossier personnel part dans la copie, réglages compris.

# Raison, sous un chemin. 70.
copie-laisse-caches = Fichiers temporaires, refaits tout seuls

# Raison, sous un chemin. 70.
copie-laisse-corbeille = Corbeille

# Raison, sous un chemin. 70.
copie-laisse-applications = Applications, à réinstaller

# Raison, sous un chemin. 70.
copie-laisse-cle = La clé de cette sauvegarde

# Raison, sous un chemin. 70.
copie-laisse-machine-allumee = Machine virtuelle allumée. Éteins-la pour la copier

# Raison, sous un chemin. 70.
copie-laisse-autre-disque = Un autre disque est branché ici

# Raison, sous un chemin. 70.
copie-laisse-illisible = Fichier que le système n'a pas pu lire

# Titre d'avis : la liste des destinations est perdue. 60.
sauvegarde-avis-registre = La liste de tes sauvegardes était abîmée

# Corps du même avis. 120.
sauvegarde-avis-registre-suite = Tes copies sont intactes. Rouvre-les avec leur clé dans Réglages, Stockage et Fil.

# « Remplacer » toucherait une machine virtuelle allumée. 120.
erreur-sauvegarde-machine = Une machine virtuelle est allumée. Éteins-la d'abord, ou restaure à côté. Rien n'a été écrasé.

# « Remplacer » toucherait un fichier qui n'a pas pu être copié avant. 120.
erreur-sauvegarde-ecraserait = Un des fichiers à remplacer ne peut pas être copié avant. Restaure à côté. Rien n'a été écrasé.

# Une sauvegarde existe déjà à cet endroit. 120.
erreur-sauvegarde-deja-la = Une sauvegarde est déjà ici. Rouvre-la avec sa clé, ou commences-en une neuve à côté.

# Troisième date quand des fichiers sont abîmés depuis. $complete : date. 80.
copie-date-saine = Dernière relecture sans défaut : { $complete }

# Alerte sous une destination dont des fichiers sont abîmés. 120.
copie-abimee = Des fichiers de cette copie sont abîmés. Commence une copie sur un autre disque.

# Bouton. 40.
copie-abimes = Voir les fichiers abîmés

# Titre. 40.
copie-abimes-titre = Fichiers abîmés

# Sous le titre. 160.
copie-abimes-dit = Ces fichiers ne se relisent pas dans la copie. Ceux de ton dossier personnel ne sont pas touchés.

# Un contrôle partiel a trouvé un dommage. 160.
copie-abimes-inconnus = Le contrôle rapide a trouvé un dommage. Relis tout pour savoir quels fichiers sont touchés.

# Bouton : une sauvegarde neuve près d'une ancienne. 40.
copie-neuve-a-cote = Commencer à côté

# Sous les deux boutons. 120.
copie-neuve-a-cote-dit = L'ancienne sauvegarde reste intacte dans son dossier. La neuve aura sa propre clé.
