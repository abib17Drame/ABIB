#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Épreuve du Secours : regarder sans toucher, copier, réparer, réinstaller, effacer (SEC-S1 à SEC-S5).

    epreuve_secours.py   sur une machine jetable, après epreuve_installation.py : elle reprend son disque
"""
import errno
import hashlib
import json
import os
import subprocess
import sys
import time

import juges
from epreuve_installation import ICI as INSTALLATION
from epreuve_installation import attendre_ecran, ecouter
from image import RACINE
from machine import Echec, Machine, exiger_jetable
from registre import lancer

ICI = RACINE / "sortie" / "secours"
MESURES, FAUTES = {}, []
MIO = 1 << 20
# Ce qu'il faut lire quand Anaconda ou la suite s'arrête.
PANNE = ("grep -H luks- /proc/[0-9]*/mountinfo | sort -u -k5,5 | cut -c1-200 | head -30; tail -n 40 /tmp/ks-script-*.log; "
         "grep -vE 'DEBUG|DBG' /tmp/storage.log | tail -80; grep -v udevadm /tmp/program.log | tail -60; "
         "tail -n 60 /tmp/anaconda.log; journalctl -b --no-pager -u 'abib-secours@*' -u 'abib-installation@*' | grep -v Anaconda.Modules | tail -80")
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
            except OSError as e:
                if e.errno == errno.ENXIO:
                    return vus
                if e.errno not in (errno.EINVAL, errno.EOPNOTSUPP):
                    raise
                # Ce système de fichiers ne montre pas ses trous : tout se lit.
                debut, fin = position, -(-os.fstat(f.fileno()).st_size // MIO)
                if debut >= fin:
                    return vus
                f.seek(debut * MIO)
                for n in range(debut, fin):
                    bloc = f.read(MIO)
                    if bloc.strip(b"\0"):
                        vus[n] = hashlib.sha256(bloc).digest()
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
    """Deux comptes et leurs fichiers, avec un droit et un attribut à retrouver, puis une coupure en pleine écriture.

    Rend les documents attendus et leur empreinte, notés avant que le Secours ne tourne."""
    code, sortie = m.executer(r"""set -e
for i in $(seq 60); do grep -q abib-secours /boot/grub2/custom.cfg && break; sleep 2; done
useradd -m -G wheel -c Awa awa > /dev/null; useradd -m -c Moussa moussa > /dev/null
echo awa:motdepasse | chpasswd > /dev/null 2>&1
for c in awa moussa; do install -d -o $c -g $c /var/home/$c/Documents; done
cd /var/home/awa/Documents
for i in $(seq 400); do head -c $((i * 37)) /dev/urandom > "note $i.txt"; done
ln "note 1.txt" lien-dur; ln -s "note 2.txt" lien; setfacl -m u:moussa:r "note 3.txt"
chown -Rh awa:awa .; echo secret > /var/home/moussa/Documents/a-moi; chown moussa:moussa /var/home/moussa/Documents/a-moi
getfacl -p "note 3.txt" | grep -q '^user:moussa:r--$'
sync; cd /var/home; sha256sum awa/Documents/note*.txt awa/Documents/lien-dur moussa/Documents/a-moi""", 200)
    if code:
        raise Echec(f"documents non préparés : {sortie[-600:]}")
    attendus = juges.sommes(sortie)
    exiger("les documents d'essai sont tous là", len(attendus) == 402, len(attendus))
    etape("menu", m.executer("cat /boot/grub2/custom.cfg; ls -l /sysroot/ostree/abib-secours*")[1])
    m.executer("systemd-run --quiet bash -c 'while :; do head -c 9000 /dev/urandom > /var/home/awa/brouillon; sync /var/home/awa/brouillon; done'")
    time.sleep(3)
    return attendus


def copies(usb, attendus):
    """SEC-S2 : la clé USB est rouverte ici, machine éteinte. Seuls les fichiers qu'elle porte comptent."""
    vue = ICI / "usb"
    vue.mkdir(exist_ok=True)
    lancer("mount", "-o", "ro,loop", usb, vue)
    try:
        rangees = [d for d in vue.iterdir() if d.is_dir() and d.name.startswith("ABIB")]
        if len(rangees) != 1:
            return [f"un seul dossier attendu : {[d.name for d in rangees]}"]
        # Le reste du dossier personnel vient aussi. Il change pendant l'essai : seuls les documents se comparent.
        trouves = {n: e for n, e in juges.dossier(rangees[0]).items() if "/Documents/" in n}
        return juges.ecarts(attendus, trouves)
    finally:
        lancer("umount", vue)


def preuve(m):
    """Les fichiers, leurs droits et leurs noms, dans un ordre qui ne change pas."""
    code, sortie = m.executer(
        "set -eo pipefail; cd /var/home && find . -type f -print0 | sort -z | xargs -0 sha256sum | sha256sum; find . | wc -l; "
        "stat -c '%n %u %g %a %C' awa awa/Documents 'awa/Documents/note 3.txt' moussa moussa/Documents/a-moi; getfacl -p 'awa/Documents/note 3.txt'")
    if code or "user:moussa:r--" not in sortie:
        raise Echec(f"la preuve ne se lit pas : {sortie[-600:]}")
    return sortie


def poser(m, choix):
    """Parle à l'installateur comme son écran, et rend sa dernière réponse."""
    code, sortie = m.executer(f"""python3 - <<'FIN' '{json.dumps(choix)}'
import json, socket, sys
s = socket.socket(socket.AF_UNIX); s.connect("/run/abib-installation.sock"); f = s.makefile("rw")
f.write(sys.argv[1] + chr(10)); f.flush()
print([json.loads(l) for l in f if "etape" not in l][-1])
FIN""", 1800)
    return sortie if code == 0 else f"code {code} : {sortie}"


def a_cote(m, disque, cle, phrase):
    """Un voisin chiffré, avec sa partition `boot` et son menu : ABIB s'installe, puis se réinstalle, sans y toucher."""
    code, dit = m.executer(f"""set -e
for d in /dev/vda*; do blockdev --setrw $d; done
wipefs -aq /dev/vda
printf 'label: gpt\\n,1G,U\\n,2G,L\\n,8G,L\\n' | sfdisk -q --wipe always --wipe-partitions always /dev/vda
udevadm settle
mkfs.vfat -F 32 /dev/vda1 >/dev/null
mkfs.ext4 -qL boot /dev/vda2
printf %s '{phrase}' | cryptsetup luksFormat -q --key-file - /dev/vda3
mkdir -p /mnt/e; mount /dev/vda2 /mnt/e; echo voisin > /mnt/e/vmlinuz; umount /mnt/e
mount /dev/vda1 /mnt/e; mkdir -p /mnt/e/EFI/fedora
echo "search --no-floppy --root-dev-only --fs-uuid --set=dev $(blkid -s UUID -o value /dev/vda2)" > /mnt/e/EFI/fedora/grub.cfg
umount /mnt/e; sync; udevadm trigger --settle --action=change /dev/vda1 /dev/vda2 /dev/vda3
lsblk -Jbo NAME,SIZE,START,MODEL,SERIAL,ROTA /dev/vda""", 180)
    if code:
        raise Echec(f"voisin : {dit}")
    vda = json.loads(dit[dit.index("{"):])["blockdevices"][0]
    fin = max(p["start"] * 512 + p["size"] for p in vda["children"])
    clef = "cbde-fghi-jkln-rtuv-cbde-fghi-jkln-rtuv"
    # virtio se dit tournant sans donner de vitesse : l'installateur ne le croit pas, son écran non plus (MAT-002).
    choix = {"disque": {"noyau": "vda", "modele": (vda["model"] or "").strip(), "serie": (vda["serial"] or "").strip(), "taille": vda["size"],
                        "externe": False, "support": False, "mecanique": False, "contenus": ["Linux"], "occupe": sum(p["size"] for p in vda["children"]),
                        "libre": vda["size"] - MIO - fin, "esp": "vda1", "gpt": True, "reprise": None},
             "mode": "ACote", "recopie": "", "phrase": phrase, "cle": clef, "cle_retapee": clef,
             "langue": "fr_FR.UTF-8", "clavier": "fr-oss"}

    def voisin():
        """Chaque octet de ses deux partitions, et leur place dans la table."""
        code, lu = m.executer("set -eo pipefail; sha256sum /dev/vda2 /dev/vda3; sfdisk -d /dev/vda | grep -E '^/dev/vda[123] '", 600)
        if code or lu.count("\n") != 4:
            raise Echec(f"le voisin ne se lit pas : {lu}")
        return lu

    # L'installateur refuse tant que la clé n'est pas relue en entier (INS-008).
    if m.executer("for i in $(seq 240); do [ -e /run/abib-support-sain ] && exit 0; sleep 5; done; exit 1", 1250)[0]:
        raise Echec("la clé ne se dit pas saine")
    avant = voisin()
    etape("le voisin", avant)
    lu = poser(m, choix)
    exiger("INS-009 un Fedora voisin fait refuser", "refus-voisin" in lu and voisin() == avant, lu)
    # Le même disque, avec Ubuntu : son menu est ailleurs, mais ostree le voit (ADR-069).
    code, son_menu = m.executer("set -e; mount /dev/vda1 /mnt/e; mv /mnt/e/EFI/fedora /mnt/e/EFI/ubuntu; cat /mnt/e/EFI/ubuntu/grub.cfg; umount /mnt/e; sync")
    if code or "search" not in son_menu:
        raise Echec(f"menu du voisin : {son_menu}")
    lu = poser(m, choix)
    if "fini" not in lu:
        print(m.executer(PANNE, 60)[1])
    exiger("INS-S7 installé à côté", "fini" in lu, lu)
    exiger("INS-009 le voisin n'a pas changé", voisin() == avant, "ses partitions ont changé")

    def demarrer(nom):
        m.couper()
        m.cle = None
        allumer(m, phrase)
        etape(nom, m.executer("lsblk -o NAME,SIZE,FSTYPE,LABEL,MOUNTPOINTS")[1])
        ubuntu = m.executer("cat /boot/efi/EFI/ubuntu/grub.cfg")
        exiger(f"{nom} : le menu d'Ubuntu reste", ubuntu == (0, son_menu), ubuntu)

    demarrer("INS-S7 ABIB démarre à côté")
    m.executer("useradd -m -c Awa awa; echo garde > /var/home/awa/note; chown awa:awa /var/home/awa/note; sync")
    m.couper()
    m.cle = cle
    allumer(m)
    volumes = dire(m, "Regarder")[0]["Vue"]["volumes"]
    noyau = next(v["noyau"] for v in volumes if v["noyau"] != "vda3")
    # Un Fedora posé après ABIB a pris le dossier commun. Puis il part, et tout redevient possible.
    menu = "mkdir -p /mnt/e; blockdev --setrw /dev/vda /dev/vda1; mount /dev/vda1 /mnt/e; cd /mnt/e/EFI/fedora; "
    ferme = "; cd /; umount /mnt/e; sync; blockdev --setro /dev/vda1 /dev/vda"
    m.executer(menu + "cp grub.cfg /run/notre.cfg; cp ../ubuntu/grub.cfg grub.cfg" + ferme)
    esp = m.executer("sha256sum /dev/vda1", 120)[1]
    vu = dire(m, {"Ouvrir": {"volume": noyau, "secret": phrase}}, "Reparer",
              {"Reinstaller": {"secret": phrase, "langue": "fr_FR.UTF-8", "clavier": "fr-oss"}}, delai=1800)
    exiger("INS-009 le Secours refuse aussi", vu[1:] == [{"Erreur": "refus-voisin"}] * 2, vu)
    exiger("INS-009 un refus n'écrit rien", m.executer("sha256sum /dev/vda1", 120)[1] == esp, "l'ESP a changé")
    m.executer(menu + "cp /run/notre.cfg grub.cfg" + ferme)
    # Sans versions à démarrer, remettre l'ESP ne réparerait rien : le Secours le dit.
    boot = m.executer("lsblk -nrpo NAME,LABEL /dev/vda | awk '$2 == \"boot\" && $1 != \"/dev/vda2\" {print $1}'")[1]
    bouger = "blockdev --setrw /dev/vda {0}; mount {0} /mnt/e; mv /mnt/e/{1} /mnt/e/{2}; umount /mnt/e; sync; blockdev --setro {0} /dev/vda"
    m.executer(bouger.format(boot, "loader", "ailleurs"))
    vu = dire(m, {"Ouvrir": {"volume": noyau, "secret": phrase}}, "Reparer")
    exiger("SEC-003 pas de fausse réparation", vu[1] == {"Erreur": "rate-boot"}, vu)
    m.executer(bouger.format(boot, "ailleurs", "loader"))
    refaire = [{"Ouvrir": {"volume": noyau, "secret": phrase}},
               {"Reinstaller": {"secret": phrase, "langue": "fr_FR.UTF-8", "clavier": "fr-oss"}}]
    # Anaconda échoue une fois notre partition reformatée : l'ancien système revient, et il démarre sans la clé (C1).
    tenue = "for i in $(seq 240); do [ -e /run/abib-support-sain ] && exit 0; sleep 5; done; exit 1"
    exiger("la clé relue", m.executer(tenue, 1250)[0] == 0, "la clé ne se dit pas saine")
    identite = m.executer(f"blkid -p -s UUID -o value {boot}")[1]

    def echouer(nom):
        code, lu = m.executer(f"""cat > /run/client.py <<'FIN'\n{CLIENT}\nFIN
systemd-run --quiet --unit=essai-echec -p StandardOutput=file:/run/echec.txt python3 /run/client.py '{json.dumps(refaire)}'
for i in $(seq 1200); do [ "$(blkid -p -s LABEL -o value {boot})" = abib-refaite ] && break; sleep 0.5; done
for i in $(seq 1200); do pkill -KILL -f '[o]stree.*container.*deploy' && break; sleep 0.5; done || exit 1
for i in $(seq 600); do systemctl is-active --quiet essai-echec || break; sleep 1; done; tail -n 1 /run/echec.txt""", 1900)
        if '"rate-reinstaller"' not in lu:
            print(m.executer(PANNE, 60)[1])
        exiger(f"{nom} se dit, et l'ancien système revient", code == 0 and '"rate-reinstaller"' in lu, lu)
        exiger(f"{nom} : le démarrage d'avant est revenu", m.executer(f"blkid -p -s UUID -o value {boot}")[1] == identite, "autre identité")
        demarrer(f"{nom} : ABIB démarre encore")
        exiger(f"{nom} : le document est resté", m.executer("cat /var/home/awa/note")[1] == "garde", "note absente")
        m.couper()
        m.cle = cle
        allumer(m)

    echouer("SEC-004 une pose ratée")
    # Le courant part pendant la pose, une fois notre partition reformatée. Puis on recommence.
    code, lu = m.executer(f"""cat > /run/client.py <<'FIN'\n{CLIENT}\nFIN
systemd-run --quiet --unit=essai-coupure python3 /run/client.py '{json.dumps(refaire)}'
for i in $(seq 1200); do [ "$(blkid -p -s LABEL -o value {boot})" = abib-refaite ] && sleep 15 && exit 0; sleep 0.5; done; exit 1""", 900)
    exiger("SEC-S4 coupée pendant la pose", code == 0, lu)
    m.couper()
    allumer(m)
    volumes = dire(m, "Regarder")[0]["Vue"]["volumes"]
    exiger("SEC-S4 les deux disques chiffrés sont là", {"vda3", noyau} <= {v["noyau"] for v in volumes}, volumes)
    # La reprise échoue à son tour : /boot est déjà refaite, seule la copie gardée peut encore la rendre.
    exiger("la clé relue après la coupure", m.executer(tenue, 1250)[0] == 0, "la clé ne se dit pas saine")
    echouer("SEC-004 une pose coupée puis ratée")
    vu = dire(m, *refaire, delai=1800)
    if vu[1] != "Fait":
        print(m.executer(PANNE, 60)[1])
    exiger("C1 réinstallé à côté", vu[1] == "Fait", vu)
    exiger("C1 le voisin n'a toujours pas changé", voisin() == avant, "ses partitions ont changé")
    demarrer("C1 ABIB démarre encore")
    exiger("C1 le document est là", m.executer("cat /var/home/awa/note")[1] == "garde", "note absente")
    return m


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
        attendus = peupler(m)
        m.couper()

        avant = empreinte(disque)
        m.cle, m.usb = cle, usb
        allumer(m)
        vue = dire(m, "Regarder")[0]["Vue"]
        volume, vers = vue["volumes"][0]["noyau"], vue["sorties"][0]["id"]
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
        fautes = copies(usb, attendus)
        exiger("SEC-S2 chaque document est sur la clé, entier et chez son propriétaire", not fautes, fautes[:20])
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

        temoin = preuve(m)
        m.executer("sync")
        m.couper()
        m.cle = cle
        allumer(m)
        vu = dire(m, ouvrir, {"Reinstaller": {"secret": phrase, "langue": "fr_FR.UTF-8", "clavier": "fr-oss"}}, delai=1800)
        if vu[1] != "Fait":
            print(m.executer(PANNE, 60)[1])
        exiger("SEC-S4 réinstallation", vu[1] == "Fait", vu)
        m.couper()
        m.cle = None
        allumer(m, phrase)
        apres = preuve(m)
        exiger("SEC-S4 les fichiers sont les mêmes", apres == temoin, f"{temoin}\n---\n{apres}")
        exiger("SEC-S4 le fichier privé est là", m.executer("cat /var/home/moussa/Documents/a-moi") == (0, "secret"), "a-moi absent ou changé")
        lu = m.executer("LC_ALL=C runuser -u awa -- cat /var/home/moussa/Documents/a-moi 2>&1")
        exiger("SEC-S4 chacun chez soi", juges.acces_refuse(*lu), lu)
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
        m = a_cote(m, disque, cle, phrase)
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
