#!/bin/bash
# SPDX-License-Identifier: GPL-3.0-or-later
# Une page face à de faux outils du système, dans un espace de montage privé. Rien n'est changé sur la machine :
#   unshare -m dbus-run-session -- bash outils/atelier/avec-faux.sh "wpctl cosmic-randr" son Tab Tab Left
. "$(dirname "$0")/commun.sh"
export A R
for nom in $1; do
    [ -e "/usr/bin/$nom" ] || touch "/usr/bin/$nom"
    install -m 755 "$R/outils/atelier/faux/$nom" "$A/$nom"; mount --bind "$A/$nom" "/usr/bin/$nom"
done
shift; : > "$A/ordres.log"
bash "$R/outils/atelier/regarder.sh" "$@"
echo "--- ordres reçus"; tail -n 8 "$A/ordres.log"
