#!/bin/bash
# SPDX-License-Identifier: GPL-3.0-or-later
# ASS-S1 et ASS-S2 : un programme hostile à la place du moteur, avec les vrais bwrap et systemd.
# Demande une session systemd : sur un serveur, `loginctl enable-linger` d'abord.
set -eu
export XDG_RUNTIME_DIR=${XDG_RUNTIME_DIR:-/run/user/$(id -u)}
cd "$(dirname "$0")/.."
cargo test --locked -p abib-assistant -- --ignored --exact moteur::essais::un_moteur_hostile_ne_sort_pas |
    tee /dev/stderr | grep -q "1 passed"
