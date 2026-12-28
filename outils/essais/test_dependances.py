# SPDX-License-Identifier: GPL-3.0-or-later
"""PUB-009 et VUL-002 : une dépendance change de main, un paquet a une faille corrigée. On le dit."""
import json
import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import dependances  # noqa: E402
import vulnerabilites as v  # noqa: E402

AVIS = """<updates>
<update type="security"><id>FEDORA-1</id><severity>Important</severity><issued date="2026-12-01 01:02:03"/><pkglist><collection>
 <package name="curl" version="8.10" release="1.fc45" epoch="0"/><package name="absent" version="2" release="1.fc45" epoch="0"/>
</collection></pkglist></update>
<update type="security"><id>FEDORA-2</id><severity>Important</severity><issued date="2026-12-02 01:02:03"/><pkglist><collection>
 <package name="curl" version="8.10" release="3.fc45" epoch="0"/><package name="nm" version="1.2" release="1.fc45" epoch="0"/>
</collection></pkglist></update>
<update type="bugfix"><id>FEDORA-3</id><pkglist><collection><package name="zlib" version="9" release="1.fc45" epoch="0"/></collection></pkglist></update>
</updates>"""


class Dependances(unittest.TestCase):
    def test_pub_009_un_nouvel_editeur_arrete_la_construction(self):
        avant = {("a", "1.0"): ("alice", ""), ("b", "1.0"): ("bob", "")}
        voulus = {("a", "1.1"), ("b", "1.0"), ("c", "2.0")}
        self.assertEqual(len(list(dependances.constats(voulus, avant))), 3)
        qui = {("a", "1.1"): "mallory", ("c", "2.0"): "carole"}
        neuf = dependances.completer(voulus, avant, lambda n, x: qui[n, x])
        relu = dependances.lire(dependances.ecrire(neuf))
        self.assertEqual(relu, neuf)
        (constat,) = dependances.constats(voulus, relu)
        self.assertIn("a 1.1 vient de mallory, avant de alice", constat)
        # Monter encore la crate sans avoir relu garde la marque. L'ancien éditeur, lui, reste connu.
        encore = dependances.completer({("a", "1.2")}, relu, lambda *_: "mallory")
        self.assertEqual(encore, {("a", "1.2"): ("mallory", "alice")})
        self.assertEqual(dependances.completer({("a", "1.2")}, relu, lambda *_: "alice"), {("a", "1.2"): ("alice", "")})
        # Le même éditeur, ou une crate jamais vue : rien à relire.
        self.assertEqual(dependances.completer({("b", "1.1")}, avant, lambda *_: "bob"), {("b", "1.1"): ("bob", "")})

    def test_pub_009_le_verrou_des_editeurs_suit_les_deux_ateliers(self):
        verrou = dependances.lire(dependances.VERROU.read_text(encoding="utf-8"))
        # Les marques « à relire » attendent une personne : c'est le travail « dependances » qui les refuse, pas cet essai.
        self.assertEqual(verrou.keys(), dependances.paquets())


class Vulnerabilites(unittest.TestCase):
    def test_vul_002_l_ordre_des_versions_est_celui_de_rpm(self):
        for petit, grand in (("1.9", "1.10"), ("1.0~rc1", "1.0"), ("1.0", "1.0^git1"), ("1.0^git1", "1.0.1"), ("1.a", "1.1"),
                             ("2.0.a", "2.0.b"), ("1.0", "1.0.1"), ("1.0~rc1", "1.0~rc2")):
            self.assertEqual((v.comparer(petit, grand), v.comparer(grand, petit)), (-1, 1), (petit, grand))
        self.assertEqual(v.comparer("1.05", "1.5"), 0)

    def test_vul_002_seul_un_paquet_en_retard_est_signale(self):
        spdx = json.dumps({"packages": [
            {"name": "curl", "versionInfo": "8.9-7.fc45"}, {"name": "nm", "versionInfo": "1:1.1-1.fc45"}, {"name": "zlib", "versionInfo": "1-1.fc45"}]})
        self.assertEqual(v.failles(v.du_spdx(spdx), AVIS), {("Important", "curl"): (("0", "8.10", "3.fc45"), "FEDORA-2", "2026-12-02 01:02:03")})

    def test_vul_002_la_variante_en_retard_ne_se_cache_pas_derriere_l_autre(self):
        vieux, neuf = {"name": "curl", "versionInfo": "8.9-7.fc45"}, {"name": "curl", "versionInfo": "8.10-3.fc45"}
        for ordre in ([vieux, neuf], [neuf, vieux]):
            self.assertEqual(len(v.failles(v.du_spdx(json.dumps({"packages": ordre})), AVIS)), 1)

    def test_vul_002_le_vrai_verrou_se_lit(self):
        paquets = v.du_verrou((v.image.VERROUS / "systeme.txt").read_text(encoding="utf-8"))
        self.assertEqual(paquets["NetworkManager-openvpn"][0], "1")
        self.assertEqual(paquets["cosmic-files"][1], "1.12.0")


if __name__ == "__main__":
    unittest.main()
