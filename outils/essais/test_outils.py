# SPDX-License-Identifier: GPL-3.0-or-later
import hashlib
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import image  # noqa: E402
import regles  # noqa: E402
import rouge  # noqa: E402
import tracabilite  # noqa: E402

LICENCE = "// SPDX-License-Identifier: GPL-3.0-or-later\n"


def constats(chemin, texte):
    return [c[1] for c in regles.controler(Path(chemin), texte)]


class Regles(unittest.TestCase):
    def test_spdx(self):
        self.assertEqual(constats("a.rs", "fn main() {}\n"), ["LIC-001"])
        self.assertEqual(constats("a.rs", LICENCE), [])

    def test_rust(self):
        for code, regle in (
            ('let c = "#7D3CFF";', "JET-001"),
            ("let c = Color::from_rgb8(1, 2, 3);", "JET-001"),
            ('Command::new("ls")', "COD-005"),
            ("Command::new(&nom)", "COD-005"),
            ("#[allow(dead_code)]", "COD-003"),
            ("unsafe { f() }", "COD-004"),
        ):
            self.assertEqual(constats("composants/x/src/main.rs", LICENCE + code), [regle], code)
        for code in ('Command::new("/usr/bin/ls")', '#[allow(dead_code, reason = "ABI")]', "// unsafe et #7D3CFF", "#![forbid(unsafe_code)]"):
            self.assertEqual(constats("composants/x/src/main.rs", LICENCE + code), [], code)

    def test_domaine_pur(self):
        code = LICENCE + "use std::fs::File;"
        self.assertEqual(constats("composants/x/src/domaine/a.rs", code), ["COD-001"])
        self.assertEqual(constats("composants/x/src/adaptateurs/a.rs", code), [])
        self.assertEqual(constats("composants/x/src/domaine/a.rs", LICENCE + "#[cfg(test)]\nmod essais { use std::fs; }"), [])

    def ftl(self, valeur, commentaire="# Barre. Longueur maximale : 20.\n", langue="fr"):
        return constats(f"textes/{langue}/barre.ftl", f"# SPDX-License-Identifier: GPL-3.0-or-later\n\n{commentaire}cle = {valeur}\n")

    def test_fluent(self):
        for valeur, regle in (
            ("C'est fait !", "ECR-004"),
            ("Oups, le disque est plein", "ECR-004"),
            ("Valider", "ECR-002"),
            ("Le disque est plein ; libère de la place", "ECR-009"),
            ("Version : 3", "ECR-006"),
            ("Il reste 12 500 fichiers", "ECR-006"),
            (" ".join(["mot"] * 20), "ECR-003"),
        ):
            self.assertIn(regle, self.ftl(valeur), valeur)
        self.assertEqual(self.ftl("Version\u00a0: { $version }"), [])
        self.assertEqual(self.ftl("Version: { $version }", langue="en"), [])
        self.assertEqual(self.ftl("Installer la version", commentaire=""), ["ECR"])
        # Deux textes sous la même clé : l'un des deux disparaît.
        self.assertEqual(self.ftl("Un\n\n# Bouton. 20.\ncle = Deux"), ["ECR"])

    def test_script_long(self):
        self.assertEqual(constats("a.sh", "# SPDX-License-Identifier: X\n" * 51), ["COD"])


class Rouge(unittest.TestCase):
    def test_juger(self):
        echec = "running 1 test\n\nthread 'x' panicked at a.rs:3:5:\nassertion failed: faux\nnote: run\n"
        self.assertEqual(rouge.juger(101, echec), (True, "rouge, par : assertion failed: faux"))
        self.assertFalse(rouge.juger(101, "error[E0425]: cannot find\nerror: could not compile `x`")[0])
        self.assertFalse(rouge.juger(0, "running 0 tests\n")[0])
        self.assertFalse(rouge.juger(0, "running 1 test\ntest result: ok")[0])


class Tracabilite(unittest.TestCase):
    connus = {"MAJ-S1": ("maj.md", "Implémentée"), "MAJ-001": ("maj.md", "Implémentée"), "FIL-S1": ("fil.md", "Validée")}

    def test_verdict(self):
        juste = tracabilite.verdict(self.connus, {"MAJ-S1": ["a:1"]}, [("abc", "MAJ-001"), ("abc", "ADR-014")])
        self.assertEqual(juste, [])
        self.assertEqual(len(tracabilite.verdict(self.connus, {"MAJ-S9": ["a:1"]}, [("abc", "MAJ-404")])), 3)


class Verrou(unittest.TestCase):
    A, B = "a" * 64, "b" * 64

    def test_lecture(self):
        self.assertEqual(image.lire_verrou(f"# x\n{self.A}  vim-2:9.1-1.fc45.x86_64\n"), {"vim-2:9.1-1.fc45.x86_64": self.A})
        for mauvais in ("", "vim", f"{self.A}  vim-1.x86_64\n{self.B}  vim-1.x86_64\n", f"{self.A}  vim-latest\n"):
            with self.assertRaises(image.Echec):
                image.lire_verrou(mauvais)

    def test_ecarts(self):
        self.assertEqual(image.ecarts({"v": self.A}, {"v": self.A}), [])
        self.assertEqual(image.ecarts({"v": self.A, "w": self.A}, {"v": self.B, "x": self.A}),
                         ["absent : w", "non verrouillé : x", "empreinte différente : v"])

    def test_img_002_ce_qui_est_verifie_est_ce_qui_s_installe(self):
        with tempfile.TemporaryDirectory() as d:
            d = Path(d)
            (d / "sortie/rpms/systeme").mkdir(parents=True)
            (d / "systeme.txt").write_text(f"{hashlib.sha256(b'bon').hexdigest()}  v-1-1.x86_64\n")
            paquet, bis = d / "sortie/rpms/systeme/v.rpm", d / "sortie/rpms/systeme/w.rpm"

            def figer():
                faux = lambda lieu: image.ranger("".join(f"{f.name} v-1-1.x86_64\n" for f in image.paquets_de(lieu)), lieu)
                with mock.patch.multiple(image, RACINE=d, RPMS=d / "sortie/rpms", VERROUS=d, inventorier=faux), image.figes("systeme") as lieu:
                    return [f.name for f in Path(lieu).iterdir()]

            paquet.write_bytes(b"bon")
            self.assertEqual(figer(), ["v.rpm"])
            paquet.write_bytes(b"change apres le telechargement")
            self.assertRaisesRegex(image.Echec, "empreinte", figer)
            paquet.write_bytes(b"bon")
            bis.write_bytes(b"autre")
            self.assertRaisesRegex(image.Echec, "double", figer)
            bis.unlink()
            bis.symlink_to(paquet)
            self.assertRaisesRegex(image.Echec, "inattendus", figer)

    def test_version(self):
        for v in ("2026.13.1", "1.0", "2026.12.1; rm"):
            self.assertIsNone(image.VERSION.fullmatch(v))
        self.assertTrue(image.VERSION.fullmatch("2026.12.1"))


if __name__ == "__main__":
    unittest.main()
