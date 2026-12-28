# SPDX-License-Identifier: GPL-3.0-or-later
"""La construction lie les fichiers identiques entre eux. Écrire dans l'un ne doit jamais changer l'autre (GOU-001)."""
import re
import sys
import tempfile
import unittest
from pathlib import Path

ETAPES = Path(__file__).resolve().parents[2] / "image/etapes"
sys.path.insert(0, str(ETAPES))
import ranger  # noqa: E402
import session  # noqa: E402


class Ecrire(unittest.TestCase):
    def test_gou_s1_le_clair_par_defaut_ne_change_pas_le_theme_sombre(self):
        """Le Terminal restait blanc la nuit : le thème sombre se disait clair."""
        with tempfile.TemporaryDirectory() as d:
            sombre = Path(d) / "com.system76.CosmicTheme.Dark/v2/is_dark"
            mode = Path(d) / "com.system76.CosmicTheme.Mode/v1/is_dark"
            for dossier in (sombre.parent, mode.parent):
                dossier.mkdir(parents=True)
            sombre.write_text("true", encoding="utf-8")
            mode.hardlink_to(sombre)
            session.origines(Path(d))
            self.assertEqual((mode.read_text(encoding="utf-8"), sombre.read_text(encoding="utf-8")), ("false", "true"))

    def test_les_droits_du_fichier_restent(self):
        with tempfile.TemporaryDirectory() as d:
            fichier = Path(d) / "ordre"
            fichier.write_text("avant", encoding="utf-8")
            fichier.chmod(0o755)
            ranger.poser(fichier, "après")
            self.assertEqual((fichier.read_text(encoding="utf-8"), fichier.stat().st_mode & 0o777), ("après", 0o755))

    def test_aucune_etape_n_ecrit_dans_un_fichier_existant(self):
        for etape in ETAPES.glob("*.py"):
            directes = re.findall(r".*(?:\.write_text\(|copyfile\().*", etape.read_text(encoding="utf-8"))
            self.assertEqual(directes if etape.name != "ranger.py" else [], [], etape.name)


if __name__ == "__main__":
    unittest.main()
