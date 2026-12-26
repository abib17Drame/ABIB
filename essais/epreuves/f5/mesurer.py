#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Mesure F5 sur un réseau fermé, dans la machine : écart de comptage, coupure, échéance, surcoût.

    mesurer.py BINAIRE CGROUP2   en administrateur, sur une machine jetable
"""
import json
import os
import pathlib
import shutil
import statistics
import subprocess
import sys
import time

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[3] / "outils"))
from machine import exiger_jetable

TEMOIN, RACINE = sys.argv[1], pathlib.Path(sys.argv[2]) / "abib-f5"
EPINGLES = pathlib.Path("/sys/fs/bpf/abib-temoin")
SERVEUR = "10.77.0.2"
RECEVOIR = """
import socket,threading
def avaler(c):
    while c.recv(1<<16): pass
s=socket.create_server(('0.0.0.0',7000),backlog=64)
while True: threading.Thread(target=avaler,args=(s.accept()[0],),daemon=True).start()
"""
ENVOYER = """
import socket,sys,time
s=socket.create_connection(('10.77.0.2',7000)); n=int(sys.argv[1]); b=bytes(min(n,65536))
while n>0: s.sendall(b[:n]); n-=len(b)
s.shutdown(socket.SHUT_WR); s.recv(1)
"""


def faire(*a, **k):
    return subprocess.run([str(x) for x in a], check=True, text=True, capture_output=True, **k).stdout


def dans(cgroup, *a, **k):
    """Lance une commande déjà rangée dans son cgroup avant son premier octet."""
    return subprocess.Popen(["sh", "-c", 'echo $$ > "$0/cgroup.procs"; exec "$@"', str(cgroup), *map(str, a)], **k)


def compte(cgroup):
    ident = str(cgroup.stat().st_ino)
    for ligne in faire(TEMOIN, "lire").splitlines():
        i, octets, _ = ligne.split()
        if i == ident:
            return int(octets)
    return 0


def interface():
    return int(pathlib.Path("/sys/class/net/f5a/statistics/tx_bytes").read_text())


def ecart(app, taille):
    a, i = compte(app), interface()
    assert dans(app, sys.executable, "-c", ENVOYER, taille).wait() == 0
    time.sleep(0.05)
    c, reel = compte(app) - a, interface() - i
    return {"envoyé": taille, "compté": c, "interface": reel, "écart/envoyé %": round(100 * (c - taille) / taille, 2),
            "écart/interface %": round(100 * (c - reel) / reel, 2)}


def coupure(app):
    """Téléversement continu. Délai maximal entre l'ordre et le silence du fil, durée de la commande comprise."""
    p = dans(app, sys.executable, "-c", ENVOYER, 10**12)
    time.sleep(0.4)
    a = interface()
    time.sleep(0.2)
    coulait = interface() - a > 10**6
    ident = app.stat().st_ino
    debut = time.monotonic()
    subprocess.run([TEMOIN, "couper", str(ident)], check=True)
    dernier, avant = time.monotonic(), interface()
    while time.monotonic() < debut + 1.2:
        n = interface()
        if n != avant:
            dernier, avant = time.monotonic(), n
    vivante = p.poll() is None
    # La relance reste coupée.
    q = dans(app, sys.executable, "-c", ENVOYER, 1000, stderr=subprocess.DEVNULL)
    time.sleep(0.3)
    relance = q.poll() is None or q.returncode != 0
    q.kill()
    subprocess.run([TEMOIN, "rendre", str(ident)], check=True)
    a = interface()
    time.sleep(3)
    reprise = interface() - a > 10**6
    p.kill()
    p.wait()
    return round((dernier - debut) * 1000, 1), coulait and vivante, relance, reprise


def debit(app, *limite):
    t = json.loads(faire("sh", "-c", f'echo $$ > "{app}/cgroup.procs"; exec iperf3 -J -c {SERVEUR} -t 1 {" ".join(limite)}'))
    return t["end"]["sum_sent"]["bits_per_second"] / 1e6


def nettoyer():
    if EPINGLES.exists():
        shutil.rmtree(EPINGLES)
    subprocess.run(["ip", "netns", "del", "f5"], capture_output=True, check=False)
    for d in sorted(RACINE.rglob("*"), reverse=True) if RACINE.exists() else []:
        if d.is_dir():
            d.rmdir()
    if RACINE.exists():
        RACINE.rmdir()


def main():
    exiger_jetable()
    nettoyer()
    a, b, enfant = RACINE / "app-a.scope", RACINE / "app-b.scope", RACINE / "app-a.scope" / "enfant"
    for d in (a, b, enfant):
        d.mkdir(parents=True, exist_ok=True)
    for c in ("ip netns add f5", "ip link add f5a type veth peer name f5b netns f5", "ip addr add 10.77.0.1/24 dev f5a", "ip link set f5a up",
              "ip -n f5 addr add 10.77.0.2/24 dev f5b", "ip -n f5 link set f5b up"):
        faire(*c.split())
    serveurs = [subprocess.Popen(["ip", "netns", "exec", "f5", *c], stdout=subprocess.DEVNULL) for c in
                ([sys.executable, "-c", RECEVOIR], ["iperf3", "-s"])]
    time.sleep(1)
    r = {"noyau": os.uname().release}
    try:
        profondeur = len(RACINE.relative_to(sys.argv[2]).parts) + 1
        sans, avec = [], []
        for _ in range(6):
            # En alternance : la dérive de la machine touche les deux mesures.
            sans.append(debit(b))
            faire(TEMOIN, "poser", RACINE, profondeur)
            avec.append(debit(b))
            shutil.rmtree(EPINGLES)
            time.sleep(0.2)
        faire(TEMOIN, "poser", RACINE, profondeur)
        reglage = pathlib.Path("/proc/sys/kernel/bpf_stats_enabled")
        reglage.write_text("1")
        debit(b, "-b", "100M")
        couts = [ligne.split() for ligne in faire(TEMOIN, "cout").splitlines()]
        reglage.write_text("0")
        r["à 100 Mbit/s"] = {n: {"ns par passage": round(int(t) / max(int(k), 1)), "cœur %": round(int(t) / 1e9 * 100, 3)} for n, t, k in couts}
        r["comptage"] = [ecart(a, n) for n in (10_000, 50_000, 5_000_000, 200_000_000)]
        avant = compte(a)
        assert dans(enfant, sys.executable, "-c", ENVOYER, 1_000_000).wait() == 0
        r["enfant compté à son application"] = compte(a) - avant
        essais = [coupure(a) for _ in range(5)]
        r["coupure ms"] = [e[0] for e in essais]
        r["application vivante, relance coupée, reprise"] = [all(e[k] for e in essais) for k in (1, 2, 3)]
        ident = str(a.stat().st_ino)
        faire(TEMOIN, "couper", ident, "1.0")
        t = time.monotonic()
        dans(a, sys.executable, "-c", ENVOYER, 1000).wait()
        r["échéance d'une seconde, connexion rétablie après s"] = round(time.monotonic() - t, 2)
        m = statistics.median
        r["débit Mbit/s sans, avec"] = [round(m(y)) for y in (sans, avec)]
        r["dispersion sans %"] = round(100 * (max(sans) - min(sans)) / m(sans), 1)
        r["perte %, médiane des paires"] = round(m(100 * (1 - a / s) for s, a in zip(sans, avec, strict=True)), 2)
    finally:
        for s in serveurs:
            s.kill()
        nettoyer()
    print(json.dumps(r, ensure_ascii=False, indent=1))


if __name__ == "__main__":
    main()
