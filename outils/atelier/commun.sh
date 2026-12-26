# SPDX-License-Identifier: GPL-3.0-or-later
# À charger par les autres essais : un bureau Wayland sans écran, une maison jetable, des touches et des captures.
# Demande : sway grim wtype dbus, les composants compilés (voir plans/reprise/essayer.md).
R=$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)
A=${ATELIER:-/tmp/abib-atelier}
mkdir -p "$A"/{xdg,maison,donnees,config,etat,vues}; chmod 700 "$A/xdg"
export XDG_RUNTIME_DIR=$A/xdg HOME=$A/maison XDG_DATA_HOME=$A/donnees XDG_CONFIG_HOME=$A/config XDG_STATE_HOME=$A/etat
export WLR_BACKENDS=headless WLR_LIBINPUT_NO_DEVICES=1 WLR_RENDERER=pixman LIBGL_ALWAYS_SOFTWARE=1
export LANG=${LANGUE:-fr_FR.UTF-8} LC_CTYPE=C.UTF-8
REGLAGES=$R/composants/abib-barre/target/debug/abib-reglages
printf 'output HEADLESS-1 resolution %s\noutput * bg #CBD5DA solid_color\ndefault_border none\n' "${TAILLE:-1366x768}" > "$A/sway.conf"

# Le bureau reste ouvert d'un essai à l'autre. Pour l'arrêter : kill $(cat $ATELIER/sway.pid)
bureau() {
    if ! kill -0 "$(cat "$A/sway.pid" 2>/dev/null)" 2>/dev/null; then
        rm -f "$A"/xdg/wayland-*
        nohup sway -c "$A/sway.conf" > "$A/sway.log" 2>&1 < /dev/null &
        echo $! > "$A/sway.pid"; sleep 2
    fi
    WAYLAND_DISPLAY=$(basename "$(ls "$A"/xdg/wayland-* | grep -v lock | head -1)"); export WAYLAND_DISPLAY
}
# Le clavier virtuel doit exister avant la première touche. Sans lui, elle se perd.
clavier() { wtype -s 60000 -k Shift_L & CLAVIER=$!; sleep .3; }
touches() { for t in "$@"; do wtype -k "$t"; sleep .12; done; }
vue() { grim "$A/vues/$1.png"; echo "$A/vues/$1.png"; }
