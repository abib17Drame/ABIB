#!/bin/bash
# SPDX-License-Identifier: GPL-3.0-or-later
# Le vrai trousseau dans une maison jetable, et le vrai lecteur de PDF dans son bac.
#   dbus-run-session -- bash outils/epreuve_enligne.sh
set -eu
cd "$(dirname "$0")/../composants/abib-barre"
cargo test --locked -p abib-reglages --no-run 2>/dev/null
maison=$(mktemp -d); trap 'kill $trousseau; rm -rf "$maison"' EXIT
export CARGO_HOME=${CARGO_HOME:-$HOME/.cargo} RUSTUP_HOME=${RUSTUP_HOME:-$HOME/.rustup}
export HOME=$maison XDG_DATA_HOME=$maison/donnees XDG_RUNTIME_DIR=$maison
printf 'essai' | gnome-keyring-daemon --unlock --foreground --components=secrets > /dev/null 2>&1 & trousseau=$!
sleep 1
cargo test --locked -p abib-reglages -- --ignored trousseau::essais::le_trousseau_garde_puis_oublie enligne::essais::un_pdf_se_lit_enferme |
    tee /dev/stderr | grep -q "2 passed"
