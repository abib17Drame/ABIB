# SPDX-License-Identifier: GPL-3.0-or-later
"""INS-S1, IMG-001 : les applications de la clé sont figées, et rien d'interdit n'y monte (ADR-080)."""
import sys
import tempfile
import unittest
from pathlib import Path

RACINE = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(RACINE / "outils"))
import applications_cle as cle  # noqa: E402

A, B = "a" * 64, "b" * 64
FIREFOX, PAPERS = "app/org.mozilla.firefox/x86_64/stable", "app/org.gnome.Papers/x86_64/stable"


class ApplicationsDeLaCle(unittest.TestCase):
    def test_les_deux_applications_sont_exigees(self):
        self.assertEqual(cle.lire(f"{A}  {FIREFOX}\n{B}  {PAPERS}\n"), {FIREFOX: A, PAPERS: B})
        with self.assertRaisesRegex(cle.Echec, "Papers"):
            cle.lire(f"{A}  {FIREFOX}\n")

    def test_les_langues_gardees_font_partie_de_la_version(self):
        """Flatpak ne prend que nos deux langues, et le dit dans le nom du dossier : « empreinte-en-fr »."""
        langues = "runtime/org.freedesktop.Platform.Locale/x86_64/25.08"
        verrou = cle.lire(f"{A}  {FIREFOX}\n{B}  {PAPERS}\n{A}-en-fr  {langues}\n")
        self.assertEqual(verrou[langues], f"{A}-en-fr")
        self.assertIn(f"active)\" = {A}-en-fr ]", cle.ordres(verrou))
        self.assertIn(f"--commit={A} {langues}", cle.ordres(verrou))

    def test_un_verrou_abime_est_refuse(self):
        for mauvais in (f"{A[:-1]}  {FIREFOX}", f"{A}  {FIREFOX}\n{B}  {FIREFOX}", f"{A}  {FIREFOX}; reboot"):
            with self.assertRaises(cle.Echec):
                cle.lire(f"{mauvais}\n{B}  {PAPERS}\n")

    def test_les_formats_sous_brevets_ne_montent_pas_sur_la_cle(self):
        for r in ("org.freedesktop.Platform.openh264/x86_64/2.5.1", "org.freedesktop.Platform.codecs-extra/x86_64/25.08-extra",
                  "org.freedesktop.Platform.GL.default/x86_64/25.08-extra", "org.freedesktop.Platform.ffmpeg-full/x86_64/24.08"):
            with self.assertRaisesRegex(cle.Echec, "distribuer"):
                cle.lire(f"{A}  {FIREFOX}\n{B}  {PAPERS}\n{A}  runtime/{r}\n")

    def test_les_versions_posees_se_lisent_sur_le_disque(self):
        with tempfile.TemporaryDirectory() as lieu:
            branche = Path(lieu, FIREFOX)
            (branche / A).mkdir(parents=True)
            (branche / "active").symlink_to(A)
            Path(lieu, "app/org.mozilla.firefox/current").symlink_to("x86_64/stable")
            self.assertEqual(cle.posees(Path(lieu)), {FIREFOX: A})

    def test_ce_que_porte_la_cle_fait_partie_des_applications_d_origine(self):
        origine = (RACINE / "image/racine/usr/share/abib/applications-origine").read_text(encoding="utf-8").splitlines()
        self.assertTrue(set(cle.demandees()) <= set(origine))

    def test_le_verrou_livre_se_lit(self):
        cle.lire(cle.VERROU.read_text(encoding="utf-8"))


if __name__ == "__main__":
    unittest.main()
