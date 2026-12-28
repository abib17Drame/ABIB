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
from pathlib import Path

from epreuve_installation import ICI, MESURES, SESSION, attendre_ecran, ecouter, ecran, etape, ouvrir_sans_reseau, touches
from machine import Echec, Machine, exiger_jetable
from registre import lancer

SYSTEMD = f"{SESSION} systemctl --user"
# La moitié de la ligne choisie de la Recherche : 620 sur 60 points.
LIGNE = 18000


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
    if barres := m.executer("ps -eo args= | grep -E '[c]osmic-(panel|launcher|notif)|[a]bib-barre'")[1]:
        raise Echec(f"SES-002 : une barre tourne par-dessus l'installateur\n{barres}")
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
    touches(m, "esc")
    ouvrir_sans_reseau(m, SESSION, "ecran-0-essai")


def lire_ppm(chemin):
    """Largeur, hauteur, octets : le format le plus simple de QEMU, trois octets par point.

    QEMU remplit chaque rangée jusqu'à un multiple de quatre octets, contre la définition du format : on les retire."""
    octets = chemin.read_bytes()
    _, taille, _, points = octets.split(b"\n", 3)
    largeur, hauteur = map(int, taille.split())
    pas = len(points) // hauteur
    return largeur, hauteur, b"".join(points[y * pas:y * pas + largeur * 3] for y in range(hauteur))


def soufre(largeur, hauteur, points):
    """Les points soufre de la moitié basse, sur les seules rangées qui en sont pleines : la ligne choisie de la
    Recherche. Le demi-cercle du fond est du même jaune, mais trois fois moins large."""
    total = 0
    for y in range(hauteur // 2, hauteur):
        rangee = points[largeur * y * 3:largeur * (y + 1) * 3]
        jaunes = sum(r > 230 and 180 < v < 215 and b < 40 for r, v, b in zip(rangee[::3], rangee[1::3], rangee[2::3]))
        total += jaunes if jaunes * 3 > largeur else 0
    return total


def voir(m, vue):
    m.qmp("screendump", filename=str(vue.resolve()), format="ppm")
    return lire_ppm(vue)


def clair(points):
    """Le bureau s'ouvre de jour, l'installateur reste de nuit, et un écran sans rien est gris sombre."""
    echantillon = points[::997]
    return sum(echantillon) / len(echantillon) > 120


def bureau_a_l_ecran(m, vue):
    """Les secondes avant de voir le bureau, sans toucher à rien. `None` : il n'est pas venu en une minute."""
    debut = time.monotonic()
    while time.monotonic() - debut < 60:
        if clair(voir(m, vue)[2]):
            return round(time.monotonic() - debut)
        if round(time.monotonic() - debut) % 5 == 0:
            temoigner(m)
        time.sleep(1)
    return None


def temoigner(m):
    """L'écran se fait attendre : la clé lit-elle encore, et le banc suit-il ? Sans cela, un écran gris ne dit rien de sa cause."""
    lus = {b["device"]: (b["stats"]["rd_bytes"] // 1_000_000, b["stats"]["rd_total_time_ns"] // 1_000_000) for b in m.qmp("query-blockstats")}
    pression = Path("/proc/pressure/io").read_text(encoding="utf-8").splitlines()[0]
    libre = next(l for l in Path("/proc/meminfo").read_text(encoding="utf-8").splitlines() if l.startswith("Cached"))
    print(f"attente : clé {lus.get('cle')} (Mo lus, ms de lecture), processeurs {m.qmp('query-status')['status']}, {pression}, {libre}", flush=True)


def chercher(m, vue, avant):
    """La Recherche a dix secondes pour montrer sa ligne."""
    for _ in range(10):
        if soufre(*voir(m, vue)) > avant + LIGNE:
            return
        time.sleep(1)


def essayer_livree(m, attente):
    """L'ISO à télécharger, au clavier seulement. `attente` : le temps mesuré jusqu'à l'installateur, avec de la marge."""
    m.demarrer()
    ouvrir_livree(m, attente)


def ouvrir_livree(m, attente):
    """La suite, quand la machine est déjà partie."""
    time.sleep(attente)
    for nom, noms in (("langue", ("tab", "ret")), ("clavier", ("ret",)), ("choix", ("tab", "ret"))):
        m.photo(ICI / f"ecran-l-{nom}.png")
        touches(m, *noms)
        time.sleep(3)
    vue, vus = ICI / "ecran-livree.ppm", []
    duree = bureau_a_l_ecran(m, vue)
    # Avant la première touche : c'est là que l'écran est redevenu gris, dans l'épreuve 52129798183.
    if duree is not None and (seconde := reste_a_l_ecran(m, vue)) is not None:
        raise Echec(f"SES-003 : le bureau d'essai a disparu après {seconde} s sans toucher à rien")
    # Super ouvre la Recherche : elle n'apparaît que si la vraie Barre tourne, et l'installateur n'y répond pas.
    for nom in ("essai", "recherche"):
        m.photo(ICI / f"ecran-l-{nom}.png")
        vus.append(soufre(*voir(m, vue)))
        if nom == "essai":
            touches(m, "meta_l")
            chercher(m, vue, vus[0])
    etape("points soufre avant et après Super", vus)
    etape("bureau d'essai à l'écran, en secondes", duree)
    if duree is None or duree > 15:
        raise Echec("SES-003 : la personne reste devant un écran vide, sans toucher à rien")
    if vus[1] < vus[0] + LIGNE:
        raise Echec("l'ISO à télécharger n'ouvre pas son bureau d'essai")


def reste_a_l_ecran(m, vue):
    """Une personne qui lit ne touche à rien. Le bureau reste. Rend la seconde où il a disparu, ou `None`."""
    debut = time.monotonic()
    while (ecoule := time.monotonic() - debut) < 60:
        if not clair(voir(m, vue)[2]):
            m.photo(ICI / "ecran-l-disparu.png")
            return round(ecoule)
        time.sleep(1)
    return None


def machine(iso, disque, debit=None):
    """Un disque vide : l'essai n'a rien à y lire, ni à y écrire."""
    disque.unlink(missing_ok=True)
    lancer("truncate", "-s", "2G", disque)
    return Machine(disque, ICI / "vm-essai", memoire=4096, cle=iso, reseau=False, debit=debit)


def main(iso):
    exiger_jetable()
    MESURES.update(json.loads((ICI / "mesures.json").read_text(encoding="utf-8")))
    m = machine(iso, ICI / "essai.raw")
    try:
        essai_rate(m)
        essayer(m)
    finally:
        m.couper()
    # Les mêmes touches que sur l'ISO livrée, sans lecteur d'écran. Ici, un défaut laisse un journal.
    m = machine(iso, ICI / "essai.raw")
    try:
        essayer_livree(m, MESURES["installateur, en secondes"] * 1.3 + 20)
    except Echec:
        print(m.executer("journalctl -b --no-pager -o short-monotonic -n 400", 60)[1], flush=True)
        raise
    finally:
        m.couper()


if __name__ == "__main__":
    if len(sys.argv) != 2:
        sys.exit(__doc__)
    try:
        main(sys.argv[1])
    except (Echec, subprocess.CalledProcessError) as e:
        sys.exit(f"ÉCHEC {e}")
