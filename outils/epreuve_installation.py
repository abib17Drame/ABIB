#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Épreuve de l'installation : la clé, un disque vide, le clavier seul, puis le premier démarrage (INS-S1, CHI-S1).

    epreuve_installation.py VERSION   sur une machine jetable, après image.py construire
"""
import json
import os
import re
import subprocess
import sys
import time

from image import RACINE
from iso import construire
from machine import Echec, Machine, exiger_jetable
import registre
from registre import lancer

ICI = RACINE / "sortie" / "installation"
SESSION = ("runuser -u abib -- env HOME=/var/home/abib XDG_RUNTIME_DIR=/run/user/$(id -u abib) "
           "DBUS_SESSION_BUS_ADDRESS=unix:path=/run/user/$(id -u abib)/bus")
MESURES = {}


def etape(nom, valeur):
    MESURES[nom] = valeur
    print(f"=== {nom} : {valeur}", flush=True)
    (ICI / "mesures.json").write_text(json.dumps(MESURES, ensure_ascii=False, indent=2), encoding="utf-8")


def touches(m, *noms):
    for nom in noms:
        m.touches(nom)
        time.sleep(0.4)
    time.sleep(2)


def ecran(m):
    """Ce qu'un lecteur d'écran entend. L'épreuve voit l'installateur comme une personne aveugle (C8)."""
    return m.executer(f"{SESSION} /usr/bin/python3 /usr/libexec/abib-lire")[1]


def ecouter(m):
    """Comme le bouton « Lecteur d'écran » : sans lui, les fenêtres ne décrivent rien et l'épreuve est aveugle."""
    # at-spi 2.61 ne publie plus que celle-ci. Nos fenêtres la suivent.
    code, dit = m.executer(f"for i in $(seq 60); do {SESSION} busctl --user set-property org.a11y.Bus /org/a11y/bus "
                           "org.a11y.Status IsEnabled b true 2>&1 && exit 0; sleep 1; done; exit 1", 90)
    if code:
        raise Echec(f"accessibilité : {dit[-400:]}")


def attendre_ecran(m, texte, delai, chaque=2, rate=None):
    fin = time.monotonic() + delai
    while time.monotonic() < fin:
        if texte in (lu := ecran(m)):
            return lu
        # Une erreur affichée ne s'en ira pas seule : inutile d'attendre la fin du délai.
        if rate and rate in lu:
            break
        time.sleep(chaque)
    raise Echec(f"« {texte} » attendu, l'écran dit :\n{lu}")


def sans_trace(m, phrase):
    """La phrase n'est restée ni dans le journal, ni dans un fichier de la clé, ni sur le disque neuf hors du coffre."""
    # Le motif passe par un fichier que la recherche écarte : dans la commande, elle se trouverait elle-même.
    m.executer(f"umask 077; printf %s '{phrase}' > /dev/shm/motif")
    restes = m.executer("ls -d /run/abib-installation /run/install/ks.cfg 2> /dev/null; "
                        "grep -rlFs --exclude-dir=journal --exclude-dir=initramfs -f /dev/shm/motif /run /tmp /var/tmp /var/log /root /etc /home /var/home | head; "
                        "journalctl -b --no-pager -o cat | grep -cF -f /dev/shm/motif | grep -v '^0$'; rm /dev/shm/motif", 180)[1].strip()
    etape("phrase restée en clair", restes or "nulle part")
    if restes:
        raise Echec(f"CHI-003 : la phrase du disque est restée en clair :\n{restes}")


def fermer_l_essai(m):
    """« Essayer ABIB » : plus rien n'efface un disque, et le compte n'administre pas (INS-007)."""
    code, dit = m.executer("runuser -u abib -- touch /run/abib-essai/demande; for i in $(seq 50); do [ -e /run/abib-essai-ferme ] && break; sleep 0.2; done; "
                           "id -nG abib; ls /run/abib-*.sock; [ -e /run/abib-essai-ferme ] && ! ls /run/abib-installation.sock /run/abib-secours.sock "
                           "&& ! id -nG abib | grep -qw wheel")
    etape("essai fermé", dit)
    if code:
        raise Echec("INS-007 : le mode essai laisse l'installation ou l'administration ouverte")


def installer(m):
    m.demarrer()
    m.attendre(400)
    try:
        ecouter(m)
        attendre_ecran(m, "Bonjour", 120)
        m.photo(ICI / "ecran-1-langue.png")
        # La langue déjà montrée se garde d'une seule touche.
        touches(m, "ret")
        attendre_ecran(m, "Essaie ton clavier", 10)
        touches(m, "ret")
        attendre_ecran(m, "Que veux-tu faire", 10)
        touches(m, "tab", "tab", "ret")
        attendre_ecran(m, "abri d'abord", 10)
        touches(m, "ret")
        m.photo(ICI / "ecran-1b-avant.png")
        touches(m, "tab", "tab", "tab", "tab", "tab", "ret")
        attendre_ecran(m, "Go, vide", 20)
        m.photo(ICI / "ecran-2-disque.png")
        touches(m, "tab", "ret")
        lu = attendre_ecran(m, "Une phrase pour le disque", 10)
        phrase = re.search(r"valeur='([a-z ]{12,})'", lu) or re.search(r"\b((?:[a-z]{4,8} ){4}[a-z]{4,8})\b", lu)
        m.photo(ICI / "ecran-3-phrase.png")
        touches(m, "ret")
        cle = "-".join(re.findall(r"\b([A-Z]{4}(?:-[A-Z]{4}){3})\b", lu_cle := attendre_ecran(m, "Note cette clé", 10))[:2])
        if not phrase or len(cle) != 39:
            raise Echec(f"phrase ou clé illisible :\n{lu}\n{lu_cle}")
        touches(m, "ret")
        attendre_ecran(m, "Recopie la clé", 10)
        m.taper(cle.lower())
        touches(m, "ret")
        attendre_ecran(m, "Tout est prêt", 10)
        m.photo(ICI / "ecran-4-resume.png")
        debut = time.monotonic()
        touches(m, "ret")
        attendre_ecran(m, "ABIB s'installe", 10)
        time.sleep(45)
        m.photo(ICI / "ecran-5-copie.png")
        attendre_ecran(m, "C'est installé", 1500, 10, "installation s'est arrêtée")
        etape("durée de la copie, en secondes", round(time.monotonic() - debut))
        m.photo(ICI / "ecran-6-fin.png")
        fermer_l_essai(m)
        sans_trace(m, phrase[1])
        return phrase[1], cle.lower()
    except Echec:
        m.photo(ICI / "ecran-rate.png")
        print(m.executer(# `-u` et `-t` ensemble ne gardent que ce qui répond aux deux : une demande chacun.
                         "journalctl -b --no-pager -u 'abib-installation*' | tail -80; journalctl -b --no-pager -t greetd | tail -10; "
                         "tail -n 60 /tmp/anaconda.log /tmp/storage.log; findmnt; lsblk -f", 60)[1])
        raise


# Le temps du coffre : de la question à l'ouverture. La saisie y est, et le calcul de la clé aussi.
DEMARRAGE = """systemd-analyze | head -1
u=$(systemctl list-units --all --plain --no-legend 'systemd-cryptsetup@*' | awk '{print $1; exit}')
a=$(systemctl show -P InactiveExitTimestampMonotonic "$u"); b=$(systemctl show -P ActiveEnterTimestampMonotonic "$u")
fin=$(systemctl show -P ActiveEnterTimestampMonotonic graphical.target)
echo "coffre $(( (b - a) / 1000 )) ms, écran de connexion à $(( (fin - b + a) / 1000 )) ms hors coffre"
systemctl list-jobs --no-legend --no-pager; systemd-analyze blame | head -12; systemctl --failed --plain --no-legend"""


def demarrage(m):
    """BUD-001 hors saisie, et aucun service du système en échec."""
    dit = m.executer(DEMARRAGE)[1]
    etape("démarrage du disque chiffré", dit)
    rates = m.executer("systemctl --failed --plain --no-legend")[1]
    if rates:
        raise Echec(f"services du système en échec : {rates}\n" + m.executer("cat /etc/fstab; findmnt /; journalctl -b --no-pager -p err | tail -30")[1])


def premier_demarrage(m, phrase):
    """Sans la clé USB. La phrase se tape avec le clavier choisi pendant l'installation (IMG-S3)."""
    m.cle = None
    m.demarrer()
    time.sleep(35)
    m.photo(ICI / "ecran-7-phrase.png")
    m.taper(phrase)
    m.photo(ICI / "ecran-7-tapee.png")
    m.touches("ret")
    try:
        m.attendre(300)
        # Pour l'épreuve du Secours, qui part de ce disque. Il ne quitte pas la machine jetable.
        (ICI / "phrase").write_text(phrase, encoding="utf-8")
    except Echec:
        m.photo(ICI / "ecran-rate.png")
        # Échap retire l'image du démarrage et montre les messages.
        m.touches("esc")
        time.sleep(2)
        m.photo(ICI / "ecran-rate-messages.png")
        raise
    etape("disques", m.executer("lsblk -o NAME,SIZE,FSTYPE,LABEL,MOUNTPOINTS; btrfs subvolume list /sysroot; findmnt -t btrfs")[1])
    etape("départ graphique", m.executer("systemctl get-default; ls -Zd /var")[1])
    etape("version", m.executer("bootc status --format yaml | grep -E 'image:|transport|signature|version' | head")[1])
    etape("cartes réseau", m.executer("ls /sys/class/net")[1])
    if MESURES["cartes réseau"] != "lo":
        raise Echec("INS-S1 : cette machine a un réseau, l'épreuve ne prouve rien")
    etape("applications sans réseau", m.executer(
        "flatpak list --app --columns=application,version; ls -Zd /var/lib/flatpak/app /var/lib/flatpak/repo; du -sh /var/lib/flatpak; ls /usr/share/applications", 60)[1])
    luks = m.executer("p=$(blkid -t TYPE=crypto_LUKS -o device); cryptsetup luksDump $p | grep -E 'Version|PBKDF|Memory|Keyslots|^  [0-9]: luks2'")[1]
    etape("chiffrement", luks)
    if luks.count("argon2id") != 2:
        raise Echec("deux clés Argon2id attendues : la phrase et la clé de secours")
    code, _ = m.executer("for i in $(seq 90); do pgrep -f 'abib-reglages accueil' > /dev/null && exit 0; sleep 1; done; exit 1", 120)
    time.sleep(8)
    m.photo(ICI / "ecran-8-accueil.png")
    if code:
        print(m.executer("systemctl get-default; systemctl --no-pager --failed; systemctl --no-pager status cosmic-greeter greetd | head -40; "
                         "ls -Zd / /var /var/home /var/lib /var/lib/cosmic-greeter /etc; ls -l /dev/dri; tail -n 3 /etc/passwd; cat /proc/cmdline; "
                         "journalctl -b --no-pager | grep -E 'avc: |AVC ' | tail -40; journalctl -b --no-pager -p warning | tail -80", 60)[1], flush=True)
        # L'écran s'ouvre-t-il si on le demande ? La réponse sépare un réglage oublié d'un vrai défaut.
        m.executer("systemctl isolate graphical.target", 60)
        time.sleep(40)
        m.photo(ICI / "ecran-9-demande.png")
        print(m.executer("journalctl -b --no-pager -t abib-accueil -u cosmic-greeter | tail -40")[1], flush=True)
        raise Echec("l'accueil ne s'ouvre pas après l'installation")
    demarrage(m)


def ouvrir_sans_reseau(m, session, nom):
    """INS-S1 : Firefox et le lecteur PDF s'ouvrent, sans internet. Leur fenêtre se voit sur la photo."""
    for id_, court in (("org.mozilla.firefox", "firefox"), ("org.gnome.Papers", "pdf")):
        m.executer(f"{session} systemd-run --user --unit=banc-{court} /usr/bin/flatpak run {id_}")
        time.sleep(20)
        m.photo(ICI / f"{nom}-{court}.png")
        code, dit = m.executer(f"{session} flatpak ps --columns=application | grep -x {id_} && {session} systemctl --user is-active banc-{court}")
        journal = m.executer(f"journalctl -b --no-pager -o cat _SYSTEMD_USER_UNIT=banc-{court}.service | tail -20")[1]
        etape(f"{court} sans réseau", dit + "\n" + journal)
        m.executer(f"{session} systemctl --user stop banc-{court}")
        if code:
            raise Echec(f"INS-S1 : {id_} ne s'ouvre pas sans réseau")


PORTAIL = ("gdbus call --session --dest org.freedesktop.portal.Desktop --object-path /org/freedesktop/portal/desktop "
           "--method org.freedesktop.portal.Settings.ReadOne org.freedesktop.appearance color-scheme")
APPLICATIONS = {"fichiers": "cosmic-files", "terminal": "cosmic-term", "firefox": "flatpak run org.mozilla.firefox", "pdf": "flatpak run org.gnome.Papers"}


def theme(m, session, sombre):
    """La même écriture que les Réglages : à côté, puis renommée."""
    m.executer(f"{session} bash -c 'd=~/.config/cosmic/com.system76.CosmicTheme.Mode/v1; mkdir -p $d; "
               f"printf {str(sombre).lower()} > $d/is_dark.neuf; mv $d/is_dark.neuf $d/is_dark'")
    time.sleep(3)


def nuit_partout(m, session, photos):
    """ADR-085 : le fond suit le thème, dans les deux sens, dès la première bascule d'un compte neuf. Pour les applications,
    l'épreuve garde les photos et ce que le portail leur répond : 1 sombre, 2 clair, 0 sans préférence."""
    from essai_cle import clair, voir
    vue, vus = ICI / "ecran-nuit.ppm", []
    for sombre in (False, True, False):
        theme(m, session, sombre)
        vus.append((sombre, clair(voir(m, vue)[2]), m.executer(f"{session} {PORTAIL}")[1]))
    etape("sombre demandé, écran clair, portail", vus)
    for court, ordre in APPLICATIONS.items():
        m.executer(f"{session} systemd-run --user --unit=nuit-{court} /usr/bin/{ordre}")
        time.sleep(15)
        for moment, sombre in (("jour", False), ("nuit", True), ("retour", False)):
            theme(m, session, sombre)
            m.photo(ICI / f"{photos}-{court}-{moment}.png")
        m.executer(f"{session} systemctl --user stop nuit-{court}; sleep 1")
    if [clair_ for _, clair_, _ in vus] != [True, False, True]:
        raise Echec("ADR-085 : le fond ne suit pas le thème\n" + m.executer(
            f"{session} bash -c 'tail -n +1 ~/.config/cosmic/com.system76.CosmicBackground*/v1/all; systemctl --user status abib-fond abib-secours-fond'")[1])


def creer_le_compte(m, nom, session):
    """L'accueil, au clavier. Rend 0 quand la Barre est là."""
    touches(m, "tab", "ret")
    touches(m, "ret")
    m.taper(nom)
    m.touches("ret")
    m.taper("soleil")
    touches(m, "ret")
    # Le réseau, puis la fin.
    touches(m, "ret")
    touches(m, "ret")
    return m.executer(f"for i in $(seq 120); do [ \"$({session} is-active abib-barre 2> /dev/null)\" = active ] && exit 0; sleep 1; done; exit 1", 150)[0]


def premiere_session(m, nom="lea"):
    """L'accueil crée le compte d'une personne, et son bureau s'ouvre. Jamais « essai » : un reste du banc s'y cacherait."""
    session = (f"runuser -u {nom} -- env XDG_RUNTIME_DIR=/run/user/$(id -u {nom}) "
               f"DBUS_SESSION_BUS_ADDRESS=unix:path=/run/user/$(id -u {nom})/bus systemctl --user")
    code = creer_le_compte(m, nom, session)
    time.sleep(8)
    m.photo(ICI / "ecran-9-bureau.png")
    dit = m.executer(f"id {nom}; {session} is-active abib-compositeur abib-barre abib-avis abib-secours-barre; {session} --failed --no-legend --plain; getenforce")[1]
    etape("le bureau d'une personne", dit)
    if code or dit.split("\n")[1:] != ["active", "active", "active", "inactive", "Enforcing"]:
        raise Echec("SES-001 : le bureau d'un compte neuf ne s'ouvre pas entier\n" + m.executer(
            "journalctl -b --no-pager -p warning | tail -60; journalctl -b --no-pager -t abib-accueil | tail -20")[1])
    ouvrir_sans_reseau(m, session.removesuffix(" systemctl --user"), "ecran-9")
    nuit_partout(m, session.removesuffix(" systemctl --user").replace(" env ", f" env HOME=/var/home/{nom} "), "ecran-9")
    m.touches("meta_l", "l")
    time.sleep(4)
    m.photo(ICI / "ecran-9-verrou.png")
    if m.executer(f"ls /run/user/$(id -u {nom})/cosmic-greeter-*.lock")[0]:
        raise Echec("CPT-003 : Super+L ne verrouille pas")
    # Le Secours part de ce disque : il le retrouve sans compte, comme avant.
    m.executer(f"loginctl terminate-user {nom}; sleep 3; userdel -r {nom}; sync")


def main(version):
    exiger_jetable()
    ICI.mkdir(parents=True, exist_ok=True)
    registre.ouvrir()
    lancer("podman", "build", "-q", "--build-arg", f"ORIGINE=localhost/abib:{version}", "-t", "localhost/essai:f2",
           "-f", RACINE / "essais/epreuves/f2/Containerfile", RACINE)
    # Sans « console= » : Anaconda le recopierait sur le disque, et la phrase se demanderait sur une prise série.
    iso = construire(version, "localhost/essai:f2", registre.pour_la_cle("localhost/essai:f2"))
    etape("taille de la clé, en Go", round(iso.stat().st_size / 1e9, 2))
    disque = ICI / "disque.raw"
    lancer("truncate", "-s", "60G", disque)
    m = Machine(disque, ICI / "vm", memoire=6144, cle=iso, reseau=False)
    try:
        phrase, _ = installer(m)
        m.couper()
        premier_demarrage(m, phrase)
        premiere_session(m)
        m.executer("sync")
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
