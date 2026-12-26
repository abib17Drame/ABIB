# SPDX-License-Identifier: GPL-3.0-or-later
"""FIC-009 : un volume que Windows n'a pas fermé ne s'ouvre pas en écriture."""
import importlib.machinery
import importlib.util
import io
import struct
import sys
import unittest
from pathlib import Path

sys.dont_write_bytecode = True
CHEMIN = Path(__file__).resolve().parents[2] / "image/racine/usr/libexec/abib-ntfs-ferme"
CHARGEUR = importlib.machinery.SourceFileLoader("ntfs", str(CHEMIN))
ntfs = importlib.util.module_from_spec(importlib.util.spec_from_loader("ntfs", CHARGEUR))
CHARGEUR.exec_module(ntfs)


def volume(drapeaux, nom=b"NTFS    "):
    octets = bytearray(64 * 1024)
    octets[3:11] = nom
    struct.pack_into("<HB", octets, 11, 512, 8)
    struct.pack_into("<Q", octets, 48, 4)
    struct.pack_into("<b", octets, 64, -10)
    fiche = 4 * 4096 + 3 * 1024
    octets[fiche:fiche + 4] = b"FILE"
    struct.pack_into("<H", octets, fiche + 20, 56)
    struct.pack_into("<II", octets, fiche + 56, 0x10, 72)
    struct.pack_into("<II", octets, fiche + 128, 0x70, 40)
    struct.pack_into("<H", octets, fiche + 128 + 20, 24)
    struct.pack_into("<BBH", octets, fiche + 128 + 24 + 8, 3, 1, drapeaux)
    return io.BytesIO(octets)


class Ntfs(unittest.TestCase):
    def test_propre_ou_sale(self):
        self.assertTrue(ntfs.propre(volume(0)))
        self.assertFalse(ntfs.propre(volume(1)))

    def test_le_doute_ferme(self):
        self.assertFalse(ntfs.propre(volume(0, b"EXFAT   ")))
        self.assertFalse(ntfs.propre(io.BytesIO(bytes(4096) + b"x")))


if __name__ == "__main__":
    unittest.main()
