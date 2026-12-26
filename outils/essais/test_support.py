# SPDX-License-Identifier: GPL-3.0-or-later
"""INS-S6 : un seul octet modifié sur la clé, et rien ne s'installe."""
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

RACINE = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(RACINE / "outils"))
import iso  # noqa: E402

RELIRE = RACINE / "image/cle/racine/usr/libexec/abib-support"


class Support(unittest.TestCase):
    def relire(self, cle):
        """Rend les marques posées."""
        with tempfile.TemporaryDirectory() as marques:
            subprocess.run([RELIRE, cle, marques], check=False, capture_output=True)
            return sorted(p.name for p in Path(marques).iterdir())

    def test_un_octet_modifie_arrete_tout(self):
        with tempfile.TemporaryDirectory() as d:
            cle = Path(d)
            (cle / "abib").mkdir()
            couche = cle / "abib/couche"
            couche.write_bytes(bytes(100_000))
            iso.empreintes(cle)
            self.assertEqual(self.relire(cle), ["abib-support-sain"])
            abime = bytearray(100_000)
            abime[70_000] = 1
            couche.write_bytes(abime)
            self.assertEqual(self.relire(cle), ["abib-support-abime"])
            couche.unlink()
            self.assertEqual(self.relire(cle), ["abib-support-abime"], "un fichier manquant")
            (cle / "abib.sha256").unlink()
            self.assertEqual(self.relire(cle), ["abib-support-abime"], "sans la liste")


if __name__ == "__main__":
    unittest.main()
