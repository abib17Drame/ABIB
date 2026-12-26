# SPDX-License-Identifier: GPL-3.0-or-later
"""SEC-006, SEC-009 : l'entrée du Secours vient de la version saine et n'écrit nulle part."""
import importlib.machinery
import importlib.util
import unittest
from pathlib import Path

CHEMIN = Path(__file__).resolve().parents[2] / "image/racine/usr/libexec/abib-entree-secours"
chargeur = importlib.machinery.SourceFileLoader("secours", str(CHEMIN))
secours = importlib.util.module_from_spec(importlib.util.spec_from_loader("secours", chargeur))
chargeur.exec_module(secours)

ENTREE = """title ABIB 2026.12.1
version 2
options rd.luks.uuid=luks-1 rd.vconsole.keymap=fr root=UUID=r rootflags=subvol=racine rw ostree=/ostree/boot.1/default/abc/0 quiet
linux /ostree/default-abc/vmlinuz-7.1
initrd /ostree/default-abc/initramfs-7.1.img
"""


class Secours(unittest.TestCase):
    def test_la_version_en_cours_est_choisie(self):
        autre = secours.champs(ENTREE.replace("/abc/0", "/vieux/0"))
        ici = secours.champs(ENTREE)
        self.assertIs(secours.en_cours([autre, ici], "BOOT_IMAGE=x ostree=/ostree/boot.1/default/abc/0 quiet"), ici)

    def test_sec_009_rien_ne_s_ouvre_en_ecriture(self):
        ligne = next(l for l in secours.bloc(secours.champs(ENTREE), "u-1").splitlines() if l.startswith("  linux "))
        mots = ligne.split()
        self.assertNotIn("rw", mots)
        self.assertIn("ro", mots)
        self.assertIn("rootflags=subvol=racine,ro,rescue=nologreplay", mots)
        self.assertEqual([m for m in mots if m.startswith(("ostree=", "rootflags="))],
                         ["ostree=/ostree/abib-secours", "rootflags=subvol=racine,ro,rescue=nologreplay"])
        self.assertIn("rd.vconsole.keymap=fr", mots, "la phrase se tape avec le bon clavier")

    def test_ce_que_la_personne_a_ecrit_reste(self):
        neuf = secours.bloc(secours.champs(ENTREE), "u-1")
        une = secours.remplacer("set a=1\n", neuf)
        self.assertEqual(secours.remplacer(une + "set b=2\n", neuf), une + "set b=2\n")


if __name__ == "__main__":
    unittest.main()
