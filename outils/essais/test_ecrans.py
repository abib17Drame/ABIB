# SPDX-License-Identifier: GPL-3.0-or-later
"""AFF-009 : chaque prise vidéo est interrogée, et rien d'autre n'est touché."""
import pathlib
import subprocess
import tempfile
import unittest

IMAGE = pathlib.Path(__file__).parents[2] / "image/racine/usr"


class Ecrans(unittest.TestCase):
    def test_aff_009_chaque_prise_est_interrogee(self):
        with tempfile.TemporaryDirectory() as t:
            t = pathlib.Path(t)
            for prise in ("card0-eDP-1", "card0-HDMI-A-1", "card0"):
                (t / prise).mkdir()
                (t / prise / "status").write_text("disconnected\n")
            subprocess.run([IMAGE / "libexec/abib-detecter-ecrans", t], check=True)
            self.assertEqual((t / "card0-eDP-1/status").read_text(), "detect\n")
            self.assertEqual((t / "card0-HDMI-A-1/status").read_text(), "detect\n")
            self.assertEqual((t / "card0/status").read_text(), "disconnected\n")

    def test_la_personne_ne_peut_lancer_que_cette_unite(self):
        regle = (IMAGE / "share/polkit-1/rules.d/52-abib-ecrans.rules").read_text()
        self.assertTrue((IMAGE / "lib/systemd/system/abib-detecter-ecrans.service").is_file())
        self.assertIn('action.lookup("unit") === "abib-detecter-ecrans.service"', regle)
        self.assertIn('action.lookup("verb") === "start"', regle)


if __name__ == "__main__":
    unittest.main()
