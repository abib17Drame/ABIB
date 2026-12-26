#!/usr/bin/bash
# SPDX-License-Identifier: GPL-3.0-or-later
# /var n'est posé qu'à l'installation : une version suivante n'y ajoute rien. Ce que les paquets y ont mis se décrit
# donc dans /usr, et systemd le recrée à chaque démarrage. À lancer après finir.sh, qui efface graines et identifiants :
# rien de propre à une machine ne doit devenir un modèle livré à tous (IMG-005).
set -euo pipefail

connus=$(systemd-tmpfiles --cat-config | awk '$1 !~ /^#/ && NF > 1 {print $2}' | sort -u)
{
  echo '# Écrit par var.sh.'
  find /var -mindepth 1 \( -path /var/cache -o -path /var/tmp -o -path /var/lib/dnf -o -path /var/lib/rpm \) -prune \
    -o -type d -printf 'd %p 0%m %u %g - -\n' -o -type l -printf 'L %p - - - - %l\n' -o -type f -printf 'C %p 0%m %u %g - -\n'
} | CONNUS="$connus" awk 'BEGIN {n = split(ENVIRON["CONNUS"], a, "\n"); for (i = 1; i <= n; i++) vu[a[i]] = 1} /^#/ || !vu[$2]' \
  | LC_ALL=C sort > /usr/lib/tmpfiles.d/abib-var.conf
# Une ligne « C » copie depuis /usr/share/factory.
while read -r genre chemin _; do
  [ "$genre" = C ] || continue
  install -D "$chemin" "/usr/share/factory$chemin"
done < /usr/lib/tmpfiles.d/abib-var.conf
cat /usr/lib/tmpfiles.d/abib-var.conf
find /run -mindepth 1 -maxdepth 1 ! -name .containerenv ! -name secrets ! -name rpms ! -name identite -exec rm -rf {} + 2> /dev/null || true
