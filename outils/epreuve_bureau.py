#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Épreuve F2 : la Barre ABIB dans une vraie session COSMIC, avec de vraies frappes.

    epreuve_bureau.py VERSION   sur une machine jetable
"""
import json
import os
import re
import statistics
import subprocess
import sys
import time

from image import RACINE
from machine import Echec, Machine, exiger_jetable
import registre
from registre import lancer

ICI = RACINE / "sortie" / "f2"
JOURNAL = "/home/essai/barre.log"
SESSION = "runuser -u essai -- env HOME=/home/essai USER=essai XDG_RUNTIME_DIR=/run/user/$(id -u essai) WAYLAND_DISPLAY=wayland-1 XDG_CURRENT_DESKTOP=COSMIC LANG=fr_FR.UTF-8 DBUS_SESSION_BUS_ADDRESS=unix:path=/run/user/$(id -u essai)/bus"
OUVERTURES, BRANCHEMENTS = 200, 50
MESURES = {}


def etape(nom, valeur):
    MESURES[nom] = valeur
    print(f"=== {nom} : {valeur}", flush=True)
    (ICI / "mesures.json").write_text(json.dumps(MESURES, ensure_ascii=False, indent=2), encoding="utf-8")


def installer(version):
    registre.ouvrir()
    lancer("podman", "build", "-q", "--build-arg", f"ORIGINE=localhost/abib:{version}", "-t", "localhost/essai:f2",
           "-f", RACINE / "essais/epreuves/f2/Containerfile", RACINE)
    registre.publier("localhost/essai:f2")
    return registre.installer("localhost/essai:f2", ICI / "disque.raw")


def journal(m, commande=f"cat {JOURNAL}"):
    return m.executer(commande)[1]


def etat(m):
    m.executer(f"{SESSION} /usr/libexec/abib-barre etat")
    time.sleep(0.05)
    lignes = re.findall(r'^etat (\w+) "(.*)" (\d+)$', journal(m), re.M)
    if not lignes:
        raise Echec("la Barre ne dit pas son état")
    return lignes[-1]


def exiger(m, mode, requete=None):
    trouve = etat(m)
    if trouve[0] != mode or (requete is not None and trouve[1] != requete):
        raise Echec(f"attendu {mode} {requete!r}, trouvé {trouve}")


def attendre_image(m, photo, delai=120):
    """Le programme tourne avant que son écran soit peint : une touche tapée trop tôt se perd."""
    fin = time.monotonic() + delai
    while time.monotonic() < fin:
        m.photo(photo)
        # Le fond uni du compositeur pèse 5 Ko, l'accueil plus de 300.
        if photo.stat().st_size > 100_000:
            time.sleep(2)
            m.photo(photo)
            return
        time.sleep(1)
    raise Echec(f"l'écran reste vide après {delai} s")


def accueil(m):
    """Le premier démarrage, au clavier seul : ACC-S1. Le compte vient de l'accueil, pas de l'épreuve."""
    code, sortie = m.executer("for i in $(seq 90); do pgrep -f 'abib-reglages accueil' > /dev/null && exit 0; sleep 1; done; "
                              "journalctl -b --no-pager -t abib-accueil -t greetd | tail -40; journalctl -b --no-pager -u 'cosmic-greeter*' | tail -20; exit 1", 120)
    if code:
        raise Echec(f"l'accueil ne s'ouvre pas : {sortie}")
    attendre_image(m, ICI / "ecran-0-accueil.png")
    # ACC-S3 : une coupure pendant la création laisse sa marque et un compte à moitié fait. L'accueil revient quand même.
    code, sortie = m.executer("printf coupe > /var/lib/abib/accueil-en-cours && sync && useradd --create-home coupe && systemctl restart cosmic-greeter; "
                              "sleep 3; for i in $(seq 60); do pgrep -f 'abib-reglages accueil' > /dev/null && exit 0; sleep 1; done; exit 1", 90)
    seuil("ACC-S3 : l'accueil reprend après une coupure", sortie or "ouvert", code == 0)
    attendre_image(m, ICI / "ecran-0-accueil.png")
    m.touches("tab")
    m.touches("ret")
    time.sleep(3)
    m.photo(ICI / "ecran-0-clavier.png")
    m.touches("ret")
    time.sleep(3)
    m.taper("essai")
    m.touches("ret")
    m.taper("soleil")
    m.photo(ICI / "ecran-0-nom.png")
    m.touches("ret")
    time.sleep(4)
    m.photo(ICI / "ecran-0-reseau.png")
    m.touches("ret")
    time.sleep(3)
    debut = time.monotonic()
    m.touches("ret")
    code, sortie = m.executer("for i in $(seq 60); do id essai > /dev/null 2>&1 && [ ! -e /var/lib/abib/accueil-en-cours ] && exit 0; sleep 0.5; done; "
                              "systemctl --no-pager status abib-accueil.socket | head -12; ls -lZ /run/abib-accueil.sock; "
                              # Deux demandes : `-t` et `-u` ensemble ne gardent que ce qui répond aux deux.
                              "journalctl -b --no-pager -t abib-accueil | tail -20; journalctl -b --no-pager -u 'abib-accueil*' | tail -30; "
                              "journalctl -b --no-pager | grep -E 'avc: |AVC ' | tail -20; exit 1", 60)
    if code:
        m.photo(ICI / "ecran-0-rate.png")
        raise Echec(f"l'accueil ne crée pas le compte : {sortie}")
    seuil("ACC-S3 : aucun compte incomplet ne reste", *(lambda r: (r[1] or "aucun", r[0] == 0))(
        m.executer("! getent passwd coupe && [ ! -e /var/home/coupe ]")))
    etape("compte de l'accueil", m.executer("id essai; stat -c '%a %U %C' /var/home/essai; cat /etc/locale.conf /etc/vconsole.conf")[1])
    return debut


def ouvrir_session(m):
    debut = accueil(m)
    code, sortie = m.executer("for i in $(seq 90); do [ -S /run/user/$(id -u essai)/wayland-1 ] && exit 0; sleep 1; done; "
                              "journalctl -b --no-pager | tail -40; exit 1", 120)
    if code:
        raise Echec(f"la session ne s'ouvre pas : {sortie}")
    etape("de l'accueil au bureau, en secondes", round(time.monotonic() - debut, 1))
    time.sleep(12)
    unites = m.executer(f"{SESSION} systemctl --user --no-legend --plain list-units 'abib-*' 'graphical*' --all; "
                        f"{SESSION} systemctl --user --no-legend --plain --failed list-units; journalctl -b --no-pager -o cat _SYSTEMD_USER_UNIT=abib-compositeur.service | tail -5")[1]
    seuil("unités de la session", unites, " failed " not in unites and "abib-barre.service" in unites)
    etape("assistant de COSMIC encore là", m.executer("pkill -u essai -f cosmic-initial-setup && echo oui || echo non")[1])
    etape("processus du bureau", m.executer("ps -u essai -o comm= | sort | uniq -c | grep -i cosmic")[1])


def parcours(m):
    """Le chemin d'une personne : ouvrir, chercher, lancer, réduire, ramener."""
    m.photo(ICI / "ecran-1-barre.png")
    m.touches("meta_l")
    time.sleep(1.5)
    exiger(m, "Recherche", "")
    m.photo(ICI / "ecran-2-recherche.png")
    m.taper("ter")
    time.sleep(1)
    m.photo(ICI / "ecran-3-resultat.png")
    m.touches("ret")
    time.sleep(6)
    mode, _, fenetres = etat(m)
    m.photo(ICI / "ecran-4-fenetre.png")
    if (mode, fenetres) != ("Applications", "1"):
        raise Echec(f"le terminal ne s'est pas ouvert : {mode}, {fenetres} fenêtre(s)")
    etape("parcours au clavier", "Super, trois lettres, Entrée : le terminal s'ouvre et la Barre le montre")


def lecteur(m):
    """F3 : ce que reçoit un lecteur d'écran, puis ce qu'Orca dit."""
    m.executer(f"{SESSION} gsettings set org.gnome.desktop.a11y.applications screen-reader-enabled true; "
               f"nohup {SESSION} orca --replace --debug --debug-file=/home/essai/orca.txt > /home/essai/orca.err 2>&1 &")
    time.sleep(12)
    m.touches("meta_l")
    time.sleep(1.5)
    m.taper("ter")
    time.sleep(2)
    code, sortie = m.executer(f"timeout 30 {SESSION} /usr/bin/python3 /usr/libexec/abib-lire abib-barre")
    seuil("lecteur d'écran, Barre", sortie[-1500:], code == 0 and "'Recherche'" in sortie and "'ter'" in sortie)
    m.touches("up")
    time.sleep(2)
    m.touches("esc")
    etape("état de l'accès", m.executer(f"""
        for p in IsEnabled ScreenReaderEnabled; do {SESSION} busctl --user get-property org.a11y.Bus /org/a11y/bus org.a11y.Status $p; done 2>&1
        {SESSION} gsettings get org.gnome.desktop.a11y.applications screen-reader-enabled 2>&1; rpm -q dconf
        {SESSION} busctl --user call org.a11y.Bus /org/a11y/bus org.a11y.Bus GetAddress 2>&1
        ps -u essai -o pid,args | grep -E 'at-spi|orca|dconf' | grep -v grep
        {SESSION} python3 /usr/libexec/abib-lire 2>&1 | head -20
        journalctl -b --no-pager -o cat | grep -iE 'a11y|at-spi|avc' | tail -15""", 60)[1])
    for nom in ("cosmic-settings", "cosmic-files"):
        m.executer(f"nohup {SESSION} {nom} > /dev/null 2>&1 &")
        time.sleep(8)
        etape(f"lecteur d'écran, {nom}", m.executer(f"timeout 30 {SESSION} /usr/bin/python3 /usr/libexec/abib-lire {nom}")[1])
        m.photo(ICI / f"ecran-6-{nom}.png")
        m.executer(f"pkill -x {nom}")
    dites = m.executer("grep -a 'SPEECH OUTPUT' /home/essai/orca*.txt | tail -40; tail -c 600 /home/essai/orca.err")[1]
    seuil("phrases d'Orca, dont la Recherche et son résultat", dites, "Recherche" in dites and "Terminal" in dites)
    m.executer("pkill -f orca")
    time.sleep(2)


FAUTES = []


def seuil(nom, valeur, tenu):
    """Un seuil raté n'arrête pas les mesures suivantes, mais l'épreuve finit en échec."""
    etape(nom, valeur)
    if not tenu:
        FAUTES.append(f"{nom} : {valeur}")


def ouvertures(m):
    # Super lance un programme qui envoie l'ordre : ce que ce lancement coûte, hors de la Barre.
    etape("lancer un ordre, 50 fois (ms)", m.executer(SESSION + """ python3 - <<'FIN'
import subprocess, time
durees = []
for _ in range(50):
    debut = time.perf_counter()
    subprocess.run(["/usr/libexec/abib-barre", "etat"], check=True)
    durees.append((time.perf_counter() - debut) * 1000)
    time.sleep(0.05)
durees.sort()
print(f"médiane {durees[25]:.1f}, p95 {durees[47]:.1f}, max {durees[-1]:.1f}")
FIN""", 60)[1])
    avant = len(journal(m))
    rates = []
    for i in range(OUVERTURES):
        m.touches("meta_l")
        time.sleep(0.12 + (i % 4) * 0.06)
        m.taper("f")
        time.sleep(0.15)
        mode, requete, _ = etat(m)
        if (mode, requete) != ("Recherche", "f"):
            rates.append((i, mode, requete))
            charge = m.executer("cat /proc/pressure/cpu; ps -eo pcpu,comm --sort=-pcpu | head -6")[1]
            time.sleep(0.5)
            # Une lettre en retard finit par arriver. Une lettre perdue est partie à la fenêtre d'avant.
            etape(f"ouverture {i} sans la frappe, une demi-seconde plus tard", f"{etat(m)}\n{journal(m)[-400:]}\n{charge}")
        if mode == "Recherche":
            m.touches("esc")
            time.sleep(0.15)
    texte = journal(m)[avant:]
    temps = sorted(float(t) for t in re.findall(r"premiere_image_ms (\S+)", texte))
    seuil("ouvertures sans la frappe", f"{len(rates)} sur {OUVERTURES} {rates[:5]}", not rates)
    seuil("focus perdus", texte.count("focus_perdu"), "focus_perdu" not in texte)
    mesure = {"n": len(temps), "médiane": statistics.median(temps), "p95": temps[int(len(temps) * 0.95)], "max": temps[-1]} if temps else {}
    # Le reste du chemin (touche, compositeur, lancement de l'ordre) n'est pas dans ce chiffre : le rapport le dit.
    # Le 95e centile, comme tout budget (budgets.md). Le maximum reste écrit.
    seuil("ordre reçu à première image (ms), p95 sous 150", mesure, len(temps) >= OUVERTURES and mesure["p95"] < 150)


def ecrans(m):
    """Le connecteur du second écran est forcé par le noyau, comme un câble branché puis retiré."""
    pids = "pgrep -x cosmic-comp -u essai; pgrep -x abib-barre"
    avant = m.executer(pids)[1]
    code, sortie = m.executer(f"""
        c=$(ls -d /sys/class/drm/card*-Virtual-2) || exit 3
        for i in $(seq {BRANCHEMENTS}); do echo on > $c/status; sleep .4; echo off > $c/status; sleep .4; done
        cat $c/status""", 120)
    if code:
        seuil("branchements d'écran", f"non mesuré : {sortie}", False)
        return
    time.sleep(2)
    garde = m.executer(pids)[1] == avant
    seuil("branchements d'écran", f"{BRANCHEMENTS}, session {'gardée' if garde else 'PERDUE'}", garde)
    m.touches("meta_l")
    time.sleep(1)
    exiger(m, "Recherche")
    m.photo(ICI / "ecran-5-apres.png")
    m.touches("esc")


def volets(m):
    """Le tiroir agit sur la vraie machine : le son change au clavier, et le système le confirme."""
    son = f"{SESSION} wpctl get-volume @DEFAULT_AUDIO_SINK@"
    m.executer(f"{SESSION} wpctl set-volume @DEFAULT_AUDIO_SINK@ 40%")
    for nom, mode in (("reglages", "Reglages"), ("agenda", "Agenda"), ("arret", "Arret")):
        m.executer(f"{SESSION} /usr/libexec/abib-barre {nom}")
        time.sleep(2)
        seuil(f"volet {nom}", etat(m)[0], etat(m)[0] == mode)
        m.photo(ICI / f"ecran-7-{nom}.png")
        if nom == "reglages":
            code, avant = m.executer(son)
            if code == 0:
                for touche in ("tab", "right", "right"):
                    m.touches(touche)
                    time.sleep(0.3)
                time.sleep(1.5)
                apres = m.executer(son)[1]
                seuil("son réglé au clavier", f"{avant} puis {apres}", avant != apres)
            else:
                etape("son réglé au clavier", f"non mesuré, pas de sortie son : {avant}")
            m.photo(ICI / "ecran-7-reglages-2.png")
        for _ in range(2):
            m.touches("esc")
            time.sleep(0.4)
    exiger(m, "Applications")


def captures(m):
    """AUD-S3 : l'écran, puis une zone, au clavier. Un avis affiché n'y est pas, et la zone est exacte."""
    images = "$(runuser -u essai -- env HOME=/home/essai xdg-user-dir PICTURES)"

    def prendre(nom, *touches):
        m.touches("print")
        time.sleep(1)
        for touche in touches:
            m.touches(touche)
            time.sleep(0.8)
        time.sleep(4)
        m.executer(f'd="{images}"; mv "$d/$(ls -t "$d" | head -n1)" /tmp/{nom}.png')
        return m.executer(f"/usr/bin/python3 -c \"import struct; print(*struct.unpack('>II', open('/tmp/{nom}.png','rb').read(24)[16:]))\"")[1]

    def ecart(a, b, rogne=""):
        """La part des octets qui diffèrent entre deux images décodées, en pour cent."""
        lire = "gst-launch-1.0 -q filesrc location=/tmp/{}.png ! pngdec ! videoconvert ! {} video/x-raw,format=RGB ! filesink location=/tmp/{}.rgb"
        return m.executer(f"{lire.format(a, rogne, a)} && {lire.format(b, '', b)} && "
                          f"n=$(stat -c %s /tmp/{b}.rgb) && [ $n = $(stat -c %s /tmp/{a}.rgb) ] && "
                          f"echo $(( $(cmp -l /tmp/{a}.rgb /tmp/{b}.rgb | wc -l) * 100 / n ))", 60)

    entiere = prendre("entiere", "ret")
    seuil("capture de l'écran", entiere, entiere == "1366 768")
    m.executer(f"{SESSION} gdbus call --session --dest org.freedesktop.Notifications --object-path /org/freedesktop/Notifications "
               "--method org.freedesktop.Notifications.Notify essai 0 '' 'Un avis privé' 'Il ne doit pas être dans l image' '[]' '{}' 20000")
    time.sleep(1.5)
    m.photo(ICI / "ecran-8-avis.png")
    prendre("sans-avis", "ret")
    vu = ecart("entiere", "sans-avis")
    seuil("capture sans l'avis (écart en %)", vu[1], vu == (0, "0"))
    zone = prendre("zone", "down", "ret", "ret")
    vu = ecart("sans-avis", "zone", "videocrop left=342 right=341 top=192 bottom=192 !")
    seuil("zone au clavier, exacte (taille, écart en %)", f"{zone}, {vu[1]}", zone == "683 384" and vu == (0, "0"))


def repos(m):
    """BUR-009 : processeur au repos, et mémoire telle que systemd la compte pour l'unité de la Barre."""
    time.sleep(3)
    calcul = "awk '{print $14+$15}' /proc/$p/stat"
    code, sortie = m.executer(
        f"p=$(pgrep -x abib-barre); a=$({calcul}); sleep 20; b=$({calcul}); echo processeur $((b-a)); "
        "g=/sys/fs/cgroup$(cut -d: -f3 /proc/$p/cgroup); echo unité $g; echo MemoryCurrent $(($(cat $g/memory.current) / 1048576)) Mio; "
        "echo cartes $(readlink /sys/class/drm/renderD*/device/driver); tr '\\0' '\\n' < /proc/$p/environ | grep ICED_BACKEND; "
        "grep -E '^(anon|file|shmem|kernel) ' $g/memory.stat; grep -E 'VmRSS|RssAnon|Threads' /proc/$p/status; "
        "for q in $(cat $g/cgroup.procs); do echo \"$(cat /proc/$q/comm) $(grep RssAnon /proc/$q/status)\"; done; "
        # Ce qui pèse, par origine : sans ce détail, un écart entre deux bancs ne s'explique pas.
        "awk '/^[0-9a-f]+-/{n=$6?$6:\"[anonyme]\"} /^Rss:/{r[n]+=$2} /^Anonymous:/{a[n]+=$2} END{for(n in r) print r[n], a[n], n}' "
        "/proc/$p/smaps | sort -nr | head -15", 60)
    etape("processeur au repos (centièmes de seconde sur 20 s) et mémoire", sortie if code == 0 else f"non mesuré : {sortie}")


def main(version):
    exiger_jetable()
    ICI.mkdir(parents=True, exist_ok=True)
    m = Machine(installer(version), ICI / "vm", ecrans=2)
    try:
        m.demarrer()
        m.attendre(480)
        ouvrir_session(m)
        parcours(m)
        lecteur(m)
        ouvertures(m)
        volets(m)
        captures(m)
        repos(m)
        ecrans(m)
        if FAUTES:
            raise Echec("seuils ratés : " + " ; ".join(FAUTES))
    finally:
        try:
            m.photo(ICI / "ecran-fin.png")
            print(journal(m, f"head -c 1500 {JOURNAL}; echo; journalctl -b --no-pager _UID=$(id -u essai) -p warning | tail -30"))
        except (Echec, OSError) as e:
            print("pas de journal :", e)
        m.couper()


if __name__ == "__main__":
    if len(sys.argv) != 2:
        sys.exit(__doc__)
    os.umask(0o022)
    try:
        main(sys.argv[1])
    except (Echec, subprocess.CalledProcessError) as e:
        sys.exit(f"ÉCHEC {e}")
