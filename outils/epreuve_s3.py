#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Sauvegarder vers un stockage S3, avec le vrai restic et un vrai serveur en `https` : `rclone serve s3` (SAU-S1 à S4).

    epreuve_s3.py CHEMIN_DE_RCLONE

L'autorité du serveur ne vaut que dans l'espace de noms de cette épreuve : la machine ne la connaît jamais.
"""
import os
import signal
import socket
import subprocess
import sys
import tempfile
import time
from pathlib import Path

import epreuve_sauvegarde as base
from epreuve_sauvegarde import Machine, documents, empreintes, seuil

AUTORITES = Path("/etc/ssl/certs/ca-certificates.crt")
DEDANS = "ABIB_EPREUVE_S3"
ACCES = {"AWS_ACCESS_KEY_ID": "essai", "AWS_SECRET_ACCESS_KEY": "secretdessai"}


def port_libre():
    with socket.socket() as s:
        s.bind(("127.0.0.1", 0))
        return s.getsockname()[1]


class Serveur:
    def __init__(self, rclone, lieu):
        self.rclone, self.lieu, self.port = rclone, lieu, port_libre()
        self.paniers = lieu / "paniers"
        (self.paniers / "copies").mkdir(parents=True)
        self.certificat, self.cle = lieu / "s3.crt", lieu / "s3.cle"
        subprocess.run(["openssl", "req", "-x509", "-newkey", "ec", "-pkeyopt", "ec_paramgen_curve:prime256v1", "-nodes", "-days", "2", "-subj", "/CN=localhost",
                        "-addext", "subjectAltName=DNS:localhost", "-keyout", self.cle, "-out", self.certificat], check=True, capture_output=True)
        subprocess.run(["mount", "--bind", self.certificat, AUTORITES], check=True)
        self.processus = None

    @property
    def adresse(self):
        return f"https://localhost:{self.port}/copies"

    def ouvrir(self):
        journal = (self.lieu / "s3.log").open("a")
        self.processus = subprocess.Popen([self.rclone, "serve", "s3", "--addr", f"127.0.0.1:{self.port}", "--cert", self.certificat, "--key", self.cle,
                                           "--auth-key", ",".join(ACCES.values()), self.paniers],
                                          env={"HOME": str(self.lieu)}, stdout=journal, stderr=journal)
        for _ in range(100):
            with socket.socket() as s:
                if s.connect_ex(("127.0.0.1", self.port)) == 0:
                    return
            time.sleep(0.1)
        raise SystemExit("le serveur S3 ne répond pas\n" + (self.lieu / "s3.log").read_text()[-2000:])

    def fermer(self):
        self.processus.kill()
        self.processus.wait()


def carte(acces):
    return [str(len(acces)), *(m for paire in acces.items() for m in paire)]


def creer(a, s3):
    _, erreur = a.appeler("Ajouter", "sssa{ss}", "s3", "Loin", s3.adresse.replace("https", "http"), *carte(ACCES))
    seuil("en clair : refusé", erreur, "sauvegarde-chemin" in erreur)
    _, erreur = a.appeler("Ajouter", "sssa{ss}", "s3", "Loin", s3.adresse, *carte(ACCES | {"AWS_SECRET_ACCESS_KEY": "faux"}))
    restes = list((a.maison / ".local/state/abib/sauvegarde").glob("*.cle"))
    seuil("un faux accès : refusé, sans reste", erreur, "sauvegarde-refus" in erreur and a.lire("Etat")[0] == [] and not restes)
    rendu, erreur = a.appeler("Ajouter", "sssa{ss}", "s3", "Loin", s3.adresse, *carte(ACCES))
    seuil("la sauvegarde naît chez le serveur", erreur, bool(rendu) and (s3.paniers / "copies/config").is_file())
    ident, cle = rendu
    secrets = [p for p in (a.maison / ".local/state/abib/sauvegarde").iterdir() if p.is_file() and ACCES["AWS_SECRET_ACCESS_KEY"].encode() in p.read_bytes()]
    seuil("l'accès n'est lisible que par la personne", len(secrets), len(secrets) == 1 and secrets[0].stat().st_mode & 0o077 == 0)
    a.lire("ConfirmerCle", "ss", ident, cle)
    return ident, cle


def copier(a, ident):
    a.lire("Sauvegarder", "s", ident)
    return a.attendre()


def retrouver(s3, cle, neuve, avant):
    """SAU-S1 : une machine neuve, avec la clé et l'accès."""
    b = Machine(*neuve)
    try:
        _, erreur = b.appeler("Rouvrir", "sssa{ss}s", "s3", "Loin", s3.adresse, *carte(ACCES), "mauvaise")
        seuil("une mauvaise clé n'ouvre rien", erreur, "sauvegarde-cle" in erreur)
        t = time.monotonic()
        _, erreur = b.appeler("Rouvrir", "sssa{ss}s", "s3", "Loin", s3.adresse, *carte(ACCES | {"AWS_ACCESS_KEY_ID": "autre"}), cle)
        seuil("un accès retiré se dit tout de suite, s", (erreur, round(time.monotonic() - t)), "sauvegarde-refus" in erreur and time.monotonic() - t < 10)
        (ident,) = b.lire("Rouvrir", "sssa{ss}s", "s3", "Loin", s3.adresse, *carte(ACCES), cle)
        version = b.lire("Versions", "s", ident)[0][0][0]
        b.lire("Restaurer", "ssass", ident, version, "0", "manquants")
        cause = b.attendre()["cause"]
        apres = empreintes(b.maison / "Documents")
        seuil("SAU-S1 : empreintes identiques sur la machine neuve", f"{len(apres)} fichiers {cause}", len(avant) == 300 and apres == avant)
    finally:
        b.arreter()


def coupure(a, ident, s3):
    """SAU-S4 : le serveur part en plein envoi et revient : la même copie finit. Absent dès le départ, cela se dit vite."""
    (a.maison / "Documents/film.bin").write_bytes(os.urandom(200_000_000))
    objets = lambda: sum(p.stat().st_size for p in (s3.paniers / "copies/data").rglob("*") if p.is_file())
    depart, date = objets(), a.etat()["terminee"]
    a.lire("Sauvegarder", "s", ident)
    while objets() - depart < 40_000_000:
        time.sleep(0.01)
    s3.fermer()
    time.sleep(12)
    seuil("SAU-S4 : coupée, la copie attend le réseau", a.etat()["presence"], a.etat()["presence"] == "en-cours")
    s3.ouvrir()
    e = a.attendre()
    seuil("SAU-S4 : le réseau revient, la copie finit", e["cause"], e["terminee"] > date and e["echecs"] == 0 and not e["cause"])
    s3.fermer()
    t, date = time.monotonic(), e["terminee"]
    a.lire("Sauvegarder", "s", ident)
    e = a.attendre()
    duree = round(time.monotonic() - t)
    seuil("SAU-S4 : sans réseau, la cause est nommée, s", (e["cause"], duree), e["cause"] == "erreur-sauvegarde-reseau" and duree < 60)
    seuil("SAU-S3 : l'échec garde la date du dernier succès", e["echecs"], e["terminee"] == date and e["echecs"] == 1)
    s3.ouvrir()
    e = copier(a, ident)
    seuil("SAU-S4 : la suivante réussit", e["cause"], e["terminee"] > date and e["echecs"] == 0)


def coupure_muette(a, ident, s3):
    """SAU-005 : `restic check` ne dit rien avant la fin. Coupé en plein travail, il a le temps de revenir."""
    date = a.etat()["complete"]
    a.lire("Verifier", "s", ident)
    time.sleep(1)
    # Le serveur se fige, puis disparaît : la première plainte n'arrive qu'après dix secondes de travail.
    s3.processus.send_signal(signal.SIGSTOP)
    time.sleep(11)
    s3.fermer()
    time.sleep(4)
    seuil("SAU-005 : coupée, la vérification attend le réseau", a.etat()["presence"], a.etat()["presence"] == "en-cours")
    s3.ouvrir()
    e = a.attendre()
    seuil("SAU-005 : le réseau revient, la vérification finit", e["cause"], e["complete"] > date and not e["cause"])


def menteur(a, ident, s3):
    """SAU-S2 : le serveur rend un octet faux."""
    a.lire("Verifier", "s", ident)
    complete = a.attendre()["complete"]
    paquet = max((p for p in (s3.paniers / "copies/data").rglob("*") if p.is_file()), key=lambda p: p.stat().st_size)
    with paquet.open("r+b") as f:
        f.seek(5_000)
        f.write(b"mensonge" * 4)
    time.sleep(1.1)
    a.lire("Verifier", "s", ident)
    e = a.attendre()
    seuil("SAU-005 : tout relu, puis l'octet faux se dit", e["cause"], complete > 0 and e["complete"] == complete and e["cause"] == "erreur-sauvegarde-abimee")


def main(rclone):
    with tempfile.TemporaryDirectory() as lieu:
        lieu = Path(lieu)
        s3, bus = Serveur(rclone, lieu), []
        s3.ouvrir()
        documents(lieu / "awa", 300)
        for _ in range(2):
            r = subprocess.Popen(["dbus-daemon", "--session", "--nofork", "--print-address"], stdout=subprocess.PIPE, text=True)
            bus.append((r, r.stdout.readline().strip()))
        a = Machine(lieu / "awa", bus[0][1])
        try:
            ident, cle = creer(a, s3)
            e = copier(a, ident)
            seuil("SAU-004 : copié, et un échantillon relu", e["cause"], e["terminee"] and e["echantillon"] and not e["cause"])
            retrouver(s3, cle, (lieu / "neuve", bus[1][1]), empreintes(a.maison / "Documents"))
            coupure(a, ident, s3)
            coupure_muette(a, ident, s3)
            menteur(a, ident, s3)
        finally:
            a.arreter()
            s3.fermer()
            for r, _ in bus:
                r.send_signal(signal.SIGTERM)
                r.wait(5)
    print(f"{len(base.RATES)} raté(s)")
    return bool(base.RATES)


if __name__ == "__main__":
    if len(sys.argv) != 2:
        sys.exit(__doc__)
    if DEDANS not in os.environ:
        os.environ[DEDANS] = "1"
        os.execv("/usr/bin/unshare", ["unshare", "--user", "--map-root-user", "--mount", sys.executable, *sys.argv])
    sys.exit(main(str(Path(sys.argv[1]).resolve())))
