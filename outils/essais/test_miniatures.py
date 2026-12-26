# SPDX-License-Identifier: GPL-3.0-or-later
"""MEN-002 : Fichiers n'a que des miniatures dessinées dans un bac."""
import importlib.util
import pathlib
import re
import shlex
import shutil
import subprocess
import sys
import tempfile
import unittest

IMAGE = pathlib.Path(__file__).parents[2] / "image"
FICHES = IMAGE / "racine/usr/share/thumbnailers"
RUST = IMAGE.parent / "composants/abib-reglages/src/miniatures.rs"

sys.path.insert(0, str(IMAGE / "etapes"))
_spec = importlib.util.spec_from_file_location("session", IMAGE / "etapes/session.py")
session = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(session)


def ordre(fiche):
    return shlex.split(re.search(r"(?m)^Exec=(.*)$", (FICHES / fiche).read_text(encoding="utf-8"))[1])


class Miniatures(unittest.TestCase):
    def test_men_002_les_fiches_sans_bac_partent(self):
        with tempfile.TemporaryDirectory() as d:
            d = pathlib.Path(d)
            (d / "librsvg.thumbnailer").touch()
            self.assertRaises(SystemExit, session.une_seule_porte, d)
            (d / "abib.thumbnailer").touch()
            (d / "autre.thumbnailer").touch()
            session.une_seule_porte(d)
            self.assertEqual([f.name for f in d.iterdir()], ["abib.thumbnailer"])

    def test_men_002_le_seuil_est_le_meme_des_deux_cotes(self):
        rust = int(re.search(r"LUI_MEME: u64 = ([\d_]+)", RUST.read_text(encoding="utf-8"))[1].replace("_", ""))
        reglage = session.ORIGINE["com.system76.CosmicFiles/v1/thumb_cfg"]
        self.assertEqual(int(re.search(r"max_size_mb: (\d+)", reglage)[1]) * 1_000_000, rust)

    @unittest.skipUnless(shutil.which("bwrap"), "sans bwrap")
    def test_men_s1_le_programme_piege_ne_voit_que_lui(self):
        with tempfile.TemporaryDirectory(dir="/var/tmp") as d:
            d = pathlib.Path(d)
            piege, secret, sortie = d / "piege.exe", d / "secret.txt", d / "sortie.png"
            piege.write_text("moi")
            secret.write_text("banque")
            sortie.touch()
            mots = ordre("abib-programmes.thumbnailer")
            outil = mots.index("--") + 1
            voir = f"cat {piege} > {sortie}; cat {secret} >> {sortie}; echo non > {piege}; ls /sys/class/net /home /run >> {sortie}; exit 0"
            # Le même bac, un autre programme : celui qu'une icône piégée ferait tourner.
            mots = [{"%i": str(piege), "%o": str(sortie), "%s": "512"}.get(m, m) for m in mots[:outil]]
            subprocess.run([*mots, "/usr/bin/bash", "-c", voir], check=True, stderr=subprocess.DEVNULL)
            self.assertEqual(sortie.read_text(), "moi")
            self.assertEqual(piege.read_text(), "moi")

    def test_men_002_chaque_fiche_passe_par_un_bac(self):
        self.assertEqual(ordre("abib.thumbnailer")[:2], ["/usr/libexec/abib-reglages", "miniature"])
        mots = ordre("abib-programmes.thumbnailer")
        self.assertIn("--unshare-all", mots)
        self.assertNotIn("--share-net", mots)
        self.assertEqual(sorted(f.name for f in FICHES.iterdir()), ["abib-programmes.thumbnailer", "abib.thumbnailer"])


if __name__ == "__main__":
    unittest.main()
