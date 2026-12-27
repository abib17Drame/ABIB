#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""L'import d'un ancien disque, pour de vrai : un dossier d'essai que le noyau tient en lecture seule (MIG-S1).

    epreuve_migration.py [Go]      après `cargo build --release -p abib-migration --example importer`, en root
"""
import hashlib
import os
import random
import signal
import subprocess
import sys
import tempfile
import time
from pathlib import Path

RACINE = Path(__file__).resolve().parent.parent
IMPORTER = Path(os.environ.get("CARGO_TARGET_DIR", RACINE / "target")) / "release/examples/importer"
RATES = []


def seuil(quoi, valeur, bon):
    print(f"{'tenu ' if bon else 'RATÉ '} {quoi} : {valeur}")
    if not bon:
        RATES.append(quoi)


def empreintes(dossier):
    def une(p):
        with p.open("rb") as f:
            return hashlib.file_digest(f, "sha256").hexdigest()
    return {str(p.relative_to(dossier)): une(p) for p in sorted(dossier.rglob("*")) if p.is_file() and not p.is_symlink()}


def disque(racine, octets):
    hasard = random.Random(11)
    documents = racine / "Users/Awa/Documents"
    for i in range(2000):
        d = documents / f"Année {i % 7}/cours {i % 40}"
        d.mkdir(parents=True, exist_ok=True)
        (d / f"note {i} é.docx").write_bytes(hasard.randbytes(hasard.randint(0, 40_000)))
    (racine / "Users/Awa/Videos").mkdir()
    for i in range(octets // 250_000_000):
        with (racine / f"Users/Awa/Videos/film {i}.mp4").open("wb") as f:
            for _ in range(25):
                f.write(hasard.randbytes(10_000_000))
    with (documents / "resté en ligne.pdf").open("wb") as f:
        f.truncate(3_000_000)
    (documents / "desktop.ini").write_text("[.ShellClassInfo]")
    (documents / "Mes images").symlink_to(racine / "Users/Awa/Pictures")
    (racine / "Users/Public/Documents").mkdir(parents=True)


def etat(racine):
    return {str(p): (p.lstat().st_size, p.lstat().st_mtime_ns, p.lstat().st_atime_ns, p.lstat().st_ctime_ns) for p in racine.rglob("*")}


def importer(source, arrivee):
    r = subprocess.run([IMPORTER, source, arrivee], capture_output=True, text=True)
    return {l.split()[0]: [int(n) for n in l.split()[1:]] for l in r.stdout.splitlines()}, r.stderr.strip()


def essayer(lieu, octets):
    source, monte, arrivee = lieu / "disque", lieu / "monte", lieu / "maison"
    source.mkdir()
    monte.mkdir()
    disque(source, octets)
    _, erreur = importer(source, arrivee)
    seuil("MIG-002 : source ouverte en écriture refusée", erreur, "SourceOuverteEnEcriture" in erreur and not arrivee.exists())
    # Cet espace de montage est privé : rien ne sort de cette épreuve.
    subprocess.run(["mount", "--bind", source, monte], check=True)
    subprocess.run(["mount", "-o", "remount,bind,ro", monte], check=True)
    voulues = empreintes(source / "Users/Awa")
    # Lister un dossier change sa date de lecture : un premier passage l'a fait, le second est la référence.
    etat(source)
    dates = etat(source)
    # Coupé en route, puis repris.
    coupe = subprocess.Popen([IMPORTER, monte, arrivee], stdout=subprocess.DEVNULL)
    time.sleep(1.5)
    coupe.send_signal(signal.SIGKILL)
    coupe.wait()
    t = time.monotonic()
    bilan, erreur = importer(monte, arrivee)
    duree = time.monotonic() - t
    seuil("MIG-S1 : source inchangée, dates de lecture comprises", f"{len(dates)} entrées", etat(source) == dates)
    seuil("MIG-S1 : bilan après une coupure", bilan or erreur, bilan.get("Documents", [0])[0] + bilan.get("Documents", [0, 0])[1] == 2000)
    venues = {**{f"Documents/{k}": v for k, v in empreintes(arrivee / "XDG_DOCUMENTS_DIR").items()},
              **{f"Videos/{k}": v for k, v in empreintes(arrivee / "XDG_VIDEOS_DIR").items()}}
    laisses = {"Documents/resté en ligne.pdf", "Documents/desktop.ini"}
    seuil("MIG-S1 : compte et empreintes", f"{len(venues)} fichiers", venues == {k: v for k, v in voulues.items() if k not in laisses})
    seuil("les fichiers laissés sont nommés", bilan["Documents"][4], bilan["Documents"][4] == 3)
    poids = sum(p.stat().st_size for p in arrivee.rglob("*") if p.is_file())
    seuil("débit, copie et relecture, Mo/s", round(bilan["Videos"][3] / 1e6 / duree), True)
    seuil("poids importé, Mo", round(poids / 1e6), True)
    bilan, _ = importer(monte, arrivee)
    seuil("un second import ne double rien", bilan, bilan["Documents"][:3] == [0, 2000, 0] and bilan["Videos"][0] == 0)
    petit = lieu / "petit"
    petit.mkdir()
    subprocess.run(["mount", "-t", "tmpfs", "-o", "size=5M", "abib", petit], check=True)
    _, erreur = importer(monte, petit)
    seuil("disque trop petit : dit avant de copier", erreur, "Place(" in erreur and not empreintes(petit))


def debrancher(lieu):
    """L'ancien disque part en route : jamais un succès, jamais « ce disque n'accepte plus d'écriture » (MIG-S1)."""
    source, monte = lieu / "petits", lieu / "amovible"
    monte.mkdir()
    for i in range(3000):
        d = source / f"Users/Awa/Documents/dossier {i % 60}"
        d.mkdir(parents=True, exist_ok=True)
        (d / f"note {i}.txt").write_bytes(os.urandom(2000))
    issues = []
    for essai in range(12):
        arrivee = lieu / f"venue {essai}"
        subprocess.run(["mount", "--bind", source, monte], check=True)
        subprocess.run(["mount", "-o", "remount,bind,ro", monte], check=True)
        p = subprocess.Popen([IMPORTER, monte, arrivee], stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True)
        while len(list(arrivee.rglob("*.txt"))) < 40 * (essai + 1) and p.poll() is None:
            time.sleep(0.002)
        subprocess.run(["umount", "-l", monte], check=True)
        _, erreur = p.communicate()
        issues.append(erreur.strip() or f"code {p.returncode}, {len(list(arrivee.rglob('*.txt')))} fichiers")
    seuil("disque débranché : toujours dit, 12 fois", sorted(set(issues)), all("SourcePartie" in i for i in issues))


def main():
    if "--dedans" not in sys.argv:
        return subprocess.run(["unshare", "--mount", "--propagation", "private", sys.executable, __file__, "--dedans", *sys.argv[1:]]).returncode
    octets = int(float(next(iter(sys.argv[2:]), "1")) * 1e9)
    with tempfile.TemporaryDirectory(dir=os.environ.get("ABIB_ESSAI")) as lieu:
        lieu = Path(lieu)
        try:
            essayer(lieu, octets)
            debrancher(lieu)
        finally:
            for point in ("petit", "monte", "amovible"):
                subprocess.run(["umount", lieu / point], capture_output=True)
    print(f"{len(RATES)} raté(s)")
    return bool(RATES)


if __name__ == "__main__":
    sys.exit(main())
