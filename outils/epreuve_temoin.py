#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Épreuve du Témoin sur un réseau fermé : TEM-S1, S2, S4 à S7 et TEM-007, avec le vrai noyau.

    epreuve_temoin.py [ecrire]   en administrateur. Ne touche qu'à ses propres cgroups, réseau et dossiers.
"""
import json
import os
import re
import shutil
import signal
import subprocess
import sys
import tempfile
import time
from pathlib import Path

import contrats

RACINE = Path(__file__).resolve().parent.parent
PROGRAMME = RACINE / "target/release/abib-temoind"
RECEVOIR = """
import socket,threading
def avaler(c):
    while c.recv(1<<16): pass
s=socket.create_server(('0.0.0.0',7000),backlog=64)
while True: threading.Thread(target=avaler,args=(s.accept()[0],),daemon=True).start()
"""
ENVOYER = """
import socket,sys
s=socket.create_connection(('10.78.0.2',7000)); n=int(sys.argv[1]); b=bytes(min(n,65536))
while n>0: s.sendall(b[:n]); n-=len(b)
s.shutdown(socket.SHUT_WR); s.recv(1)
"""
# Les deux droits de l'unité, pas un de plus (TEM-009).
DROITS = "-all,+bpf,+net_admin"
MESURES = {}


def faire(*a, **k):
    return subprocess.run([str(x) for x in a], check=True, text=True, capture_output=True, **k).stdout


def seuil(nom, valeur, tenu):
    MESURES[nom] = valeur
    print(f"{'tenu ' if tenu else 'RATÉ '} {nom} : {valeur}", flush=True)
    if not tenu:
        raise SystemExit(1)


def emis():
    return int(Path("/sys/class/net/abibt0/statistics/tx_bytes").read_text())


class Banc:
    def __init__(self, lieu):
        self.lieu = lieu
        monte = next(l.split()[1] for l in Path("/proc/mounts").read_text().splitlines() if l.split()[2] == "cgroup2")
        self.arbre = Path(monte) / f"abib-epreuve-{os.getpid()}"
        self.session = self.arbre / "user.slice/user-0.slice/user@0.service/app.slice"
        self.session.mkdir(parents=True)
        self.epingles = lieu / "bpf"
        self.epingles.mkdir()
        faire("mount", "-t", "bpf", "bpf", self.epingles)
        profondeur = len(self.arbre.relative_to(monte).parts) + 5
        self.milieu = {"PATH": "/usr/bin", "ABIB_CGROUP": str(self.arbre), "ABIB_PROFONDEUR": str(profondeur),
                       "ABIB_TEMOIN": str(lieu / "etat"), "ABIB_EPINGLES": str(self.epingles / "temoin")}
        self.bus = subprocess.Popen(["dbus-daemon", "--session", "--print-address", "--nofork"], stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, text=True)
        self.milieu["DBUS_SYSTEM_BUS_ADDRESS"] = self.adresse = self.bus.stdout.readline().strip()
        self.temoin, self.lances = None, []

    def demarrer(self):
        self.temoin = subprocess.Popen(["setpriv", f"--bounding-set={DROITS}", f"--inh-caps={DROITS}", "--no-new-privs", str(PROGRAMME)], env=self.milieu)
        for _ in range(100):
            if self.etat() is not None:
                return
            time.sleep(0.02)
        raise SystemExit("le Témoin ne répond pas")

    def tuer(self):
        self.temoin.send_signal(signal.SIGKILL)
        self.temoin.wait()

    def tout_couper(self, oui):
        self.tuer()
        garde = self.lieu / "etat/coupures.json"
        garde.write_text(json.dumps({**json.loads(garde.read_text()), "tout": oui}))
        self.demarrer()

    def appeler(self, methode, *a):
        return subprocess.run(["busctl", f"--address={self.adresse}", "--json=short", "call", "sn.abib.Temoin1", "/sn/abib/Temoin1",
                               "sn.abib.Temoin1", methode, *map(str, a)], capture_output=True, text=True)

    def etat(self):
        r = self.appeler("Etat")
        return {l[0]: l[2:] for l in json.loads(r.stdout)["data"][0]} if r.returncode == 0 else None

    def dans(self, unite, *a, **k):
        """Lance dans l'unité, rangée avant le premier octet, comme systemd."""
        lieu = self.session / unite
        lieu.mkdir(exist_ok=True)
        p = subprocess.Popen(["sh", "-c", 'echo $$ > "$0/cgroup.procs"; exec "$@"', str(lieu), *map(str, a)], **k)
        self.lances.append(p)
        return p

    def envoyer(self, unite, n, programme=sys.executable, **k):
        return self.dans(unite, programme, "-c", ENVOYER, n, stderr=subprocess.DEVNULL, **k)

    def fermer(self):
        for p in [*self.lances, self.temoin, self.bus]:
            if p and p.poll() is None:
                p.kill()
                p.wait()
        faire("umount", self.epingles)
        for d in sorted(self.arbre.rglob("*"), reverse=True):
            if d.is_dir():
                d.rmdir()
        self.arbre.rmdir()


def attendre(condition, delai):
    debut = time.monotonic()
    while time.monotonic() - debut < delai:
        if condition():
            return time.monotonic() - debut
        time.sleep(0.02)
    return None


def scenarios(b):
    a, relance = "app-flatpak-org.exemple.Editeur-1.scope", "app-flatpak-org.exemple.Editeur-2.scope"
    cle = "org.exemple.Editeur"
    b.demarrer()
    brut = faire("busctl", f"--address={b.adresse}", "--xml-interface", "introspect", "sn.abib.Temoin1", "/sn/abib/Temoin1")
    seuil("CTR-003 : contrat", "comparé", contrats.comparer("Temoin1", brut, sys.argv[1:] == ["ecrire"]))

    p = b.envoyer(a, 50_000)
    delai = attendre(lambda: cle in b.etat(), 3)
    p.wait()
    time.sleep(0.6)
    compte = b.etat()[cle][1]
    seuil("TEM-S1 : délai d'affichage, s", round(delai or 99, 2), delai is not None and delai < 1)
    seuil("TEM-S1 : écart sur 50 Ko, %", round((compte - 50_000) / 500, 2), abs(compte - 50_000) <= 2_500)

    deguise = b.lieu / "rien-a-voir"
    shutil.copy2(os.path.realpath(sys.executable), deguise)
    avant = b.etat()[cle][1]
    b.envoyer(a, 80_000, deguise, env={**os.environ, "PYTHONHOME": sys.base_prefix}).wait()
    time.sleep(0.6)
    gagne = b.etat()[cle][1] - avant
    seuil("TEM-S6 : octets d'un programme renommé", gagne, 80_000 <= gagne < 90_000)
    lignes = json.loads(b.appeler("Historique", "sx", cle, 0).stdout)["data"][0]
    seuil("TEM-006 : destinations", lignes, lignes[0][0] == "10.78.0.2" and lignes[0][1] == b.etat()[cle][1])

    p = b.envoyer(a, 10**12)
    time.sleep(0.5)
    coulait = emis()
    time.sleep(0.2)
    coulait = emis() - coulait > 10**6
    debut = time.monotonic()
    b.appeler("Couper", "su", cle, 0)
    fin, avant = time.monotonic(), emis()
    while time.monotonic() < debut + 1:
        if (n := emis()) != avant:
            fin, avant = time.monotonic(), n
    seuil("TEM-002 : coupure, ms, commande comprise", round((fin - debut) * 1000, 1), coulait and fin - debut < 0.5 and p.poll() is None)
    q = b.envoyer(relance, 1_000)
    time.sleep(1.2)
    seuil("TEM-003 : octets d'une relance coupée", emis() - avant, emis() == avant and q.poll() is None)
    autre = b.envoyer("app-org.exemple.Autre@1.service", 1_000)
    seuil("une autre application passe", autre.wait(3), autre.returncode == 0)

    # Le bus de l'épreuve n'a pas de polkit : l'état s'écrit comme le service l'aurait gardé. Le geste se voit dans « bureau ».
    b.tout_couper(True)
    bloquee = b.envoyer("app-org.exemple.Autre@2.service", 1_000)
    avant = emis()
    time.sleep(1)
    seuil("TEM-S5 : octets sortis, tout coupé", emis() - avant, emis() == avant and bloquee.poll() is None)
    bloquee.kill()
    b.tout_couper(False)
    debut = time.monotonic()
    rendue = b.envoyer("app-org.exemple.Autre@3.service", 1_000)
    code = rendue.wait(3)
    seuil("TEM-S5 : le réseau revient, s", round(time.monotonic() - debut, 2), code == 0 and time.monotonic() - debut < 1)
    avant = emis()
    ancienne = b.envoyer(relance, 1_000)
    time.sleep(1)
    seuil("TEM-S5 : la coupure plus ancienne reste", emis() - avant, emis() == avant and ancienne.poll() is None)
    ancienne.kill()

    b.tuer()
    avant = emis()
    r = b.envoyer("app-flatpak-org.exemple.Editeur-3.scope", 1_000)
    time.sleep(1.2)
    seuil("TEM-S7 : octets sortis, Témoin tué et application relancée", emis() - avant, emis() == avant)
    seuil("TEM-S4 : le Témoin mort ne répond pas « rien »", b.etat(), b.etat() is None)
    # Un redémarrage vide le noyau : les épingles disparaissent, l'état sur disque reste.
    shutil.rmtree(b.epingles / "temoin")
    b.demarrer()
    avant = emis()
    time.sleep(1.5)
    seuil("TEM-S7 : octets après repose du programme", emis() - avant, emis() == avant and b.etat()[cle][2])
    b.appeler("Couper", "su", cle, 2)
    debut = time.monotonic()
    # Une connexion neuve à chaque essai : une ancienne attend selon TCP, de plus en plus longtemps, et non selon ABIB.
    while (essai := b.envoyer(a, 1_000)) and time.monotonic() - debut < 6:
        try:
            if essai.wait(0.2) == 0:
                break
        except subprocess.TimeoutExpired:
            essai.kill()
    t = time.monotonic() - debut
    seuil("TEM-S2 : le réseau revient à l'heure dite, s", round(t, 1), 1.8 <= t < 3.2)
    for x in (p, q, r):
        x.kill()

    time.sleep(6)
    jiffies = lambda: sum(map(int, Path(f"/proc/{b.temoin.pid}/stat").read_text().rsplit(")", 1)[1].split()[11:13]))
    debut = jiffies()
    time.sleep(5)
    seuil("au repos, 5 s : temps de processeur, ms", (jiffies() - debut) * 10, jiffies() - debut <= 1)
    debut = jiffies()
    if shutil.which("iperf3"):
        serveur = subprocess.Popen(["ip", "netns", "exec", "abibt", "iperf3", "-s", "-1"], stdout=subprocess.DEVNULL)
        time.sleep(0.4)
        b.dans(a, "iperf3", "-c", "10.78.0.2", "-b", "100M", "-t", "5", stdout=subprocess.DEVNULL).wait()
        serveur.wait(5)
        part = (jiffies() - debut) / 5
        seuil("TEM-007 : service à 100 Mbit/s, % d'un cœur", part, part <= 1)
    memoire = int(re.search(r"VmRSS:\s+(\d+)", Path(f"/proc/{b.temoin.pid}/status").read_text())[1]) / 1024
    seuil("mémoire du service, Mio", round(memoire, 1), memoire < 25)


def main():
    with tempfile.TemporaryDirectory() as lieu:
        for c in ("ip netns add abibt", "ip link add abibt0 type veth peer name abibt1 netns abibt", "ip addr add 10.78.0.1/24 dev abibt0",
                  # Sans adresse IPv6, le noyau ne demande pas de routeur : ces octets ne viennent d’aucune application.
                  "ip link set abibt0 addrgenmode none", "ip link set abibt0 up", "ip netns exec abibt ip addr add 10.78.0.2/24 dev abibt1", "ip netns exec abibt ip link set abibt1 up"):
            faire(*c.split())
        serveur = subprocess.Popen(["ip", "netns", "exec", "abibt", sys.executable, "-c", RECEVOIR])
        banc = None
        try:
            time.sleep(0.4)
            banc = Banc(Path(lieu))
            scenarios(banc)
        finally:
            if banc:
                banc.fermer()
            serveur.kill()
            serveur.wait()
            faire("ip", "netns", "del", "abibt")
    print(json.dumps(MESURES, ensure_ascii=False))


if __name__ == "__main__":
    main()
