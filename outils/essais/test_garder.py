# SPDX-License-Identifier: GPL-3.0-or-later
"""IMG-001, ISO-008 : un paquet ne remplace pas nos fichiers sans que cela se voie."""
import sys
import tempfile
import unittest
from pathlib import Path

RACINE = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(RACINE / "image/etapes"))
import garder  # noqa: E402


class Garder(unittest.TestCase):
    def test_nos_fichiers_reviennent_apres_les_paquets(self):
        with tempfile.TemporaryDirectory() as d:
            source, cible = Path(d) / "nous", Path(d) / "systeme"
            for dossier in (source / "usr", cible / "usr"):
                dossier.mkdir(parents=True)
            (source / "usr/portail").write_text("abib", encoding="utf-8")
            (source / "usr/intact").write_text("abib", encoding="utf-8")
            (source / "usr/lien").symlink_to("/dev/null")
            (cible / "usr/portail").write_text("cosmic", encoding="utf-8")
            (cible / "usr/intact").write_text("abib", encoding="utf-8")
            (cible / "usr/lien").write_text("paquet", encoding="utf-8")
            self.assertEqual(garder.remettre(source, cible), [str(cible / "usr/lien"), str(cible / "usr/portail")])
            self.assertEqual((cible / "usr/portail").read_text(encoding="utf-8"), "abib")
            self.assertTrue((cible / "usr/lien").is_symlink())
            self.assertEqual(garder.remettre(source, cible), [])

    def test_la_construction_les_remet_juste_apres_les_paquets(self):
        texte = (RACINE / "image/Containerfile").read_text(encoding="utf-8")
        self.assertRegex(texte, r"/run/identite/\*\.rpm \\\n && python3 /etapes/garder\.py /run/racine && ")
        self.assertIn(":/run/racine:ro", (RACINE / "outils/image.py").read_text(encoding="utf-8"))


if __name__ == "__main__":
    unittest.main()
