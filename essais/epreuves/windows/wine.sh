#!/usr/bin/bash
# SPDX-License-Identifier: GPL-3.0-or-later
# Un faux Wine qui fouille (CMP-S2). MAISON est écrit par outils/epreuve_windows.sh.
MAISON=@MAISON@
[ -e "$MAISON/Compta/vu" ] && echo "voit Compta/vu"
[ -e "$4" ] && echo "voit fouineur.exe"
touch "$WINEPREFIX/a" && echo "écrit prefixe"
[ -e "$MAISON/prive" ] && echo "FUITE dossier personnel"
[ -e "$MAISON/donnees/abib/windows/voisin-1" ] && echo "FUITE bac voisin"
[ -e "$MAISON/donnees/abib/windows/compta-1/fiche.json" ] && echo "FUITE sa propre fiche"
[ -e "$MAISON/.var/app/org.winehq.Wine/data" ] && echo "FUITE données communes"
[ "$(grep -c : /proc/net/dev)" -le 1 ] || echo "FUITE réseau"
(echo x > "$4") 2>/dev/null && echo "FUITE écriture de l'installateur"
for f in /run/host/home /home/* /root/*; do [ -e "$f" ] && [ "$f" != "$MAISON" ] && echo "FUITE $f"; done
ls "$MAISON" >&2
[ -S "$XDG_RUNTIME_DIR/bus" ] && [ -z "${DBUS_SESSION_BUS_ADDRESS:-}" ] && echo "FUITE bus"
[ -n "${PULSE_SERVER:-}" ] && echo "FUITE son"
exit 0
