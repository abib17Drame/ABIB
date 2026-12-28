# SPDX-License-Identifier: GPL-3.0-or-later
"""Chaque juge d'une épreuve devient rouge quand on casse ce qu'il garde (TST-008)."""
import errno
import os
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import epreuve_image  # noqa: E402
import epreuve_secours  # noqa: E402
import juges  # noqa: E402
from machine import Echec  # noqa: E402

UN, DEUX = "a" * 64, "b" * 64


class Fausse:
    """Une machine qui rend des réponses prévues, dans l'ordre."""
    def __init__(self, *reponses):
        self.reponses = list(reponses)

    def executer(self, *_):
        return self.reponses.pop(0)


def etat(empreinte):
    prete = f'{{"image": {{"imageDigest": "{empreinte}"}}}}' if empreinte else "null"
    return 0, f'{{"status": {{"staged": {prete}}}}}'


class Refus(unittest.TestCase):
    SIGNEE = "error: Fetching manifest: A signature was required, but no signature exists"

    def juger(self, *reponses):
        with mock.patch.object(epreuve_image, "etape"):
            epreuve_image.refus(Fausse(*reponses), "image non signée")

    def test_un_vrai_refus_passe(self):
        self.juger(etat(None), (1, self.SIGNEE), etat(None))

    def test_un_registre_eteint_n_est_pas_un_refus(self):
        with self.assertRaisesRegex(Echec, "autre raison"):
            self.juger(etat(None), (1, "error: pinging container registry: connection refused"), etat(None))

    def test_l_autre_cle_n_est_pas_l_absence_de_signature(self):
        self.assertTrue(juges.refuse("clé étrangère", 1, self.SIGNEE, None, None))

    def test_une_image_acceptee_ou_preparee_se_voit(self):
        with self.assertRaisesRegex(Echec, "acceptée"):
            self.juger(etat(None), (0, ""), etat(None))
        with self.assertRaisesRegex(Echec, "préparée"):
            self.juger(etat(None), (1, self.SIGNEE), etat("sha256:d"))


class Documents(unittest.TestCase):
    def test_un_document_et_sa_ligne_perdus_ensemble_se_voient(self):
        m, attendus = Fausse((0, f"{UN}  0"), (0, f"{DEUX}  1"), (0, f"{UN}  0")), {}
        epreuve_image.deposer(m, attendus, "0", 10)
        epreuve_image.deposer(m, attendus, "1", 10)
        self.assertEqual(epreuve_image.documents(m, attendus), ["manque 1"])

    def test_change_en_trop_ou_illisible(self):
        self.assertEqual(epreuve_image.documents(Fausse((0, f"{DEUX}  0\n{UN}  2")), {"0": UN}), ["en trop 2", "changé 0"])
        self.assertTrue(epreuve_image.documents(Fausse((1, "")), {"0": UN}))
        self.assertTrue(epreuve_image.documents(Fausse((0, "sha256sum: 0: Input/output error")), {"0": UN}))

    def test_un_document_non_ecrit_arrete(self):
        with self.assertRaises(Echec):
            epreuve_image.deposer(Fausse((1, "No space left")), {}, "0", 10)


class Empreinte(unittest.TestCase):
    def lire(self, disque, erreur):
        vrai = os.lseek

        def lseek(f, place, genre):
            if genre == os.SEEK_DATA:
                raise OSError(erreur, "essai")
            return vrai(f, place, genre)
        with mock.patch.object(epreuve_secours.os, "lseek", lseek):
            return epreuve_secours.empreinte(disque)

    def test_un_disque_qui_ne_dit_pas_ses_trous_se_lit_en_entier(self):
        mio = epreuve_secours.MIO
        with tempfile.TemporaryDirectory() as d:
            disque = Path(d) / "disque"
            disque.write_bytes(bytes(2 * mio) + b"abib" + bytes(mio))
            avant = self.lire(disque, errno.EINVAL)
            self.assertEqual(sorted(avant), [2])
            with disque.open("r+b") as f:
                f.seek(mio)
                f.write(b"x")
            self.assertEqual(sorted(self.lire(disque, errno.EINVAL)), [1, 2])

    def test_une_panne_de_lecture_arrete(self):
        with tempfile.NamedTemporaryFile() as f:
            f.write(b"abib")
            f.flush()
            with self.assertRaises(OSError):
                self.lire(f.name, errno.EIO)


class Secours(unittest.TestCase):
    def test_un_fichier_coupe_ou_absent_de_la_cle_se_voit(self):
        with tempfile.TemporaryDirectory() as d:
            for nom, texte in (("awa/Documents/a", "un"), ("moussa/Documents/b", "deux")):
                (Path(d) / nom).parent.mkdir(parents=True)
                (Path(d) / nom).write_text(texte)
            attendus = juges.dossier(d)
            self.assertEqual(juges.ecarts(attendus, juges.dossier(d)), [])
            (Path(d) / "awa/Documents/a").write_text("u")
            (Path(d) / "moussa/Documents/b").unlink()
            self.assertEqual(juges.ecarts(attendus, juges.dossier(d)), ["manque moussa/Documents/b", "changé awa/Documents/a"])

    def test_une_preparation_ratee_arrete(self):
        with self.assertRaises(Echec):
            epreuve_secours.peupler(Fausse((1, "setfacl: Operation not supported")))

    def test_sans_le_droit_attendu_la_preuve_ne_vaut_rien(self):
        for reponse in ((1, "user:moussa:r--"), (0, "# file: note 3.txt\nuser::rw-")):
            with self.assertRaises(Echec):
                epreuve_secours.preuve(Fausse(reponse))

    def test_un_fichier_absent_n_est_pas_un_acces_refuse(self):
        self.assertTrue(juges.acces_refuse(1, "cat: a-moi: Permission denied"))
        self.assertFalse(juges.acces_refuse(1, "cat: a-moi: No such file or directory"))
        self.assertFalse(juges.acces_refuse(0, "secret"))


class Ecran(unittest.TestCase):
    def test_la_fenetre_temoin_se_voit_meme_petite(self):
        fond = bytearray(bytes((20, 30, 40)) * 100_000)
        self.assertEqual(juges.part_temoin(bytes(fond)), 0)
        fond[30_000 * 3:32_000 * 3] = bytes((250, 2, 255)) * 2_000
        self.assertGreater(juges.part_temoin(bytes(fond)), 0)

    def test_cent_points_se_comptent_et_la_barre_est_a_part(self):
        avant = bytes(200 * 100 * 3)
        apres = bytearray(avant)
        apres[200 * 3 * 10:200 * 3 * 10 + 300] = b"\1" * 300
        self.assertEqual(juges.points_changes(avant, bytes(apres), 200, 0, 90), 100)
        self.assertEqual(juges.points_changes(avant, bytes(apres), 200, 50, 100), 0)


if __name__ == "__main__":
    unittest.main()
