# SPDX-License-Identifier: GPL-3.0-or-later
"""SEC-S1 : l'empreinte d'un disque voit un octet, et ne voit pas les trous que l'hôte déplace."""
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from epreuve_secours import MIO, empreinte  # noqa: E402


class Empreinte(unittest.TestCase):
    def test_seul_le_contenu_compte(self):
        with tempfile.TemporaryDirectory() as d:
            disque = Path(d) / "disque"
            with disque.open("wb") as f:
                f.truncate(40 * MIO)
                for place in (5 * MIO + 12_288, 20 * MIO, 40 * MIO - 4096):
                    f.seek(place)
                    f.write(b"abib" * 1024)
            avant = empreinte(disque)
            self.assertEqual(sorted(avant), [5, 20, 39])
            # Des zéros écrits collés aux données : les trous bougent, le disque non.
            with disque.open("r+b") as f:
                f.seek(5 * MIO)
                f.write(bytes(12_288))
                f.seek(10 * MIO + 4096)
                f.write(bytes(3 * MIO))
            self.assertEqual(empreinte(disque), avant)
            with disque.open("r+b") as f:
                f.seek(20 * MIO + 9000)
                f.write(b"x")
            apres = empreinte(disque)
            self.assertEqual([n for n in apres if apres[n] != avant.get(n)], [20])


if __name__ == "__main__":
    unittest.main()
