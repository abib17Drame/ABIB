#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Ce qui dépend du matériel, sur du matériel imité par QEMU : prises USB, VPN strict, puce, cadre d'un enfant.

    epreuve_materiel.py   sur une machine jetable, après epreuve_installation.py : elle démarre une couche posée sur son disque

Le disque installé ne change pas : l'épreuve du Secours en part ensuite. Une vraie puce et une vraie prise restent à essayer.
"""
import json
import os
import shutil
import subprocess
import sys
import tempfile
import threading
import time
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path

import juges
from epreuve_installation import ICI as INSTALLATION
from epreuve_installation import creer_le_compte
from image import RACINE
from machine import OVMF, Echec, Machine, exiger_jetable
from registre import lancer

ICI = RACINE / "sortie" / "materiel"
MESURES, FAUTES = {}, []
NOM, PASSE, CODE = "lea", "soleil", "tamarinier"
SESSION = (f"runuser -u {NOM} -- env HOME=/var/home/{NOM} LANG=fr_FR.UTF-8 XDG_RUNTIME_DIR=/run/user/$(id -u {NOM}) "
           f"DBUS_SESSION_BUS_ADDRESS=unix:path=/run/user/$(id -u {NOM})/bus")
CARTE = bytes.fromhex("525400123456")
HOTE, PORT, WEB = "10.0.2.2", 51820, 8099
CLAVIER, CLE = "0627:0001", "46f4:0001"
FERMEE = "loginctl show-session $(loginctl show-seat seat0 -P ActiveSession) -P LockedHint"

# Trouve un bouton par le nom que dit le lecteur d'écran, et le touche.
TOUCHER = r'''
import sys, time, gi
gi.require_version("Atspi", "2.0")
from gi.repository import Atspi
def tous(n):
    if n is None: return
    yield n
    for i in range(n.get_child_count()): yield from tous(n.get_child_at_index(i))
Atspi.init()
fin, vus = time.monotonic() + 25, []
while time.monotonic() < fin:
    vus = [n for n in tous(Atspi.get_desktop(0)) if n.get_name()]
    for n in vus:
        a = n.get_action_iface()
        if n.get_name() == sys.argv[1] and a and Atspi.Action.get_n_actions(n):
            Atspi.Action.do_action(n, 0); sys.exit(0)
    time.sleep(1)
print([n.get_name() for n in vus][:80]); sys.exit(1)
'''

# Tout ce qui voudrait sortir à côté du VPN : par le chemin ordinaire, puis en forçant la carte.
SORTIR = r'''
import glob, os, socket, subprocess
carte = next(c for c in os.listdir("/sys/class/net") if c.startswith("en")).encode()
question = b"\x12\x34\x01\x00\x00\x01\x00\x00\x00\x00\x00\x00\x07example\x03org\x00\x00\x01\x00\x01"
def envoyer(famille, sorte, vers, forcer):
    try:
        with socket.socket(famille, sorte) as s:
            s.settimeout(2)
            if forcer: s.setsockopt(socket.SOL_SOCKET, 25, carte)
            s.connect(vers); s.send(question)
    except OSError: pass
for forcer in (False, True):
    for vers in (("10.0.2.3", 53), ("10.0.2.2", 9999)): envoyer(socket.AF_INET, socket.SOCK_DGRAM, vers, forcer)
    envoyer(socket.AF_INET, socket.SOCK_STREAM, ("10.0.2.2", 8099), forcer)
    envoyer(socket.AF_INET6, socket.SOCK_DGRAM, ("fec0::3", 53), forcer)
subprocess.run(["ping", "-c1", "-W1", "-I", carte.decode(), "10.0.2.2"], capture_output=True)
try: subprocess.run(["getent", "ahosts", "essai.example.org"], capture_output=True, timeout=30)
except subprocess.TimeoutExpired: pass
print("tout essayé")
'''


def etape(nom, valeur):
    MESURES[nom] = valeur
    print(f"=== {nom} : {valeur}", flush=True)
    (ICI / "mesures.json").write_text(json.dumps(MESURES, ensure_ascii=False, indent=2), encoding="utf-8")


def seuil(nom, valeur, tenu):
    etape(nom, valeur)
    if not tenu:
        FAUTES.append(nom)
        print(f"ÉCHEC {nom} : {valeur}", flush=True)
    return tenu


def attendre(m, commande, voulu, delai):
    """Rend la dernière réponse, attendue ou non."""
    fin = time.monotonic() + delai
    while (dit := m.executer(commande)[1]) != voulu and time.monotonic() < fin:
        time.sleep(1)
    return dit


def python(m, texte, *mots, qui="", delai=60):
    """Lance un programme dans la machine, pour root ou pour la session."""
    mots = " ".join(f"'{mot}'" for mot in mots)
    return m.executer(f"cat > /run/banc.py <<'FIN'\n{texte}\nFIN\nchmod 644 /run/banc.py; {qui} /usr/bin/python3 /run/banc.py {mots} 2>&1", delai)


class Reelle(Machine):
    """La machine installée, avec une puce, des prises USB et tout son réseau écrit dans un fichier d'ici."""

    def __init__(self, couche, puce):
        self.puce, self.moteur, self.trames = puce, None, ICI / "reseau.pcap"
        super().__init__(couche, ICI / "vm", memoire=4096, forme="qcow2", plus=[
            "-chardev", f"socket,id=puce,path={puce / 'prise'}", "-tpmdev", "emulator,id=tpm0,chardev=puce", "-device", "tpm-crb,tpmdev=tpm0",
            "-device", "qemu-xhci,id=prises", "-object", f"filter-dump,id=vu,netdev=r,file={self.trames}"])

    def demarrer(self):
        (self.puce / "prise").unlink(missing_ok=True)
        self.moteur = subprocess.Popen(["swtpm", "socket", "--tpm2", "--terminate", "--tpmstate", f"dir={self.puce}", "--ctrl", f"type=unixio,path={self.puce / 'prise'}"])
        for _ in range(50):
            if (self.puce / "prise").exists():
                break
            time.sleep(0.1)
        super().demarrer()

    def eteindre(self):
        """Un arrêt propre, comme au menu."""
        try:
            self.executer("systemctl --no-block poweroff", 10)
        except Echec:
            pass
        try:
            self.processus.wait(150)
        except subprocess.TimeoutExpired:
            self.photo(ICI / "ecran-arret.png")
            raise Echec("la machine ne s'éteint pas") from None
        self.couper()
        self.moteur.wait(20)

    def allumer(self, nom, *secrets, attente=35):
        self.demarrer()
        time.sleep(attente)
        for i, secret in enumerate(secrets):
            self.photo(ICI / f"ecran-{nom}-{i}.png")
            self.taper(secret)
            self.touches("ret")
            time.sleep(12)
        try:
            self.attendre(300)
        finally:
            self.photo(ICI / f"ecran-{nom}-fin.png")


def repond(m, delai):
    """La machine a-t-elle fini de démarrer ?"""
    try:
        m.attendre(delai)
    except Echec as e:
        if m.processus.poll() is not None:
            raise Echec(f"la machine s'est éteinte : {e}") from e
        return False
    return True


def tete(couche, secret):
    """L'en-tête du disque lu d'ici, machine éteinte : (nombre de clés, le secret ouvre-t-il ?)."""
    table = json.loads(subprocess.run(["sfdisk", "--json", INSTALLATION / "disque.raw"], check=True, capture_output=True, text=True).stdout)
    debut = table["partitiontable"]["partitions"][2]["start"] // 2048
    fichier = ICI / "tete.raw"
    fichier.unlink(missing_ok=True)
    lancer("qemu-img", "dd", "-f", "qcow2", "-O", "raw", "bs=1M", f"skip={debut}", f"count={debut + 32}", f"if={couche}", f"of={fichier}")
    dit = json.loads(subprocess.run(["cryptsetup", "luksDump", "--dump-json-metadata", fichier], check=True, capture_output=True, text=True).stdout)
    ouvre = subprocess.run(["cryptsetup", "open", "--test-passphrase", "--disable-external-tokens", "--key-file", "-", fichier], input=secret.encode(), capture_output=True)
    fichier.unlink()
    return len(dit["keyslots"]), ouvre.returncode == 0


def accueil(m, mode, demande, delai=90):
    """La demande que les Réglages envoient au programme administrateur, une fois polkit d'accord."""
    code, dit = m.executer(f"PKEXEC_UID=$(id -u {NOM}) /usr/libexec/abib-accueil {mode} <<'FIN'\n{json.dumps(demande)}\nFIN", delai)
    return json.loads(dit.splitlines()[-1]) if code == 0 and dit else {"erreur": dit}


def verrouiller(m):
    m.touches("meta_l", "l")
    dit = attendre(m, FERMEE, "yes", 20)
    time.sleep(2)
    return dit


def ouvrir(m):
    m.touches("shift")
    time.sleep(1)
    m.taper(PASSE)
    m.touches("ret")
    return attendre(m, FERMEE, "no", 20)


def prises(m):
    """{« marque:modèle » : autorisé}, d'après le noyau de la machine."""
    dit = m.executer("for d in /sys/bus/usb/devices/*; do [ -e $d/idVendor ] && echo \"$(cat $d/idVendor):$(cat $d/idProduct) $(cat $d/authorized)\"; done")[1]
    return dict(l.split() for l in dit.splitlines())


def usb(m):
    """PER-S2 : session fermée à clé, un appareil neuf attend. Celui que l'on vient de retirer revient."""
    lancer("truncate", "-s", "64M", ICI / "cle.raw")
    m.qmp("blockdev-add", **{"driver": "raw", "node-name": "cle", "file": {"driver": "file", "filename": str(ICI / "cle.raw")}})
    # QEMU donne nos touches au dernier clavier branché, et ABIB le refuse. Lié à l'écran, il ne les reçoit pas.
    brancher = {"clavier": lambda: m.qmp("device_add", driver="usb-kbd", id="clavier", bus="prises.0", port="1", display="ecran"),
                "cle": lambda: m.qmp("device_add", driver="usb-storage", id="cle", drive="cle", serial="ABIB1", bus="prises.0", port="2")}
    clavier = "grep -c 'QEMU USB Keyboard' /proc/bus/input/devices"
    seuil("USB : fermer à clé se sait (LockedHint)", dit := verrouiller(m), dit == "yes")
    brancher["clavier"]()
    brancher["cle"]()
    time.sleep(4)
    etape("USB : verrouillé", prises(m))
    seuil("PER-003 un clavier et une clé neufs attendent", prises(m), prises(m).get(CLAVIER) == "0" and prises(m).get(CLE) == "0")
    vus = m.executer(f"{clavier}; ls /dev/sd* 2> /dev/null")[1]
    seuil("PER-003 le système n'a ni leurs touches ni leur contenu", vus, vus == "0")
    seuil("USB : le mot de passe rouvre", dit := ouvrir(m), dit == "no")
    time.sleep(3)
    vus = m.executer(f"{clavier}; lsblk -dno NAME,TRAN | grep usb")[1].split()
    seuil("PER-003 ouverte, les deux marchent", (prises(m), vus), prises(m).get(CLAVIER) == prises(m).get(CLE) == "1" and len(vus) == 3)
    seuil("USB : fermée encore", dit := verrouiller(m), dit == "yes")
    seuil("PER-003 déjà branchés, ils continuent", prises(m), prises(m).get(CLAVIER) == prises(m).get(CLE) == "1")
    m.qmp("device_del", id="cle")
    time.sleep(4)
    seuil("USB : la clé est partie", prises(m), CLE not in prises(m))
    brancher["cle"]()
    time.sleep(4)
    seuil("PER-003 la clé retirée puis remise revient", prises(m), prises(m).get(CLE) == "1")
    ouvrir(m)
    for nom in ("cle", "clavier"):
        m.qmp("device_del", id=nom)
    etape("USB : ce que dit le journal", m.executer("journalctl -b --no-pager -o cat -u abib-usb | tail -20")[1])


def reste(m):
    dit = m.executer(f"cat /run/abib-famille/{NOM}")[1]
    return int(dit) if dit.isdigit() else None


def famille(m):
    """FAM-S1 et FAM-S2 : la fin arrive malgré l'horloge reculée, rien ne se ferme, et trente minutes rouvrent."""
    ouvert = "systemctl --user show -P ActiveState banc-document"
    m.executer(f"{SESSION} systemd-run --user --unit=banc-document /usr/bin/cosmic-term; systemctl stop chronyd")
    time.sleep(5)
    seuil("FAM : un programme est ouvert avant la fin", dit := m.executer(f"{SESSION} {ouvert}")[1], dit == "active")
    minute = int(m.executer("date '+%-H %-M'")[1].split()[0]) * 60 + int(m.executer("date '+%-H %-M'")[1].split()[1])
    regles = {"debut": (minute - 60) % 1440, "fin": (minute + 4) % 1440, "minutes": 0, "age": 12}
    dit = accueil(m, "famille", {"acte": "regler", "compte": NOM, "regles": regles})
    seuil("FAM : la règle est prise", dit, dit == {"fait": True})
    etape("FAM-004 : le filtre d'âge", m.executer(f"malcontent-client get-app-filter {NOM}; {SESSION} malcontent-client get-app-filter {NOM} 2>&1 | head -5")[1])
    time.sleep(20)
    avant = reste(m)
    seuil("FAM-001 le temps qui reste se lit, en secondes", avant, avant is not None and 100 < avant <= 240)
    # Finie, l'unité s'oublie et ses dates avec elle : le journal, lui, garde son passage.
    avis = m.executer("journalctl -b --no-pager -o cat USER_UNIT=abib-famille-avis.service | tail -5; journalctl -b --no-pager -o cat -u abib-famille | tail -5")[1]
    seuil("FAM-003 la prévenance est partie chez l'enfant", avis, "Finished" in avis)
    m.photo(ICI / "ecran-famille-avis.png")
    m.executer("date -s '1 hour ago'")
    time.sleep(20)
    seuil("FAM-S2 horloge reculée d'une heure, la limite tient", apres := reste(m), apres is not None and avant is not None and apres < avant)
    m.executer("systemctl restart abib-famille")
    time.sleep(5)
    # Le compte s'écrit une fois par minute : un arrêt brutal en rend une au plus.
    seuil("FAM-S2 programme relancé, elle tient encore", encore := reste(m), encore is not None and apres is not None and encore <= apres + 60)
    seuil("FAM-003 à la fin, l'écran se ferme à clé", dit := attendre(m, FERMEE, "yes", 330), dit == "yes")
    m.photo(ICI / "ecran-famille-fin.png")
    dit = accueil(m, "famille", {"acte": "accorder", "compte": NOM, "minutes": 30})
    ouvrir(m)
    time.sleep(20)
    seuil("FAM-S1 trente minutes de plus, l'écran reste ouvert", vu := (dit, reste(m), m.executer(FERMEE)[1]), (vu[1] or 0) > 1600 and vu[2] == "no")
    seuil("FAM-S1 le document est resté ouvert", dit := m.executer(f"{SESSION} {ouvert}")[1], dit == "active")
    dit = accueil(m, "famille", {"acte": "retirer", "compte": NOM})
    time.sleep(20)
    seuil("FAM-007 règles retirées, rien ne tourne", vu := (dit, m.executer("systemctl is-active abib-famille; ls /run/abib-famille 2> /dev/null")[1]), vu[1] == "inactive")
    m.executer(f"{SESSION} systemctl --user stop banc-document; hwclock -s; systemctl start chronyd")


class Bonjour(BaseHTTPRequestHandler):
    def do_GET(self):
        self.send_response(200)
        self.end_headers()
        self.wfile.write(b"bonjour")

    def log_message(self, *_):
        pass


class Vpn:
    """Un vrai serveur WireGuard, sur la machine du banc. La machine virtuelle le joint par sa box, comme sur internet."""
    LIEN = "abib-banc"

    def __init__(self):
        self.cles = [self.cle() for _ in range(2)]
        self.web = ThreadingHTTPServer(("0.0.0.0", WEB), Bonjour)
        threading.Thread(target=self.web.serve_forever, daemon=True).start()

    @staticmethod
    def cle():
        prive = subprocess.run(["wg", "genkey"], check=True, capture_output=True, text=True).stdout.strip()
        return prive, subprocess.run(["wg", "pubkey"], input=prive, check=True, capture_output=True, text=True).stdout.strip()

    def ouvrir(self):
        lancer("ip", "link", "add", self.LIEN, "type", "wireguard")
        lue, ecrite = os.pipe()
        os.write(ecrite, self.cles[0][0].encode())
        os.close(ecrite)
        subprocess.run(["wg", "set", self.LIEN, "listen-port", str(PORT), "private-key", f"/dev/fd/{lue}", "peer", self.cles[1][1],
                        "allowed-ips", "10.9.0.2/32"], check=True, pass_fds=[lue])
        os.close(lue)
        lancer("ip", "addr", "add", "10.9.0.1/24", "dev", self.LIEN)
        lancer("ip", "link", "set", self.LIEN, "up")

    def fermer(self):
        subprocess.run(["ip", "link", "del", self.LIEN], check=False, capture_output=True)

    def fichier(self):
        return (f"[Interface]\nPrivateKey = {self.cles[1][0]}\nAddress = 10.9.0.2/32\n\n[Peer]\nPublicKey = {self.cles[0][1]}\n"
                f"AllowedIPs = 0.0.0.0/0\nEndpoint = {HOTE}:{PORT}\nPersistentKeepalive = 5\n")


def toucher(m, nom):
    code, dit = python(m, TOUCHER, nom, qui=SESSION)
    if code:
        m.photo(ICI / "ecran-touche-absente.png")
        raise Echec(f"« {nom} » introuvable à l'écran : {dit}")
    time.sleep(2)


def fuites(m, geste=None):
    """Ce qui sort de la machine pendant les essais de sortie, vu d'ici."""
    depart = m.trames.stat().st_size
    if geste:
        geste()
    code, dit = python(m, SORTIR, delai=90)
    if code or "tout essayé" not in dit:
        raise Echec(f"les essais de sortie n'ont pas tous eu lieu : {dit}")
    time.sleep(2)
    octets = m.trames.read_bytes()
    return juges.dehors(octets[:24] + octets[depart:], CARTE, (HOTE, PORT))


def par_le_vpn(m):
    return m.executer(f"curl -s -m 8 http://10.9.0.1:{WEB}")[1]


def reglages_reseau(m):
    m.executer(f"{SESSION} busctl --user set-property org.a11y.Bus /org/a11y/bus org.a11y.Status IsEnabled b true; "
               f"{SESSION} systemctl --user stop banc-reglages; {SESSION} systemd-run --user --collect --unit=banc-reglages /usr/libexec/abib-reglages")
    toucher(m, "Réseau")


def vpn(m, serveur):
    """RES-S4 : le VPN se monte depuis les Réglages. Rien ne sort à côté, même quand il tombe."""
    # La question de polkit n'est pas l'objet : sa réponse est donnée d'avance. Ce qu'elle demanderait se lit ici.
    etape("VPN : sans mot de passe, le pare-feu répond", m.executer(f"{SESSION} bash -c 'pkcheck --action-id org.fedoraproject.FirewallD1.config --process $$; echo $?'")[1])
    m.executer("printf '%s\\n' 'polkit.addRule(function(a, s) { if (a.id.indexOf(\"org.fedoraproject.FirewallD1.\") == 0 && s.user == \"" + NOM + "\") return polkit.Result.YES; });' "
               "> /etc/polkit-1/rules.d/00-banc.rules; chmod 644 /etc/polkit-1/rules.d/00-banc.rules; systemctl restart polkit")
    temoins = fuites(m)
    seuil("VPN : sans blocage, le banc voit tout sortir", temoins,
          {"udp 10.0.2.3 53", "udp 10.0.2.2 9999", f"tcp 10.0.2.2 {WEB}", "udp fec0::3 53", "1 10.0.2.2 0"} <= set(temoins))
    m.executer(f"d=$({SESSION} xdg-user-dir DOWNLOAD); {SESSION} mkdir -p \"$d\"; {SESSION} tee \"$d/banc.conf\" > /dev/null <<'FIN'\n{serveur.fichier()}\nFIN")
    reglages_reseau(m)
    toucher(m, "Ajouter un VPN")
    toucher(m, "Bloquer tout hors du VPN")
    m.photo(ICI / "ecran-vpn-ajouter.png")
    toucher(m, "banc.conf")
    cible = "firewall-cmd --policy=abib-strict --get-target 2>&1 || firewall-cmd --info-policy=abib-strict | grep target"
    time.sleep(12)
    m.photo(ICI / "ecran-vpn-pose.png")
    etape("VPN : le pare-feu", m.executer(f"{cible}; firewall-cmd --info-policy=abib-strict; nmcli -f NAME,TYPE,ZONE,DEVICE connection show --active")[1])
    if "banc" not in m.executer("nmcli -g NAME connection show --active")[1].split():
        toucher(m, "banc")
        time.sleep(5)
    seuil("RES-007 le VPN marche", dit := par_le_vpn(m), dit == "bonjour")
    seuil("RES-S4 VPN ouvert : rien ne sort à côté", vus := fuites(m), not vus)
    serveur.fermer()
    seuil("RES-S4 le serveur tombe : rien ne sort à côté", vus := fuites(m), not vus)
    seuil("RES-S4 VPN fermé : rien ne sort à côté", vus := fuites(m, lambda: m.executer("nmcli connection down banc")), not vus)
    serveur.ouvrir()


def vpn_au_demarrage(m):
    octets = m.trames.read_bytes()
    etape("RES-S4 l'ordre du démarrage", m.executer("journalctl -b --no-pager -o short-monotonic -u firewalld -u NetworkManager | grep -E 'Start(ing|ed)|state change|pare-feu' | cut -c1-200 | head -20")[1])
    seuil("RES-S4 rien n'est sorti pendant le démarrage", vus := juges.dehors(octets, CARTE, (HOTE, PORT)), len(octets) > 2000 and not vus)
    seuil("RES-S4 après un redémarrage, le blocage tient", vus := fuites(m), not vus)
    seuil("RES-007 après un redémarrage, le VPN marche", dit := par_le_vpn(m), dit == "bonjour")
    reglages_reseau(m)
    toucher(m, "Autoriser internet sans VPN")
    time.sleep(8)
    m.executer("nmcli connection down banc")
    seuil("RES-007 le blocage se lève quand on le demande", vus := fuites(m), f"tcp 10.0.2.2 {WEB}" in vus)


def essayer(m, secret):
    """Ce secret ouvre-t-il le disque, demandé au programme d'origine ?"""
    return m.executer(f"p=$(blkid -t TYPE=crypto_LUKS -o device); printf %s '{secret}' | cryptsetup open --test-passphrase --disable-external-tokens --key-file - $p")[0] == 0


def se_connecter(m):
    attendre(m, "loginctl show-seat seat0 -P ActiveSession | grep -c .", "1", 90)
    time.sleep(12)
    m.taper(PASSE)
    m.touches("ret")
    dit = attendre(m, f"{SESSION} systemctl --user is-active abib-barre", "active", 90)
    time.sleep(6)
    if dit != "active":
        m.photo(ICI / "ecran-connexion-ratee.png")
        raise Echec(f"la session ne se rouvre pas : {dit}")


def relier(m, phrase):
    dit = accueil(m, "chiffrement", {"acte": "relier", "phrase": phrase, "code": CODE}, 180)
    return seuil("CHI-007 la puce se relie", dit, dit == {"fait": "reliee"})


def partie(nom, faire, *arguments):
    """Une partie ratée ne cache pas les suivantes."""
    debut = time.monotonic()
    try:
        faire(*arguments)
    except (Echec, subprocess.CalledProcessError, KeyError, ValueError) as e:
        seuil(f"{nom} : épreuve finie", str(e)[-1500:], False)
    etape(f"{nom} : durée en secondes", round(time.monotonic() - debut))


def puce(m, couche, phrase, neuve="papyrus vortex cupide colibri"):
    """CHI-S4 puis CHI-S6, sur le disque qui démarre."""
    luks = "cryptsetup luksDump $(blkid -t TYPE=crypto_LUKS -o device) | grep -c 'systemd-tpm2$'"
    # Secure Boot éteint : la mesure du démarrage n'est plus la même, comme après un micrologiciel neuf.
    m.eteindre()
    shutil.copy(m.variables, ICI / "variables-reliees.fd")
    shutil.copy(OVMF / "OVMF_VARS_4M.fd", m.variables)
    m.demarrer()
    time.sleep(60)
    m.taper(CODE)
    m.touches("ret")
    time.sleep(12)
    m.photo(ICI / "ecran-mesure-changee-raison.png")
    seuil("CHI-S4 mesures changées : la puce refuse le code", ouvert := repond(m, 60), not ouvert)
    if not ouvert:
        m.taper(phrase)
        m.touches("ret")
    try:
        m.attendre(300)
    finally:
        m.photo(ICI / "ecran-mesure-changee-fin.png")
    vu = m.executer(f"mokutil --sb-state; {luks}; journalctl -b --no-pager -o cat -u 'systemd-cryptsetup@*' | tail -12")[1]
    seuil("CHI-S4 la phrase ouvre, Secure Boot est bien éteint, la puce est toujours inscrite", vu, "disabled" in vu.splitlines()[0] and "\n1\n" in vu)
    if not relier(m, phrase):
        return
    seuil("CHI-S4 une seule place de puce, l'ancienne est partie", dit := m.executer(luks)[1], dit.splitlines()[-1:] == ["1"])
    dit = accueil(m, "chiffrement", {"acte": "changer", "phrase": phrase, "neuve": neuve}, 180)
    seuil("CHI-009 la phrase change", vu := (dit, essayer(m, phrase), essayer(m, neuve)), vu == ({"fait": "changee"}, False, True))
    m.eteindre()
    seuil("CHI-009 l'en-tête, lu machine éteinte", (vu := tete(couche, neuve), vieux := tete(couche, phrase)), vu == (3, True) and vieux == (3, False))
    m.allumer("puce-reliee", CODE)
    seuil("CHI-S4 reliée de nouveau : le code suffit", dit := m.executer("systemctl is-system-running")[1], dit in ("running", "starting", "degraded"))
    dit = accueil(m, "chiffrement", {"acte": "effacer", "phrase": neuve}, 120)
    seuil("CHI-S6 effacé", dit, dit == {"fait": "efface"})
    m.couper()
    seuil("CHI-S6 l'en-tête, lu machine éteinte : plus une clé", vu := tete(couche, neuve), vu == (0, False))
    m.demarrer()
    time.sleep(35)
    for secret in (CODE, neuve):
        m.taper(secret)
        m.touches("ret")
        time.sleep(12)
    m.photo(ICI / "ecran-efface.png")
    try:
        m.executer("true", 60)
        seuil("CHI-S6 le disque effacé ne démarre plus", "il a démarré", False)
    except (Echec, OSError):
        seuil("CHI-S6 le disque effacé ne démarre plus", "aucune réponse", True)


def main():
    exiger_jetable()
    shutil.rmtree(ICI, ignore_errors=True)
    (ICI / "vm").mkdir(parents=True)
    phrase = (INSTALLATION / "phrase").read_text(encoding="utf-8")
    shutil.copy(INSTALLATION / "vm" / "variables.fd", ICI / "vm" / "variables.fd")
    couche = ICI / "couche.qcow2"
    lancer("qemu-img", "create", "-q", "-f", "qcow2", "-F", "raw", "-b", (INSTALLATION / "disque.raw").resolve(), couche)
    seuil("le juge de l'en-tête voit les deux clés", vu := tete(couche, phrase), vu == (2, True))
    serveur = Vpn()
    serveur.ouvrir()
    # Le profil AppArmor de swtpm n'admet pas tous les dossiers. /tmp en est.
    m = Reelle(couche, Path(tempfile.mkdtemp(prefix="abib-puce-", dir="/tmp")))
    try:
        m.allumer("phrase", phrase)
        m.executer("for i in $(seq 90); do pgrep -f 'abib-reglages accueil' > /dev/null && exit 0; sleep 1; done", 120)
        time.sleep(8)
        if creer_le_compte(m, NOM, f"{SESSION} systemctl --user"):
            m.photo(ICI / "ecran-compte-rate.png")
            raise Echec("le bureau ne s'ouvre pas")
        time.sleep(10)
        partie("USB", usb, m)
        partie("Famille", famille, m)
        partie("VPN", vpn, m, serveur)
        if relier(m, phrase):
            m.eteindre()
            m.allumer("code", CODE)
            etape("CHI-007 le code seul ouvre le disque", m.executer("systemd-analyze | head -1; journalctl -b --no-pager -o cat -u 'systemd-cryptsetup@*' | tail -8")[1])
        partie("Connexion", se_connecter, m)
        partie("VPN au démarrage", vpn_au_demarrage, m)
        partie("Puce", puce, m, couche, phrase)
    except Echec:
        m.photo(ICI / "ecran-rate.png")
        raise
    finally:
        m.couper()
        serveur.fermer()
        couche.unlink(missing_ok=True)
    if FAUTES:
        raise Echec("non tenu : " + " ; ".join(FAUTES))


if __name__ == "__main__":
    os.umask(0o022)
    try:
        main()
    except (Echec, subprocess.CalledProcessError) as e:
        sys.exit(f"ÉCHEC {e}")
