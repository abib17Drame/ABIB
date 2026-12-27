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
import registre
from machine import Echec, exiger_jetable

FOIS = 2
# Une clé USB 2 lit environ 30 Mo par seconde. C'est la plus lente qu'on attend d'une personne.
DEBIT = 30_000_000
ORDRES = ("linux /boot/vmlinuz root=live:CDLABEL=ABIB rd.live.image enforcing=0 quiet splash "
          "console=tty0 console=ttyS0 systemd.journald.forward_to_console=1", "initrd /boot/initramfs.img", "boot")
SUIVIS = ("abib-support", "abib-ferme-installation", "abib-compositeur", "abib-barre", "abib-fond", "Startup finished", "abib-session.target")
# GRUB lit un clavier américain.
SIGNES = {" ": ("spc",), "/": ("slash",), ".": ("dot",), "=": ("equal",), ":": ("shift", "semicolon"), "_": ("shift", "minus"), "-": ("minus",)}


def ecrire(m, texte):
    for lettre in texte:
        m.touches(*SIGNES.get(lettre, ("shift", lettre.lower()) if lettre.isupper() else (lettre,)))
        time.sleep(0.06)
    m.touches("ret")
    time.sleep(1)


def demarrer_bavarde(m, *mots):
    """« Haut » arrête le compte à rebours sans changer de ligne, puis « c » ouvre la ligne de commande."""
    m.demarrer()
    for _ in range(30):
        m.touches("up")
        time.sleep(0.5)
    m.touches("c")
    time.sleep(1)
    for ordre in (" ".join((ORDRES[0], *mots)), ORDRES[1]):
        ecrire(m, ordre)
    m.photo(essai_cle.ICI / "ecran-l-grub.png")
    ecrire(m, ORDRES[-1])


def essayer(iso, fois, journal=False):
    bavarde = fois % 2 == 1
    m = essai_cle.machine(iso, essai_cle.ICI / "essai.raw")
    try:
        demarrer_bavarde(m) if bavarde else m.demarrer()
        essai_cle.ouvrir_livree(m, 50)
        if journal:
            print((m.dossier / "console.txt").read_text(errors="replace")[-60000:], flush=True)
        return None
    except Echec as e:
        m.photo(essai_cle.ICI / f"ecran-panne-{fois}.png")
        if bavarde:
            print((m.dossier / "console.txt").read_text(errors="replace")[-60000:], flush=True)
        return str(e)
    finally:
        m.couper()


def attendre(vu, delai):
    """Les secondes avant que `vu` soit vrai, ou `None`."""
    debut = time.monotonic()
    while (ecoule := time.monotonic() - debut) < delai:
        if vu():
            return round(ecoule)
        time.sleep(1)
    return None


def lente(iso, nom, *mots, ensuite=DEBIT):
    """La même ISO sur une clé lente. Rend les secondes : l'installateur, puis le bureau, puis la Recherche."""
    m, vue = essai_cle.machine(iso, essai_cle.ICI / "essai.raw", DEBIT), essai_cle.ICI / "ecran-lente.ppm"

    def choisie():
        largeur, _, points = essai_cle.voir(m, vue)
        rangees = (points[y:y + largeur * 3] for y in range(0, len(points), largeur * 3))
        return any(sum(r > 230 and 180 < v < 215 and b < 40 for r, v, b in zip(l[::3], l[1::3], l[2::3])) * 5 > largeur for l in rangees)

    try:
        demarrer_bavarde(m, *mots)
        temps = [attendre(choisie, 400)]
        m.qmp("block_set_io_throttle", device="cle", bps=0, bps_rd=ensuite, bps_wr=0, iops=0, iops_rd=0, iops_wr=0)
        for touches in (("tab", "ret"), ("ret",), ("tab", "ret")):
            time.sleep(5)
            essai_cle.touches(m, *touches)
        temps.append(attendre(lambda: essai_cle.clair(essai_cle.voir(m, vue)[2]), 300))
        essai_cle.touches(m, "meta_l")
        temps.append(attendre(lambda: essai_cle.soufre(*essai_cle.voir(m, vue)) > essai_cle.LIGNE, 120))
        m.photo(essai_cle.ICI / f"ecran-lente-{nom.split()[0]}.png")
        essai_cle.etape(f"clé lente, {nom} : installateur, bureau, Recherche, en secondes", temps)
        journal = (m.dossier / "console.txt").read_text(errors="replace").splitlines()
        print("\n".join(l[:200] for l in journal if any(mot in l for mot in SUIVIS)), flush=True)
        return temps
    finally:
        m.couper()


def main(version):
    import iso_essai  # il se sert de cet essai quand le sien échoue

    exiger_jetable()
    essai_cle.ICI.mkdir(parents=True, exist_ok=True)
    registre.ouvrir()
    iso = iso_essai.fabriquer(version)
    # Deux fois la même clé : seule la relecture change. Ce qui les sépare est donc son prix pour la personne.
    lente(iso, "avec relecture")
    lente(iso, "sans relecture", "systemd.mask=abib-support.service")
    lente(iso, "presque arrêtée", ensuite=3_000_000)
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
