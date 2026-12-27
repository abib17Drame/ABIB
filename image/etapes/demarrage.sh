#!/usr/bin/bash
# SPDX-License-Identifier: GPL-3.0-or-later
# L'écran de la phrase du disque prend le thème ABIB (ADR-065), puis l'initramfs se construit avec lui.
set -euo pipefail
themes=/usr/share/plymouth/themes
# Le nom du clavier vient d'une image toute faite, liée à cette version de Plymouth (CHI-005).
install -m 0644 "$themes/spinner/keymap-render.png" "$themes/abib/keymap-render.png"
sed -i 's/^Theme=.*/Theme=abib/' /usr/share/plymouth/plymouthd.defaults
# Une faute se découvre ici, pas devant une machine qui ne montre plus son champ.
[ "$(plymouth-set-default-theme)" = abib ]
test -f "$(plymouth --get-splash-plugin-path)/two-step.so"

# IMG-009 : tous les claviers dans l'initramfs, qui est générique.
noyau=$(ls /usr/lib/modules)
DRACUT_NO_XATTR=1 dracut --force --no-hostonly --reproducible --kver "$noyau" "/usr/lib/modules/$noyau/initramfs.img"
# Lu d'abord en entier : « grep -q » couperait la lecture.
contenu=$(lsinitrd "/usr/lib/modules/$noyau/initramfs.img")
grep -q 'plymouth/themes/abib/entry.png' <<< "$contenu"
