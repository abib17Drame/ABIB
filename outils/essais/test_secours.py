# SPDX-License-Identifier: GPL-3.0-or-later
"""SEC-006, SEC-009 : l'entrée du Secours vient de la version saine et n'écrit nulle part."""
import contextlib
import importlib.machinery
import importlib.util
import tempfile
import unittest
from pathlib import Path
from unittest import mock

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

    def test_sec_006_une_coupure_ne_mele_jamais_deux_versions(self):
        with tempfile.TemporaryDirectory() as d:
            racine, perso = Path(d), Path(d, "custom.cfg")
            (racine / "ostree/deploy").mkdir(parents=True)
            entrees, versions = [], []
            for nom in ("un.0", "deux.0"):
                (racine / "ostree/deploy" / nom).mkdir()
                versions.append(racine / "ostree/deploy" / nom)
                entrees.append(secours.champs(ENTREE.replace("7.1", nom)))

            def accord():
                """Le noyau et le système que le menu ouvrirait maintenant."""
                mots = perso.read_text().split()
                noyau = mots[mots.index("linux") + 1].rpartition("vmlinuz-")[2]
                lien = next(m for m in mots if m.startswith("ostree=")).removeprefix("ostree=/")
                return noyau, (racine / lien).resolve().name

            secours.publier(versions[0], entrees[0], "u", perso, racine)
            self.assertEqual(accord(), ("un.0", "un.0"))
            # Le courant se coupe à chaque synchronisation, renommage ou effacement, l'un après l'autre.
            for geste in ("sync", "rename", "unlink"):
                for rang in range(3):
                    vrai, vus = getattr(secours.os, geste), []

                    def coupe(*a, **k):
                        vus.append(a)
                        if len(vus) > rang:
                            raise KeyboardInterrupt
                        return vrai(*a, **k)

                    with mock.patch.object(secours.os, geste, coupe), contextlib.suppress(KeyboardInterrupt):
                        secours.publier(versions[1], entrees[1], "u", perso, racine)
                    noyau, systeme = accord()
                    self.assertEqual(noyau, systeme, f"{geste} {rang}")
                    secours.publier(versions[0], entrees[0], "u", perso, racine)
            secours.publier(versions[1], entrees[1], "u", perso, racine)
            self.assertEqual(accord(), ("deux.0", "deux.0"))
            self.assertEqual(len(list((racine / "ostree").glob("abib-secours*"))), 1)

    def test_ce_que_la_personne_a_ecrit_reste(self):
        neuf = secours.bloc(secours.champs(ENTREE), "u-1")
        une = secours.remplacer("set a=1\n", neuf)
        self.assertEqual(secours.remplacer(une + "set b=2\n", neuf), une + "set b=2\n")


if __name__ == "__main__":
    unittest.main()
