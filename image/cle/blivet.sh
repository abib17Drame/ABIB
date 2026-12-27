#!/usr/bin/bash
# SPDX-License-Identifier: GPL-3.0-or-later
# ADR-069 : blivet 3.14.2 oublie la phrase d'un disque à chaque nouvelle lecture, contre sa propre documentation
# (« not clobber user-obtained information like passphrases », Blivet.reset). Sans elle, on ne réinstalle pas.
# À retirer quand l'amont l'aura corrigé : cette étape échoue alors d'elle-même.
set -euo pipefail
fichier=$(rpm -ql python3-blivet | grep '/blivet/populator/populator\.py$')
[ "$(grep -cx '        encryption_data\.reset()' "$fichier")" -eq 1 ]
sed -i '/^        encryption_data\.reset()$/d' "$fichier"
rm -f "$(dirname "$fichier")"/__pycache__/populator.*.pyc
/usr/bin/python3 -c 'import blivet.populator.populator'
rm "$0"
