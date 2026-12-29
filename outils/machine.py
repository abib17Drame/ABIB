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


# La touche à enfoncer pour obtenir ce signe sur un clavier AZERTY. QEMU nomme les touches par leur place en QWERTY.
AZERTY = {"a": "q", "q": "a", "z": "w", "w": "z", "m": "semicolon", " ": "spc", "-": "6"}


class Echec(Exception):
    pass


def exiger_jetable():
    """TST-006 : refuse de tourner ailleurs que sur une machine marquée par le banc."""
    if not MARQUE.is_file():
        raise Echec(f"refus : {MARQUE} est absent, cette machine n'est pas jetable")


class Machine:
    def __init__(self, disque, dossier, memoire=3072, ecrans=1, cle=None, usb=None, reseau=True, debit=None, pointeur=False, forme="raw", plus=()):
        exiger_jetable()
        self.disque, self.dossier, self.memoire, self.ecrans = Path(disque), Path(dossier), memoire, ecrans
        # Une clé USB à brancher au démarrage. La remettre à None la retire.
        self.cle = cle
        self.reseau = reseau
        # La forme du disque, et ce qu'une épreuve ajoute à la machine.
        self.forme, self.plus = forme, plus
        # Une tablette : le pointeur va droit au point demandé.
        self.pointeur = pointeur
        # Octets lus par seconde sur la clé. Sans limite, la mémoire du banc répond à sa place, bien plus vite qu'une vraie clé.
        self.debit = debit
        # Un disque externe où l'on peut écrire.
        self.usb = usb
        self.dossier.mkdir(parents=True, exist_ok=True)
        self.variables = self.dossier / "variables.fd"
        if not self.variables.exists():
            shutil.copy(OVMF / "OVMF_VARS_4M.ms.fd", self.variables)
        self.processus = None
        self.liaison, self.recu = None, b""

    def demarrer(self):
        for nom in ("commande", "qmp"):
            (self.dossier / nom).unlink(missing_ok=True)
        cle = ["-drive", f"if=none,id=cle,file={self.cle},format=raw,readonly=on"
               + (f",throttling.bps-read={self.debit}" if self.debit else ""), "-device", "qemu-xhci",
               "-device", "usb-storage,drive=cle,removable=on,bootindex=0"] if self.cle else []
        if self.usb:
            cle += [*([] if self.cle else ["-device", "qemu-xhci"]), "-drive", f"if=none,id=usb,file={self.usb},format=raw",
                    "-device", "usb-storage,drive=usb,removable=on"]
        self.processus = subprocess.Popen([
            "qemu-system-x86_64", "-machine", "q35,smm=on,accel=kvm", "-cpu", "host", "-smp", "2", "-m", str(self.memoire),
            "-global", "driver=cfi.pflash01,property=secure,value=on",
            "-drive", f"if=pflash,format=raw,unit=0,readonly=on,file={OVMF / 'OVMF_CODE_4M.ms.fd'}",
            "-drive", f"if=pflash,format=raw,unit=1,file={self.variables}",
            "-drive", f"file={self.disque},format={self.forme},if=virtio,cache=none",
            *(["-netdev", "user,id=r", "-device", "virtio-net-pci,netdev=r"] if self.reseau else ["-nic", "none"]), "-device", "virtio-rng-pci",
            "-device", f"virtio-vga,id=ecran,xres=1366,yres=768,max_outputs={self.ecrans}", *(["-device", "virtio-tablet-pci"] if self.pointeur else []), "-display", "none", "-device", "virtio-serial",
            "-chardev", f"socket,id=c,path={self.dossier / 'commande'},server=on,wait=off",
            "-device", "virtserialport,chardev=c,name=abib.essai",
            "-serial", f"file:{self.dossier / 'console.txt'}", "-qmp", f"unix:{self.dossier / 'qmp'},server=on,wait=off", *cle, *self.plus])
        # QEMU crée ses prises après son départ : une touche envoyée avant n'a nulle part où aller.
        for _ in range(100):
            if (self.dossier / "qmp").exists():
                return
            time.sleep(0.1)
        raise Echec("QEMU n'a pas ouvert sa prise de commande")

    def executer(self, script, delai=120):
        """Rend (code, sortie). Lève Echec si la machine ne répond pas à temps."""
        fin, numero = time.monotonic() + delai, os.urandom(6).hex()
        demande = f"{numero} ".encode() + base64.b64encode(script.encode()) + b"\n"
        while True:
            try:
                return self._demander(numero, demande, fin)
            except ConnectionError as e:
                # QEMU a fermé la liaison. La machine reconnaît un numéro déjà traité : renvoyer n'exécute pas deux fois.
                self._debrancher()
                if time.monotonic() >= fin:
                    raise Echec("liaison fermée") from e
                time.sleep(0.5)

    def _debrancher(self):
        if self.liaison:
            self.liaison.close()
        self.liaison, self.recu = None, b""

    def _demander(self, numero, demande, fin):
        # Une seule liaison pour toute la vie de la machine : se rebrancher à chaque ordre finit par la perdre.
        if not self.liaison:
            prise = socket.socket(socket.AF_UNIX)
            try:
                prise.connect(str(self.dossier / "commande"))
            except OSError:
                prise.close()
                raise
            self.liaison = prise
        self.liaison.settimeout(max(fin - time.monotonic(), 0.01))
        try:
            self.liaison.sendall(demande)
            while True:
                # Une réponse à une demande abandonnée peut encore arriver : son numéro la trahit.
                *lignes, self.recu = self.recu.split(b"\n")
                for ligne in lignes:
                    mots = ligne.decode(errors="replace").split(" ")
                    if mots[0] == numero and len(mots) == 3:
                        return int(mots[1]), base64.b64decode(mots[2]).decode(errors="replace").strip()
                self.liaison.settimeout(max(fin - time.monotonic(), 0.01))
                morceau = self.liaison.recv(65536)
                if not morceau:
                    raise ConnectionResetError
                self.recu += morceau
        except TimeoutError as e:
            # Une demande peut être partie à moitié : la suivante repart d'une ligne neuve.
            self._debrancher()
            raise Echec("pas de réponse") from e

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
            return reponse["return"]

    def touches(self, *noms):
        """Un accord : enfoncé dans l'ordre, relâché ensemble. Noms QKeyCode de QEMU."""
        self.qmp("send-key", keys=[{"type": "qcode", "data": n} for n in noms], **{"hold-time": 40})

    def taper(self, texte):
        """Sur un clavier AZERTY, celui que l'accueil et l'installateur choisissent en français."""
        for lettre in texte:
            self.touches(AZERTY.get(lettre, lettre))
            time.sleep(0.08)

    def pointer(self, x, y):
        """Amène le pointeur à ce point d'un écran de 1366 sur 768. Demande une machine avec `pointeur`."""
        self.qmp("input-send-event", events=[{"type": "abs", "data": {"axis": a, "value": v * 32767 // n}} for a, v, n in (("x", x, 1366), ("y", y, 768))])

    def bouton(self, bas):
        self.qmp("input-send-event", events=[{"type": "btn", "data": {"button": "left", "down": bas}}])

    def photo(self, chemin):
        self.qmp("screendump", filename=str(Path(chemin).resolve()), format="png")

    def couper(self):
        """Coupure de courant : rien n'est vidé, rien n'est prévenu."""
        self._debrancher()
        if self.processus and self.processus.poll() is None:
            self.processus.kill()
            self.processus.wait()
