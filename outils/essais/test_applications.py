# SPDX-License-Identifier: GPL-3.0-or-later
"""L'interface ne porte pas la marque COSMIC (licences-droit.md)."""
import sys
import tempfile
import unittest
from pathlib import Path

RACINE = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(RACINE / "image/etapes"))
import applications  # noqa: E402

AMONT = """[Desktop Entry]
Name=COSMIC Files
Name[fr]=Fichiers COSMIC
Name[de]=COSMIC Dateien
Exec=cosmic-files %U
Icon=com.system76.CosmicFiles
Comment=File manager for the COSMIC desktop
Actions=Neuf;

[Desktop Action Neuf]
Name=New window
Exec=cosmic-files
"""


class Applications(unittest.TestCase):
    def test_nom_icone_et_actions(self):
        with tempfile.TemporaryDirectory() as d:
            fichier = Path(d) / "com.system76.CosmicFiles.desktop"
            fichier.write_text(AMONT, encoding="utf-8")
            applications.main(Path(d))
            texte = fichier.read_text(encoding="utf-8")
        self.assertNotIn("COSMIC", texte)
        self.assertIn("Name[fr]=Fichiers\n", texte)
        self.assertIn("Exec=cosmic-files %U\n", texte)
        self.assertIn("[Desktop Action Neuf]\nName=New window\n", texte)
        self.assertEqual(texte.count("Icon="), 1)

    def test_une_application_oubliee_arrete_la_construction(self):
        with tempfile.TemporaryDirectory() as d:
            for texte in ("Name=COSMIC Player\nExec=x\n", "Name=Lecteur\nComment[fr]=Pour le bureau COSMIC\n",
                          "Name=Lecteur\n\n[Desktop Action Neuf]\nName=New COSMIC window\n"):
                (Path(d) / "x.desktop").write_text(f"[Desktop Entry]\n{texte}", encoding="utf-8")
                with self.assertRaises(SystemExit, msg=texte):
                    applications.main(Path(d))

    def test_aucune_phrase_d_abib_ne_porte_la_marque(self):
        for fichier in sorted((RACINE / "textes").rglob("*.ftl")):
            dites = [ligne for ligne in fichier.read_text(encoding="utf-8").splitlines() if not ligne.startswith("#")]
            self.assertNotIn("cosmic", "\n".join(dites).lower(), fichier.name)

    def test_chaque_icone_existe(self):
        dossier = RACINE / "image/racine/usr/share/icons/hicolor/scalable/apps"
        for *_, icone in applications.APPLICATIONS.values():
            if icone:
                self.assertTrue((dossier / f"{applications.ICONE}{icone}.svg").exists(), icone)


if __name__ == "__main__":
    unittest.main()
