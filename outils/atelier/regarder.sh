#!/bin/bash
# SPDX-License-Identifier: GPL-3.0-or-later
# Montre une page des Réglages, puis ce que donnent des touches :
#   dbus-run-session -- bash outils/atelier/regarder.sh energie Tab Tab Return
. "$(dirname "$0")/commun.sh"
page=${1:?"nom de la page : son, ecran, comptes, reseau, installer, secours, accueil…"}; shift
bureau; clavier
"$REGLAGES" "$page" > "$A/$page.log" 2>&1 & P=$!; sleep 3; vue "$page-1"
[ $# -gt 0 ] && { touches "$@"; sleep 1; vue "$page-2"; }
kill $P $CLAVIER; tail -n 3 "$A/$page.log"
