# SPDX-License-Identifier: GPL-3.0-or-later
"""Le nom de COSMIC ne se lit pas dans les applications (ADR-087, IMG-001)."""
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "image/etapes"))
import marque  # noqa: E402

TEXTES = """cosmic-terminal = Terminal COSMIC
menu-about = À propos de terminal COSMIC...
comment = Émulateur de terminal pour le bureau COSMIC
menu-about = About COSMIC Files...
app = COSMIC Settings
made-for-cosmic = Applis faites pour COSMIC
    .desc = Not all toolkits support auto-switching. Non-COSMIC apps may need to be restarted after a theme change.
enable-flathub-cosmic = Activez les dépôts Flathub et les Flatpak COSMIC pour voir les applets disponibles.
"""


class Marque(unittest.TestCase):
    def test_app_les_phrases_perdent_la_marque_et_le_programme_garde_sa_taille(self):
        # Un nom de réglage ou un chemin n'est pas une phrase : il reste, sinon le programme ne le retrouve plus.
        code = b"\x7fELF\x00COSMIC Dark\x00XDG_CURRENT_DESKTOP=COSMIC\x00com.system76.CosmicTheme.Dark\n\xff\x00"
        avant = code + b"fin." + TEXTES.encode() + code
        apres, faits = marque.nettoyer(avant)
        self.assertEqual((len(apres), faits), (len(avant), 8))
        self.assertTrue(apres.startswith(code) and apres.endswith(code))
        lus = [ligne.rstrip(" ") for ligne in apres[len(code) + 4:-len(code)].decode().splitlines()]
        self.assertEqual(lus, [
            "cosmic-terminal = Terminal", "menu-about = À propos du Terminal...", "comment = Émulateur de terminal",
            "menu-about = About Files...", "app = Settings", "made-for-cosmic = Applis du bureau",
            "    .desc = Not all toolkits support auto-switching. Other apps may need to be restarted after a theme change.",
            "enable-flathub-cosmic = Activez les dépôts Flathub et les Flatpak pour voir les applets disponibles."])

    def test_app_un_programme_dont_les_textes_ont_disparu_arrete_la_construction(self):
        with tempfile.TemporaryDirectory() as d:
            (Path(d) / "bin").mkdir()
            programme = Path(d) / "bin/cosmic-term"
            programme.write_bytes(b"\x7fELF" + TEXTES.encode())
            programme.chmod(0o755)
            marque.main(Path(d))
            self.assertEqual(programme.stat().st_mode & 0o777, 0o755)
            self.assertNotIn(b"Terminal COSMIC", programme.read_bytes())
            with self.assertRaises(SystemExit):
                marque.main(Path(d))


if __name__ == "__main__":
    unittest.main()
