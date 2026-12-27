# SPDX-License-Identifier: GPL-3.0-or-later
"""FIC-011 : le partage local est fermé d'origine. Rien n'écoute, et le pare-feu refuse ce qui entre."""
import pathlib
import re
import unittest

IMAGE = pathlib.Path(__file__).parents[2] / "image"


class Partage(unittest.TestCase):
    def test_fic_011_aucun_serveur_de_fichiers_dans_l_image(self):
        paquets = {l.strip() for l in (IMAGE / "paquets.txt").read_text(encoding="utf-8").splitlines() if l and l[0] != "#"}
        serveurs = {"samba", "nfs-utils", "bluez-obexd", "gnome-user-share", "rygel", "vsftpd", "openssh-server", "warpinator", "localsend"}
        self.assertEqual(paquets & serveurs, set())

    def test_fic_011_le_pare_feu_ne_laisse_entrer_aucun_partage(self):
        zones = IMAGE / "racine/usr/lib/firewalld/zones"
        self.assertIn('target="DROP"', (zones / "abib.xml").read_text(encoding="utf-8"))
        for zone in zones.glob("*.xml"):
            ouverts = set(re.findall(r'<service name="([^"]+)"', zone.read_text(encoding="utf-8")))
            self.assertEqual(ouverts & {"samba", "ssh", "nfs", "ftp", "obex"}, set(), zone.name)
            self.assertNotIn("<port ", zone.read_text(encoding="utf-8"), zone.name)


if __name__ == "__main__":
    unittest.main()
