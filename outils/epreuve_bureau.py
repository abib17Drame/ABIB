#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Épreuve F2 : la Barre ABIB dans une vraie session COSMIC, avec de vraies frappes.

    epreuve_bureau.py VERSION   sur une machine jetable
"""
import json
import os
import re
import shlex
import statistics
import subprocess
import sys
import time

from epreuve_fond import fond_vivant
from epreuve_goutte import matiere
import juges
from essai_cle import voir
from image import RACINE
from machine import Echec, Machine, exiger_jetable
import registre
from registre import lancer

ICI = RACINE / "sortie" / "f2"
JOURNAL = "/home/essai/barre.log"
SESSION = "runuser -u essai -- env HOME=/home/essai USER=essai XDG_RUNTIME_DIR=/run/user/$(id -u essai) WAYLAND_DISPLAY=wayland-1 XDG_CURRENT_DESKTOP=COSMIC LANG=fr_FR.UTF-8 DBUS_SESSION_BUS_ADDRESS=unix:path=/run/user/$(id -u essai)/bus"
OUVERTURES, BRANCHEMENTS = 200, 50
BARRE = 56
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
    code, sortie = m.executer("printf 'coupe\\ndossier neuf\\n' > /var/lib/abib/accueil-en-cours && sync && useradd --create-home coupe && systemctl restart cosmic-greeter; "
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


GUETTEUR = """import glob, os, select, struct, sys
voies = [os.open(p, os.O_RDONLY) for p in glob.glob('/dev/input/event*')]
while True:
    for voie in select.select(voies, [], [])[0]:
        s, us, genre, code, valeur = struct.unpack('llHHi', os.read(voie, 24))
        if genre == 1 and code in (125, 33) and valeur < 2:
            print(f'{s + us / 1e6:.4f} {"super" if code == 125 else "lettre"} {valeur}', flush=True)
"""


def chaine(m):
    """Le trajet des ouvertures : Super relâchée, ordre reçu, clavier pris, lettre enfoncée. En millisecondes après Super."""
    touches = [(float(h), n, v) for h, n, v in re.findall(r"^(\S+) (super|lettre) ([01])$", m.executer("cat /run/touches.log")[1], re.M)]
    prises = [(float(a) - float(d) / 1000, float(a)) for d, a in re.findall(r"^clavier_ms (\S+) a (\S+)$", journal(m), re.M)]
    trajets = []
    for h, _, _ in (t for t in touches if t[1:] == ("super", "0")):
        lettre = next((t[0] for t in touches if t[1:] == ("lettre", "1") and t[0] > h), None)
        prise = next((p for p in prises if p[0] > h), None)
        if lettre and prise:
            trajets.append(tuple(round((x - h) * 1000) for x in (*prise, lettre)))
    return trajets


def ouvertures_chargees(m):
    """Une machine occupée : deux calculs par cœur, comme une application qui s'installe ou une page lourde."""
    m.executer("printf %s " + shlex.quote(GUETTEUR) + " > /run/guetteur.py; : > /run/touches.log; nohup python3 /run/guetteur.py > /run/touches.log 2>&1 &")
    for charge in (False, True):
        if charge:
            m.executer(f"for i in $(seq $(($(nproc) * 2))); do {SESSION} systemd-run --user -q --slice=app.slice --unit=charge-$i sh -c 'while :; do :; done'; done")
            time.sleep(2)
        rates = []
        m.executer(": > /run/touches.log")
        for i in range(60 if charge else 20):
            m.touches("meta_l")
            time.sleep(0.12)
            m.taper("f")
            time.sleep(0.4)
            if etat(m)[:2] != ("Recherche", "f"):
                rates.append(i)
            m.touches("esc")
            time.sleep(0.2)
        etape(f"trajet (ordre, clavier, lettre), {'machine occupée' if charge else 'machine calme'}", f"ratées {rates}, {chaine(m)}")
    m.executer(f"{SESSION} systemctl --user stop 'charge-*'; pkill -f guetteur.py")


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
        return ranger(nom)

    def ranger(nom):
        # Attendre le fichier, pas une durée. La première prise paraît plus lente (cause non vérifiée), le temps se note.
        attente = m.executer(f'd="{images}"; for i in $(seq 100); do f="$(ls -t "$d" 2> /dev/null | head -n1)"; [ -n "$f" ] && ! pgrep -u essai -x gst-launch-1.0 > /dev/null && '
                             f'mv "$d/$f" /tmp/{nom}.png && echo $(( i * 2 )) && exit 0; sleep 0.2; done; echo jamais; exit 1')[1]
        etape(f"capture {nom} rangée, en dixièmes de seconde après la dernière touche", attente)
        time.sleep(1)
        return m.executer(f"/usr/bin/python3 -c \"import struct; print(*struct.unpack('>II', open('/tmp/{nom}.png','rb').read(24)[16:]))\"")[1]

    def ecart(a, b, rogne="", rogne_b=""):
        """Le nombre exact d'octets différents entre deux images décodées."""
        lire = "gst-launch-1.0 -q filesrc location=/tmp/{}.png ! pngdec ! videoconvert ! {} video/x-raw,format=RGB ! filesink location=/tmp/{}.rgb"
        return m.executer(f"{lire.format(a, rogne, a)} && {lire.format(b, rogne_b, b)} && "
                          f"n=$(stat -c %s /tmp/{b}.rgb) && [ $n = $(stat -c %s /tmp/{a}.rgb) ] && "
                          f"cmp -l /tmp/{a}.rgb /tmp/{b}.rgb | wc -l", 60)

    entiere = prendre("entiere", "ret")
    seuil("capture de l'écran", entiere, entiere == "1366 768")
    # L'annonce « image rangée » prend la place d'un avis, six secondes. On part d'un écran sans elle.
    time.sleep(7)
    largeur, haut, vide = voir(m, ICI / "avis.ppm")
    envoi, debut = m.executer(f"{SESSION} gdbus call --session --dest org.freedesktop.Notifications --object-path /org/freedesktop/Notifications "
               "--method org.freedesktop.Notifications.Notify essai 0 '' 'Un avis privé' 'Il ne doit pas être dans l image' '[]' '{}' 20000"), time.monotonic()
    time.sleep(1.5)
    m.photo(ICI / "ecran-8-avis.png")
    montre = juges.points_changes(vide, voir(m, ICI / "avis.ppm")[2], largeur, 0, haut - BARRE)
    m.touches("print")
    time.sleep(1)
    m.touches("ret")
    depuis = time.monotonic() - debut
    time.sleep(0.8)
    ranger("sans-avis")
    # La Barre compte les avis et dit l'heure : elle change sans rien livrer. Au-dessus d'elle, pas un point ne bouge.
    sans_barre = f"videocrop bottom={BARRE} !"
    vu = ecart("entiere", "sans-avis", sans_barre, sans_barre)
    seuil("AUD-S3 capture sans l'avis (octets différents)", vu[1], vu == (0, "0"))
    # Un avis jamais montré, ou déjà parti, rendrait la capture propre pour rien. Il reste six secondes.
    seuil("AUD-S3 l'avis était à l'écran à la prise (points, secondes)", f"{montre}, {depuis:.1f}",
          envoi[0] == 0 and montre > 5000 and depuis < 5.5)
    zone = prendre("zone", "down", "ret", "ret")
    vu = ecart("sans-avis", "zone", "videocrop left=342 right=341 top=192 bottom=192 !")
    seuil("AUD-S3 zone au clavier, exacte (taille, octets différents)", f"{zone}, {vu[1]}", zone == "683 384" and vu == (0, "0"))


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


def origine(m):
    """Ce que la machine neuve doit être : formats du pays, provenance, poids, ports fermés."""
    milieu = m.executer(f"{SESSION} systemctl --user show-environment | grep '^LC_'; timedatectl show -p Timezone --value; "
                        "grep -o 'fr-SN' /home/essai/.var/app/org.libreoffice.LibreOffice/config/libreoffice/4/user/registrymodifications.xcu")[1]
    seuil("LNG-004 formats du Sénégal", milieu, all(v in milieu for v in ("LC_PAPER=fr_FR.UTF-8", "LC_TIME=fr_FR.UTF-8", "Africa/Dakar", "fr-SN")))
    source = m.executer("python3 -c \"import json; d = json.load(open('/usr/share/abib/provenance.json')); "
                        "print(d['predicate']['buildDefinition']['resolvedDependencies'][0]['digest']['gitCommit'])\"")
    seuil("PUB-007 provenance", source[1], source[0] == 0 and re.fullmatch(r"[0-9a-f]{40}", source[1]) is not None)
    poids = m.executer("du -sx --block-size=1M /usr | cut -f1", 120)[1]
    seuil("IMG-007 poids de /usr (Mio), sous 6 Go", poids, poids.isdigit() and int(poids) < 5722)
    # Un voisin de réseau : une interface de plus, vue du dehors, tous les ports TCP et les UDP connus.
    code, vus = m.executer("""
        ip netns add voisin && ip link add dedans type veth peer name dehors && ip link set dehors netns voisin
        ip addr add 10.77.0.1/24 dev dedans && ip link set dedans up
        ip netns exec voisin ip addr add 10.77.0.2/24 dev dehors && ip netns exec voisin ip link set dehors up; sleep 2
        ip netns exec voisin timeout 100 python3 - <<'FIN'
import asyncio, socket
async def voir(porte, borne):
    async with borne:
        try:
            _, ecrit = await asyncio.wait_for(asyncio.open_connection("10.77.0.1", porte), 1)
            ecrit.close()
            return porte
        except ConnectionRefusedError:
            return -porte
        except (OSError, asyncio.TimeoutError):
            return 0
async def tout():
    borne = asyncio.Semaphore(900)
    vus = await asyncio.gather(*(voir(p, borne) for p in range(1, 65536)))
    print("ouverts", [p for p in vus if p > 0], "refus", sum(p < 0 for p in vus))
import resource
resource.setrlimit(resource.RLIMIT_NOFILE, (4096, 4096))
asyncio.run(tout())
s = socket.socket(socket.AF_INET, socket.SOCK_DGRAM); s.settimeout(1); recus = []
for p in (53, 67, 68, 69, 111, 123, 137, 138, 161, 500, 631, 1900, 5353, 5355):
    s.sendto(b"\\0" * 12, ("10.77.0.1", p))
    try:
        s.recvfrom(100); recus.append(p)
    except OSError:
        pass
print("udp", recus)
FIN
        r=$?; ip netns del voisin; exit $r""", 130)
    seuil("MEN-S2 tous les ports, vus d'un voisin", vus, code == 0 and "ouverts []" in vus and "udp []" in vus)


def solidite(m):
    """Une Barre tuée revient. Tuée trois fois, COSMIC la remplace, et la touche Super sert encore."""
    unite = f"{SESSION} systemctl --user"
    seuil("SES-S5 le terminal a sa portée", *(lambda s: (s, "cosmic" in s.lower() and s.count("/app.slice/") > 0))(
        m.executer("for p in $(pgrep -u essai -x cosmic-term); do cat /proc/$p/cgroup; done")[1]))
    ouvert = m.executer("pgrep -u essai -x cosmic-term")[1]
    duree = m.executer(f"a=$(pgrep -x abib-barre); d=$(date +%s%N); kill -KILL $a; "
                       "for i in $(seq 100); do b=$(pgrep -x abib-barre); [ -n \"$b\" ] && [ \"$b\" != \"$a\" ] && "
                       "[ -S /run/user/$(id -u essai)/abib-barre.sock ] && break; sleep 0.05; done; echo $(( ($(date +%s%N) - d) / 1000000 ))")[1]
    seuil("ARC-S1 la Barre tuée revient (ms)", duree, duree.isdigit() and int(duree) < 2000)
    seuil("ARC-S1 le programme ouvert reste", ouvert, ouvert != "" and m.executer("pgrep -u essai -x cosmic-term")[1] == ouvert)
    # Une panne sur trois permises ne change rien d'autre : ni remplaçant, ni avis perdu.
    seuil("SES-S1 une seule panne n'appelle pas le secours", *(lambda s: (s, s.split() == ["active", "inactive", "inactive"]))(
        m.executer(f"sleep 3; {unite} is-active abib-avis abib-secours-avis abib-secours-barre")[1]))
    cause = m.executer("journalctl --no-pager -b USER_UNIT=abib-barre.service | grep -i 'kill' | tail -2")[1]
    seuil("ARC-S1 le journal dit la cause", cause, "KILL" in cause)
    # Bloquée, elle existe encore : seul son silence la trahit (MAJ-014).
    figee = m.executer("a=$(pgrep -x abib-barre); kill -STOP $a; for i in $(seq 70); do b=$(pgrep -x abib-barre); "
                       "[ -n \"$b\" ] && [ \"$b\" != \"$a\" ] && break; sleep 1; done; echo $i; sleep 3", 100)[1]
    seuil("Barre figée relancée, en secondes", figee, figee.strip().isdigit() and int(figee) < 60)
    m.executer(f"for i in 1 2 3; do pkill -KILL -x abib-barre; sleep 1.5; done; sleep 6; {unite} is-active abib-barre")
    # Essai 52327118481 : le compositeur s'est arrêté ici, et rien ne disait pourquoi.
    seuil("SES-S1 le compositeur tient quand la Barre tombe", *(lambda s: (s, s.startswith("active")))(m.executer(
        f"{unite} is-active abib-compositeur; journalctl --no-pager -b -o cat _COMM=cosmic-comp + USER_UNIT=abib-compositeur.service | cut -c1-300 | tail -25; "
        "coredumpctl --no-pager info cosmic-comp 2> /dev/null | cut -c1-200 | tail -40")[1]))
    vues = m.executer("ps -u essai -o comm= | grep -E 'cosmic-(panel|launcher|notif)' | sort -u")[1]
    seuil("SES-S1 les remplaçants", vues, all(n in vues for n in ("cosmic-panel", "cosmic-launcher", "cosmic-notific")))
    time.sleep(3)
    m.photo(ICI / "ecran-9-secours.png")
    # Sa pendule dit « 8:49 PM » alors que l'origine demande 24 h : ce que le compte et l'image en disent.
    print("  la pendule du secours :", m.executer(
        "for d in /home/essai/.config/cosmic /usr/share/cosmic; do grep -r . $d/com.system76.CosmicAppletTime 2>&1; done; "
        "journalctl --no-pager -b -o cat _COMM=cosmic-applet-t _COMM=cosmic-panel | grep -iE 'time|config' | tail -8")[1])
    m.touches("meta_l")
    time.sleep(3)
    m.photo(ICI / "ecran-9-secours-super.png")
    avant, apres = ((ICI / f"ecran-9-secours{n}.png").read_bytes() for n in ("", "-super"))
    seuil("ARC-S3 la touche Super ouvre la recherche de COSMIC", f"{len(avant)} puis {len(apres)} octets", avant != apres)
    m.touches("esc")
    dit = m.executer("journalctl --no-pager -b -o cat USER_UNIT=abib-secours-dire.service | tail -5")[1]
    seuil("SES-S1 l'avis est parti, une seule fois", dit, dit.count("Finished") == 1)
    tenu = m.executer(f"{SESSION} busctl --user status org.freedesktop.Notifications | grep ^Comm=")[1]
    seuil("SES-002 le nom des avis change de main", tenu, "cosmic-notific" in tenu)
    # Masquée, elle laisse sa place dès l'ouverture : le même relais, demandé par abib-session.
    m.executer(f"{unite} reset-failed; {unite} start abib-avis abib-barre; sleep 4")
    seuil("la Barre reprend sa place", *(lambda s: (s, "cosmic-panel" not in s and "abib-barre" in s))(
        m.executer("ps -u essai -o comm= | grep -E 'cosmic-panel|abib-barre' | sort -u")[1]))


def temoin(m, lues):
    """Une fenêtre d'une couleur unique, qui note chaque ligne tapée. Elle prouve d'abord qu'elle se voit et qu'elle entend."""
    m.executer("""printf '%s\\n' 'printf "\\033[48;2;255;0;255m\\033[2J"' 'cat > /home/essai/frappes' > /home/essai/temoin""")
    m.executer(f"cd /home/essai; {SESSION} setsid cosmic-term > /dev/null 2>&1 &")
    time.sleep(5)
    m.taper("bash temoin")
    m.touches("ret")
    time.sleep(1.5)
    m.taper("vu")
    m.touches("ret")
    time.sleep(1)
    part = juges.part_temoin(voir(m, ICI / "verrou.ppm")[2])
    m.photo(ICI / "ecran-10-temoin.png")
    if part < 0.1 or m.executer(lues)[1] != "vu":
        raise Echec(f"la fenêtre témoin ne sert à rien : {part:.2f} de l'écran, {m.executer(lues)}")


def verrou(m):
    """CPT-S2 : Super+L verrouille. Le programme du verrou est tué : rien du bureau ne se montre, et il revient."""
    def vue(nom):
        m.photo(ICI / f"ecran-10-{nom}.png")
        return (ICI / f"ecran-10-{nom}.png").read_bytes()
    marque = "ls /run/user/$(id -u essai)/cosmic-greeter-*.lock"
    lues = "cat /home/essai/frappes"
    temoin(m, lues)
    bureau = vue("bureau")
    m.touches("meta_l", "l")
    time.sleep(4)
    dit = m.executer("loginctl show-session $(loginctl show-seat seat0 -P ActiveSession) -P LockedHint")[1]
    seuil("PER-003 la machine sait que l'écran est fermé", dit, dit == "yes")
    seuil("CPT-003 l'ordre de verrouiller est suivi", m.executer(marque)[1], m.executer(marque)[0] == 0 and vue("verrou") != bureau)
    fonds = m.executer("cat /home/essai/.local/state/cosmic/com.system76.CosmicBackground/v1/wallpapers")[1]
    seuil("GOU-027 le verrou connaît l'image de l'écran", fonds, ".local/state/abib/fond/" in fonds)
    # La liste était bonne et l'écran gris : seul l'écran répond. Ce gris est celui du compositeur quand rien n'est peint.
    points = voir(m, ICI / "verrou.ppm")[2]
    nus = [points[i:i + 3] for i in range(0, len(points) - 2, 3 * 101)]
    gris = round(sum(max(abs(a - b) for a, b in zip(p, (39, 41, 42), strict=True)) <= 1 for p in nus) / len(nus), 2)
    seuil("GOU-027 le fond se voit derrière le verrou (part de gris nu)", gris, gris < 0.2)
    # À gauche de l'heure, toujours dans la carte. Il gardait les couleurs de l'ouverture de la session.
    sombre = "true" in m.executer("cat /home/essai/.config/cosmic/com.system76.CosmicTheme.Mode/v1/is_dark")[1]
    l, h, points = voir(m, ICI / "verrou.ppm")
    carte = points[(h // 2 * l + l // 4) * 3]
    seuil("GOU-001 la carte du verrou suit le thème (sombre, clarté)", [sombre, carte], (carte < 120) == sombre)
    # Pendant toute la panne : la fenêtre témoin ne paraît jamais, et ne reçoit aucune lettre. Une demi-seconde sans
    # regarder ne prouve rien : la panne se refait alors en entier. Ce qui s'est vu une fois compte toujours.
    montre, releves = 0, []
    while len(releves) < 3 and (not releves or releves[-1][0] >= 0.5):
        tue = m.executer("p=$(pgrep -u essai -x cosmic-greeter); kill -KILL $p && echo $p")[1]
        trou, quand, dernier, debut = 0, 0, time.monotonic(), time.monotonic()
        m.touches("a")
        m.touches("ret")
        while time.monotonic() - debut < 6:
            montre = max(montre, juges.part_temoin(voir(m, ICI / "verrou.ppm")[2]))
            ici = time.monotonic()
            trou, quand, dernier = max((trou, quand), (ici - dernier, ici - debut)) + (ici,)
        releves.append((round(trou, 3), round(quand, 1)))
    vue("tue")
    seuil("CPT-S2 sans son programme, rien du bureau (part de l'écran)", montre, montre == 0)
    seuil("CPT-S2 le plus long moment sans regarder, et quand, en secondes", releves, releves[-1][0] < 0.5)
    seuil("CPT-S2 aucune lettre n'arrive au bureau", *(lambda s: (s, s == "vu"))(m.executer(lues)[1]))
    neuf = m.executer("pgrep -u essai -x cosmic-greeter")[1]
    seuil("CPT-S2 le verrou revient", f"{tue} puis {neuf}", neuf not in ("", tue) and vue("revenu") != bureau)
    # Verrouillé, le compositeur garde le clavier : la Barre ne s'ouvre pas.
    m.touches("meta_l")
    time.sleep(1)
    mode = etat(m)[0]
    seuil("CPT-S2 le bureau reste fermé", mode, mode == "Applications")
    m.executer("pkill -n -u essai -x cosmic-term")
    # Une lettre tapée pendant la panne a pu entrer dans le champ.
    for _ in range(12):
        m.touches("backspace")
    m.taper("soleil")
    m.touches("ret")
    # GOU-S13 : le logo fond et remplit la Barre.
    for i in range(10):
        vue(f"remplit-{i:02}")
    time.sleep(3)
    vue("ouvert")
    seuil("le mot de passe rouvre", m.executer(marque)[1], m.executer(marque)[0] != 0)


def perte(m):
    """SES-S2 : le compositeur meurt. L'explication vient avant la connexion, en moins de cinq secondes."""
    duree = m.executer("d=$(date +%s%N); pkill -KILL -u essai -x cosmic-comp; for i in $(seq 200); do pgrep -f 'abib-reglages perte' > /dev/null && break; sleep 0.1; done; "
                       "echo $(( ($(date +%s%N) - d) / 1000000 ))")[1]
    time.sleep(3)
    m.photo(ICI / "ecran-11-perte.png")
    seuil("SES-S2 de la panne à l'explication (ms)", duree, duree.isdigit() and int(duree) < 5000)
    # Aucun autre geste : le compositeur doit finir de lui-même.
    m.touches("ret")
    m.executer("for i in $(seq 40); do pgrep -u cosmic-greeter -x cosmic-greeter && exit 0; sleep 0.5; done; exit 1")
    time.sleep(6)
    m.photo(ICI / "ecran-11-connexion.png")
    code, vus = m.executer("ls -A /run/abib-perte; pgrep -u cosmic-greeter -x cosmic-greeter")
    seuil("SES-S2 puis la connexion", vus, code == 0 and m.executer("pgrep -f 'abib-reglages perte'")[0] != 0)


def main(version):
    exiger_jetable()
    ICI.mkdir(parents=True, exist_ok=True)
    m = Machine(installer(version), ICI / "vm", ecrans=2, pointeur=True)
    try:
        m.demarrer()
        m.attendre(480)
        ouvrir_session(m)
        parcours(m)
        lecteur(m)
        ouvertures(m)
        ouvertures_chargees(m)
        volets(m)
        captures(m)
        repos(m)
        fond_vivant(m, SESSION, ICI, seuil, etape)
        matiere(m, SESSION, ICI, seuil, etape)
        ecrans(m)
        origine(m)
        solidite(m)
        verrou(m)
        perte(m)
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
