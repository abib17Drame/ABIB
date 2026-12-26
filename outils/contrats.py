#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Le contrat D-Bus et le code disent la même chose (CTR-003).

    contrats.py            compare contrats/ avec les services construits
    contrats.py ecrire     réécrit contrats/ depuis le code : un changement se voit dans le diff
"""
import os
import re
import signal
import subprocess
import sys
import tempfile
import time
from pathlib import Path

RACINE = Path(__file__).resolve().parent.parent
SERVICES = {"Echeance1": "abib-echeance", "Fil1": "abib-fil", "Maj1": "abib-majd", "Avis1": "abib-avis", "Sauvegarde1": "abib-fil sauvegarde", "Assistant1": "abib-assistant"}


def lire(nom, composant):
    """Lance le service dans un dossier jetable et sur un bus privé, puis demande son interface."""
    with tempfile.TemporaryDirectory() as lieu:
        os.mkdir(f"{lieu}/fil")
        milieu = {"PATH": "/usr/bin", "HOME": lieu, "ABIB_FIL": f"{lieu}/fil"}
        # Un service système parle ici au même bus jetable.
        lancer = f"DBUS_SYSTEM_BUS_ADDRESS=$DBUS_SESSION_BUS_ADDRESS exec {RACINE}/target/debug/{composant}"
        commande = ["/usr/bin/dbus-run-session", "--", "/bin/sh", "-c", lancer]
        service = subprocess.Popen(commande, env=milieu, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, start_new_session=True)
        try:
            adresse = None
            for _ in range(50):
                time.sleep(0.1)
                for enfant in Path(f"/proc/{service.pid}/task/{service.pid}/children").read_text().split():
                    try:
                        texte = Path(f"/proc/{enfant}/environ").read_bytes().decode()
                    except OSError:
                        continue
                    if m := re.search(r"DBUS_SESSION_BUS_ADDRESS=([^\0]+)", texte):
                        adresse = m[1]
                if adresse:
                    break
            demande = ["/usr/bin/busctl", f"--address={adresse}", "--xml-interface", "introspect", f"sn.abib.{nom}", f"/sn/abib/{nom}"]
            for _ in range(30):
                reponse = subprocess.run(demande, capture_output=True, text=True)
                if reponse.returncode == 0:
                    return reponse.stdout
                time.sleep(0.1)
            raise SystemExit(f"{composant} ne répond pas : {reponse.stderr}")
        finally:
            # Le bus n'emporte pas toujours le service : on arrête tout le groupe lancé ici.
            os.killpg(service.pid, signal.SIGTERM)
            service.wait(5)


def reduire(texte, nom):
    interface = re.search(rf'<interface name="sn\.abib\.{nom}">.*?</interface>', texte, re.S)[0]
    return re.sub(r"<!--.*?-->\s*", "", interface, flags=re.S)


def comparer(nom, brut, ecrire=False):
    """Vrai si l'interface du service en marche est celle du contrat."""
    texte = f"<!-- SPDX-License-Identifier: GPL-3.0-or-later -->\n<node>\n  {reduire(brut, nom)}\n</node>\n"
    chemin = RACINE / "contrats" / f"sn.abib.{nom}.xml"
    if ecrire:
        chemin.write_text(texte, encoding="utf-8")
    elif not chemin.exists() or chemin.read_text(encoding="utf-8") != texte:
        print(f"{chemin.relative_to(RACINE)} CTR-003 le code et le contrat diffèrent", file=sys.stderr)
        return False
    return True


def main():
    # Le Témoin demande le noyau et l'administrateur : epreuve_temoin.py compare le sien.
    ecarts = 0
    for nom, composant in SERVICES.items():
        ecarts += not comparer(nom, lire(nom, composant), sys.argv[1:] == ["ecrire"])
    print(f"{len(SERVICES)} contrat(s), {ecarts} écart(s)")
    return ecarts > 0


if __name__ == "__main__":
    sys.exit(main())
