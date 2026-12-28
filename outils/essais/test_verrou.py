# SPDX-License-Identifier: GPL-3.0-or-later
"""CPT-003 : l'écran de verrouillage relit le clavier et les couleurs, et un ordre de verrouiller trouve toujours quelqu'un."""
import contextlib
import os
import signal
import subprocess
import tempfile
import time
import unittest
from pathlib import Path

VERROU = Path(__file__).resolve().parents[2] / "image/racine/usr/libexec/abib-verrou"
# Un faux verrou : il dit son numéro en naissant, prévient logind quand il écoute, puis attend. Il peut naître cassé ou lent.
FAUX = """#!/usr/bin/bash
cd "$XDG_RUNTIME_DIR"
echo $$ >> nes
[ ! -e casse ] || exit 1
[ ! -e lent ] || sleep 1.5
echo "[\\"sleep\\",\\"COSMIC Greeter\\",\\"delay\\",1000,$$]" >> ecoutent
exec tail -f /dev/null
"""
SYSTEMCTL = """#!/usr/bin/bash
[ -e "$XDG_RUNTIME_DIR/actif" ]
"""


def attendre(vrai, delai=10):
    fin = time.monotonic() + delai
    while time.monotonic() < fin:
        if vrai():
            return True
        time.sleep(0.05)
    return False


class Verrou(unittest.TestCase):
    def setUp(self):
        dossier = tempfile.TemporaryDirectory()
        self.addCleanup(dossier.cleanup)
        self.d = Path(dossier.name)
        for nom, texte in (("systemctl", SYSTEMCTL), ("faux", FAUX), ("busctl", '#!/usr/bin/bash\ncat "$XDG_RUNTIME_DIR/ecoutent"\n'),
                           ("systemd-cat", '#!/usr/bin/bash\nshift 2\nexec "$@"\n')):
            (self.d / nom).write_text(texte)
            (self.d / nom).chmod(0o755)
        texte = VERROU.read_text().replace("/usr/bin/cosmic-greeter", str(self.d / "faux"))
        for lent, vite in (("sleep 5", "sleep 0.1"), ("sleep 1", "sleep 0.1")):
            self.assertIn(lent, texte)
            texte = texte.replace(lent, vite)
        (self.d / "verrou").write_text(texte)
        self.p = subprocess.Popen(["/usr/bin/bash", self.d / "verrou"], start_new_session=True,
                                  env={"PATH": f"{self.d}:/usr/bin:/bin", "XDG_RUNTIME_DIR": str(self.d)})
        self.addCleanup(self.finir)
        # Un réglage change avant que le bureau soit prêt : le signal ne tue pas le verrou.
        time.sleep(0.3)
        if self._testMethodName == "test_un_signal_trop_tot_ne_le_tue_pas":
            self.p.send_signal(signal.SIGUSR1)
        (self.d / "actif").touch()
        self.assertTrue(attendre(lambda: len(self.ecoutent()) == 1))
        time.sleep(0.2)

    def test_une_ouverture_lente_garde_son_verrou(self):
        with tempfile.TemporaryDirectory() as d:
            for nom in ("systemctl", "faux", "busctl", "systemd-cat"):
                (Path(d) / nom).write_text((self.d / nom).read_text())
                (Path(d) / nom).chmod(0o755)
            # Le temps de cent essais d'autrefois passe en une seconde.
            texte = (self.d / "verrou").read_text().replace("sleep 0.2", "sleep 0.001").replace(str(self.d), d)
            p = subprocess.Popen(["/usr/bin/bash", "-c", texte], start_new_session=True, env={"PATH": f"{d}:/usr/bin:/bin", "XDG_RUNTIME_DIR": d})
            time.sleep(3)
            self.assertIsNone(p.poll(), "il a cessé d'attendre")
            (Path(d) / "actif").touch()
            ne = attendre((Path(d) / "nes").exists)
            os.killpg(p.pid, signal.SIGKILL)
            p.wait()
            self.assertTrue(ne)

    def ecoutent(self):
        dit = self.d / "ecoutent"
        dits = dit.read_text() if dit.exists() else ""
        return [n for n in self.vivants() if f",{n}]" in dits]

    def finir(self):
        with contextlib.suppress(ProcessLookupError):
            os.killpg(self.p.pid, signal.SIGKILL)
        self.p.wait()

    def nes(self):
        nes = self.d / "nes"
        return [int(n) for n in nes.read_text().split()] if nes.exists() else []

    def vivants(self):
        return [n for n in self.nes() if Path(f"/proc/{n}").exists() and " Z " not in Path(f"/proc/{n}/stat").read_text()]

    def test_un_neuf_prend_la_place_et_il_y_en_a_toujours_un(self):
        ancien = self.nes()[0]
        self.p.send_signal(signal.SIGUSR1)
        jamais_seul = []
        self.assertTrue(attendre(lambda: jamais_seul.append(len(self.ecoutent())) or ancien not in self.vivants()))
        self.assertGreaterEqual(min(jamais_seul[:-1]), 1)
        self.assertEqual(self.vivants(), self.nes()[1:])
        time.sleep(0.5)
        self.assertEqual(len(self.nes()), 2)

    def test_ferme_rien_ne_part_avant_l_ouverture(self):
        marque = self.d / "cosmic-greeter-2.lock"
        marque.touch()
        self.p.send_signal(signal.SIGUSR1)
        time.sleep(1)
        self.assertEqual(self.vivants(), self.nes())
        self.assertEqual(len(self.nes()), 1)
        marque.unlink()
        self.assertTrue(attendre(lambda: len(self.nes()) == 2 and self.vivants() == self.nes()[1:]))

    def test_ferme_pendant_le_relais_personne_ne_part(self):
        self.p.send_signal(signal.SIGUSR1)
        self.assertTrue(attendre(lambda: len(self.ecoutent()) == 2))
        (self.d / "cosmic-greeter-2.lock").touch()
        time.sleep(1)
        self.assertEqual(len(self.vivants()), 2)

    def test_un_neuf_lent_est_attendu(self):
        (self.d / "lent").touch()
        ancien = self.nes()[0]
        self.p.send_signal(signal.SIGUSR1)
        vus = []
        self.assertTrue(attendre(lambda: vus.append(len(self.ecoutent())) or ancien not in self.vivants()))
        self.assertGreaterEqual(min(vus), 1)

    def test_un_neuf_casse_laisse_l_ancien(self):
        (self.d / "casse").touch()
        self.p.send_signal(signal.SIGUSR1)
        time.sleep(5)
        self.assertEqual(self.vivants(), self.nes()[:1])
        nombre = len(self.nes())
        self.assertGreater(nombre, 1)
        time.sleep(0.5)
        self.assertEqual(len(self.nes()), nombre)

    def test_un_signal_trop_tot_ne_le_tue_pas(self):
        self.assertIsNone(self.p.poll())
        self.assertTrue(attendre(lambda: len(self.nes()) == 2 and self.ecoutent() == self.nes()[1:]))

    def test_le_bureau_parti_il_s_arrete_meme_ferme(self):
        (self.d / "cosmic-greeter-2.lock").touch()
        self.p.send_signal(signal.SIGUSR1)
        time.sleep(0.3)
        (self.d / "actif").unlink()
        for n in self.vivants():
            os.kill(n, signal.SIGTERM)
        self.assertTrue(attendre(lambda: self.p.poll() is not None))

    def test_tue_il_revient(self):
        os.kill(self.nes()[0], signal.SIGKILL)
        self.assertTrue(attendre(lambda: len(self.nes()) == 2 and self.vivants() == self.nes()[1:]))
