# SPDX-License-Identifier: GPL-3.0-or-later
"""ISO-001 : les applications d'origine se laissent mettre en pause, et rien d'autre avec elles."""
import pathlib
import subprocess
import tempfile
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

    def completer(self, echec="", catalogue="actif"):
        """Le vrai service, avec un faux Flatpak qui note ce qu'on lui demande."""
        with tempfile.TemporaryDirectory() as lieu:
            ici = pathlib.Path(lieu)
            (ici / "abib").mkdir()
            (ici / "run").mkdir()
            (ici / "liste").write_text("org.mozilla.firefox\n", encoding="utf-8")
            (ici / "abib/applications-origine").write_text("org.mozilla.firefox\n", encoding="utf-8")
            (ici / "abib/applications-a-completer").write_text("org.mozilla.firefox\norg.gnome.Papers\n", encoding="utf-8")
            # Coupé avant la fin, le dossier existe sans rien d'actif.
            (ici / f"flatpak-var/appstream/flathub/x86_64/{'active' if catalogue == 'actif' else '.active-coupe'}").mkdir(parents=True)
            faux = ici / "flatpak"
            faux.write_text(f"""#!/bin/bash
echo "$*" >> {ici}/appels
case "$*" in
  *--show-commit*Papers) exit 1 ;;
  *--show-commit*) echo abc123 ;;
  update*) exit {echec or 0} ;;
esac
""", encoding="utf-8")
            faux.chmod(0o755)
            texte = (IMAGE / "libexec/abib-applications-origine").read_text(encoding="utf-8")
            for vrai, copie in (("/usr/bin/flatpak", faux), ("/var/lib/abib", ici / "abib"), ("/var/lib/flatpak", ici / "flatpak-var"),
                                ("/run/abib-applications", ici / "run"), ("/usr/share/abib/applications-origine", ici / "liste")):
                texte = texte.replace(vrai, str(copie))
            code = subprocess.run(["bash", "-c", texte], check=False, capture_output=True, timeout=20).returncode
            reste = (ici / "abib/applications-a-completer").exists()
            return code, reste, [l for l in (ici / "appels").read_text(encoding="utf-8").splitlines() if l.startswith("update")]

    def test_app_s2_completer_firefox_ne_change_ni_sa_version_ni_ses_acces(self):
        """Une nouvelle version peut demander plus : elle passe par les Réglages, qui comparent (APP-003)."""
        code, reste, mises = self.completer()
        self.assertEqual((code, reste, len(mises)), (0, False, 1), "le lecteur PDF, retiré, ne revient pas")
        self.assertIn("--commit=abc123 org.mozilla.firefox", mises[0])

    def test_app_sans_sa_reduction_rien_ne_s_installe(self):
        with tempfile.TemporaryDirectory() as d:
            ici = pathlib.Path(d)
            (ici / "abib/acces").mkdir(parents=True)
            (ici / "abib/acces/org.mozilla.firefox").write_text("[Context]\n")
            (ici / "liste").write_text("org.mozilla.firefox\n")
            (ici / "flatpak").write_text(f'#!/bin/bash\necho "$*" >> {ici}/appels\n')
            (ici / "flatpak").chmod(0o755)
            texte = (IMAGE / "libexec/abib-applications-origine").read_text(encoding="utf-8")
            for vrai, copie in (("/usr/bin/flatpak", ici / "flatpak"), ("/var/lib/abib", ici / "etat"), ("/var/lib/flatpak", ici / "var"),
                                ("/run/abib-applications", ici), ("/usr/share/abib/", f"{ici}/abib/")):
                texte = texte.replace(vrai, str(copie))
            texte = texte.replace(f"{ici}/abib/applications-origine", f"{ici}/liste")
            faire = lambda: subprocess.run(["bash", "-c", texte], check=False, capture_output=True, timeout=20).returncode  # noqa: E731
            (ici / "var").write_text("pas un dossier")
            self.assertEqual((faire(), (ici / "appels").exists()), (1, False))
            (ici / "var").unlink()
            self.assertEqual(faire(), 0)
            self.assertIn("install", (ici / "appels").read_text())
            self.assertTrue((ici / "var/overrides/org.mozilla.firefox").is_symlink())

    def test_un_decodeur_manque_se_retente(self):
        self.assertEqual(self.completer(echec="1")[:2], (1, True))

    def test_app_le_catalogue_arrive_avant_la_premiere_ouverture_de_la_boutique(self):
        """Elle restait vide plusieurs minutes : elle téléchargeait le catalogue de trois dépôts avant de rien montrer."""
        self.assertIn("update --system --noninteractive --appstream flathub", self.completer(catalogue="coupe")[2][0], "un essai coupé se refait")
        self.assertFalse([m for m in self.completer()[2] if "--appstream" in m], "déjà là, il ne se redemande pas")
        self.assertEqual(self.completer(echec="1", catalogue="coupe")[0], 1, "raté, il se retente")
        self.assertIn(" flatpak-add-fedora-repos.service", (IMAGE.parents[1] / "etapes/finir.sh").read_text(encoding="utf-8"))

    def test_la_spec_demande_un_editeur_de_texte(self):
        self.assertIn("org.gnome.TextEditor", (IMAGE / "share/abib/applications-origine").read_text(encoding="utf-8"))


if __name__ == "__main__":
    unittest.main()
