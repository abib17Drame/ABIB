# SPDX-License-Identifier: GPL-3.0-or-later
"""JET-001, A11-004 : les applications de COSMIC portent les couleurs d'ABIB, et tout s'y lit."""
import re
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

RACINE = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(RACINE / "image/etapes"))
import session  # noqa: E402
import theme  # noqa: E402

FOND = """(
    base: "#1B1B1BFF",
    component: (
        base: "#2E2E2EFF",
        selected_text: "#63D0DFFF",
        on: "#FFFFFFFF",
        on_disabled: "#FFFFFFA6",
    ),
    on: "#C4C4C4FF",
)"""


class Theme(unittest.TestCase):
    def test_les_jetons_sont_ceux_de_la_spec(self):
        texte = (RACINE / "specs/03-design/jetons.md").read_text(encoding="utf-8")
        lus = {n: {"Light": j, "Dark": s} for n, j, s in re.findall(r"^\| `([\w-]+)` \| `(#\w{6})` \| `(#\w{6})` \| \w", texte, re.MULTILINE)}
        for mode, jetons in theme.JETONS.items():
            for nom, valeur in jetons.items():
                self.assertEqual(valeur, lus[nom][mode], nom)

    def test_un_gris_et_un_accent_deviennent_les_notres(self):
        neuf = theme.traduire(FOND, "background", "Dark")
        self.assertIn('base: "#15212AFF"', neuf)
        self.assertIn('selected_text: "#F5C400FF"', neuf)
        self.assertIn('on_disabled: "#E9EFF2A6"', neuf, "la transparence reste")
        self.assertEqual(theme.illisibles(neuf), [])
        self.assertEqual(len(theme.illisibles(neuf.replace("#E9EFF2FF", "#1B2D39FF"))), 1)

    def test_le_terminal_se_lit_dans_les_deux_modes(self):
        for mode in ("Light", "Dark"):
            texte = theme.terminal(mode)
            fond = re.search(r'background: "(#\w{6})"', texte)[1]
            self.assertIn("foreground", texte)
            vus = re.findall(r'(\w+): "(#\w{6})"', texte)
            for nom, couleur in vus:
                # Le noir d'une nuit sert de fond aux programmes, jamais de texte courant.
                if nom != "background" and not (mode == "Dark" and couleur == theme.JETONS["Dark"]["fond"]):
                    self.assertGreaterEqual(theme.contraste(couleur, fond), theme.CONTRASTE, f"{mode} {nom} {couleur}")

    def test_gou_s2_la_feuille_gtk_se_lit_le_jour_et_la_nuit(self):
        jour, nuit = theme.gtk().split("@media (prefers-color-scheme: dark)")
        for bloc in (jour, nuit):
            for nom in theme.GTK:
                fond, encre = (re.search(rf"--{nom}-{q}-color: (#\w{{6}});", bloc)[1] for q in ("bg", "fg"))
                self.assertGreaterEqual(theme.contraste(encre, fond), theme.CONTRASTE, nom)
        self.assertEqual(theme.gtk().count("{"), theme.gtk().count("}"))

    def test_gou_s1_aucun_theme_que_le_bac_a_sable_n_a_pas(self):
        with tempfile.TemporaryDirectory() as d:
            for nom in ("Adwaita", "adw-gtk3", "adw-gtk3-dark"):
                (Path(d) / nom / "gtk-3.0").mkdir(parents=True)
            session.theme_absent_du_bac(Path(d))
            self.assertEqual([p.name for p in Path(d).iterdir()], ["Adwaita"])
            self.assertRaises(SystemExit, session.theme_absent_du_bac, Path(d))

    def test_gou_s2_la_feuille_d_une_personne_n_est_pas_remplacee(self):
        script = RACINE / "image/racine/usr/libexec/abib-style"
        with tempfile.TemporaryDirectory() as d:
            modele, feuille = Path(d) / "modele.css", Path(d) / "gtk-4.0/gtk.css"

            def poser(texte):
                modele.write_text(texte, encoding="utf-8")
                subprocess.run(["bash", script, modele], check=True, timeout=10, env={"XDG_CONFIG_HOME": d, "HOME": d, "PATH": "/usr/bin:/bin"})
                return feuille.read_text(encoding="utf-8")
            self.assertEqual(poser(f"{theme.MARQUE}\nun"), f"{theme.MARQUE}\nun")
            self.assertEqual(poser(f"{theme.MARQUE}\ndeux"), f"{theme.MARQUE}\ndeux", "une version neuve remplace la nôtre")
            feuille.write_text("window { color: red }", encoding="utf-8")
            self.assertEqual(poser(f"{theme.MARQUE}\ntrois"), "window { color: red }")

    def test_gou_s6_les_applications_prennent_la_couleur_de_la_personne(self):
        """GOU-008 : les sept couleurs, avec les valeurs d'`abib-jetons`, et le retour à celle d'origine."""
        source = (RACINE / "bibliotheques/abib-jetons/src/matieres.rs").read_text(encoding="utf-8")
        couleurs = {nom.lower(): v.replace("_", "") for nom, v in re.findall(r"Self::(\w+) => Couleur::hexa\(0x([0-9A-F_]+)\)", source)}
        self.assertEqual(len(couleurs), 7)
        with tempfile.TemporaryDirectory() as d:
            modele, choix = Path(d) / "modele.css", Path(d) / "config/abib/couleur"
            modele.write_text(theme.gtk(), encoding="utf-8")
            choix.parent.mkdir(parents=True)
            for nom, hexa in [*couleurs.items(), ("soufre", "F5C400")]:
                choix.write_text(nom, encoding="utf-8")
                subprocess.run(["bash", RACINE / "image/racine/usr/libexec/abib-style", modele], check=True, timeout=10,
                               env={"PATH": "/usr/bin:/bin", "HOME": d, "XDG_CONFIG_HOME": f"{d}/config"})
                feuille = (Path(d) / "config/gtk-4.0/gtk.css").read_text(encoding="utf-8")
                self.assertIn(f"--accent-bg-color: #{hexa};", feuille, nom)

    def test_gou_s6_la_nuit_fichiers_et_les_fenetres_prennent_la_couleur(self):
        """Le contour des fenêtres restait jaune à côté d'une Barre rose."""
        source = (RACINE / "bibliotheques/abib-jetons/src/matieres.rs").read_text(encoding="utf-8")
        self.assertEqual({n: v.lstrip("#") for n, v in theme.TEINTES.items()},
                         {n.lower(): v.replace("_", "") for n, v in re.findall(r"Self::(\w+) => Couleur::hexa\(0x([0-9A-F_]+)\)", source)})
        with tempfile.TemporaryDirectory() as d:
            for mode in ("Light", "Dark"):
                (Path(d) / f"cosmic/com.system76.CosmicTheme.{mode}/v2").mkdir(parents=True)
                for nom in ("background", "accent"):
                    (Path(d) / f"cosmic/com.system76.CosmicTheme.{mode}/v2" / nom).write_text('(\n    base: "#63D0DFFF",\n    on: "#000000FF",\n)' if (mode, nom) == ("Dark", "accent") else '"#FFFFFFFF"', encoding="utf-8")
            theme.ecrire(Path(d) / "cosmic")
            ici = Path(d) / "config/cosmic/com.system76.CosmicTheme.Dark/v2"
            choix, modele = Path(d) / "config/abib/couleur", Path(d) / "modele.css"
            choix.parent.mkdir(parents=True)
            modele.write_text(theme.gtk(), encoding="utf-8")

            def choisir(nom):
                choix.write_text(nom, encoding="utf-8")
                subprocess.run(["bash", RACINE / "image/racine/usr/libexec/abib-style", modele, Path(d) / "abib/couleurs"], check=True,
                               timeout=10, env={"PATH": "/usr/bin:/bin", "HOME": d, "XDG_CONFIG_HOME": f"{d}/config"})
                return (ici / "accent").read_text(encoding="utf-8") if (ici / "accent").exists() else None

            self.assertIsNone(choisir("soufre"), "sans choix, rien ne s'écrit")
            self.assertIn(theme.TEINTES["rose"], choisir("rose"))
            retour = choisir("soufre")
            self.assertTrue(theme.TEINTES["soufre"] in retour and theme.TEINTES["rose"] not in retour)
            (ici / "accent").write_text("à moi", encoding="utf-8")
            self.assertEqual(choisir("vert"), "à moi")

    def test_gou_s2_la_feuille_generee_par_cosmic_laisse_la_place(self):
        with tempfile.TemporaryDirectory() as d:
            modele, dossier = Path(d) / "modele.css", Path(d) / "gtk-4.0"
            (dossier / "cosmic").mkdir(parents=True)
            modele.write_text(f"{theme.MARQUE}\nnous", encoding="utf-8")
            lien, perso = dossier / "gtk.css", Path(d) / "perso.css"
            perso.write_text("window { color: red }", encoding="utf-8")
            (dossier / "cosmic/light.css").write_text("de COSMIC", encoding="utf-8")
            for cible, attendu in ((dossier / "cosmic/light.css", f"{theme.MARQUE}\nnous"), (perso, "window { color: red }")):
                lien.unlink(missing_ok=True)
                lien.symlink_to(cible)
                subprocess.run(["bash", RACINE / "image/racine/usr/libexec/abib-style", modele], check=True, timeout=10,
                               env={"XDG_CONFIG_HOME": d, "HOME": d, "PATH": "/usr/bin:/bin"})
                self.assertEqual(lien.read_text(encoding="utf-8"), attendu)
            self.assertEqual((dossier / "cosmic/light.css").read_text(encoding="utf-8"), "de COSMIC", "on retire le lien, pas la feuille")

    def test_gou_s2_cosmic_n_ecrit_pas_sa_feuille_par_dessus(self):
        with tempfile.TemporaryDirectory() as d:
            for mode in ("Light", "Dark"):
                (Path(d) / f"com.system76.CosmicTheme.{mode}/v2").mkdir(parents=True)
                (Path(d) / f"com.system76.CosmicTheme.{mode}/v2/background").write_text('"#FFFFFFFF"', encoding="utf-8")
            theme.ecrire(Path(d))
            self.assertEqual((Path(d) / "com.system76.CosmicTk/v1/apply_theme_global").read_text(encoding="utf-8"), "false")

    def test_gou_s2_la_nuit_un_menu_s_ecrit_a_l_encre(self):
        """Le soufre dit « tu es ici ». Fichiers écrivait tout son en-tête avec."""
        with tempfile.TemporaryDirectory() as d:
            for mode in ("Light", "Dark"):
                (Path(d) / f"com.system76.CosmicTheme.{mode}/v2").mkdir(parents=True)
                (Path(d) / f"com.system76.CosmicTheme.{mode}/v2/background").write_text('"#FFFFFFFF"', encoding="utf-8")
            theme.ecrire(Path(d))
            for mode in ("Light", "Dark"):
                self.assertEqual((Path(d) / f"com.system76.CosmicTheme.{mode}/v2/accent_text").read_text(encoding="utf-8"),
                                 f'Some("{theme.JETONS[mode]["encre"]}FF")')
        self.assertIn(theme.JETONS["Dark"]["encre"], theme.traduire('    on: "#63D0DFFF",', "text_button", "Dark"))

    def test_deux_fichiers_lies_ne_se_traduisent_qu_une_fois(self):
        """La construction lie les fichiers identiques : écrire dans l'un changerait l'autre avant son tour."""
        with tempfile.TemporaryDirectory() as d:
            for mode in ("Light", "Dark"):
                dossier = Path(d) / f"com.system76.CosmicTheme.{mode}/v2"
                dossier.mkdir(parents=True)
                (dossier / "background").write_text(FOND if mode == "Dark" else '"#FFFFFFFF"', encoding="utf-8")
                (dossier / "secondary").hardlink_to(dossier / "background")
            theme.ecrire(Path(d))
            self.assertEqual((dossier / "secondary").read_text(encoding="utf-8"), theme.traduire(FOND, "secondary", "Dark"))

    def test_gou_s11_aucune_surface_ne_floute_ce_qui_est_derriere(self):
        """La surface de la Barre dépasse ce qu'elle peint : le verre dépoli de COSMIC brouillait la moitié de l'écran."""
        with tempfile.TemporaryDirectory() as d:
            for mode in ("Light", "Dark"):
                dossier = Path(d) / f"com.system76.CosmicTheme.{mode}/v2"
                dossier.mkdir(parents=True)
                (dossier / "background").write_text('"#FFFFFFFF"', encoding="utf-8")
                (dossier / "frosted_system_interface").write_text("true", encoding="utf-8")
            theme.ecrire(Path(d))
            for lu in Path(d).glob("com.system76.CosmicTheme.*/v2/frosted_*"):
                self.assertEqual(lu.read_text(encoding="utf-8"), "false", lu)
            self.assertEqual(len(list(Path(d).glob("com.system76.CosmicTheme.*/v2/frosted_*"))), 10)

    def test_une_forme_inconnue_arrete_la_construction(self):
        with tempfile.TemporaryDirectory() as d:
            for mode in ("Light", "Dark"):
                (Path(d) / f"com.system76.CosmicTheme.{mode}/v3").mkdir(parents=True)
            with self.assertRaises(SystemExit):
                theme.ecrire(Path(d))


if __name__ == "__main__":
    unittest.main()
