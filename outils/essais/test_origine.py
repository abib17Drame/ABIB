# SPDX-License-Identifier: GPL-3.0-or-later
"""ISO-001 : les applications d'origine se laissent mettre en pause, et rien d'autre avec elles."""
import pathlib
import unittest

IMAGE = pathlib.Path(__file__).parents[2] / "image/racine/usr"
UNITE = "abib-applications-origine.service"


class Origine(unittest.TestCase):
    def test_la_pause_ne_vise_que_ce_service(self):
        regle = (IMAGE / "share/polkit-1/rules.d/54-abib-applications.rules").read_text(encoding="utf-8")
        self.assertIn(f'action.lookup("unit") === "{UNITE}"', regle)
        self.assertIn('subject.isInGroup("wheel")', regle)
        self.assertIn('verbe === "start" || verbe === "stop"', regle)

    def test_un_disque_plein_ne_coute_pas_un_telechargement_toutes_les_cinq_minutes(self):
        unite = (IMAGE / "lib/systemd/system" / UNITE).read_text(encoding="utf-8")
        for ligne in ("RestartSteps=", "RestartMaxDelaySec=", "RuntimeDirectory=abib-applications"):
            self.assertIn(ligne, unite)

    def test_la_spec_demande_un_editeur_de_texte(self):
        self.assertIn("org.gnome.TextEditor", (IMAGE / "share/abib/applications-origine").read_text(encoding="utf-8"))


if __name__ == "__main__":
    unittest.main()
