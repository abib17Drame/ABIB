#!/usr/bin/bash
# SPDX-License-Identifier: GPL-3.0-or-later
# ADR-080 : Firefox et le lecteur PDF, posés dans la clé. L'essai les ouvre, l'installation les recopie.
set -euo pipefail
mkdir -p /var/lib/flatpak /var/lib/abib
cp -a /run/applications/. /var/lib/flatpak/
# Leurs accès réduits sont là avant leur première ouverture (ISO-003).
mkdir -p /var/lib/flatpak/overrides
for fiche in /usr/share/abib/{acces,acces-communs}/*; do ln -sfn "$fiche" /var/lib/flatpak/overrides/; done
# Notées comme faites : retirées par la personne, elles ne reviennent pas (APP).
grep -v '^#' /tmp/abib-applications-cle.txt > /var/lib/abib/applications-origine
# Ce que la clé n'a pas le droit de porter se complétera avec internet.
cp /var/lib/abib/applications-origine /var/lib/abib/applications-a-completer
while read -r id; do flatpak info --system "$id" > /dev/null; done < /var/lib/abib/applications-origine
rm "$0" /tmp/abib-applications-cle.txt
