#!/usr/bin/bash
# SPDX-License-Identifier: GPL-3.0-or-later
# La Barre écrit en Mona Sans, qu'elle porte en elle. Au démarrage elle ouvrait quand même chaque police de la machine,
# et chacune comptait dans sa mémoire (BUR-009, ADR-054). Elle ne garde que des Noto. Limites : ADR-054.
set -euo pipefail
sortie="${1:-/usr/share/abib/polices-barre.conf}"
fichiers="$(rpm -ql google-noto-sans-vf-fonts google-noto-sans-arabic-vf-fonts google-noto-sans-cjk-vf-fonts google-noto-sans-mono-vf-fonts google-noto-color-emoji-fonts)"
dossiers="$(grep -E '\.(ttf|otf|ttc)$' <<< "$fichiers" | xargs -d '\n' -n1 dirname | sort -u)"
[ -n "$dossiers" ]
{
  echo '<?xml version="1.0"?>'
  echo '<!DOCTYPE fontconfig SYSTEM "urn:fontconfig:fonts.dtd">'
  echo '<fontconfig>'
  sed 's|.*|  <dir>&</dir>|' <<< "$dossiers"
  echo '</fontconfig>'
} > "$sortie"
cat "$sortie"
