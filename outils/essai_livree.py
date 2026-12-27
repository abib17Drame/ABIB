#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""L'ISO à télécharger, seule et plusieurs fois (INS-007, SES-003). Un essai court, pour chercher une panne rare.

    essai_livree.py VERSION   sur une machine jetable, après image.py construire

Elle n'a aucune commande du banc. Une fois sur deux, GRUB reçoit donc au clavier de quoi écrire le journal sur la prise série.
"""
import subprocess
import sys
import time

import essai_cle
import iso_essai
import registre
from machine import Echec, exiger_jetable

FOIS = 4
ORDRES = ("linux /boot/vmlinuz root=live:CDLABEL=ABIB rd.live.image enforcing=0 quiet splash "
          "console=tty0 console=ttyS0 systemd.journald.forward_to_console=1", "initrd /boot/initramfs.img", "boot")
# GRUB lit un clavier américain.
SIGNES = {" ": ("spc",), "/": ("slash",), ".": ("dot",), "=": ("equal",), ":": ("shift", "semicolon"), "_": ("shift", "minus")}


def ecrire(m, texte):
    for lettre in texte:
        m.touches(*SIGNES.get(lettre, ("shift", lettre.lower()) if lettre.isupper() else (lettre,)))
        time.sleep(0.06)
    m.touches("ret")
    time.sleep(1)


def demarrer_bavarde(m):
    """« Haut » arrête le compte à rebours sans changer de ligne, puis « c » ouvre la ligne de commande."""
    m.demarrer()
    for _ in range(30):
        m.touches("up")
        time.sleep(0.5)
    m.touches("c")
    time.sleep(1)
    for ordre in ORDRES[:-1]:
        ecrire(m, ordre)
    m.photo(essai_cle.ICI / "ecran-l-grub.png")
    ecrire(m, ORDRES[-1])


def essayer(iso, fois):
    bavarde = fois % 2 == 1
    m = essai_cle.machine(iso, essai_cle.ICI / "essai.raw")
    try:
        demarrer_bavarde(m) if bavarde else m.demarrer()
        essai_cle.ouvrir_livree(m, 50)
        return None
    except Echec as e:
        m.photo(essai_cle.ICI / f"ecran-panne-{fois}.png")
        if bavarde:
            print((m.dossier / "console.txt").read_text(errors="replace")[-60000:], flush=True)
        return str(e)
    finally:
        m.couper()


def main(version):
    exiger_jetable()
    essai_cle.ICI.mkdir(parents=True, exist_ok=True)
    registre.ouvrir()
    iso = iso_essai.fabriquer(version)
    pannes = {fois: panne for fois in range(FOIS) if (panne := essayer(iso, fois))}
    for fois, panne in pannes.items():
        print(f"=== essai {fois} : {panne}", flush=True)
    if pannes:
        raise Echec(f"{len(pannes)} essais ratés sur {FOIS}")


if __name__ == "__main__":
    if len(sys.argv) != 2:
        sys.exit(__doc__)
    try:
        main(sys.argv[1])
    except (Echec, subprocess.CalledProcessError) as e:
        sys.exit(f"ÉCHEC {e}")
