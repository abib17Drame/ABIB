# SPDX-License-Identifier: GPL-3.0-or-later
"""INS-S5 : pendant un essai depuis la clé, aucun disque interne ne s'ouvre en écriture."""
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

CLE = Path(__file__).resolve().parents[2] / "image/cle"
REGLES = CLE / "racine/usr/lib/udev/rules.d/81-abib-cle.rules"
DEFAUT, SORTIE = "ENV{UDISKS_MOUNT_OPTIONS_DEFAULTS}=", 'GOTO="abib_cle_fin"'


class EssaiCle(unittest.TestCase):
    def setUp(self):
        self.lignes = [l for l in REGLES.read_text(encoding="utf-8").splitlines() if l and not l.startswith("#")]

    def test_toutes_les_options_ferment(self):
        options = [l.split(DEFAUT)[1].split('"')[1].split(",") for l in self.lignes if DEFAUT in l]
        self.assertGreaterEqual(len(options), 4)
        for o in options:
            self.assertIn("ro", o)
            self.assertNotIn("rw", o)

    def test_la_regle_generale_ne_depend_que_du_branchement(self):
        premiere = next(i for i, l in enumerate(self.lignes) if DEFAUT in l)
        self.assertTrue(self.lignes[premiere].startswith("ENV{UDISKS"), "sans condition")
        sorties = [l for l in self.lignes[:premiere] if SORTIE in l]
        self.assertEqual([l.split(",")[0] for l in sorties], [
            'ACTION=="remove"', 'SUBSYSTEM!="block"', 'ENV{ID_FS_USAGE}!="filesystem"', 'ENV{ID_BUS}=="usb"'])


class Collisions(unittest.TestCase):
    def test_le_banc_et_la_cle_ne_s_ecrasent_pas(self):
        """La clé se pose par-dessus le système du banc : un même chemin des deux côtés rend l'épreuve muette."""
        racine = Path(__file__).parents[2]
        vus = {}
        for d in ("essais/machine/racine", "image/cle/racine", "image/racine"):
            for f in (p for p in (racine / d).rglob("*") if p.is_file()):
                chemin = f.relative_to(racine / d)
                self.assertNotIn(chemin, vus, f"{d} et {vus.get(chemin)}")
                vus[chemin] = d


class PorteFermee(unittest.TestCase):
    """INS-007 : le bureau d'essai n'a ni droits d'administrateur, ni l'installation à portée."""

    def porte(self, ferme, demande=True, essayer=True, bureau=0, ouvert=0):
        """Lance la vraie porte, avec de faux écrans. Rend ce qui s'est ouvert, dans l'ordre."""
        texte = (CLE / "racine/usr/libexec/abib-porte-cle").read_text(encoding="utf-8")
        with tempfile.TemporaryDirectory() as d:
            d = Path(d)
            (d / "abib-essai").mkdir()
            (d / "session-d").mkdir()
            for nom, corps in (("systemd-cat", 'case "$*" in *essai-tombe) echo tombe ;; *) echo installateur ;; esac' + ('; touch "$XDG_RUNTIME_DIR/abib-essai"' if essayer else "")), ("session", f"echo bureau; exit {bureau}"),
                               ("rate", "echo sortie"), ("systemctl", f"echo {ouvert}"),
                               ("sleep", f"[ -e {d}/abib-essai/demande ] && {'touch' if demande else 'true'} {d}/abib-essai-ferme")):
                (d / nom).write_text(f"#!/usr/bin/bash\n{corps}\n", encoding="utf-8")
                (d / nom).chmod(0o755)
            if ferme:
                (d / "abib-essai-ferme").touch()
            texte = texte.replace("/run/", f"{d}/").replace("/usr/libexec/abib-session", str(d / "session")).replace("/usr/libexec/abib-essai-rate", str(d / "rate"))
            fini = subprocess.run(["bash", "-c", texte], env={"PATH": f"{d}:/usr/bin:/bin", "XDG_RUNTIME_DIR": str(d / "session-d")},
                                  capture_output=True, text=True, timeout=30)
            return fini.returncode, fini.stdout.split()

    def test_le_bureau_attend_la_fermeture(self):
        self.assertEqual(self.porte(ferme=False), (0, ["installateur", "bureau"]))
        self.assertEqual(self.porte(ferme=False, demande=False), (1, ["installateur"]), "pas fermée : pas de bureau")
        self.assertEqual(self.porte(ferme=False, essayer=False), (1, ["installateur"]), "une panne n'ouvre pas le bureau")
        self.assertEqual(self.porte(ferme=True), (0, ["bureau"]), "après un essai, seulement le bureau")

    def test_un_bureau_qui_ne_s_ouvre_pas_laisse_une_sortie(self):
        """L'installation est fermée jusqu'au redémarrage : relancer le même bureau en boucle enfermerait la personne."""
        self.assertEqual(self.porte(ferme=False, bureau=1), (0, ["installateur", "bureau", "installateur", "sortie"]))

    def test_un_essai_tombe_ne_se_dit_pas_jamais_ouvert(self):
        self.assertEqual(self.porte(ferme=False, bureau=1, ouvert=81234567), (0, ["installateur", "bureau", "tombe", "sortie"]))

    def test_l_essai_arrete_la_relecture_de_la_cle(self):
        """Elle ne sert qu'à installer, ce que l'essai ferme. Elle lirait 6 Go sur la clé d'où le bureau s'ouvre (INS-007)."""
        service = (CLE / "racine/usr/lib/systemd/system/abib-ferme-installation.service").read_text(encoding="utf-8")
        ordres = [l for l in service.splitlines() if l.startswith("ExecStart=")]
        rang = {mot: next((i for i, l in enumerate(ordres) if mot in l), None) for mot in ("stop abib-installation.socket", "abib-support.service", "touch")}
        self.assertIsNotNone(rang["abib-support.service"])
        self.assertLessEqual(rang["stop abib-installation.socket"], rang["abib-support.service"], "ce qui efface un disque se ferme d'abord")
        self.assertLess(rang["abib-support.service"], rang["touch"], "avant que le bureau parte")
        relecture = (CLE / "racine/usr/lib/systemd/system/abib-support.service").read_text(encoding="utf-8")
        self.assertIn("\nSuccessExitStatus=TERM\n", relecture, "arrêtée exprès, elle n'est pas en panne")

    def test_ni_administrateur_ni_travail_de_fond(self):
        texte = (CLE / "Containerfile").read_text(encoding="utf-8")
        compte = next(l for l in texte.splitlines() if "useradd" in l)
        self.assertNotIn("wheel", compte)
        masquees = " ".join(l for l in texte.splitlines() if " mask " in l)
        for unite in ("abib-applications-origine.service", "abib-catalogue.service", "abib-entretien.timer", "abib-applications.timer", "abib-versions.timer"):
            self.assertIn(unite, masquees)
        ferme = (CLE / "racine/usr/lib/systemd/system/abib-ferme-installation.service").read_text(encoding="utf-8")
        for prise in (CLE / "racine/usr/lib/systemd/system").glob("abib-*.socket*"):
            self.assertIn(prise.name.removesuffix(".d"), ferme)


class BarreALEcran(unittest.TestCase):
    def test_la_recherche_se_reconnait_a_sa_ligne(self):
        """L'ISO livrée n'a aucune commande : seul l'écran dit si le bureau s'est ouvert."""
        sys.path.insert(0, str(CLE.parents[1] / "outils"))
        import essai_cle
        ciel, ligne = b"\x40\x80\xc0" * (700 * 200), bytes((0xFF, 0xC8, 0)) * (700 * 60)
        self.assertEqual(essai_cle.soufre(700, 200, ciel), 0)
        self.assertGreater(essai_cle.soufre(700, 200, ciel[:700 * 140 * 3] + ligne), essai_cle.LIGNE)
        self.assertEqual(essai_cle.soufre(700, 200, ligne + ciel[:700 * 140 * 3]), 0, "le haut de l'écran ne compte pas")

    def test_le_jaune_du_fond_n_est_pas_la_recherche(self):
        """Vu dans l'épreuve 52146294956 : le demi-cercle comptait 17 297 points, la vraie Recherche passait inaperçue."""
        import essai_cle
        gris, jaune = b"\xb8\xc9\xd0", bytes((0xFF, 0xC8, 0))
        fond = gris * (1366 * 768 // 2) + (gris * 800 + jaune * 200 + gris * 366) * 384
        self.assertEqual(essai_cle.soufre(1366, 768, fond), 0)

    def test_qemu_remplit_chaque_rangee_jusqu_a_quatre_octets(self):
        """Vu dans l'épreuve 52152324215 : sur 1366 points, deux octets de plus par rangée décalaient deux couleurs sur trois."""
        import essai_cle
        with tempfile.TemporaryDirectory() as lieu:
            vue = Path(lieu, "vue.ppm")
            vue.write_bytes(b"P6\n1366 4\n255\n" + (bytes((0xFF, 0xC8, 0)) * 1366 + b"\0\0") * 4)
            # Sans assertEqual : montrer la différence de 16 000 octets prendrait une minute.
            self.assertTrue(essai_cle.lire_ppm(vue) == (1366, 4, bytes((0xFF, 0xC8, 0)) * 1366 * 4))
            vue.write_bytes(b"P6\n4 2\n255\n" + b"abc" * 8)
            self.assertEqual(essai_cle.lire_ppm(vue)[2], b"abc" * 8)

    def test_un_ecran_vide_n_est_pas_un_bureau(self):
        """Le compositeur peint ce gris avant que la Barre et le fond arrivent : une personne n'y voit rien (SES-003)."""
        import essai_cle
        self.assertFalse(essai_cle.clair(bytes((39, 41, 42)) * 20000))
        self.assertTrue(essai_cle.clair(bytes((184, 201, 208)) * 20000))


if __name__ == "__main__":
    unittest.main()
