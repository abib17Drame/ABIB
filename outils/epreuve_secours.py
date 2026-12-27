#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Épreuve du Secours : regarder sans toucher, copier, réparer, réinstaller, effacer (SEC-S1 à SEC-S5).

    epreuve_secours.py   sur une machine jetable, après epreuve_installation.py : elle reprend son disque
"""
import hashlib
import json
import os
import subprocess
import sys
import time

from epreuve_installation import ICI as INSTALLATION
from epreuve_installation import attendre_ecran, ecouter
from image import RACINE
from machine import Echec, Machine, exiger_jetable
from registre import lancer

ICI = RACINE / "sortie" / "secours"
MESURES, FAUTES = {}, []
MIO = 1 << 20
# Parle au programme en root comme le fait l'écran : une demande, puis ses réponses jusqu'à la dernière.
CLIENT = r'''
import json, socket, sys
s = socket.socket(socket.AF_UNIX); s.connect("/run/abib-secours.sock"); f = s.makefile("rw")
for d in json.loads(sys.argv[1]):
    f.write(json.dumps(d) + "\n"); f.flush()
    while True:
        r = json.loads(f.readline())
        if not (isinstance(r, dict) and next(iter(r)) in ("Etape", "Avance")):
            break
    print(json.dumps(r, ensure_ascii=False))
'''


def etape(nom, valeur):
    MESURES[nom] = valeur
    print(f"=== {nom} : {valeur}", flush=True)
    (ICI / "mesures.json").write_text(json.dumps(MESURES, ensure_ascii=False, indent=2), encoding="utf-8")


def exiger(nom, vrai, vu):
    etape(nom, "tenu" if vrai else f"RATÉ : {vu}")
    if not vrai:
        raise Echec(nom)


def empreinte(disque):
    """L'empreinte de chaque Mio qui n'est pas vide. Les blocs sont alignés : le système hôte peut déplacer les bords des
    trous du fichier, ou changer un trou en zéros, sans que le disque ait changé."""
    vus, position = {}, 0
    with open(disque, "rb") as f:
        while True:
            try:
                debut = os.lseek(f.fileno(), position * MIO, os.SEEK_DATA) // MIO
            except OSError:
                return vus
            position = max(os.lseek(f.fileno(), max(debut, position) * MIO, os.SEEK_HOLE) // MIO + 1, debut + 1)
            f.seek(debut * MIO)
            for n in range(debut, position):
                bloc = f.read(MIO)
                if bloc.strip(b"\0"):
                    vus[n] = hashlib.sha256(bloc).digest()


def intact(nom, disque, avant):
    """Compare, et dit où le disque a changé. La suite de l'épreuve n'en dépend pas : l'échec se rend à la fin."""
    apres = empreinte(disque)
    changes = sorted(n for n in avant.keys() | apres.keys() if avant.get(n) != apres.get(n))
    etape(nom, "tenu" if not changes else f"RATÉ : {len(changes)} Mio changés, aux places {changes[:20]}")
    if changes:
        FAUTES.append(nom)
        print(subprocess.run(["sfdisk", "-l", disque], check=False, capture_output=True, text=True).stdout, flush=True)
    return apres


def ecritures(m):
    """Les écritures reçues par le disque malade depuis le démarrage, selon le noyau de la machine."""
    etape("écritures sur le disque malade", m.executer(
        "for d in /sys/class/block/vda*; do echo $(basename $d) $(awk '{print $5, $7}' $d/stat) $(cat $d/ro); done; "
        "journalctl -b --no-pager | grep -iE 'vda|btrfs|ext4|recover' | tail -30")[1])


def dire(m, *demandes, delai=600):
    code, sortie = m.executer(f"python3 - <<'FIN' '{json.dumps(demandes, ensure_ascii=False)}'\n{CLIENT}\nFIN", delai)
    if code:
        raise Echec(f"{sortie}\n{m.executer('journalctl -b --no-pager -u abib-secours@* | tail -60')[1]}")
    return [json.loads(l) for l in sortie.splitlines()]


def allumer(m, phrase=None, menu=False):
    m.demarrer()
    if menu:
        # Le menu reste deux secondes. La touche S choisit le Secours.
        for _ in range(30):
            m.touches("s")
            time.sleep(0.4)
    if phrase:
        time.sleep(23 if menu else 35)
        # Des « s » tapés pour le menu ont pu finir dans le champ de la phrase.
        for _ in range(35 if menu else 0):
            m.touches("backspace")
        m.photo(ICI / f"ecran-phrase-{'menu' if menu else 'normal'}.png")
        m.taper(phrase)
        m.touches("ret")
    m.attendre(400)


def peupler(m):
    """Deux comptes et leurs fichiers, avec un droit et un attribut à retrouver, puis une coupure en pleine écriture."""
    m.executer(r"""set -e
for i in $(seq 60); do grep -q abib-secours /boot/grub2/custom.cfg && break; sleep 2; done
useradd -m -G wheel -c Awa awa; useradd -m -c Moussa moussa
echo awa:motdepasse | chpasswd
for c in awa moussa; do install -d -o $c -g $c /var/home/$c/Documents; done
cd /var/home/awa/Documents
for i in $(seq 400); do head -c $((i * 37)) /dev/urandom > "note $i.txt"; done
ln "note 1.txt" lien-dur; ln -s "note 2.txt" lien; setfacl -m u:moussa:r "note 3.txt"
chown -Rh awa:awa .; echo secret > /var/home/moussa/Documents/a-moi; chown moussa:moussa /var/home/moussa/Documents/a-moi
sync""", 200)
    etape("menu", m.executer("cat /boot/grub2/custom.cfg; ls -l /sysroot/ostree/abib-secours")[1])
    m.executer("systemd-run --quiet bash -c 'while :; do head -c 9000 /dev/urandom > /var/home/awa/brouillon; sync /var/home/awa/brouillon; done'")
    time.sleep(3)


def main():
    exiger_jetable()
    ICI.mkdir(parents=True, exist_ok=True)
    phrase = (INSTALLATION / "phrase").read_text(encoding="utf-8")
    disque, cle = INSTALLATION / "disque.raw", next((RACINE / "sortie").rglob("*.iso"))
    usb = ICI / "usb.raw"
    lancer("truncate", "-s", "8G", usb)
    lancer("mkfs.vfat", "-F", "32", "-n", "SORTIE", usb)
    m = Machine(disque, INSTALLATION / "vm", memoire=6144)
    try:
        allumer(m, phrase)
        peupler(m)
        m.couper()

        avant = empreinte(disque)
        m.cle, m.usb = cle, usb
        allumer(m)
        vue = dire(m, "Regarder")[0]["Vue"]
        volume, vers = vue["volumes"][0]["noyau"], vue["sorties"][0]["noyau"]
        ouvrir = {"Ouvrir": {"volume": volume, "secret": phrase}}
        faux = dire(m, {"Ouvrir": {"volume": volume, "secret": "pas la bonne phrase"}}, "Verifier", "Reparer",
                    {"Effacer": {"secret": "x", "recopie": "x"}})
        exiger("SEC-S5 sans la phrase, rien", faux == [{"Erreur": "rate-phrase"}] + [{"Erreur": "rate-ferme"}] * 3, faux)
        vu = dire(m, ouvrir, "Verifier", {"Copier": {"comptes": ["awa", "moussa"], "vers": vers}}, {"Rapport": {"vers": vers}})
        etape("ouverture et vérification", vu[:2])
        exiger("SEC-S2 copie", "Copie" in vu[2] and vu[2]["Copie"]["illisibles"] == 0 and vu[2]["Copie"]["fichiers"] >= 402, vu[2])
        etape("ce que le noyau a refusé", m.executer("journalctl -k -b --no-pager | grep -iE 'read-only|write' | tail -5")[1])
        ecritures(m)
        m.couper()
        avant = intact("SEC-S1 aucun octet changé, depuis la clé", disque, avant)

        # Le même Secours, choisi au menu de démarrage du disque.
        m.cle = m.usb = None
        allumer(m, phrase, menu=True)
        exiger("le menu ouvre le Secours", m.executer("grep -c abib.secours /proc/cmdline")[1] == "1", m.executer("cat /proc/cmdline")[1])
        time.sleep(10)
        m.photo(ICI / "ecran-secours-menu.png")
        # La prise ne sert qu'un écran à la fois, et il est ouvert : l'épreuve prend sa place après la photo.
        libre = m.executer("systemctl stop cosmic-greeter; for i in $(seq 40); do "
                           "systemctl list-units --no-legend 'abib-secours@*' | grep -q . || exit 0; sleep 0.5; done; exit 1", 60)[0]
        exiger("l'écran fermé rend la main", libre == 0, "la connexion de l'écran reste ouverte")
        etape("Secours du menu", dire(m, {"Ouvrir": {"volume": volume, "secret": ""}}, "Verifier"))
        etape("services en échec", m.executer("systemctl --failed --no-legend --plain")[1])
        ecritures(m)
        m.couper()
        intact("SEC-S1 aucun octet changé, depuis le menu", disque, avant)

        # Un autre système a pris la place : plus d'entrée dans le micrologiciel, plus de fichiers sur l'ESP.
        m.cle = cle
        m.variables.unlink()
        m = Machine(disque, INSTALLATION / "vm", memoire=6144, cle=cle)
        allumer(m)
        m.executer(f"d=$(lsblk -nrpo NAME,PARTTYPE | awk '/c12a7328/ && /vda/ {{print $1}}'); blockdev --setrw /dev/vda $d; mkdir -p /mnt/e; "
                   "mount $d /mnt/e; mkdir -p /mnt/e/EFI/Microsoft/Boot; echo w > /mnt/e/EFI/Microsoft/Boot/bootmgfw.efi; "
                   "rm -rf /mnt/e/EFI/fedora /mnt/e/EFI/BOOT; umount /mnt/e")
        vu = dire(m, ouvrir, "Verifier", "Reparer")
        exiger("SEC-S3 la panne est vue, puis réparée", vu[1] == {"Constats": ["Demarrage"]} and vu[2] == "Fait", vu)
        etape("micrologiciel", m.executer("efibootmgr")[1])
        m.couper()
        m.cle = None
        allumer(m, phrase)
        exiger("SEC-S3 ABIB redémarre, Windows est intact",
               m.executer("cat /boot/efi/EFI/Microsoft/Boot/bootmgfw.efi")[1] == "w", "fichier de Windows absent")

        preuve = ("cd /var/home && find . -type f -print0 | sort -z | xargs -0 sha256sum | sha256sum; find . | wc -l; "
                  "stat -c '%n %u %g %a %C' awa awa/Documents 'awa/Documents/note 3.txt' moussa moussa/Documents/a-moi; "
                  "getfacl -p 'awa/Documents/note 3.txt'")
        temoin = m.executer(preuve)[1]
        m.executer("sync")
        m.couper()
        m.cle = cle
        allumer(m)
        vu = dire(m, ouvrir, {"Reinstaller": {"secret": phrase, "langue": "fr_FR.UTF-8", "clavier": "fr-oss"}}, delai=1800)
        if vu[1] != "Fait":
            print(m.executer("grep -H luks- /proc/[0-9]*/mountinfo | sort -u -k5,5 | cut -c1-200 | head -30; tail -n 40 /tmp/ks-script-*.log; grep -vE 'DEBUG|DBG' /tmp/storage.log | tail -80; grep -v udevadm /tmp/program.log | tail -60; tail -n 60 /tmp/anaconda.log; journalctl -b --no-pager -u 'abib-secours@*' | grep -v Anaconda.Modules | tail -80", 60)[1])
        exiger("SEC-S4 réinstallation", vu[1] == "Fait", vu)
        m.couper()
        m.cle = None
        allumer(m, phrase)
        apres = m.executer(preuve)[1]
        exiger("SEC-S4 les fichiers sont les mêmes", apres == temoin, f"{temoin}\n---\n{apres}")
        exiger("SEC-S4 chacun chez soi", m.executer("runuser -u awa -- cat /var/home/moussa/Documents/a-moi")[0] != 0, "awa lit moussa")
        etape("comptes", m.executer("getent passwd awa moussa; id awa; passwd -S awa")[1])
        m.executer("sync")
        m.couper()

        m.cle = cle
        allumer(m)
        nom = vue["volumes"][0]["nom"]
        vu = dire(m, ouvrir, {"Effacer": {"secret": phrase, "recopie": "autre"}}, {"Effacer": {"secret": phrase, "recopie": nom}}, "Regarder")
        etape("après l'effacement", m.executer("lsblk -o NAME,FSTYPE,LABEL,RO; wipefs /dev/vda3; journalctl -b --no-pager -o cat -u 'abib-secours@*' | tail -8")[1])
        exiger("effacer demande le nom, puis efface", vu[1] == {"Erreur": "refus-recopie"} and vu[2] == "Fait"
               and vu[3]["Vue"]["volumes"] == [], vu)
        ecouter(m)
        attendre_ecran(m, "Bonjour", 120)
        if FAUTES:
            raise Echec(" ; ".join(FAUTES))
    except Echec:
        if m.processus and m.processus.poll() is None:
            m.photo(ICI / "ecran-rate.png")
        raise
    finally:
        m.couper()


if __name__ == "__main__":
    try:
        main()
    except (Echec, subprocess.CalledProcessError) as e:
        sys.exit(f"ÉCHEC {e}")
