# SPDX-License-Identifier: GPL-3.0-or-later
"""La clé USB n'installe qu'un système signé (PUB-001). Lancé avec skopeo quand la machine l'a."""
import hashlib
import json
import shutil
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

RACINE = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(RACINE / "outils"))
import registre  # noqa: E402


def image(dossier):
    """Une image vide, au format oci."""
    blobs = dossier / "blobs/sha256"
    blobs.mkdir(parents=True)

    def ranger(objet, genre):
        texte = json.dumps(objet).encode()
        nom = hashlib.sha256(texte).hexdigest()
        (blobs / nom).write_bytes(texte)
        return {"mediaType": f"application/vnd.oci.image.{genre}.v1+json", "digest": f"sha256:{nom}", "size": len(texte)}
    config = ranger({"architecture": "amd64", "os": "linux", "rootfs": {"type": "layers", "diff_ids": []}}, "config")
    manifeste = ranger({"schemaVersion": 2, "mediaType": "application/vnd.oci.image.manifest.v1+json", "config": config, "layers": []}, "manifest")
    (dossier / "index.json").write_text(json.dumps({"schemaVersion": 2, "manifests": [manifeste]}))
    (dossier / "oci-layout").write_text('{"imageLayoutVersion": "1.0.0"}')


class CleSignee(unittest.TestCase):
    def test_la_politique_vise_le_chemin_reel(self):
        lien = (RACINE / "image/cle/racine/usr/lib/tmpfiles.d/abib-cle.conf").read_text().split("L ")[1].split()
        source = (RACINE / "composants/abib-accueil/src/kickstart.rs").read_text().split('SOURCE: &str = "')[1].split('"')[0]
        self.assertEqual(source.replace(lien[0], lien[-1]), registre.CLE)
        gardien = (RACINE / "composants/abib-majd/src/gardien.rs").read_text()
        self.assertEqual(gardien.split('SUR_LA_CLE: &str = "')[1].split('"')[0], registre.CLE)
        self.assertEqual(registre.politique("x")["default"], [{"type": "reject"}])

    @unittest.skipUnless(shutil.which("skopeo"), "sans skopeo")
    def test_seule_notre_signature_passe(self):
        with tempfile.TemporaryDirectory() as d:
            d = Path(d).resolve()
            image(d / "oci")
            (d / "phrase").write_text("")
            # La copie suit la politique de la machine d'essai. Seule la lecture suit celle d'ABIB.
            verdicts = {}
            for nom in ("bonne", "etrangere", "nue"):
                signe = []
                if nom != "nue":
                    subprocess.run(["skopeo", "generate-sigstore-key", "--output-prefix", d / nom, "--passphrase-file", d / "phrase"], check=True, capture_output=True)
                    signe = ["--sign-by-sigstore-private-key", d / f"{nom}.private", "--sign-passphrase-file", d / "phrase", "--sign-identity", f"{registre.DEPOT}:stable"]
                subprocess.run(["skopeo", "copy", "-q", *signe, f"oci:{d}/oci", f"dir:{d}/cle-{nom}"], check=True, capture_output=True)
                regles = json.dumps(registre.politique(str(d / "bonne.pub"))).replace(registre.CLE, f"{d}/cle-{nom}")
                (d / "abib.json").write_text(regles)
                lu = subprocess.run(["skopeo", "--policy", d / "abib.json", "copy", "-q", f"dir:{d}/cle-{nom}", f"dir:{d}/lu-{nom}"], check=False, capture_output=True)
                verdicts[nom] = lu.returncode == 0
            self.assertEqual(verdicts, {"bonne": True, "etrangere": False, "nue": False})


if __name__ == "__main__":
    unittest.main()
