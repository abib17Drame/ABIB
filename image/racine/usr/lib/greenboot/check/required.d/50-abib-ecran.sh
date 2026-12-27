#!/usr/bin/bash
# SPDX-License-Identifier: GPL-3.0-or-later
# MAJ-S3 : une version n'est confirmée que si l'écran de connexion, ou une session, tient cinq secondes et répond.
set -uo pipefail

# Un programme bloqué garde son numéro. Le compositeur doit dire ses écrans à un programme de son compte.
repond() {
  local compte dossier prise
  compte=$(stat -c %u "/proc/$1") || return 1
  dossier=$(tr '\0' '\n' < "/proc/$1/environ" | sed -n 's/^XDG_RUNTIME_DIR=//p')
  for prise in "${dossier:-/run/user/$compte}"/wayland-*; do
    [ -S "$prise" ] || continue
    timeout --kill-after=2 5 setpriv --reuid="$compte" --regid="$(stat -c %g "/proc/$1")" --clear-groups \
      env -i XDG_RUNTIME_DIR="${prise%/*}" WAYLAND_DISPLAY="${prise##*/}" /usr/bin/cosmic-randr list > /dev/null && return 0
  done
  return 1
}

for _ in {1..18}; do
  avant=$(pgrep -o -x cosmic-comp)
  sleep 5
  if [ -n "$avant" ] && [ "$(pgrep -o -x cosmic-comp)" = "$avant" ] && systemctl -q is-active cosmic-greeter.service && repond "$avant"; then
    echo "L'écran de connexion tient et répond."
    exit 0
  fi
done
echo "L'écran de connexion ne s'affiche pas, ou ne répond pas." >&2
exit 1
