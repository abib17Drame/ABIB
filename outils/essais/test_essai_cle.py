# SPDX-License-Identifier: GPL-3.0-or-later
"""INS-S5 : pendant un essai depuis la clé, aucun disque interne ne s'ouvre en écriture."""
import unittest
from pathlib import Path

REGLES = Path(__file__).resolve().parents[2] / "image/cle/racine/usr/lib/udev/rules.d/81-abib-cle.rules"
DEFAUT, SORTIE = "ENV{UDISKS_MOUNT_OPTIONS_DEFAULTS}=", 'GOTO="abib_cle_fin"'


class EssaiCle(unittest.TestCase):
    def setUp(self):
        self.lignes = [l for l in REGLES.read_text(encoding="utf-8").splitlines() if l and not l.startswith("#")]

    def test_toutes_les_options_ferment(self):
        options = [l.split(DEFAUT)[1].split('"')[1].split(",") for l in self.lignes if DEFAUT in l]
        self.assertGreaterEqual(len(options), 4)
        for o in options:
            self.assertIn("ro", o)
            self.assertNotIn("rw", o)

    def test_la_regle_generale_ne_depend_que_du_branchement(self):
        premiere = next(i for i, l in enumerate(self.lignes) if DEFAUT in l)
        self.assertTrue(self.lignes[premiere].startswith("ENV{UDISKS"), "sans condition")
        sorties = [l for l in self.lignes[:premiere] if SORTIE in l]
        self.assertEqual([l.split(",")[0] for l in sorties], [
            'ACTION=="remove"', 'SUBSYSTEM!="block"', 'ENV{ID_FS_USAGE}!="filesystem"', 'ENV{ID_BUS}=="usb"'])


if __name__ == "__main__":
    unittest.main()
