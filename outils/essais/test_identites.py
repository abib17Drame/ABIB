# SPDX-License-Identifier: GPL-3.0-or-later
"""STO-009 : le script des comptes, joué sur une racine jetable, avec et sans panne."""
import os
import pathlib
import shutil
import subprocess
import tempfile
import unittest

SCRIPT = pathlib.Path(__file__).resolve().parents[2] / "image/racine/usr/libexec/abib-identites"
FICHIERS = ("passwd", "shadow", "group", "gshadow", "subuid", "subgid")


class Identites(unittest.TestCase):
    def setUp(self):
        self.racine = pathlib.Path(tempfile.mkdtemp())
        self.addCleanup(shutil.rmtree, self.racine)
        self.etc, self.faux = self.racine / "etc", self.racine / "faux"
        for d in (self.etc, self.faux, self.racine / "var/lib"):
            d.mkdir(parents=True)
        for f in FICHIERS:
            (self.etc / f).write_text(f"{f} avec partant\n")
        for f in ("restorecon", "chcon", "sleep"):
            self.commande(f, "exit 0")
        texte = SCRIPT.read_text().replace("/etc", str(self.etc)).replace("/var/lib", str(self.racine / "var/lib"))
        self.script = self.racine / "script"
        self.script.write_text(texte)
        self.lancer("appliquer")
        shutil.copytree(self.etc, self.racine / "ancien")
        for f in FICHIERS:
            (self.etc / f).write_text(f"{f} sans\n")
        self.lancer("noter")

    def commande(self, nom, corps):
        (self.faux / nom).write_text(f"#!/bin/sh\n{corps}\n")
        (self.faux / nom).chmod(0o755)

    def lancer(self, ordre):
        env = os.environ | {"PATH": f"{self.faux}:{os.environ['PATH']}"}
        return subprocess.run(["bash", self.script, ordre], env=env, capture_output=True, check=False).returncode

    def revenir(self):
        shutil.rmtree(self.etc)
        shutil.copytree(self.racine / "ancien", self.etc)

    def comptes(self):
        return {(self.etc / f).read_text() for f in FICHIERS}

    def test_un_retour_garde_les_comptes_recents(self):
        self.revenir()
        self.assertEqual(self.lancer("appliquer"), 0)
        self.assertEqual(self.comptes(), {f"{f} sans\n" for f in FICHIERS})

    def test_une_reprise_en_panne_ne_fait_pas_des_anciens_comptes_la_reference(self):
        self.revenir()
        self.commande("cp", "exit 1")
        self.assertNotEqual(self.lancer("appliquer"), 0)
        (self.etc / "group").write_text("group changé\n")
        self.assertNotEqual(self.lancer("noter"), 0)
        (self.faux / "cp").unlink()
        self.assertEqual(self.lancer("noter"), 0)
        self.assertEqual(self.comptes(), {f"{f} sans\n" for f in FICHIERS})

    def test_un_numero_illisible_ne_touche_a_rien(self):
        courant = self.racine / "var/lib/abib/identites/courant"
        numero = courant / "numero"
        for casser in (lambda: numero.write_text("abîmé\n"), lambda: numero.unlink(), lambda: numero.mkdir()):
            self.revenir()
            casser()
            for ordre in ("appliquer", "noter"):
                self.assertNotEqual(self.lancer(ordre), 0)
            self.assertEqual({(courant / f).read_text() for f in FICHIERS}, {f"{f} sans\n" for f in FICHIERS})

    def test_un_numero_deja_pris_ne_s_ecrase_pas(self):
        reste = self.racine / "var/lib/abib/identites/3"
        reste.mkdir()
        (reste / "passwd").write_text("à garder\n")
        (self.etc / "group").write_text("group changé\n")
        self.commande("find", "exit 0")
        self.assertEqual(self.lancer("noter"), 0)
        self.assertEqual((reste / "passwd").read_text(), "à garder\n")
        self.assertEqual((reste.parent / "courant/group").read_text(), "group changé\n")


if __name__ == "__main__":
    unittest.main()
