# SPDX-License-Identifier: GPL-3.0-or-later
"""Le fond suit le thème et l'heure (ADR-062). cosmic-bg garde un réglage pour le clair et un pour le sombre."""
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

RACINE = Path(__file__).resolve().parents[2]
CIEL = RACINE / "image/racine/usr/libexec/abib-ciel"
PERSONNEL = '(output: "all", source: Path("/var/home/awa/Images/plage.jpg"))'


class Ciel(unittest.TestCase):
    def setUp(self):
        self.lieu = tempfile.TemporaryDirectory()
        self.addCleanup(self.lieu.cleanup)
        self.reglages = Path(self.lieu.name) / "config/cosmic"

    def fichier(self, suffixe):
        return self.reglages / f"com.system76.CosmicBackground{suffixe}/v1/all"

    def poser(self, suffixe, texte):
        self.fichier(suffixe).parent.mkdir(parents=True, exist_ok=True)
        self.fichier(suffixe).write_text(texte, encoding="utf-8")

    def a(self, heure):
        """Rend l'image du clair, puis celle du sombre, à cette heure."""
        faux = Path(self.lieu.name) / "date"
        faux.write_text(f"#!/bin/sh\necho {heure}\n", encoding="utf-8")
        faux.chmod(0o755)
        subprocess.run(["bash", CIEL], check=True, timeout=10,
                       env={"HOME": self.lieu.name, "XDG_CONFIG_HOME": f"{self.lieu.name}/config", "PATH": f"{self.lieu.name}:/usr/bin:/bin"})
        return tuple(self.fichier(s).read_text(encoding="utf-8").split('Path("')[1].split('"')[0].rsplit("/", 1)[-1] if self.fichier(s).exists() else None
                     for s in (".Light", ".Dark"))

    def test_gou_s1_les_deux_themes_ont_leur_ciel_des_le_compte_neuf(self):
        for heure, voulu in (("04", ("jour.jpg", "nuit.jpg")), ("08", ("aube.jpg", "nuit.jpg")), ("13", ("jour.jpg", "nuit.jpg")),
                             ("17", ("jour.jpg", "soir.jpg")), ("21", ("jour.jpg", "nuit.jpg"))):
            self.assertEqual(self.a(heure), voulu, heure)

    def test_un_fond_choisi_reste_dans_son_theme(self):
        self.poser(".Light", PERSONNEL)
        self.assertEqual(self.a("13"), ("plage.jpg", "nuit.jpg"))

    def test_un_fond_choisi_avant_la_separation_reste_aussi(self):
        """cosmic-bg recopie l'ancien réglage dans les deux nouveaux, sauf si nous les avons déjà écrits."""
        self.poser("", PERSONNEL)
        self.assertEqual(self.a("13"), (None, None))

    def test_l_image_livree_a_les_memes_ciels(self):
        sys.path.insert(0, str(RACINE / "image/etapes"))
        import session
        for suffixe, ciel in ((".Light", "jour"), (".Dark", "nuit")):
            self.assertIn(f"abib/{ciel}.jpg", session.ORIGINE[f"com.system76.CosmicBackground{suffixe}/v1/all"])
