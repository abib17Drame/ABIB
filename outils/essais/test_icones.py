# SPDX-License-Identifier: GPL-3.0-or-later
"""Nos icônes remplacent celles de COSMIC sous leurs noms (ICO-005)."""
import sys
import tempfile
import unittest
from pathlib import Path

RACINE = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(RACINE / "image/etapes"))
import icones  # noqa: E402


class Icones(unittest.TestCase):
    def test_chaque_nom_mene_a_un_dessin(self):
        with tempfile.TemporaryDirectory() as d:
            icones.ecrire(Path(d), RACINE / "design/icones")
            icones.ecrire(Path(d), RACINE / "design/icones")
            faits = {f.name for f in (Path(d) / "scalable/actions").iterdir() if f.read_text(encoding="utf-8").startswith("<svg")}
        noms = " ".join(icones.NOMS.values()).split() + list(icones.MIROIRS.values())
        self.assertEqual(len(noms), len(set(noms)), "un nom désigne deux dessins")
        self.assertEqual(faits, {f"{n}-symbolic.svg" for n in noms})


if __name__ == "__main__":
    unittest.main()
