# SPDX-License-Identifier: GPL-3.0-or-later
"""Le contrôle de la batterie en veille n'éteint que pour la machine, et seulement quand elle est vide (ENE-004, ENE-010)."""
import os
import subprocess
import tempfile
import time
import unittest
from pathlib import Path

SCRIPT = Path(__file__).resolve().parents[2] / "image/racine/usr/lib/systemd/system-sleep/abib-batterie"
SOURIS = {"type": "Battery", "scope": "Device", "capacity": "1", "status": "Discharging"}


def pile(part, etat="Discharging", plein="50000000"):
    return {"type": "Battery", "capacity": str(part), "status": etat, "energy_full": plein}


class Batterie(unittest.TestCase):
    def reveil(self, piles, sorte="suspend", capot=None):
        """S'endort, puis se réveille à l'heure dite. Rend ce qui a été lancé, et l'attente choisie."""
        with tempfile.TemporaryDirectory() as d:
            d = Path(d)
            for nom, champs in piles.items():
                (d / "sys/class/power_supply" / nom).mkdir(parents=True)
                for champ, valeur in champs.items():
                    (d / "sys/class/power_supply" / nom / champ).write_text(f"{valeur}\n")
            (d / "sys/class/rtc/rtc0").mkdir(parents=True)
            (d / "run").mkdir()
            lid = d / "proc/acpi/button/lid/LID0"
            lid.mkdir(parents=True)
            if capot:
                (lid / "state").write_text(f"state:      {capot[0]}\n")
            for nom in ("systemctl", "systemd-run"):
                (d / nom).write_text(f"#!/bin/sh\necho {nom} \"$@\" >> {d}/lance\n")
                (d / nom).chmod(0o755)
            milieu = {**os.environ, "ABIB_ESSAI": str(d), "PATH": f"{d}:/usr/bin:/bin"}
            subprocess.run([SCRIPT, "pre", sorte], env=milieu, check=True)
            marque = d / "run/abib-reveil"
            quand, _, reste = marque.read_text().partition(" ") if marque.exists() else ("", "", "")
            dans = int(quand) - time.time() if quand else None
            if dans:
                marque.write_text(f"{int(time.time())} {reste}")
            if capot:
                (lid / "state").write_text(f"state:      {capot[1]}\n")
            subprocess.run([SCRIPT, "post", sorte], env=milieu, check=True)
            lance = d / "lance"
            return lance.read_text() if lance.exists() else "", dans and round(dans, -2)

    def test_la_pile_d_une_souris_n_eteint_rien(self):
        self.assertEqual(self.reveil({"a-souris": SOURIS}), ("", None))
        dit, dans = self.reveil({"a-souris": SOURIS, "BAT0": pile(80)})
        self.assertIn("suspend", dit)
        self.assertNotIn("poweroff", dit)
        self.assertEqual(dans, 14400)

    def test_vide_elle_s_eteint(self):
        self.assertIn("poweroff", self.reveil({"BAT0": pile(3)})[0])
        self.assertIn("poweroff", self.reveil({"BAT0": pile(3), "BAT1": pile(4)})[0])

    def test_un_capot_qui_s_ouvre_a_l_heure_dite_n_eteint_rien(self):
        self.assertEqual(self.reveil({"BAT0": pile(3)}, capot=("closed", "open"))[0], "")
        self.assertIn("poweroff", self.reveil({"BAT0": pile(3)}, capot=("closed", "closed"))[0])
        self.assertIn("poweroff", self.reveil({"BAT0": pile(3)}, capot=("open", "open"))[0])

    def test_une_seconde_batterie_pleine_compte(self):
        self.assertNotIn("poweroff", self.reveil({"BAT0": pile(0, "Not charging"), "BAT1": pile(90)})[0])

    def test_dans_le_doute_rien_ne_s_eteint(self):
        self.assertEqual(self.reveil({"BAT0": pile("")}), ("", None))
        self.assertEqual(self.reveil({"BAT0": pile(3)}, "hibernate"), ("", None))
        self.assertEqual(self.reveil({"BAT0": pile(3, "Charging")}), ("", None))


if __name__ == "__main__":
    unittest.main()
