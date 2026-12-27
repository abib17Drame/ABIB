#!/bin/bash
# SPDX-License-Identifier: GPL-3.0-or-later
# CMP-S2 : un faux Wine qui fouille, lancé par le vrai Flatpak avec les ordres des Réglages. Maison jetable.
#   dbus-run-session -- bash outils/epreuve_windows.sh
set -eu
cd "$(dirname "$0")/.."; racine=$PWD; cd composants/abib-barre
cargo test --locked -p abib-reglages --no-run 2>/dev/null
maison=$(mktemp -d); trap 'rm -rf "$maison"' EXIT
export CARGO_HOME=${CARGO_HOME:-$HOME/.cargo} RUSTUP_HOME=${RUSTUP_HOME:-$HOME/.rustup}
export HOME=$maison XDG_DATA_HOME=$maison/donnees XDG_CONFIG_HOME=$maison/config XDG_RUNTIME_DIR=$maison/prise
mkdir -m 700 "$XDG_RUNTIME_DIR"
arche=$(flatpak --default-arch)

# Un socle minuscule : bash, ls, cat, touch, et leurs bibliothèques.
socle=$maison/socle
mkdir -p "$socle"/{files,var} "$socle"/usr/{bin,lib64,lib}
for outil in bash ls cat touch grep; do
    cp "$(command -v $outil)" "$socle/usr/bin/"
    ldd "$(command -v $outil)" | grep -o '/[^ ]*' | while read -r b; do cp -Ln "$b" "$socle/usr/lib64/" 2>/dev/null || true; done
done
ln -s bash "$socle/usr/bin/sh"
ln -s ../lib64 "$socle/usr/lib/$(uname -m)-linux-gnu"
printf '[Runtime]\nname=sn.abib.Socle\nruntime=sn.abib.Socle/%s/1\nsdk=sn.abib.Socle/%s/1\n' "$arche" "$arche" > "$socle/metadata"

# Le faux Wine garde les droits du vrai : ses dossiers et son réseau doivent tomber avec --sandbox.
wine=$maison/wine
mkdir -p "$wine"/{files/bin,export,var}
cat > "$wine/metadata" <<FIN
[Application]
name=org.winehq.Wine
runtime=sn.abib.Socle/$arche/1
sdk=sn.abib.Socle/$arche/1
command=wine
[Context]
shared=network;ipc;
sockets=x11;wayland;pulseaudio;session-bus;
filesystems=home;
FIN
sed "s#@MAISON@#$maison#" "$racine/essais/epreuves/windows/wine.sh" > "$wine/files/bin/wine"
chmod +x "$wine/files/bin/wine"
(
    flatpak build-export --runtime "$maison/depot" "$socle" 1
    flatpak build-export "$maison/depot" "$wine" stable
    flatpak --user remote-add --no-gpg-verify essai "$maison/depot"
    flatpak --user install -y --noninteractive essai sn.abib.Socle//1 org.winehq.Wine//stable
) > "$maison/pose.txt" 2>&1 || { cat "$maison/pose.txt"; exit 1; }
cargo test --locked -p abib-reglages -- --ignored --exact windows::essais::un_programme_fouineur_ne_voit_que_son_bac |
    tee /dev/stderr | grep -q "1 passed"
