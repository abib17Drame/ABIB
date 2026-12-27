# SPDX-License-Identifier: GPL-3.0-or-later
"""Les ordres donnés à Anaconda, lus par l'analyseur de Fedora lui-même (INS-009)."""
import configparser
import unittest
from pathlib import Path

try:
    from pykickstart.constants import CLEARPART_TYPE_NONE, KS_SCRIPT_PREINSTALL
    from pykickstart.parser import KickstartParser
    from pykickstart.version import makeVersion
except ImportError:
    KickstartParser = None

EXEMPLES = Path(__file__).resolve().parents[2] / "composants/abib-accueil/essais"


@unittest.skipUnless(KickstartParser, "pykickstart absent : pip install pykickstart==3.78")
class Kickstart(unittest.TestCase):
    def lire(self, nom):
        lecteur = KickstartParser(makeVersion())
        lecteur.readKickstart(str(EXEMPLES / f"{nom}.ks"))
        return lecteur.handler

    def test_la_phrase_arrive_entiere(self):
        for nom in ("entier", "a-cote", "reprise"):
            chiffree = [p for p in self.lire(nom).partition.partitions if p.encrypted]
            self.assertEqual([p.passphrase for p in chiffree], ['été "à\\ côté" %end'])
            self.assertEqual(chiffree[0].luks_version, "luks2")

    def test_la_machine_demarre_sur_un_ecran(self):
        for nom in ("entier", "a-cote", "reprise", "garder"):
            self.assertTrue(self.lire(nom).xconfig.startX, nom)

    def test_a_cote_garde_la_partition_de_demarrage(self):
        lu = self.lire("a-cote")
        esp = lu.partition.partitions[0]
        self.assertEqual((esp.onPart, esp.format), ("nvme0n1p1", False))
        self.assertEqual(lu.clearpart.type, CLEARPART_TYPE_NONE)

    def test_reprendre_ne_refait_que_les_deux_partitions_d_abib(self):
        lu = self.lire("reprise")
        self.assertEqual([(p.onPart, p.format, p.grow) for p in lu.partition.partitions],
                         [("nvme0n1p1", False, False), ("nvme0n1p4", True, False), ("nvme0n1p5", True, False)])
        self.assertEqual(lu.clearpart.type, CLEARPART_TYPE_NONE)

    def test_reinstaller_garde_home_et_l_esp(self):
        lu = self.lire("garder")
        self.assertEqual([(p.onPart, p.format) for p in lu.partition.partitions], [("nvme0n1p1", False), ("nvme0n1p2", True)])
        self.assertEqual({b.name: b.preexist for b in lu.btrfs.btrfsList if b.subvol}, {"racine": False, "var": False, "home": True})

    def test_reinstaller_donne_la_phrase_sans_l_ecrire(self):
        avant, = [s for s in self.lire("garder").scripts if s.interp == "/usr/bin/python3"]
        self.assertTrue(avant.errorOnFail)
        self.assertIn('ResolveDevice("/dev/nvme0n1p3")', avant.script)
        compile(avant.script, "pre", "exec")

    def test_anaconda_ne_conseille_jamais_de_reformater_les_documents(self):
        profil = configparser.ConfigParser()
        profil.read(Path(__file__).resolve().parents[2] / "image/cle/racine/etc/anaconda/profile.d/abib.conf")
        gardes = profil["Storage Constraints"]["reformat_blocklist"].split()
        for ligne in self.lire("garder").btrfs.btrfsList:
            if ligne.preexist:
                self.assertIn(ligne.mountpoint, gardes)

    def test_le_menu_d_un_voisin_n_est_jamais_pris_pour_le_notre(self):
        for nom in ("entier", "a-cote", "reprise", "garder"):
            avant, = [s for s in self.lire(nom).scripts if s.type == KS_SCRIPT_PREINSTALL]
            self.assertTrue(avant.errorOnFail)
            self.assertIn("sysroot.bootloader none", avant.script)

    def test_un_seul_disque(self):
        for nom in ("entier", "a-cote", "reprise", "garder"):
            self.assertEqual(self.lire(nom).ignoredisk.onlyuse, ["nvme0n1"])


if __name__ == "__main__":
    unittest.main()
