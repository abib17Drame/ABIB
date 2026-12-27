# SPDX-License-Identifier: GPL-3.0-or-later

# Lien par câble. 30.
lien-cable = Cable

# Lien par la SIM. 30.
lien-mobile = Mobile network

# État d'un lien. 20.
relie = Connected

# Titre d'une partie. 40.
tunnels = VPN

# Explication. 160.
tunnels-dit = A VPN hides your destination from the local network. Whoever runs it sees it instead.

# État d'un VPN. 20.
ouvert = Open

# État d'un VPN. 20.
ferme = Closed

# Le blocage réglé et le blocage appliqué diffèrent. 160.
strict-doute = The firewall does not apply its settings: data may leave outside the VPN. Lift the block, then try again.

# Un blocage est posé. 120.
strict-pose = Nothing leaves outside the VPN, even when it drops.

# Bouton. 40.
strict-liberer = Allow internet without VPN

# Réussite. 60.
strict-leve = Internet works without the VPN.

# Refus. 120.
strict-rate = The block did not change. It needs an administrator's password.

# Bouton. 40.
tunnel-importer = Add a VPN

# Titre. 40.
tunnel-titre = Add a VPN

# Sous le titre. 80.
tunnel-sous = WireGuard or OpenVPN, from a file

# Nom d'un réglage. 60.
strict = Block everything outside the VPN

# Détail. 160.
strict-dit = If the VPN drops, internet stops. So do printers and shares on the local network.

# Titre d'une partie. 60.
tunnel-fichiers = In your downloads

# Aucun fichier. 120.
tunnel-aucun = No .conf or .ovpn file here. Download it from your VPN's website.

# Réussite. 60.
tunnel-pret = VPN added.

# Refus. 90.
tunnel-illisible = This file is not a readable VPN.

# Refus. 120.
tunnel-nom = This VPN's address cannot be found. Check internet, then try again.

# Refus. 90.
tunnel-module = This kind of VPN is not supported.

# Refus. 90.
tunnel-rate = The VPN was not added.

# Refus. 120.
tunnel-muet = The VPN does not answer. Nothing changed.

# Réussite. 40.
tunnel-ouvert = VPN open.

# Réussite. 40.
tunnel-ferme = VPN closed.

# Titre d'une partie. 50.
point = Share internet

# Explication. 140.
point-dit = This computer becomes a Wi-Fi for your other devices.

# Bouton. 40.
point-ouvrir = Create a hotspot

# Nom du réseau créé. 24.
point-nom = ABIB hotspot

# Sous le titre. 80.
point-sous = A Wi-Fi of your own, for a while

# Avant l'acte. 160.
point-prevenir = The current Wi-Fi drops if the card cannot do both. A cable keeps working.

# Nom d'un réglage. 40.
point-duree = Stops

# Un choix. 30.
point-1h = In one hour

# Un choix. 30.
point-4h = In four hours

# Un choix. 30.
point-session = When I stop it

# Ouvert. 120.
point-ouvert = Network “{ $nom }”, password { $passe }

# Bouton. 40.
point-arreter = Stop sharing

# Refus. 140.
point-rate = The hotspot did not open. This Wi-Fi card may not support it.

# Refus. 60.
point-arret-rate = Sharing did not stop.

# Pendant. 30.
attente = One moment…

# Bouton. 24.
retour = Back

# Nom d'un réglage. 50.
confiance = Trusted network

# Détail. 140.
confiance-dit = At home: nearby printers and shares can find you. Elsewhere, leave it off.

# État. 10.
oui = Yes

# État. 10.
non = No

# Nom d'un réglage. 50.
dns = Who translates site names

# Détail. 160.
dns-dit = Another service encrypts these requests. It then sees them instead of your network.

# Un choix. 40.
dns-reseau = This network, unencrypted

# Un choix. 40.
dns-quad9 = Quad9 (Switzerland)

# Un choix. 40.
dns-cloudflare = Cloudflare (United States)

# Un choix. 40.
dns-dns4eu = DNS4EU (European Union)

# Un choix. 40.
dns-famille = Family, no adult sites

# Réussite. 60.
lien-regle = Setting applied.

# Refus. 60.
lien-rate = The network refused this setting.

# Bouton. 40.
montrer = Show the password

# Bouton. 40.
oublier = Forget this network

# Réussite. 40.
oublie = Network forgotten.

# Refus. 60.
montrer-refuse = The password stays hidden.

# Refus. 60.
montrer-rate = No password to show.

# Au-dessus du carré. 90.
carre-dit = Point a phone's camera at this square.

# À la place du carré et du mot de passe, tant que l'écran est filmé ou partagé. 90.
carre-masque = Your screen is recorded or shared. The password is hidden.

# Le carré, dit au lecteur d'écran. 80.
carre = Square to scan to join { $nom }

# Titre d'une partie. 30.
passe = Password

# Bouton. 40.
tunnel-retirer = Remove { $nom }

# Réussite. 90.
tunnel-retire = VPN removed. Its file stays in your downloads.
