#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Épreuve GOU-S1 et GOU-S2 : les applications d'origine, venues de Flathub, passent au sombre et en reviennent.

    epreuve_applications.py VERSION   sur une machine jetable, avec internet
"""
import os
import re
import subprocess
import sys
import time

import epreuve_bureau as bureau
from epreuve_bureau import FAUTES, SESSION, etape, seuil
from essai_cle import voir
from image import RACINE
from machine import Echec, Machine, exiger_jetable

ICI = RACINE / "sortie" / "applications"
LISTE = "/usr/share/abib/applications-origine"
FAITES = "/var/lib/abib/applications-origine"
PORTAIL = ("gdbus call --session --dest org.freedesktop.portal.Desktop --object-path /org/freedesktop/portal/desktop "
           "--method org.freedesktop.portal.Settings.ReadOne org.freedesktop.appearance color-scheme")
DOCUMENTS = "/home/essai/Documents"
# Ce qui s'ouvre avec un vrai document. Les autres s'ouvrent seules.
# La maison telle que la session la nomme : systemd remplace la variable, d'où les apostrophes.
# /home est un lien, et un bac à sable ne connaît que le vrai chemin.
AVEC = {"org.libreoffice.LibreOffice": "--writer '${HOME}/Documents/lettre.odt'", "org.gnome.Papers": "'${HOME}/Documents/lettre.pdf'",
        "org.gnome.TextEditor": "'${HOME}/Documents/lettre.txt'", "org.gnome.Loupe": "'${HOME}/Documents/image.jpg'"}
LIVREES = {"fichiers": "/usr/bin/cosmic-files", "terminal": "/usr/bin/cosmic-term", "boutique": "/usr/bin/cosmic-store",
           "reglages": "/usr/libexec/abib-reglages"}
# La nuit, un écran lisible reste sombre à plus des deux tiers.
CLAIR_LA_NUIT = 0.33


def theme(m, sombre):
    """La même écriture que les Réglages : à côté, puis renommée."""
    m.executer(f"{SESSION} bash -c 'd=~/.config/cosmic/com.system76.CosmicTheme.Mode/v1; mkdir -p $d; "
               f"printf {str(sombre).lower()} > $d/is_dark.neuf; mv $d/is_dark.neuf $d/is_dark'")
    time.sleep(3)


def part_claire(m):
    points = voir(m, ICI / "vue.ppm")[2][::97]
    return round(sum(p > 170 for p in points) / len(points), 2)


def nettete(m):
    """Le plus grand écart entre deux points voisins, entre le haut de la surface de la Barre et la bande. Mesuré le 28 décembre
    2026 : 10 derrière un verre dépoli, 65 au moins sans lui."""
    largeur, hauteur, points = voir(m, ICI / "vue.ppm")
    ecarts = sorted(abs(points[y * largeur + x] - points[y * largeur + x + 2])
                    for y in range(hauteur * 2 // 5, hauteur * 9 // 10, 3) for x in range(0, largeur - 2, 2))
    return ecarts[-20]


def arriver(m):
    """APP : tout ce que la personne attend finit par arriver. L'ordre et l'heure de chacune sont gardés."""
    fin, vues = time.monotonic() + 1800, []
    voulues = [v for v in m.executer(f"grep -v '^#' {LISTE}")[1].split() if v]
    debut = time.monotonic()
    while time.monotonic() < fin and len(vues) < len(voulues):
        for id_ in m.executer(f"cat {FAITES}")[1].split():
            if id_ not in [v for v, _ in vues]:
                vues.append((id_, round(time.monotonic() - debut)))
        time.sleep(10)
    etape("arrivée de chaque application, en secondes", vues)
    # Un paquet avait écrasé notre fichier : la question de l'appareil photo se posait en anglais (ISO-008).
    seuil("ISO-008 ABIB pose les questions d'accès", *(lambda s: (s, s.startswith("org.freedesktop.impl.portal.Access=abib")))(
        m.executer("grep Access /usr/share/xdg-desktop-portal/cosmic-portals.conf")[1]))
    # V14 : sans catalogue prêt, la boutique tournait sans rien montrer. Un dépôt de plus la ralentit d'autant.
    depots = m.executer("flatpak remotes --system --columns=name")[1].split()
    seuil("APP dépôts d'applications", depots, depots == ["flathub"])
    seuil("APP catalogue prêt avant la boutique", *(lambda s: (s, s.startswith("oui")))(
        m.executer("ls /var/lib/flatpak/appstream/flathub/*/active/appstream.xml* > /dev/null 2>&1 && echo oui || echo non")[1]))
    manque = [v for v in voulues if v not in [w for w, _ in vues]]
    seuil("applications jamais arrivées", manque, not manque)
    # Arrivées pendant la session, elles restaient absentes de la Barre et de la Recherche jusqu'à la suivante.
    lues = m.executer("cat /home/essai/barre.log | grep 'applications relues' | tail -1; journalctl -b --no-pager -o cat _SYSTEMD_USER_UNIT=abib-barre.service | grep 'applications relues' | tail -1")[1]
    seuil("BUR-001 la Barre apprend les applications installées", lues, "relues" in lues)
    if manque:
        etape("journal des applications", m.executer("journalctl -b --no-pager -u abib-applications-origine | tail -40; df -h /var")[1])
    return [v for v, _ in vues]


def documents(m):
    m.executer(f"{SESSION} mkdir -p {DOCUMENTS}; {SESSION} bash -c 'for i in $(seq 12); do echo \"Bonjour, voici la ligne $i de ma lettre.\"; done > {DOCUMENTS}/lettre.txt'")
    for forme in ("odt", "pdf"):
        m.executer(f"cd {DOCUMENTS} && {SESSION} flatpak run org.libreoffice.LibreOffice --headless --convert-to {forme} --outdir {DOCUMENTS} {DOCUMENTS}/lettre.txt", 180)
    m.executer(f"{SESSION} cp /usr/share/backgrounds/abib/soir.jpg {DOCUMENTS}/image.jpg")
    etape("documents", m.executer(f"ls -l {DOCUMENTS}; {SESSION} systemctl --user show-environment | grep HOME; cat /home/essai/.config/user-dirs.dirs")[1])
    vus = m.executer(f"{SESSION} systemd-run --user -q --wait --pipe /usr/bin/flatpak run --command=ls org.libreoffice.LibreOffice '${{HOME}}/Documents'")[1]
    seuil("documents vus depuis le bac de LibreOffice", vus, "lettre.odt" in vus)
    etape("feuille des applications GNOME", m.executer("ls -l /home/essai/.config/gtk-4.0 /home/essai/.config/gtk-4.0/cosmic; head -n 2 /home/essai/.config/gtk-4.0/gtk.css")[1])


def passer(m, court, ordre):
    """Ouverte le jour, elle passe à la nuit et en revient sans être fermée. Puis elle s'ouvre la nuit."""
    ouvrir = f"{SESSION} systemd-run --user -q --collect --unit=vue-{court} {ordre}"
    # Une application du bac continue parfois sans son lanceur.
    tuer = f"{SESSION} flatpak kill {ordre.split()[2]} 2> /dev/null; " if "flatpak" in ordre else ""
    clore = f"{SESSION} systemctl --user stop vue-{court}; {tuer}sleep 1"
    parts = {}
    theme(m, False)
    m.executer(ouvrir)
    time.sleep(14)
    for moment, sombre in (("1-jour", False), ("2-nuit", True), ("3-retour", False)):
        theme(m, sombre)
        m.photo(ICI / f"ecran-{court}-{moment}.png")
        parts[moment] = part_claire(m)
    vivante = m.executer(f"{SESSION} systemctl --user is-active vue-{court}")[1]
    m.executer(clore)
    theme(m, True)
    m.executer(ouvrir)
    time.sleep(10)
    m.photo(ICI / f"ecran-{court}-4-nee-la-nuit.png")
    parts["4-nee-la-nuit"] = part_claire(m)
    dit = m.executer(f"journalctl -b --no-pager -o cat _SYSTEMD_USER_UNIT=vue-{court}.service | tail -8")[1]
    m.executer(clore)
    etape(f"{court}, ouverte", f"{vivante}\n{dit}")
    seuil(f"{court}, part claire de l'écran", parts, parts["2-nuit"] < CLAIR_LA_NUIT and parts["4-nee-la-nuit"] < CLAIR_LA_NUIT)


def main(version):
    exiger_jetable()
    ICI.mkdir(parents=True, exist_ok=True)
    bureau.ICI = ICI
    m = Machine(bureau.installer(version), ICI / "vm", memoire=4096)
    try:
        m.demarrer()
        m.attendre(480)
        bureau.ouvrir_session(m)
        dites = []
        for sombre in (False, True, False):
            theme(m, sombre)
            m.photo(ICI / f"ecran-0-bureau-{len(dites)}.png")
            dites.append((sombre, part_claire(m), *re.findall(r"uint32 (\d)", m.executer(f"{SESSION} {PORTAIL}")[1])))
        seuil("sombre demandé, part claire, portail (1 sombre, 2 clair)", dites,
              [d[2:] for d in dites] == [("2",), ("1",), ("2",)] and dites[1][1] < CLAIR_LA_NUIT < dites[2][1])
        seuil("GOU-S11 aucun flou au-dessus de la Barre", *(lambda n: (n, n >= 30))(nettete(m)))
        presentes = arriver(m)
        documents(m)
        theme(m, True)
        # Le corps du Terminal reste clair la nuit, et l'essai hors machine ne le montre pas : ces fichiers décident.
        etape("ce que lit le Terminal la nuit", m.executer(
            "cd /usr/share/cosmic; for f in com.system76.CosmicTheme.{Dark,Light}/v2/is_dark com.system76.CosmicTerm/v1/*; do echo \"$f : $(head -c 110 $f)\"; done; "
            "find /home/essai/.config/cosmic/com.system76.CosmicT* -type f | while read -r f; do echo \"$f : $(head -c 110 \"$f\")\"; done")[1])
        for court, ordre in LIVREES.items():
            passer(m, court, ordre)
        for id_ in presentes:
            passer(m, id_.rsplit(".", 1)[-1].lower(), f"/usr/bin/flatpak run {id_} {AVEC.get(id_, '')}")
        if FAUTES:
            raise Echec("seuils ratés : " + " ; ".join(FAUTES))
    finally:
        m.couper()


if __name__ == "__main__":
    if len(sys.argv) != 2:
        sys.exit(__doc__)
    os.umask(0o022)
    try:
        main(sys.argv[1])
    except (Echec, subprocess.CalledProcessError) as e:
        sys.exit(f"ÉCHEC {e}")
