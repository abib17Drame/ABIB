#!/bin/bash
# SPDX-License-Identifier: GPL-3.0-or-later
# Résultat, étapes et erreurs d'une épreuve finie, puis ses photos : bash outils/atelier/suivre.sh 51950340815
. "$(dirname "$0")/commun.sh"
D=repos/abib17drame/abib/actions; J=$(gh api $D/runs/$1/jobs --jq '.jobs[0].id')
gh api $D/runs/$1/jobs --jq '.jobs[0].steps[]|[.name,.status,.conclusion]|@tsv'
# GitHub laisse parfois une marque invisible en tête de ligne : elle décalerait la coupe et tronquerait une photo.
gh api $D/jobs/$J/logs | sed "s/^\xEF\xBB\xBF//" | cut -c30- > "$A/$1.log" || exit 1
grep -vE '^PHOTO|^[A-Za-z0-9+/=]{400,}' "$A/$1.log" | grep -nE '===|ÉCHEC|Traceback|FAUTE|##\[error' | cut -c1-400 | tail -40
python3 "$R/outils/atelier/photos.py" "$A/$1.log" "$A/vues/$1-"
