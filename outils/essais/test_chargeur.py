# SPDX-License-Identifier: GPL-3.0-or-later
"""La garde du chargeur de démarrage : CHI-008, CHI-S5."""
import pathlib
import subprocess
import tempfile
import unittest

GARDE = pathlib.Path(__file__).parents[2] / "image/racine/usr/libexec/abib-chargeur-sur"
ANCIEN, NEUF = b"Microsoft Corporation UEFI CA 2011", b"Microsoft UEFI CA 2023"


class Chargeur(unittest.TestCase):
    def garde(self, micrologiciel, shim, secure=1):
        with tempfile.TemporaryDirectory() as t:
            t = pathlib.Path(t)
            (t / "efi/EFI/fedora").mkdir(parents=True)
            (t / "efi/EFI/fedora/shimx64.efi").write_bytes(b"\x00MZ\xff" + shim + b"\x00")
            if micrologiciel is not None:
                (t / "db-d719b2cb-3d3a-4596-a3bc-dad00e67656f").write_bytes(b"\x07\x00\x00\x00" + micrologiciel)
            (t / "SecureBoot-8be4df61-93ca-11d2-aa0d-00e098032b8c").write_bytes(bytes([6, 0, 0, 0, secure]))
            return subprocess.run([GARDE, t, t / "efi"], capture_output=True).returncode

    def test_chi_s5_un_shim_de_2023_attend_un_micrologiciel_qui_le_connait(self):
        self.assertEqual(self.garde(ANCIEN, NEUF), 1)
        self.assertEqual(self.garde(ANCIEN + NEUF, NEUF), 0)

    def test_un_shim_signe_deux_fois_passe_partout(self):
        self.assertEqual(self.garde(ANCIEN, ANCIEN + NEUF), 0)
        self.assertEqual(self.garde(NEUF, ANCIEN + NEUF), 0)

    def test_sans_uefi_ou_sans_secure_boot_rien_ne_bloque(self):
        self.assertEqual(self.garde(None, NEUF), 0)
        self.assertEqual(self.garde(ANCIEN, NEUF, secure=0), 0)

    def test_une_reponse_qui_manque_ne_permet_rien(self):
        with tempfile.TemporaryDirectory() as t:
            t = pathlib.Path(t)
            (t / "efi").mkdir()
            essai = lambda: subprocess.run([GARDE, t / "vars", t / "efi"], capture_output=True).returncode  # noqa: E731
            (t / "vars").mkdir()
            self.assertEqual(essai(), 1, "aucune variable ne se lit")
            secure = t / "vars/SecureBoot-8be4df61-93ca-11d2-aa0d-00e098032b8c"
            (t / "vars/db-d719b2cb-3d3a-4596-a3bc-dad00e67656f").write_bytes(b"\x07\x00\x00\x00" + NEUF)
            secure.write_bytes(bytes([6, 0, 0]))
            self.assertEqual(essai(), 1, "un état coupé court")
            secure.write_bytes(bytes([6, 0, 0, 0, 1]))
            self.assertEqual(essai(), 1, "aucun chargeur à comparer")
            self.assertEqual(subprocess.run([GARDE, t / "bios/vars", t / "efi"], capture_output=True).returncode, 0)


if __name__ == "__main__":
    unittest.main()
