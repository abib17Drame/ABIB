# SPDX-License-Identifier: GPL-3.0-or-later
"""Le bilan de l'épreuve `image` refuse ce qu'il ne faisait que noter (MEN-003)."""
import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import epreuve_image  # noqa: E402

AVAHI = 'udp UNCONN 0 0 0.0.0.0:5353 0.0.0.0:* users:(("avahi-daemon",pid=1790,fd=12))'
BON = {"secure boot": "SecureBoot enabled", "selinux": "Enforcing\n", "unités en échec": "", "écran de connexion": "active",
       "ports à l'écoute": AVAHI}


class Bilan(unittest.TestCase):
    def test_chaque_point_compte(self):
        epreuve_image.exiger_le_bilan(BON)
        for nom, faux in {"secure boot": "SecureBoot disabled", "selinux": "Permissive", "unités en échec": "x.service failed",
                          "écran de connexion": "failed", "ports à l'écoute": f"{AVAHI}\ntcp LISTEN 0 128 0.0.0.0:22"}.items():
            with self.assertRaisesRegex(epreuve_image.Echec, nom):
                epreuve_image.exiger_le_bilan({**BON, nom: faux})


if __name__ == "__main__":
    unittest.main()
