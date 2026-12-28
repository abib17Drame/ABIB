# SPDX-License-Identifier: GPL-3.0-or-later
"""CPT-003 : l'écran de verrouillage relit le clavier et les couleurs, et un ordre de verrouiller trouve toujours quelqu'un."""
import os
import signal
import subprocess
import tempfile
import time
import unittest
from pathlib import Path

VERROU = Path(__file__).resolve().parents[2] / "image/racine/usr/libexec/abib-verrou"
# Un faux verrou : il dit son numéro en naissant, puis attend.
FAUX = '#!/usr/bin/bash\necho $$ >> "$XDG_RUNTIME_DIR/nes"\nexec tail -f /dev/null\n'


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
        for nom, texte in (("systemctl", '#!/usr/bin/bash\n[ ! -e "$XDG_RUNTIME_DIR/fini" ]\n'), ("faux", FAUX),
                           ("systemd-cat", '#!/usr/bin/bash\nshift 2\nexec "$@"\n')):
            (self.d / nom).write_text(texte)
            (self.d / nom).chmod(0o755)
        texte = VERROU.read_text().replace("/usr/bin/cosmic-greeter", str(self.d / "faux"))
        for lent, vite in (("sleep 5", "sleep 0.1"), ("sleep 3", "sleep 0.5"), ("sleep 1", "sleep 0.1")):
            self.assertIn(lent, texte)
            texte = texte.replace(lent, vite)
        (self.d / "verrou").write_text(texte)
        self.p = subprocess.Popen(["/usr/bin/bash", self.d / "verrou"], start_new_session=True,
                                  env={"PATH": f"{self.d}:/usr/bin:/bin", "XDG_RUNTIME_DIR": str(self.d)})
        self.addCleanup(self.finir)
        self.assertTrue(attendre(lambda: len(self.nes()) == 1))
        time.sleep(0.2)

    def finir(self):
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
        self.assertTrue(attendre(lambda: jamais_seul.append(len(self.vivants())) or ancien not in self.vivants()))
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
        self.assertTrue(attendre(lambda: len(self.nes()) == 2))
        (self.d / "cosmic-greeter-2.lock").touch()
        time.sleep(1)
        self.assertEqual(len(self.vivants()), 2)

    def test_tue_il_revient(self):
        os.kill(self.nes()[0], signal.SIGKILL)
        self.assertTrue(attendre(lambda: len(self.nes()) == 2 and self.vivants() == self.nes()[1:]))
