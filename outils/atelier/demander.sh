#!/bin/bash
# SPDX-License-Identifier: GPL-3.0-or-later
# Tape une phrase dans la Recherche face aux vrais services, confirme par Entrée, puis montre les échéances :
#   dbus-run-session -- bash outils/atelier/demander.sh "rappelle-moi d'appeler Awa dans 10 minutes"
. "$(dirname "$0")/commun.sh"
BARRE=$R/composants/abib-barre/target/debug/abib-barre
bureau; clavier
"$R/target/debug/abib-echeance" > "$A/echeance.log" 2>&1 & E=$!
"$R/target/debug/abib-assistant" > "$A/assistant.log" 2>&1 & S=$!
sleep 1; "$BARRE" > "$A/barre.log" 2>&1 & B=$!
sleep 4; "$BARRE" basculer; sleep .5
wtype -d 15 "${1:?la phrase à taper}"; sleep 2; vue demande-1
touches Return; sleep 2; vue demande-2
"$BARRE" echeances; sleep 1.5; vue demande-3
shift; [ $# -gt 0 ] && { touches "$@"; sleep 1.5; vue demande-4; }
kill $B $E $S $CLAVIER; tail -n 3 "$A/barre.log"
