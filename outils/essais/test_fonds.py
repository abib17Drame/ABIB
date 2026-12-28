# SPDX-License-Identifier: GPL-3.0-or-later
"""GOU-020 : chaque ambiance que l'on peut choisir a ses quatre moments, en trois couches."""
import re
import unittest
from pathlib import Path

RACINE = Path(__file__).resolve().parents[2]


class Fonds(unittest.TestCase):
    def test_gou_020_les_vingt_huit_fonds_sont_livres(self):
        source = (RACINE / "bibliotheques/abib-jetons/src/matieres.rs").read_text(encoding="utf-8").split("enum Teinte")[0]
        ambiances = re.findall(r'Self::\w+ => "(\w+)"', source)
        self.assertEqual(len(ambiances), 7)
        dossier = RACINE / "image/racine/usr/share/backgrounds/abib"
        manque = [f"{a}-{m}{c}" for a in ambiances for m in ("aube", "jour", "soir", "nuit") for c in ("", "-decor", "-teinte")
                  if not (dossier / f"{a}-{m}{c}.jpg").exists()]
        self.assertEqual(manque, [])


if __name__ == "__main__":
    unittest.main()
