# SPDX-License-Identifier: GPL-3.0-or-later

# Conclusion quand aucune règle ne tient. 90.
assistant-rien = Rien d'anormal dans ce qui a été vérifié. La cause est peut-être passagère.

# Bouton sous « rien ». 40.
assistant-observer = Observer pendant 10 min

# La phrase ne désigne aucune panne connue. 90.
assistant-inconnue = Je ne sais pas de quelle panne il s'agit. Choisis-la dans la liste.

# Valeur d'un contrôle que cette machine ne permet pas. 30.
assistant-non-mesuree = non mesurable ici

# Marque à côté d'une action. 30.
assistant-definitif = ne s'annule pas

# Marque à côté d'une action. 30.
assistant-annulable = s'annule

# Première ligne du rapport à partager. 90.
assistant-rapport = Rapport de diagnostic ABIB. Relis-le et efface ce que tu veux avant de l'envoyer.

# Remplace un nom personnel dans le rapport. 20.
assistant-masque = (nom retiré)

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-lenteur-memoire = La mémoire est presque pleine : il en reste { $memoire-libre }. { $premier-memoire-nom } en utilise { $premier-memoire }.

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-lenteur-memoire-diffuse = La mémoire est presque pleine : il en reste { $memoire-libre }. Aucune application ne l'explique seule.

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-lenteur-place = Le disque est presque plein : { $place-octets } libres, soit { $place-libre }. Le système n'a plus de quoi travailler.

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-lenteur-chaleur = La machine est à { $temperature }. Elle ralentit exprès pour refroidir.

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-lenteur-processeur = Le processeur est occupé à { $processeur }. { $premier-processeur-nom } en prend { $premier-processeur }.

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-lenteur-processeur-diffus = Le processeur est occupé à { $processeur }. Aucune application ouverte ne l'explique seule.

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-lenteur-disque = Les applications attendent le disque { $attente-disque } du temps. Il est lent, ou très demandé.

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-lenteur-economie = Le profil d'économie est actif : { $profil }. Il réduit la vitesse pour garder la batterie.

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-chaleur-ventilateur = La machine est à { $temperature } et le ventilateur est arrêté : { $ventilateur }.

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-chaleur-application = La machine est à { $temperature }. { $premier-processeur-nom } occupe { $premier-processeur } du processeur.

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-chaleur-performance = La machine est à { $temperature } avec le profil { $profil }. Ce profil accepte la chaleur pour aller vite.

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-chaleur-air = La machine est à { $temperature } sans gros travail en cours. L'air circule sans doute mal.

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-disque-plein-corbeille = Il reste { $place-octets }, soit { $place-libre }. La corbeille occupe { $corbeille }. La vider est définitif.

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-disque-plein-telechargements = Il reste { $place-octets }, soit { $place-libre }. Les téléchargements occupent { $telechargements }.

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-disque-plein-place = Il reste { $place-octets }, soit { $place-libre }. Vois ce qui occupe le disque avant d'effacer.

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-disque-use-alerte = Le disque annonce lui-même sa panne : alerte { $disque-alerte }. Sauvegarde tes documents aujourd'hui.

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-disque-use-erreurs = Le disque a rendu { $disque-erreurs } lectures ou écritures fausses. Sauvegarde tes documents avant tout.

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-disque-use-usure = Le disque est usé à { $disque-usure } de ce que son fabricant prévoit. Prévois une sauvegarde et un remplacement.

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-batterie-faible-chargeur = Le chargeur est branché, mais la batterie se vide encore : { $batterie-niveau }. Il est trop faible ou mal enfoncé.

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-batterie-faible-application = La machine consomme { $consommation }. { $premier-processeur-nom } occupe { $premier-processeur } du processeur.

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-batterie-faible-usee = La batterie ne garde plus que { $batterie-sante } de sa charge d'origine. C'est l'usure normale.

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-batterie-faible-performance = Le profil { $profil } est actif. Il vide la batterie plus vite.

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-batterie-faible-lumiere = La machine consomme { $consommation } et l'écran est à { $lumiere } de sa lumière.

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-pas-de-wifi-carte = Aucune carte Wi-Fi n'est visible : carte { $wifi-carte }. Elle est coupée dans le BIOS, ou son pilote manque.

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-pas-de-wifi-interrupteur = Un interrupteur ou une touche de la machine coupe le Wi-Fi : blocage { $wifi-bloque }.

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-pas-de-wifi-eteint = Le Wi-Fi est éteint dans les réglages : allumé { $wifi-allume }.

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-pas-de-wifi-aucun = La carte marche, mais elle entend { $wifi-reseaux } réseau. Approche-toi de la borne.

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-pas-de-wifi-faible = Le signal est à { $wifi-signal }. C'est trop peu pour une connexion stable.

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-pas-de-wifi-non-choisi = { $wifi-reseaux } réseaux sont à portée, mais aucun n'est choisi.

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-sans-internet-portail = Ce réseau attend que tu acceptes sa page de connexion : état { $connectivite }.

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-sans-internet-signal = Le signal du Wi-Fi est à { $wifi-signal }. Internet se perd avant la borne. Approche-toi.

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-sans-internet-passe = Le réseau a refusé le mot de passe du dernier essai : refus { $wifi-refus }. Retape-le.

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-sans-internet-adresse = La machine est reliée ({ $reseau-etat }), mais le réseau ne lui a donné aucune adresse.

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-sans-internet-passerelle = La box ou la borne ne répond plus : passerelle { $passerelle }.

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-sans-internet-noms = La box répond, mais les noms de sites sont { $noms }. Le service de noms est en panne.

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-sans-internet-debranche = La machine n'est reliée à aucun réseau : état { $reseau-etat }.

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-sans-internet-fournisseur = La box répond, mais internet s'arrête après elle : état { $connectivite }. La panne est chez le fournisseur.

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-portail-portail = Ce réseau attend que tu acceptes sa page de connexion : état { $connectivite }.

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-pas-de-son-service = Le service du son est arrêté : { $son-service }.

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-pas-de-son-aucune = Aucune sortie de son n'est visible. Le service, lui, marche : { $son-service }.

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-pas-de-son-muet = Le son est coupé sur { $son-sortie } : muet { $son-muet }.

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-pas-de-son-volume = Le volume est à { $volume } sur { $son-sortie }.

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-pas-de-son-ailleurs = Le son part vers l'écran externe : { $son-sortie }. Choisis les haut-parleurs.

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-micro-muet-coupe = « Tout couper » est actif : { $tout-coupe }. Micro et caméra sont arrêtés à ta demande.

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-micro-muet-aucun = Aucun micro n'est visible. Rebranche le tien, ou vérifie la touche micro du clavier.

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-micro-muet-muet = { $micro } est coupé : muet { $micro-muet }.

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-micro-muet-volume = { $micro } est réglé à { $micro-volume }. Les autres t'entendent à peine.

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-casque-instable-eteint = Le Bluetooth est éteint : allumé { $bluetooth-allume }.

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-casque-instable-batterie = La batterie de { $casque } est à { $casque-batterie }. Charge-le avant de chercher plus loin.

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-casque-instable-bande = { $casque } partage la bande de 2,4 GHz avec ton Wi-Fi ({ $wifi-bande }). Choisis un réseau en 5 GHz.

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-casque-instable-absent = Aucun casque n'est relié. Le Bluetooth, lui, est allumé : { $bluetooth-allume }.

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-imprimante-aucune = Aucune imprimante n'est connue de cette machine.

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-imprimante-papier = { $imprimante } n'a plus de papier : { $imprimante-alerte }.

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-imprimante-bourrage = Du papier est coincé dans { $imprimante } : { $imprimante-alerte }.

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-imprimante-encre = { $imprimante } n'a plus d'encre : { $imprimante-alerte }.

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-imprimante-injoignable = { $imprimante } ne répond pas : { $imprimante-alerte }. Elle est éteinte, ou sur un autre réseau.

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-imprimante-arretee = { $imprimante } est en pause : état { $imprimante-etat }. Documents en attente : { $travaux }.

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-ecran-externe-eteint = Écrans branchés : { $ecrans-branches }. Écrans allumés : { $ecrans-allumes }. Il faut l'activer.

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-ecran-externe-cable = La machine voit { $ecrans-branches } écran externe. Le câble, l'adaptateur ou l'entrée choisie est en cause.

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-camera-coupee = « Tout couper » est actif : { $tout-coupe }. Micro et caméra sont arrêtés à ta demande.

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-camera-debranchee = Appareils USB débranchés par le système : { $camera-coupee }. La caméra en fait sans doute partie.

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-camera-aucune = La machine voit { $camera } caméra. Un cache, une touche ou le BIOS peut la couper.

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-camera-occupee = La caméra est déjà prise par { $camera-occupee }.

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-application-ferme-memoire = Le système a fermé des applications faute de mémoire : { $memoire-tuees } depuis l'ouverture de la session.

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-application-ferme-place = Il reste { $place-octets } sur le disque. L'application ne peut plus écrire.

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-application-ferme-defaut = Arrêts brutaux dans la dernière heure : { $arrets }. Le dernier est { $arret-nom }. Le défaut est dans l'application.

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-application-lente-coupee = Applications coupées du réseau à ta demande : { $coupures }. Une application coupée attend longtemps.

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-application-lente-processeur = { $premier-processeur-nom } occupe { $premier-processeur } du processeur.

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-application-lente-memoire = { $premier-memoire-nom } utilise { $premier-memoire }. Il reste { $memoire-libre } de la mémoire.

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-maj-bloquee-place = Il reste { $place-octets }. Une version en demande 8 Go.

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-maj-bloquee-manuelle = Les mises à jour attendent ta demande : réglage manuel { $maj-manuelle }.

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-maj-bloquee-prete = La nouvelle version est { $maj-etape }. Elle s'installe au prochain redémarrage.

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-maj-bloquee-erreur = La dernière tentative s'est arrêtée : { $maj-erreur }. La version actuelle est intacte.

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-veille-impossible-empechee = { $veille-empechee } empêche la veille. Ferme-le, ou mets en veille depuis le menu Marche.

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-veille-impossible-appareil = Un appareil refuse la veille : { $veille-appareil }. Échecs depuis le démarrage : { $veille-echecs }.

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-veille-impossible-echec = La veille a échoué. Échecs depuis le démarrage : { $veille-echecs }. L'appareil en cause est inconnu.

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-heure-fausse-pile = L'horloge de la machine est en { $horloge-annee }. Sa pile est vide, ou elle a été remise à zéro.

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-heure-fausse-manuelle = L'heure automatique est éteinte : automatique { $heure-auto }.

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-heure-fausse-pas-accordee = L'heure n'a pas encore été vérifiée en ligne : vérifiée { $heure-accordee }. Il faut un réseau.

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-heure-fausse-fuseau = Le fuseau est { $fuseau }. Choisis ta ville pour avoir l'heure locale.

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-clavier-inattendu-majuscules = Verr. maj. est allumé : { $majuscules }. Appuie une fois sur cette touche.

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-clavier-inattendu-disposition = La disposition est « { $clavier-disposition } », mais ta session est en français.

# Conclusion du diagnostic. Les variables sont les mesures citées. 140.
cause-clavier-inattendu-collantes = Les touches rémanentes sont actives : { $touches-collantes }. Maj reste enfoncée après un appui.

# Nom d'une mesure dans la liste des contrôles. 40.
mesure-memoire-libre = Mémoire libre

# Nom d'une mesure dans la liste des contrôles. 40.
mesure-processeur = Travail du processeur

# Nom d'une mesure dans la liste des contrôles. 40.
mesure-attente-disque = Attente du disque

# Nom d'une mesure dans la liste des contrôles. 40.
mesure-temperature = Température

# Nom d'une mesure dans la liste des contrôles. 40.
mesure-ventilateur = Ventilateur

# Nom d'une mesure dans la liste des contrôles. 40.
mesure-place-libre = Place libre

# Nom d'une mesure dans la liste des contrôles. 40.
mesure-place-octets = Place libre en taille

# Nom d'une mesure dans la liste des contrôles. 40.
mesure-profil = Profil d'énergie

# Nom d'une mesure dans la liste des contrôles. 40.
mesure-premier-processeur = Part de l'application la plus active

# Nom d'une mesure dans la liste des contrôles. 40.
mesure-premier-processeur-nom = Application la plus active

# Nom d'une mesure dans la liste des contrôles. 40.
mesure-premier-memoire = Mémoire de la plus grosse application

# Nom d'une mesure dans la liste des contrôles. 40.
mesure-premier-memoire-part = Part de la plus grosse application

# Nom d'une mesure dans la liste des contrôles. 40.
mesure-premier-memoire-nom = Application la plus grosse

# Nom d'une mesure dans la liste des contrôles. 40.
mesure-capot = Capot fermé

# Nom d'une mesure dans la liste des contrôles. 40.
mesure-corbeille = Corbeille

# Nom d'une mesure dans la liste des contrôles. 40.
mesure-telechargements = Téléchargements

# Nom d'une mesure dans la liste des contrôles. 40.
mesure-caches = Données retéléchargeables

# Nom d'une mesure dans la liste des contrôles. 40.
mesure-points = États gardés par le Fil

# Nom d'une mesure dans la liste des contrôles. 40.
mesure-disque-alerte = Alerte du disque

# Nom d'une mesure dans la liste des contrôles. 40.
mesure-disque-usure = Usure du disque

# Nom d'une mesure dans la liste des contrôles. 40.
mesure-disque-erreurs = Erreurs du disque

# Nom d'une mesure dans la liste des contrôles. 40.
mesure-batterie-sante = Santé de la batterie

# Nom d'une mesure dans la liste des contrôles. 40.
mesure-batterie-niveau = Niveau de la batterie

# Nom d'une mesure dans la liste des contrôles. 40.
mesure-batterie-charge = État de charge

# Nom d'une mesure dans la liste des contrôles. 40.
mesure-consommation = Consommation

# Nom d'une mesure dans la liste des contrôles. 40.
mesure-secteur = Chargeur branché

# Nom d'une mesure dans la liste des contrôles. 40.
mesure-lumiere = Lumière de l'écran

# Nom d'une mesure dans la liste des contrôles. 40.
mesure-wifi-carte = Carte Wi-Fi

# Nom d'une mesure dans la liste des contrôles. 40.
mesure-wifi-bloque = Wi-Fi bloqué par la machine

# Nom d'une mesure dans la liste des contrôles. 40.
mesure-wifi-allume = Wi-Fi allumé

# Nom d'une mesure dans la liste des contrôles. 40.
mesure-wifi-reseaux = Réseaux à portée

# Nom d'une mesure dans la liste des contrôles. 40.
mesure-wifi-signal = Signal

# Nom d'une mesure dans la liste des contrôles. 40.
mesure-wifi-refus = Mot de passe refusé

# Nom d'une mesure dans la liste des contrôles. 40.
mesure-wifi-bande = Fréquence du Wi-Fi

# Nom d'une mesure dans la liste des contrôles. 40.
mesure-reseau-nom = Réseau actuel

# Nom d'une mesure dans la liste des contrôles. 40.
mesure-reseau-etat = Liaison

# Nom d'une mesure dans la liste des contrôles. 40.
mesure-adresse = Adresse

# Nom d'une mesure dans la liste des contrôles. 40.
mesure-passerelle = Box ou borne

# Nom d'une mesure dans la liste des contrôles. 40.
mesure-noms = Noms de sites

# Nom d'une mesure dans la liste des contrôles. 40.
mesure-connectivite = Accès à internet

# Nom d'une mesure dans la liste des contrôles. 40.
mesure-son-service = Service du son

# Nom d'une mesure dans la liste des contrôles. 40.
mesure-son-sortie = Sortie du son

# Nom d'une mesure dans la liste des contrôles. 40.
mesure-son-muet = Son coupé

# Nom d'une mesure dans la liste des contrôles. 40.
mesure-volume = Volume

# Nom d'une mesure dans la liste des contrôles. 40.
mesure-micro = Micro

# Nom d'une mesure dans la liste des contrôles. 40.
mesure-micro-muet = Micro coupé

# Nom d'une mesure dans la liste des contrôles. 40.
mesure-micro-volume = Niveau du micro

# Nom d'une mesure dans la liste des contrôles. 40.
mesure-tout-coupe = Tout couper

# Nom d'une mesure dans la liste des contrôles. 40.
mesure-coupures = Applications coupées du réseau

# Nom d'une mesure dans la liste des contrôles. 40.
mesure-casque = Casque relié

# Nom d'une mesure dans la liste des contrôles. 40.
mesure-casque-batterie = Batterie du casque

# Nom d'une mesure dans la liste des contrôles. 40.
mesure-bluetooth-allume = Bluetooth allumé

# Nom d'une mesure dans la liste des contrôles. 40.
mesure-imprimante = Imprimante

# Nom d'une mesure dans la liste des contrôles. 40.
mesure-imprimante-etat = État de l'imprimante

# Nom d'une mesure dans la liste des contrôles. 40.
mesure-imprimante-alerte = Alerte de l'imprimante

# Nom d'une mesure dans la liste des contrôles. 40.
mesure-travaux = Documents en attente

# Nom d'une mesure dans la liste des contrôles. 40.
mesure-ecrans-branches = Écrans externes branchés

# Nom d'une mesure dans la liste des contrôles. 40.
mesure-ecrans-allumes = Écrans externes allumés

# Nom d'une mesure dans la liste des contrôles. 40.
mesure-camera = Caméras visibles

# Nom d'une mesure dans la liste des contrôles. 40.
mesure-camera-coupee = Appareils USB débranchés

# Nom d'une mesure dans la liste des contrôles. 40.
mesure-camera-occupee = Caméra prise par

# Nom d'une mesure dans la liste des contrôles. 40.
mesure-arrets = Arrêts brutaux depuis une heure

# Nom d'une mesure dans la liste des contrôles. 40.
mesure-arret-nom = Dernier arrêt brutal

# Nom d'une mesure dans la liste des contrôles. 40.
mesure-memoire-tuees = Fermetures faute de mémoire

# Nom d'une mesure dans la liste des contrôles. 40.
mesure-maj-etape = Étape de la mise à jour

# Nom d'une mesure dans la liste des contrôles. 40.
mesure-maj-erreur = Dernière erreur

# Nom d'une mesure dans la liste des contrôles. 40.
mesure-maj-manuelle = Mise à jour manuelle

# Nom d'une mesure dans la liste des contrôles. 40.
mesure-veille-empechee = Veille empêchée par

# Nom d'une mesure dans la liste des contrôles. 40.
mesure-veille-echecs = Veilles échouées

# Nom d'une mesure dans la liste des contrôles. 40.
mesure-veille-appareil = Appareil en cause

# Nom d'une mesure dans la liste des contrôles. 40.
mesure-heure-auto = Heure automatique

# Nom d'une mesure dans la liste des contrôles. 40.
mesure-heure-accordee = Heure vérifiée en ligne

# Nom d'une mesure dans la liste des contrôles. 40.
mesure-horloge-annee = Année de l'horloge interne

# Nom d'une mesure dans la liste des contrôles. 40.
mesure-fuseau = Fuseau

# Nom d'une mesure dans la liste des contrôles. 40.
mesure-clavier-disposition = Disposition du clavier

# Nom d'une mesure dans la liste des contrôles. 40.
mesure-majuscules = Verr. maj.

# Nom d'une mesure dans la liste des contrôles. 40.
mesure-touches-collantes = Touches rémanentes

# Bouton sous une conclusion. $cible : nom d'une application. 40.
action-aide = Lire la page d'aide

# Bouton sous une conclusion. $cible : nom d'une application. 40.
action-fermer = Fermer { $cible }

# Bouton sous une conclusion. $cible : nom d'une application. 40.
action-regler-energie = Passer au profil équilibré

# Bouton sous une conclusion. $cible : nom d'une application. 40.
action-regler-lumiere = Baisser l'écran à 50 %

# Bouton sous une conclusion. $cible : nom d'une application. 40.
action-regler-wifi = Allumer le Wi-Fi

# Bouton sous une conclusion. $cible : nom d'une application. 40.
action-regler-bluetooth = Allumer le Bluetooth

# Bouton sous une conclusion. $cible : nom d'une application. 40.
action-regler-muet = Remettre le son

# Bouton sous une conclusion. $cible : nom d'une application. 40.
action-regler-volume = Monter le volume à 40 %

# Bouton sous une conclusion. $cible : nom d'une application. 40.
action-relancer-reseau = Relancer la connexion

# Bouton sous une conclusion. $cible : nom d'une application. 40.
action-relancer-son = Relancer le son

# Bouton sous une conclusion. $cible : nom d'une application. 40.
action-relancer-micro = Rouvrir le micro

# Bouton sous une conclusion. $cible : nom d'une application. 40.
action-relancer-imprimante = Relancer l'imprimante

# Bouton sous une conclusion. $cible : nom d'une application. 40.
action-ouvrir-stockage = Voir ce qui occupe le disque

# Bouton sous une conclusion. $cible : nom d'une application. 40.
action-ouvrir-corbeille = Regarder la corbeille

# Bouton sous une conclusion. $cible : nom d'une application. 40.
action-ouvrir-telechargements = Ouvrir les téléchargements

# Bouton sous une conclusion. $cible : nom d'une application. 40.
action-ouvrir-sauvegarde = Sauvegarder mes documents

# Bouton sous une conclusion. $cible : nom d'une application. 40.
action-ouvrir-reseau = Choisir un réseau

# Bouton sous une conclusion. $cible : nom d'une application. 40.
action-ouvrir-portail = Ouvrir la page de connexion

# Bouton sous une conclusion. $cible : nom d'une application. 40.
action-ouvrir-son = Choisir la sortie ou le micro

# Bouton sous une conclusion. $cible : nom d'une application. 40.
action-ouvrir-tout-coupe = Voir ce qui est coupé

# Bouton sous une conclusion. $cible : nom d'une application. 40.
action-ouvrir-peripheriques = Relier un appareil

# Bouton sous une conclusion. $cible : nom d'une application. 40.
action-ouvrir-imprimantes = Ajouter une imprimante

# Bouton sous une conclusion. $cible : nom d'une application. 40.
action-ouvrir-ecran = Régler les écrans

# Bouton sous une conclusion. $cible : nom d'une application. 40.
action-ouvrir-applications = Voir cette application

# Bouton sous une conclusion. $cible : nom d'une application. 40.
action-ouvrir-temoin = Voir les coupures

# Bouton sous une conclusion. $cible : nom d'une application. 40.
action-ouvrir-mises-a-jour = Voir les mises à jour

# Bouton sous une conclusion. $cible : nom d'une application. 40.
action-ouvrir-redemarrer = Redémarrer maintenant

# Bouton sous une conclusion. $cible : nom d'une application. 40.
action-ouvrir-heure = Régler l'heure et le fuseau

# Bouton sous une conclusion. $cible : nom d'une application. 40.
action-ouvrir-clavier = Choisir la disposition

# Bouton sous une conclusion. $cible : nom d'une application. 40.
action-ouvrir-accessibilite = Voir les touches rémanentes

# Valeur lue, dans une phrase. 15.
valeur-oui = oui

# Valeur lue, dans une phrase. 15.
valeur-non = non

# Valeur lue, dans une phrase. 15.
valeur-repond = répond

# Valeur lue, dans une phrase. 15.
valeur-muette = muette

# Valeur lue, dans une phrase. 15.
valeur-repondent = connus

# Valeur lue, dans une phrase. 15.
valeur-muets = muets

# Valeur lue, dans une phrase. 15.
valeur-power-saver = économie

# Valeur lue, dans une phrase. 15.
valeur-balanced = équilibré

# Valeur lue, dans une phrase. 15.
valeur-performance = performance

# Valeur lue, dans une phrase. 15.
valeur-connected = reliée

# Valeur lue, dans une phrase. 15.
valeur-disconnected = non reliée

# Valeur lue, dans une phrase. 15.
valeur-full = complet

# Valeur lue, dans une phrase. 15.
valeur-limited = limité

# Valeur lue, dans une phrase. 15.
valeur-portal = en attente d'accord

# Valeur lue, dans une phrase. 15.
valeur-none = aucun

# Valeur lue, dans une phrase. 15.
valeur-active = en marche

# Valeur lue, dans une phrase. 15.
valeur-inactive = arrêté

# Valeur lue, dans une phrase. 15.
valeur-failed = en panne

# Valeur lue, dans une phrase. 15.
valeur-disabled = en pause

# Valeur lue, dans une phrase. 15.
valeur-discharging = en décharge

# Valeur lue, dans une phrase. 15.
valeur-charging = en charge

# Valeur lue, dans une phrase. 15.
valeur-not-charging = en pause

# Valeur lue, dans une phrase. 15.
valeur-a-jour = à jour

# Valeur lue, dans une phrase. 15.
valeur-proposee = proposée

# Valeur lue, dans une phrase. 15.
valeur-telechargement = en téléchargement

# Valeur lue, dans une phrase. 15.
valeur-prete = prête

# Valeur lue, dans une phrase. 15.
valeur-retour = revenue à la précédente

# Valeur lue, dans une phrase. 15.
valeur-erreur-maj-signature = signature refusée

# Valeur lue, dans une phrase. 15.
valeur-erreur-maj-place = place insuffisante

# Valeur lue, dans une phrase. 20.
valeur-erreur-maj-confiance = signature inconnue

# Valeur lue, dans une phrase. 20.
valeur-erreur-maj-perimee = liste expirée

# Valeur lue, dans une phrase. 20.
valeur-erreur-maj-ecart = version inattendue

# Valeur lue, dans une phrase. 20.
valeur-erreur-maj-retenue = sans nouvelles

# Valeur lue, dans une phrase. 15.
valeur-erreur-maj-reseau = réseau absent

# Valeur lue, dans une phrase. 15.
valeur-erreur-maj-inconnue = cause inconnue

# Titre. 40.
aide-titre = Aide et diagnostic

# Sous le titre. 60.
aide-sous-titre = Mesuré sur cette machine, sans rien envoyer

# Sous le titre. 60.
aide-ici = Mesuré sur cette machine

# Champ. 60.
aide-demande = Que se passe-t-il ?

# Exemple dans le champ. 60.
aide-indice = mon ordinateur est lent

# Titre de liste. 40.
aide-pannes = Les pannes connues

# Sous un résultat. 40.
aide-genre-panne = Chercher la cause

# Sous un résultat. 40.
aide-genre-page = Page d'aide

# Pendant les mesures. 80.
aide-mesure = Je mesure. Cela prend quelques secondes.

# Pendant l'observation. 140.
aide-observe = J'observe pendant 10 min au plus. Utilise ta machine comme d'habitude.

# Bouton. 40.
aide-arreter = Arrêter les mesures

# Lien. 50.
aide-autres = Voir les autres causes possibles

# Titre de liste. 40.
aide-controles = Ce qui a été vérifié

# Au-dessus d'un bouton. 40.
aide-annulable = Ce geste s'annule.

# Au-dessus d'un bouton. 60.
aide-definitif = Ce geste ne s'annule pas. Enregistre ton travail avant.

# Bouton. 40.
aide-defaire = Annuler ce geste

# Fait. 60.
aide-faite = C'est fait. Regarde si la panne est partie.

# Fait. 60.
aide-defaite = C'est annulé. Tout est comme avant.

# Bouton. 40.
aide-lire = Lire la page d'aide

# Bouton. 40.
aide-chercher = Chercher la cause ici

# Bouton. 40.
aide-rapport = Préparer un rapport

# Titre. 40.
aide-rapport-titre = Rapport à partager

# Sous le titre. 160.
aide-rapport-dit = Voici tout ce qu'il contient. Rien ne part tout seul.

# Bouton. 40.
aide-copier = Copier le rapport

# Fait. 80.
aide-copie = Rapport copié. Relis-le avant de l'envoyer.

# Lien. 15.
aide-retour = Retour

# Indication. 90.
aide-redemarrer = Enregistre ton travail, puis redémarre depuis l'entrée de la Barre.

# Service absent. 80.
aide-absente = Le diagnostic ne répond pas. Ferme cette fenêtre, puis rouvre-la.

# Avis sous le titre. Une action n'est plus utile. 100.
aide-changee = La situation a changé. Rien n'a été fait : relance le contrôle.

# Avis sous le titre. Une application ne s'est pas fermée. 100.
aide-reste-ouverte = L'application est encore ouverte. Elle attend peut-être que tu enregistres.
# Avis sous le titre. Annuler n'a rien fait : la personne a changé ce réglage entre-temps. 100.
aide-change-depuis = Tu as changé ce réglage depuis. Ton choix est gardé.

# Échec. 80.
aide-ratee = Ce geste n'a pas marché. Rien n'a changé.

# Proposition dans la Recherche. $reglage : nom, $avant et $apres : valeurs. 60.
demande-regler = { $reglage } : { $avant } → { $apres }

# Valeur d'un curseur. $n : nombre. 6.
demande-pour-cent = { $n } %

# Fin d'une proposition. $quand : heure ou date. 30.
demande-jusqua = jusqu'à { $quand }

# Fin d'une proposition. 30.
demande-session = jusqu'à la déconnexion

# Proposition. $nom : application. 60.
demande-couper = Couper le réseau de { $nom }

# Proposition. $nom : application. 60.
demande-ouvrir = Ouvrir { $nom }

# Proposition. $nom : page des Réglages. 60.
demande-page = Ouvrir les Réglages, { $nom }

# Proposition. $texte : mots de la personne. 60.
demande-chercher = Chercher « { $texte } »

# Proposition. $titre : panne. 80.
demande-diagnostiquer = Chercher la cause : { $titre }

# Proposition. $texte : mots de la personne. 80.
demande-restaurer = Montrer les états passés de « { $texte } »

# Proposition. $quand : heure ou date, $texte : mots de la personne. 80.
demande-rappeler = Rappel, { $quand } : { $texte }

# À droite d'une proposition qui ouvre seulement. 30.
demande-ouvre = ne change rien

# Nom d'un réglage dans une proposition. 24.
demande-reglage-lumiere = Lumière

# Nom d'un réglage dans une proposition. 24.
demande-reglage-volume = Volume

# Nom d'un réglage dans une proposition. 24.
demande-reglage-muet = Son coupé

# Nom d'un réglage dans une proposition. 24.
demande-reglage-sortie = Sortie du son

# Nom d'un réglage dans une proposition. 24.
demande-reglage-silence = Silence

# Nom d'un réglage dans une proposition. 24.
demande-reglage-nuit = Nuit

# Nom d'un réglage dans une proposition. 24.
demande-reglage-energie = Énergie

# Nom d'un réglage dans une proposition. 24.
demande-reglage-wifi = Wi-Fi

# Nom d'un réglage dans une proposition. 24.
demande-reglage-bluetooth = Bluetooth

# Nom d'un réglage dans une proposition. 24.
demande-reglage-reseau = Réseau

# Nom d'un réglage dans une proposition. 24.
demande-reglage-calme = Mouvement réduit

# Page des Réglages dans une proposition. 24.
demande-page-reseau = Réseau

# Page des Réglages dans une proposition. 24.
demande-page-ecran = Écran

# Page des Réglages dans une proposition. 24.
demande-page-son = Son

# Page des Réglages dans une proposition. 24.
demande-page-imprimantes = Imprimantes

# Page des Réglages dans une proposition. 24.
demande-page-clavier = Clavier

# Page des Réglages dans une proposition. 24.
demande-page-energie = Énergie

# Page des Réglages dans une proposition. 24.
demande-page-apparence = Apparence

# Page des Réglages dans une proposition. 24.
demande-page-comptes = Comptes

# Page des Réglages dans une proposition. 24.
demande-page-stockage = Stockage

# Page des Réglages dans une proposition. 24.
demande-page-applications = Applications
