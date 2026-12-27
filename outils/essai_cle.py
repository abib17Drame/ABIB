#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""« Essayer ABIB » depuis la clé, comme une personne : le clavier, et ce que l'écran montre (INS-007, SES-003).

`essayer` passe par l'ISO du banc et regarde les services. `essayer_livree` passe par l'ISO qu'on télécharge : elle n'a
aucune commande du banc, il ne reste que les touches et l'écran.

    essai_cle.py ISO           sur une machine jetable, après epreuve_installation.py
"""
import json
import subprocess
import sys
import time

from epreuve_installation import ICI, MESURES, SESSION, attendre_ecran, ecouter, ecran, etape, touches
from machine import Echec, Machine, exiger_jetable
from registre import lancer

SYSTEMD = f"{SESSION} systemctl --user"
# La Barre remplit un bord entier de l'écran. Couleur du jeton `barre`.
BARRE, HAUTEUR = bytes.fromhex("0D1B24"), 40


def choisir_l_essai(m):
    ecouter(m)
    attendre_ecran(m, "Bonjour", 120)
    touches(m, "tab", "ret")
    attendre_ecran(m, "Essaie ton clavier", 10)
    touches(m, "ret")
    attendre_ecran(m, "Que veux-tu faire", 10)
    touches(m, "tab", "ret")


def essai_rate(m):
    """Le bureau ne s'ouvre pas : un écran le dit en moins de 15 s, et la personne en sort seule."""
    debut = time.monotonic()
    m.demarrer()
    m.attendre(400)
    ecouter(m)
    attendre_ecran(m, "Bonjour", 120)
    etape("installateur, en secondes", round(time.monotonic() - debut))
    m.executer("d=/run/user/$(id -u abib)/systemd/user/abib-compositeur.service.d; runuser -u abib -- mkdir -p $d; "
               "printf '[Service]\\nExecStart=\\nExecStart=/usr/bin/false\\n' > $d/panne.conf; " + f"{SYSTEMD} daemon-reload")
    choisir_l_essai(m)
    debut = time.monotonic()
    try:
        attendre_ecran(m, "n'a pas pu s'ouvrir", 20, 1)
    finally:
        m.photo(ICI / "ecran-0-essai-rate.png")
    duree = round(time.monotonic() - debut)
    etape("essai raté, dit en secondes", duree)
    if duree > 15:
        raise Echec("INS-007 : la personne reste trop longtemps devant du noir")
    avant = m.executer("cat /proc/sys/kernel/random/boot_id")[1]
    touches(m, "ret")
    m.attendre(400)
    for _ in range(100):
        if m.executer("cat /proc/sys/kernel/random/boot_id")[1] != avant:
            return
        time.sleep(2)
        m.attendre(400)
    raise Echec("INS-007 : « Redémarrer » ne redémarre pas")


def essayer(m):
    """Le bureau s'ouvre, avec la vraie Barre, sans secours ni service en échec. La machine vient de démarrer."""
    choisir_l_essai(m)
    debut, vus = time.monotonic(), ""
    while time.monotonic() - debut < 30:
        vus = m.executer(f"{SYSTEMD} is-active abib-compositeur abib-barre abib-secours-barre")[1]
        if vus.split() == ["active", "active", "inactive"] and "Ouvrir la Recherche" in ecran(m):
            break
        time.sleep(1)
    etape("essai ouvert, en secondes", round(time.monotonic() - debut))
    m.photo(ICI / "ecran-0-essai.png")
    lu = ecran(m)
    rates = m.executer(f"{SYSTEMD} --failed --no-legend --plain")[1]
    etape("ce que l'essai montre", lu)
    if vus.split() != ["active", "active", "inactive"] or rates or "Ouvrir la Recherche" not in lu or "La Barre s'est arrêtée" in lu:
        raise Echec(f"« Essayer ABIB » : {vus.split()}, en échec : {rates or 'rien'}\n" + m.executer(
            "journalctl -b --no-pager -t abib-session -t cosmic-comp -t abib-barre -n 60 -o cat; journalctl -b --no-pager _UID=$(id -u abib) -n 40")[1])
    touches(m, "meta_l")
    attendre_ecran(m, "'Recherche'", 10)
    m.photo(ICI / "ecran-0-essai-recherche.png")


def lire_ppm(chemin):
    """Largeur, hauteur, octets : le format le plus simple de QEMU, trois octets par point."""
    octets = chemin.read_bytes()
    _, taille, _, points = octets.split(b"\n", 3)
    largeur, hauteur = map(int, taille.split())
    return largeur, hauteur, points


def barre_visible(largeur, hauteur, points):
    """Un bord porte-t-il la Barre ? Ses signes en cachent une partie : la moitié des points suffit."""
    ligne = largeur * 3
    for debut in (0, hauteur - HAUTEUR):
        bord = points[debut * ligne:(debut + HAUTEUR) * ligne]
        pris = sum(bord[i:i + 3] == BARRE for i in range(0, len(bord), 3))
        if pris * 2 > largeur * HAUTEUR:
            return True
    return False


def essayer_livree(m, attente):
    """L'ISO à télécharger, au clavier seulement. `attente` : le temps mesuré jusqu'à l'installateur, avec de la marge."""
    m.demarrer()
    time.sleep(attente)
    for nom, noms in (("langue", ("tab", "ret")), ("clavier", ("ret",)), ("choix", ("tab", "ret"))):
        m.photo(ICI / f"ecran-l-{nom}.png")
        touches(m, *noms)
        time.sleep(3)
    vue = ICI / "ecran-livree.ppm"
    debut = time.monotonic()
    while time.monotonic() - debut < 40:
        m.qmp("screendump", filename=str(vue.resolve()), format="ppm")
        if barre_visible(*lire_ppm(vue)):
            m.photo(ICI / "ecran-l-essai.png")
            etape("ISO à télécharger : la Barre, en secondes", round(time.monotonic() - debut))
            return
        time.sleep(2)
    m.photo(ICI / "ecran-l-essai.png")
    raise Echec("l'ISO à télécharger n'ouvre pas son bureau d'essai")


def machine(iso, disque):
    """Un disque vide : l'essai n'a rien à y lire, ni à y écrire."""
    disque.unlink(missing_ok=True)
    lancer("truncate", "-s", "2G", disque)
    return Machine(disque, ICI / "vm-essai", memoire=4096, cle=iso, reseau=False)


def main(iso):
    exiger_jetable()
    MESURES.update(json.loads((ICI / "mesures.json").read_text(encoding="utf-8")))
    m = machine(iso, ICI / "essai.raw")
    try:
        essai_rate(m)
        essayer(m)
    finally:
        m.couper()


if __name__ == "__main__":
    if len(sys.argv) != 2:
        sys.exit(__doc__)
    try:
        main(sys.argv[1])
    except (Echec, subprocess.CalledProcessError) as e:
        sys.exit(f"ÉCHEC {e}")
