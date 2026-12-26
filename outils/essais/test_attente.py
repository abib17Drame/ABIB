# SPDX-License-Identifier: GPL-3.0-or-later
"""MAJ-S1 : une mise à jour annoncée et jamais posée ne fait pas reculer."""
import importlib.machinery
import importlib.util
import unittest
from pathlib import Path

CHEMIN = Path(__file__).resolve().parents[2] / "image/racine/usr/libexec/abib-attente-perimee"
chargeur = importlib.machinery.SourceFileLoader("attente", str(CHEMIN))
attente = importlib.util.module_from_spec(importlib.util.spec_from_loader("attente", chargeur))
chargeur.exec_module(attente)


def etat(en_cours, telechargee=None, repli=False):
    cache = {"imageDigest": telechargee} if telechargee else None
    return {"status": {"booted": {"cachedUpdate": cache, "image": {"imageDigest": en_cours}}, "rollbackQueued": repli}}


class Attente(unittest.TestCase):
    def test_maj_s1_annoncee_puis_jamais_posee(self):
        # bootc garde l'empreinte de la version téléchargée à côté de la version en cours.
        self.assertTrue(attente.perimee("sha256:n", etat("sha256:a", telechargee="sha256:n")))

    def test_l_essai_normal_de_la_version_attendue_reste(self):
        self.assertFalse(attente.perimee("sha256:n", etat("sha256:n")))

    def test_un_vrai_repli_de_grub_reste_a_greenboot(self):
        self.assertFalse(attente.perimee("sha256:n", etat("sha256:a", telechargee="sha256:n", repli=True)))


if __name__ == "__main__":
    unittest.main()
