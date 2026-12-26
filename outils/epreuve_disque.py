#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Épreuve F4 virtuelle : Btrfs presque plein, coupé cent fois au pire moment.

Le noyau note chaque écriture du disque (dm-log-writes). Pour chaque coupure, on rejoue jusqu'au dernier
vidage confirmé, puis on garde au hasard une partie des écritures suivantes : un disque a le droit de les
perdre ou de les mélanger. Tout fichier confirmé par `fsync` avant la coupure doit être intact.

    epreuve_disque.py [COUPURES] [GRAINE]   en administrateur, sur une machine jetable
"""
import errno
import fcntl
import hashlib
import json
import os
import random
import re
import struct
import subprocess
import sys
import time

from image import RACINE
from machine import Echec, exiger_jetable

ICI = RACINE / "sortie" / "f4"
SECTEUR, TAILLE_MO, PLEIN = 512, 3072, 0.97
RESERVE_MO = 128  # Posée à l'installation, rendue quand la place manque (STO-001).
VIDAGE, FUA, ABANDON, MARQUE = 1, 2, 4, 8
MAGIE = 0x6A736677736872
FICLONE = 0x40049409


def faire(*a, echec=True):
    r = subprocess.run([str(x) for x in a], text=True, capture_output=True, check=False)
    if echec and r.returncode:
        raise Echec(f"{' '.join(map(str, a))} : {r.stderr.strip()[-500:]}")
    return r.stdout.strip() if echec else r


def boucle(chemin):
    return faire("losetup", "--find", "--show", chemin)


def ecrire(chemin, contenu):
    """Le protocole d'ABIB : fichier temporaire, fsync, renommage, fsync du dossier (COD-006)."""
    passage = chemin.with_suffix(".nouveau")
    with open(passage, "wb") as f:
        f.write(contenu)
        f.flush()
        os.fsync(f.fileno())
    os.rename(passage, chemin)
    d = os.open(chemin.parent, os.O_RDONLY)
    os.fsync(d)
    os.close(d)


def cloner(source, cible):
    with open(source, "rb") as s, open(cible, "wb") as c:
        fcntl.ioctl(c, FICLONE, s.fileno())
        os.fsync(c.fileno())


def occupation(point):
    v = os.statvfs(point)
    return 1 - v.f_bavail / v.f_blocks


def travailler(point, hasard):
    """Remplit, puis vit : documents réécrits, points clonés et supprimés. Chaque fait confirmé est marqué."""
    docs, fil, lest = point / "Documents", point / ".fil", point / "lest"
    for d in (docs, fil, lest):
        d.mkdir()
    with open(point / "reserve", "wb") as f:
        os.posix_fallocate(f.fileno(), 0, RESERVE_MO << 20)
        os.fsync(f.fileno())
    n, avant_terme = 0, None
    while occupation(point) < PLEIN:
        try:
            (lest / f"{n}").write_bytes(hasard.randbytes(8 << 20 if occupation(point) < PLEIN - 0.02 else 1 << 20))
        except OSError as e:
            if e.errno != errno.ENOSPC:
                raise
            # Btrfs peut refuser alors que `statvfs` annonce encore de la place : on le note, et on continue plein.
            avant_terme = round(occupation(point), 4)
            break
        n += 1
    os.sync()
    attendus, refus, faits = {}, 0, 0
    fin = time.monotonic() + 45
    while time.monotonic() < fin and faits < 1500:
        faits += 1
        nom = f"doc-{hasard.randrange(40)}"
        contenu = hasard.randbytes(hasard.choice((300, 4_000, 60_000, 400_000)))
        try:
            if (docs / nom).exists() and hasard.random() < 0.5:
                points = sorted(fil.iterdir())
                if len(points) >= 20:
                    points[0].unlink()
                cloner(docs / nom, fil / f"{faits:05}-{nom}")
            ecrire(docs / nom, contenu)
        except OSError as e:
            if e.errno != errno.ENOSPC:
                raise
            refus += 1
            # La purge d'abord (STO-002). Sans point à purger, la personne supprime un fichier : cela doit marcher disque plein.
            for p in sorted(fil.iterdir())[:5] or sorted(lest.iterdir())[:1]:
                p.unlink()
            os.sync()
            continue
        attendus[faits] = (nom, hashlib.sha256(contenu).hexdigest())
        faire("dmsetup", "message", "f4", "0", "mark", f"fait-{faits}")
    return attendus, refus, avant_terme


def journal(chemin):
    """Lit le journal de dm-log-writes : (secteur, nombre, drapeaux, position des données, texte)."""
    with open(chemin, "rb") as f:
        magie, _, nombre, secteur = struct.unpack("<QQQI", f.read(28))
        if magie != MAGIE or secteur != SECTEUR:
            raise Echec("journal d'écritures illisible")
        position = SECTEUR
        for _ in range(nombre):
            f.seek(position)
            debut, longueur, drapeaux, texte = struct.unpack("<QQQQ", f.read(32))
            marque = f.read(texte).decode() if drapeaux & MARQUE else ""
            donnees = position + SECTEUR
            yield debut, longueur, drapeaux, donnees, marque
            position = donnees + (0 if drapeaux & (ABANDON | MARQUE) else longueur * SECTEUR)


def poser(entrees, notes, cible):
    for debut, longueur, drapeaux, donnees, _ in entrees:
        if longueur and not drapeaux & (ABANDON | MARQUE):
            os.pwrite(cible, os.pread(notes, longueur * SECTEUR, donnees), debut * SECTEUR)


def verifier(base, epoque, notes, promis, hasard, numero, compteur, menteur=False):
    """Monte la machine telle que la coupure l'a laissée et contrôle tout. Rend un texte par faute."""
    ecart = f"/dev/shm/f4-{numero}"
    with open(ecart, "wb") as f:
        f.truncate(512 << 20)
    b, c = boucle(base), boucle(ecart)
    fautes, point = [], ICI / "coupe"
    point.mkdir(exist_ok=True)
    try:
        faire("dmsetup", "create", "f4c", "--table", f"0 {TAILLE_MO * 2048} snapshot {b} {c} N 8")
        disque = os.open("/dev/mapper/f4c", os.O_RDWR)
        poser([e for e in epoque if (e[2] & FUA and not menteur) or hasard.random() < 0.6], notes, disque)
        os.fsync(disque)
        os.close(disque)
        r = faire("btrfs", "check", "--readonly", "/dev/mapper/f4c", echec=False)
        if r.returncode:
            fautes.append("btrfs check : " + (r.stderr or r.stdout).strip()[-300:])
        r = faire("mount", "-t", "btrfs", "/dev/mapper/f4c", point, echec=False)
        if r.returncode:
            return [*fautes, "volume perdu : " + r.stderr.strip()[-300:]]
        for nom, permis in promis.items():
            try:
                lu = hashlib.sha256((point / "Documents" / nom).read_bytes()).hexdigest()
            except OSError as e:
                lu = str(e)
            if lu not in permis:
                fautes.append(f"{nom} altéré : {lu[:60]}")
        for p in (point / ".fil").iterdir():
            try:
                p.read_bytes()
            except OSError as e:
                fautes.append(f"point {p.name} illisible : {e}")
        try:
            # Ouvrir une session écrit peu, mais doit écrire. Puis libérer de la place doit marcher.
            try:
                ecrire(point / "session", b"x" * 1_000_000)
            except OSError as e:
                if e.errno != errno.ENOSPC:
                    raise
                compteur["réserve rendue"] += 1
                (point / "reserve").unlink()
                os.sync()
                ecrire(point / "session", b"x" * 1_000_000)
            next((point / "lest").iterdir()).unlink()
            os.sync()
        except OSError as e:
            fautes.append(f"connexion impossible : {e}")
        faire("umount", point)
    finally:
        faire("umount", point, echec=False)
        faire("dmsetup", "remove", "--retry", "f4c", echec=False)
        for x in (b, c):
            faire("losetup", "--detach", x, echec=False)
        os.unlink(ecart)
    return fautes


def promesses(attendus, marque_max):
    """Par document : la dernière version confirmée, et la suivante si la coupure tombe pendant son écriture."""
    promis = {}
    for i in sorted(attendus):
        nom, somme = attendus[i]
        if i <= marque_max:
            promis[nom] = {somme}
        elif nom in promis and i == min(k for k in attendus if k > marque_max):
            promis[nom] = promis[nom] | {somme}
    return promis


def main(coupures, graine):
    exiger_jetable()
    hasard = random.Random(graine)
    ICI.mkdir(parents=True, exist_ok=True)
    disque, base, notes, point = ICI / "disque.raw", ICI / "base.raw", ICI / "notes.raw", ICI / "monte"
    point.mkdir(exist_ok=True)
    for chemin, taille in ((disque, TAILLE_MO << 20), (base, TAILLE_MO << 20), (notes, 20 << 30)):
        chemin.unlink(missing_ok=True)
        with open(chemin, "wb") as f:
            f.truncate(taille)
    faire("modprobe", "dm-log-writes")
    faire("modprobe", "dm-snapshot")
    a, n = boucle(disque), boucle(notes)
    faire("dmsetup", "create", "f4", "--table", f"0 {TAILLE_MO * 2048} log-writes {a} {n}")
    try:
        faire("mkfs.btrfs", "-q", "-L", "abib-essai", "/dev/mapper/f4")
        faire("mount", "-t", "btrfs", "-o", "noatime,compress=zstd:1", "/dev/mapper/f4", point)
        attendus, refus, avant_terme = travailler(point, hasard)
        plein = occupation(point)
        faire("umount", point)
    finally:
        faire("umount", point, echec=False)
        faire("dmsetup", "remove", "--retry", "f4", echec=False)
        for x in (a, n):
            faire("losetup", "--detach", x, echec=False)
    entrees = list(journal(notes))
    premiere = next((i for i, e in enumerate(entrees) if e[4].startswith("fait-")), None)
    if premiere is None:
        raise Echec(f"aucun document n'a pu être écrit, {refus} refus : rien à vérifier")
    instants = sorted(hasard.sample(range(premiere, len(entrees)), min(coupures, len(entrees) - premiere)))
    r = {"noyau": os.uname().release, "graine": graine, "disque Mo": TAILLE_MO, "occupé": round(plein, 4), "refus avant 97 %, à": avant_terme, "écritures": len(entrees),
         "documents confirmés": len(attendus), "refus propres, disque plein": refus, "coupures": len(instants)}
    print(json.dumps(r, ensure_ascii=False), flush=True)
    lecture, cible = os.open(notes, os.O_RDONLY), os.open(base, os.O_RDWR)
    pose, confirme, fautes, compteur = 0, 0, {}, {"réserve rendue": 0}
    # Contrôle du banc : un disque qui ment sur ses vidages doit être pris sur le fait.
    menteurs, pris = set(range(5, len(instants), 10)), 0
    for numero, instant in enumerate(instants):
        # Un vidage confirme tout ce qui le précède. Une écriture FUA ne confirme qu'elle-même.
        sur = max((i for i in range(pose, instant) if entrees[i][2] & VIDAGE), default=pose)
        depuis = pose
        for e in entrees[pose:instant]:
            if m := re.fullmatch(r"fait-(\d+)", e[4]):
                confirme = max(confirme, int(m[1]))
        if numero in menteurs:
            pris += bool(verifier(base, entrees[depuis:instant], lecture, promesses(attendus, confirme), hasard, numero, {"réserve rendue": 0}, True))
        poser(entrees[pose:sur], lecture, cible)
        os.fsync(cible)
        pose = sur
        # Une marque posée après le dernier vidage atteste que fsync avait rendu la main : elle engage quand même.
        f = verifier(base, entrees[sur:instant], lecture, promesses(attendus, confirme), hasard, numero, compteur)
        if f:
            fautes[instant] = f
            print("FAUTE", instant, f[:4], flush=True)
    r |= compteur | {"disques menteurs pris": f"{pris} sur {len(menteurs)}", "coupures avec faute": len(fautes)}
    (ICI / "mesures.json").write_text(json.dumps(r | {"fautes": fautes}, ensure_ascii=False, indent=1), encoding="utf-8")
    print(json.dumps(r, ensure_ascii=False, indent=1))
    if pris * 2 < len(menteurs):
        raise Echec("le banc ne voit pas un disque qui ment : ses résultats ne prouvent rien")
    if fautes:
        raise Echec(f"{len(fautes)} coupures sur {len(instants)} laissent une faute")


if __name__ == "__main__":
    os.umask(0o022)
    try:
        main(*(int(x) for x in (*sys.argv[1:], *("100", "4")[len(sys.argv) - 1:])))
    except Echec as e:
        sys.exit(f"ÉCHEC {e}")
