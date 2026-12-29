# SPDX-License-Identifier: GPL-3.0-or-later
"""PER-003 et FAM-003 : la machine sait que l'écran est fermé à clé, puis rouvert. Vrai guet de dossier, faux logind."""
import os
import signal
import subprocess
import tempfile
import time
import unittest
from pathlib import Path

DIT = Path(__file__).resolve().parents[2] / "image/racine/usr/libexec/abib-verrou-dit"
# Il note chaque valeur reçue. Tant que « sourd » existe, il refuse.
BUSCTL = '#!/usr/bin/bash\n[ ! -e "$NOTES/sourd" ] || exit 1\necho "${@: -1}" >> "$NOTES/dits"\n'


class VerrouDit(unittest.TestCase):
    def setUp(self):
        dossier = tempfile.TemporaryDirectory()
        self.addCleanup(dossier.cleanup)
        self.session, self.notes = Path(dossier.name) / "session", Path(dossier.name) / "notes"
        self.session.mkdir()
        self.notes.mkdir()
        (self.notes / "busctl").write_text(BUSCTL)
        (self.notes / "busctl").chmod(0o755)

    def lancer(self):
        p = subprocess.Popen(["/usr/bin/bash", DIT], start_new_session=True, env={
            "PATH": f"{self.notes}:/usr/bin:/bin", "XDG_RUNTIME_DIR": str(self.session), "NOTES": str(self.notes)})
        self.addCleanup(p.wait)
        self.addCleanup(os.killpg, p.pid, signal.SIGKILL)

    def attendre(self, *voulus):
        fin, dits = time.monotonic() + 8, self.notes / "dits"
        while (lus := dits.read_text().split() if dits.exists() else []) != list(voulus) and time.monotonic() < fin:
            time.sleep(0.05)
        self.assertEqual(lus, list(voulus))

    def test_ferme_puis_ouvert_se_disent_une_fois_chacun(self):
        self.lancer()
        self.attendre("false")
        time.sleep(3.5)
        marque = self.session / "cosmic-greeter-3.lock"
        marque.touch()
        self.attendre("false", "true")
        (self.session / "autre").touch()
        marque.unlink()
        self.attendre("false", "true", "false")

    def test_ne_apres_le_verrou_ou_refuse_il_le_dit_quand_meme(self):
        (self.session / "cosmic-greeter-3.lock").touch()
        (self.notes / "sourd").touch()
        self.lancer()
        time.sleep(4.5)
        (self.notes / "sourd").unlink()
        self.attendre("true")


if __name__ == "__main__":
    unittest.main()
