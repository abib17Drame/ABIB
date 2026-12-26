# SPDX-License-Identifier: GPL-3.0-or-later
import json
import sys
import unittest
from pathlib import Path

RACINE = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(RACINE / "outils"))
import machine  # noqa: E402


class Banc(unittest.TestCase):
    def test_tst_006_refuse_une_machine_non_marquee(self):
        machine.MARQUE = Path("/chemin/qui/n/existe/pas")
        with self.assertRaises(machine.Echec):
            machine.Machine("/dev/null", "/tmp/inutile")

    def test_pub_001_la_politique_livree_rejette_tout(self):
        politique = json.loads((RACINE / "image/racine/etc/containers/policy.json").read_text())
        self.assertEqual(politique, {"default": [{"type": "reject"}]})


if __name__ == "__main__":
    unittest.main()
