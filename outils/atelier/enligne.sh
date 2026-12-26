#!/bin/bash
# SPDX-License-Identifier: GPL-3.0-or-later
# Assistant, niveau 2, face à un faux service : la question, ce qui va partir, puis la réponse.
#   dbus-run-session -- bash outils/atelier/enligne.sh
. "$(dirname "$0")/commun.sh"
mkdir -p "$A/config/abib"; : > "$A/recu.txt"
echo '{"adresse":"http://localhost:8089/v1","modele":"essai"}' > "$A/config/abib/assistant.json"
printf essai | gnome-keyring-daemon --unlock --foreground --components=secrets > /dev/null 2>&1 & T=$!
python3 "$R/outils/atelier/faux/service.py" "$A/recu.txt" & F=$!
bureau; clavier
"$REGLAGES" assistant > "$A/enligne.log" 2>&1 & P=$!; sleep 3; vue enligne-1
touches Tab Tab; wtype -d 15 "Quand est la réunion ?"; sleep .4; vue enligne-2
touches Return; sleep 1; vue enligne-3
echo "avant l'accord : $(wc -l < "$A/recu.txt") envoi"
touches Return; sleep 2; vue enligne-4
echo "après l'accord :"; cat "$A/recu.txt"
kill $P $F $T $CLAVIER; tail -n 3 "$A/enligne.log"
