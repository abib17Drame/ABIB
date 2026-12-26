# SPDX-License-Identifier: GPL-3.0-or-later
"""Machine virtuelle jetable : démarrer, commander, photographier, couper."""
import base64
import json
import os
import shutil
import socket
import subprocess
import time
from pathlib import Path

MARQUE = Path("/etc/abib-machine-jetable")
OVMF = Path("/usr/share/OVMF")


class Echec(Exception):
    pass


def exiger_jetable():
    """TST-006 : refuse de tourner ailleurs que sur une machine marquée par le banc."""
    if not MARQUE.is_file():
        raise Echec(f"refus : {MARQUE} est absent, cette machine n'est pas jetable")


class Machine:
    def __init__(self, disque, dossier, memoire=3072, ecrans=1):
        exiger_jetable()
        self.disque, self.dossier, self.memoire, self.ecrans = Path(disque), Path(dossier), memoire, ecrans
        self.dossier.mkdir(parents=True, exist_ok=True)
        self.variables = self.dossier / "variables.fd"
        if not self.variables.exists():
            shutil.copy(OVMF / "OVMF_VARS_4M.ms.fd", self.variables)
        self.processus = None

    def demarrer(self):
        for nom in ("commande", "qmp"):
            (self.dossier / nom).unlink(missing_ok=True)
        self.processus = subprocess.Popen([
            "qemu-system-x86_64", "-machine", "q35,smm=on,accel=kvm", "-cpu", "host", "-smp", "2", "-m", str(self.memoire),
            "-global", "driver=cfi.pflash01,property=secure,value=on",
            "-drive", f"if=pflash,format=raw,unit=0,readonly=on,file={OVMF / 'OVMF_CODE_4M.ms.fd'}",
            "-drive", f"if=pflash,format=raw,unit=1,file={self.variables}",
            "-drive", f"file={self.disque},format=raw,if=virtio,cache=none",
            "-netdev", "user,id=r", "-device", "virtio-net-pci,netdev=r", "-device", "virtio-rng-pci",
            "-device", f"virtio-vga,xres=1366,yres=768,max_outputs={self.ecrans}", "-display", "none", "-device", "virtio-serial",
            "-chardev", f"socket,id=c,path={self.dossier / 'commande'},server=on,wait=off",
            "-device", "virtserialport,chardev=c,name=abib.essai",
            "-serial", f"file:{self.dossier / 'console.txt'}", "-qmp", f"unix:{self.dossier / 'qmp'},server=on,wait=off"])

    def executer(self, script, delai=120):
        """Rend (code, sortie). Lève Echec si la machine ne répond pas à temps."""
        fin, numero = time.monotonic() + delai, os.urandom(6).hex()
        with socket.socket(socket.AF_UNIX) as s:
            s.settimeout(delai)
            s.connect(str(self.dossier / "commande"))
            s.sendall(f"{numero} ".encode() + base64.b64encode(script.encode()) + b"\n")
            recu = b""
            while True:
                # Une réponse à une demande abandonnée peut encore arriver : son numéro la trahit.
                *lignes, recu = recu.split(b"\n")
                for ligne in lignes:
                    mots = ligne.decode(errors="replace").split(" ")
                    if mots[0] == numero and len(mots) == 3:
                        return int(mots[1]), base64.b64decode(mots[2]).decode(errors="replace").strip()
                s.settimeout(max(fin - time.monotonic(), 0.01))
                try:
                    morceau = s.recv(65536)
                except TimeoutError as e:
                    raise Echec("pas de réponse") from e
                if not morceau:
                    raise Echec("liaison fermée")
                recu += morceau

    def attendre(self, delai=300):
        fin = time.monotonic() + delai
        while time.monotonic() < fin:
            if self.processus.poll() is not None:
                raise Echec(f"QEMU s'est arrêté : {self.processus.returncode}")
            try:
                if self.executer("true", 5)[0] == 0:
                    return
            except (Echec, OSError, ValueError):
                time.sleep(2)
        raise Echec(f"la machine n'a pas répondu en {delai} s")

    def qmp(self, commande, **arguments):
        with socket.socket(socket.AF_UNIX) as s:
            s.connect(str(self.dossier / "qmp"))
            f = s.makefile("rw")
            f.readline()
            for c, a in (("qmp_capabilities", {}), (commande, arguments)):
                f.write(json.dumps({"execute": c, "arguments": a}) + "\n")
                f.flush()
                while "event" in (reponse := json.loads(f.readline())):
                    pass
            if "error" in reponse:
                raise Echec(str(reponse["error"]))

    def touches(self, *noms):
        """Un accord : enfoncé dans l'ordre, relâché ensemble. Noms QKeyCode de QEMU."""
        self.qmp("send-key", keys=[{"type": "qcode", "data": n} for n in noms], **{"hold-time": 40})

    def taper(self, texte):
        for lettre in texte:
            self.touches(lettre)
            time.sleep(0.07)

    def photo(self, chemin):
        self.qmp("screendump", filename=str(Path(chemin).resolve()), format="png")

    def couper(self):
        """Coupure de courant : rien n'est vidé, rien n'est prévenu."""
        if self.processus and self.processus.poll() is None:
            self.processus.kill()
            self.processus.wait()
