# SPDX-License-Identifier: GPL-3.0-or-later
"""SAI-007 : la méthode de saisie se pose sans perdre le profil de la personne."""
import os
import subprocess
import tempfile
import unittest
from pathlib import Path

SCRIPT = Path(__file__).resolve().parents[2] / "image/racine/usr/libexec/abib-saisie-complexe"
MIEN = "[Groups/0]\nName=Le mien\n"


class Saisie(unittest.TestCase):
    def poser(self, casse=""):
        """Rend le profil après le passage du script, et ce qu'il a mis de côté. `casse` : la commande qui échoue."""
        with tempfile.TemporaryDirectory() as d:
            d = Path(d)
            (d / "abib").mkdir()
            (d / "abib/saisie-complexe").write_text("japonais\n")
            (d / "fcitx5").mkdir()
            (d / "fcitx5/profile").write_text(MIEN)
            (d / "bin").mkdir()
            if casse:
                (d / "bin" / casse).write_text("#!/bin/sh\nexit 1\n")
                (d / "bin" / casse).chmod(0o755)
            texte = SCRIPT.read_text(encoding="utf-8").replace("exec /usr/bin/fcitx5", "exit 0")
            subprocess.run(["/usr/bin/bash", "-c", texte], check=True, stderr=subprocess.DEVNULL,
                           env={**os.environ, "XDG_CONFIG_HOME": str(d), "PATH": f"{d}/bin:/usr/bin:/bin"})
            cote = d / "fcitx5/profile.avant"
            return (d / "fcitx5/profile").read_text(), cote.read_text() if cote.exists() else None

    def test_sai_007_l_ancien_profil_se_garde(self):
        neuf, cote = self.poser()
        self.assertIn("Name=mozc", neuf)
        self.assertEqual(cote, MIEN)

    def test_une_copie_ou_une_ecriture_ratee_laisse_le_profil(self):
        for casse in ("cp", "sync", "mv"):
            self.assertEqual(self.poser(casse)[0], MIEN, casse)


if __name__ == "__main__":
    unittest.main()
