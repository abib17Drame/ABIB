#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Un vrai clavier et une vraie souris pour l'atelier : wtype invente son agencement, la carte demande celui de Linux.
Lit des ordres sur l'entrée : `code` tape une touche evdev, `+MASQUE` tient des touches, `gN` choisit l'agencement,
`@x,y` pose la souris, `appui` et `lache` son bouton gauche."""

import array
import ctypes
import ctypes.util
import os
import socket
import struct
import sys
import time

# Dans l'ordre des numéros d'objet : Wayland refuse un numéro qui en saute un.
LIES = ("wl_seat", "zwp_virtual_keyboard_manager_v1", "zwlr_virtual_pointer_manager_v1")
ECRAN = (1366, 768)


def agencement(noms: str, variantes: str) -> bytes:
    """Le texte d'un agencement de Linux, écrit par libxkbcommon."""
    lib = ctypes.CDLL(ctypes.util.find_library("xkbcommon"))
    lib.xkb_context_new.restype = lib.xkb_keymap_new_from_names.restype = ctypes.c_void_p
    lib.xkb_keymap_get_as_string.restype = ctypes.c_char_p
    lib.xkb_keymap_get_as_string.argtypes = [ctypes.c_void_p, ctypes.c_int]
    lib.xkb_keymap_new_from_names.argtypes = [ctypes.c_void_p, ctypes.c_void_p, ctypes.c_int]
    regles = (ctypes.c_char_p * 5)(b"evdev", b"pc105", noms.encode(), variantes.encode(), b"")
    carte = lib.xkb_keymap_new_from_names(lib.xkb_context_new(0), regles, 0)
    return lib.xkb_keymap_get_as_string(carte, 1) + b"\0"


def chaine(texte: str) -> bytes:
    """Une chaîne du protocole Wayland : longueur, texte, bourrage."""
    brut = texte.encode() + b"\0"
    return struct.pack("I", len(brut)) + brut + b"\0" * (-len(brut) % 4)


class Clavier:
    """Une connexion Wayland réduite à un clavier virtuel."""

    def __init__(self, texte: bytes) -> None:
        self.prise = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
        self.prise.connect(f"{os.environ['XDG_RUNTIME_DIR']}/{os.environ['WAYLAND_DISPLAY']}")
        self.dire(1, 1, struct.pack("I", 2))  # get_registry
        self.dire(1, 0, struct.pack("I", 3))  # sync
        rangs = {}
        for objet, genre, corps in self.lire():
            if objet == 2 and genre == 0:
                rang, taille = struct.unpack_from("II", corps)
                nom = corps[8 : 8 + taille - 1].decode()
                rangs[nom] = rang
            elif objet == 3:
                break
        for numero, nom in enumerate(LIES, 4):
            self.dire(2, 0, struct.pack("I", rangs[nom]) + chaine(nom) + struct.pack("II", 1, numero))
        self.dire(5, 0, struct.pack("II", 4, 7))
        self.dire(6, 0, struct.pack("II", 4, 8))
        memoire = os.memfd_create("agencement")
        os.write(memoire, texte)
        droits = [(socket.SOL_SOCKET, socket.SCM_RIGHTS, array.array("i", [memoire]))]
        self.prise.sendmsg([struct.pack("IIII", 7, 16 << 16, 1, len(texte))], droits)

    def dire(self, objet: int, ordre: int, corps: bytes) -> None:
        """Un message."""
        self.prise.sendall(struct.pack("II", objet, (8 + len(corps)) << 16 | ordre) + corps)

    def lire(self):
        """Les messages reçus."""
        reste = b""
        while True:
            reste += self.prise.recv(65536)
            while len(reste) >= 8:
                objet, tete = struct.unpack_from("II", reste)
                if len(reste) < tete >> 16:
                    break
                yield objet, tete & 0xFFFF, reste[8 : tete >> 16]
                reste = reste[tete >> 16 :]


def main() -> int:
    """clavier.py fr,us oss,"""
    clavier = Clavier(agencement(*sys.argv[1:3]))
    tenues = groupe = 0
    for ordre in sys.stdin.read().split() if len(sys.argv) > 3 else iter(sys.stdin.readline, ""):
        mot = ordre.strip()
        if mot[:1] == "g":
            groupe = int(mot[1:])
        elif mot[:1] == "+":
            tenues = int(mot[1:] or 0)
        elif mot[:1] == "@":
            clavier.dire(8, 1, struct.pack("IIIII", 0, *map(int, mot[1:].split(",")), *ECRAN))
            clavier.dire(8, 4, b"")
        elif mot in ("appui", "lache"):
            clavier.dire(8, 2, struct.pack("III", 0, 0x110, int(mot == "appui")))
            clavier.dire(8, 4, b"")
        elif mot:
            for etat in (1, 0):
                clavier.dire(7, 1, struct.pack("III", 0, int(mot), etat))
        clavier.dire(7, 2, struct.pack("IIII", tenues, 0, 0, groupe))
        time.sleep(0.02)
    return 0


if __name__ == "__main__":
    sys.exit(main())
