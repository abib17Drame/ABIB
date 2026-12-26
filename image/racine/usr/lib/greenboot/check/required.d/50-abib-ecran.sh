#!/usr/bin/bash
# SPDX-License-Identifier: GPL-3.0-or-later
# MAJ-S3 : une version n'est confirmée que si l'écran de connexion, ou une session, s'affiche et tient cinq secondes.
set -uo pipefail

for _ in {1..18}; do
  avant=$(pgrep -o -x cosmic-comp)
  sleep 5
  if [ -n "$avant" ] && [ "$(pgrep -o -x cosmic-comp)" = "$avant" ] && systemctl -q is-active cosmic-greeter.service; then
    echo "L'écran de connexion tient."
    exit 0
  fi
done
echo "L'écran de connexion ne s'affiche pas." >&2
exit 1
