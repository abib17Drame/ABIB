#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Épreuve F1 : installer, démarrer, mettre à jour, refuser, revenir.

    epreuve_image.py VERSION                     sur une machine jetable, après image.py construire VERSION
    epreuve_image.py VERSION coupures N GRAINE   N coupures de courant pendant une mise à jour (MAJ-S1)
    epreuve_image.py VERSION allers N GRAINE     N retours d'une version à l'autre, données et comptes suivis (STO-S4, STO-S5)
"""
import json
import os
import random
import shlex
import subprocess
import sys
import time

import juges
from image import RACINE
from machine import Echec, Machine, exiger_jetable
import registre
from registre import ESSAI, lancer

MESURES = {}


def etape(nom, valeur):
    MESURES[nom] = valeur
    print(f"=== {nom} : {valeur}", flush=True)
    (ESSAI / "mesures.json").write_text(json.dumps(MESURES, ensure_ascii=False, indent=2), encoding="utf-8")


def preparer(version, marque, casse="non", lest="0"):
    lancer("podman", "build", "-q", "--build-arg", f"ORIGINE=localhost/abib:{version}", "--build-arg", f"MARQUE={marque}",
           "--build-arg", f"CASSE={casse}", "--build-arg", f"LEST={lest}", "-t", f"localhost/essai:{marque}", "-f", RACINE / "essais/machine/Containerfile", RACINE)


def publier(marque, cle="bonne"):
    registre.publier(f"localhost/essai:{marque}", cle)


def marque(m):
    return m.executer("cat /usr/share/abib-essai/marque")[1]


def demarrage(m):
    return m.executer("cat /proc/sys/kernel/random/boot_id", 5)[1]


def redemarrer(m, delai=420):
    avant, fin = demarrage(m), time.monotonic() + delai
    m.executer("systemd-run --on-active=1 systemctl reboot")
    while time.monotonic() < fin:
        time.sleep(2)
        try:
            # L'ancien démarrage répond encore pendant qu'il s'éteint.
            if demarrage(m) not in ("", avant):
                return
        except (Echec, OSError):
            continue
    raise Echec(f"pas de nouveau démarrage en {delai} s")


def bilan(m):
    m.executer("systemctl is-system-running --wait", 240)
    for nom, script in {
        "secure boot": "mokutil --sb-state 2>&1 || bootctl status 2>/dev/null | grep -i 'secure boot'",
        "selinux": "getenforce", "unités en échec": "systemctl --failed --no-legend --plain",
        "raison des échecs": "for u in $(systemctl --failed --no-legend --plain | cut -d' ' -f1); do journalctl -b --no-pager -o cat -u $u | tail -8; done",
        "ports à l'écoute": "ss -Hltnup | grep -vE '127\\.0\\.0|\\[::1\\]'", "mémoire (Mio)": "free -m | awk '/Mem/{print $3}'",
        "place occupée": "df -h --output=used /sysroot | tail -1", "démarrage": "systemd-analyze | head -1", "zram": "zramctl --noheadings",
        "écran de connexion": "systemctl is-active cosmic-greeter", "bootc": "bootc status --format=json | head -c 1500",
    }.items():
        etape(nom, m.executer(f"timeout 60 bash -c {shlex.quote(script)}")[1])
    exiger_le_bilan(MESURES)


def exiger_le_bilan(vu):
    """Noter ne suffit pas : ces cinq points tombent en silence. MEN-003 : seule la découverte d'imprimantes écoute."""
    ports = [l for l in vu["ports à l'écoute"].splitlines() if l.strip() and '"avahi-daemon"' not in l]
    fautes = [nom for nom, bon in {
        "secure boot": "enabled" in vu["secure boot"], "selinux": vu["selinux"].strip() == "Enforcing",
        "unités en échec": not vu["unités en échec"].strip(), "ports à l'écoute": not ports,
        "écran de connexion": vu["écran de connexion"].strip() == "active"}.items() if not bon]
    if fautes:
        raise Echec("bilan : " + ", ".join(f"{n} ({vu[n][:300]})" for n in fautes))


def sans_boucle(m):
    """systemd casse une boucle d'ordre en supprimant une étape du démarrage, sans aucune unité en échec."""
    boucles = m.executer("journalctl -b --no-pager -o cat | grep -i 'ordering cycle'")[1]
    if boucles:
        raise Echec(f"boucle d'ordre au démarrage : {boucles[:600]}")


def polices(m):
    """MIG-006 : un document Office garde ses coupures si la police de remplacement a le même encombrement."""
    for office, ici in {"Calibri": "Carlito", "Cambria": "Caladea", "Arial": "Liberation Sans",
                        "Times New Roman": "Liberation Serif"}.items():
        dit = m.executer(f"fc-match -f '%{{family}}' {shlex.quote(office)}")[1]
        if ici not in dit:
            raise Echec(f"MIG-006 : {office} devient « {dit} » au lieu de {ici}")


def reseau(m):
    """La console répond avant le réseau, qui attend le pare-feu (ADR-092)."""
    if m.executer("nm-online -q -t 60", 70)[0]:
        raise Echec("pas de réseau une minute après le démarrage")


def mettre_a_jour(m, attendue, oubli=0):
    """« oubli » : secondes entre la mise à jour prête et l'arrêt. Personne n'éteint sa machine dans la seconde."""
    reseau(m)
    debut = time.monotonic()
    code, sortie = m.executer("bootc upgrade 2>&1 | tail -5; exit ${PIPESTATUS[0]}", 900)
    if code:
        raise Echec(f"mise à jour vers {attendue} : {sortie}")
    time.sleep(oubli)
    redemarrer(m)
    if marque(m) != attendue:
        print(m.executer("journalctl --list-boots --no-pager; bootc status 2>&1; journalctl -b -1 --no-pager | tail -60; "
                         "journalctl --no-pager -u ostree-finalize-staged -u 'greenboot*' | tail -40; findmnt /boot; df -h /boot")[1], flush=True)
        raise Echec(f"attendu {attendue}, trouvé {marque(m)}")
    etape(f"mise à jour vers {attendue}", f"{time.monotonic() - debut:.0f} s")


def deposer(m, attendus, nom, taille):
    """Écrit un document, attend qu'il soit sur le disque, et note son empreinte ici, hors de la machine coupée."""
    code, sortie = m.executer(f"set -e; mkdir -p /home/temoins; cd /home/temoins; head -c {taille} /dev/urandom > {nom}; sync {nom} .; sha256sum {nom}")
    if code:
        raise Echec(f"document {nom} non écrit : {sortie}")
    attendus.update(juges.sommes(sortie))


def documents(m, attendus):
    """Relit tous les documents confirmés. Rend ce qui manque, a changé ou est en trop."""
    code, sortie = m.executer("cd /home/temoins && find . -type f -printf '%P\\0' | xargs -0 sha256sum", 120)
    if code:
        return [f"illisibles : {sortie[-300:]}"]
    try:
        return juges.ecarts(attendus, juges.sommes(sortie))
    except ValueError as e:
        return [str(e)]


def refus(m, nom):
    etat = "bootc status --format=json"
    avant = juges.prete(m.executer(etat)[1])
    code, sortie = m.executer("bootc upgrade 2>&1 | tail -3; exit ${PIPESTATUS[0]}", 600)
    etape(f"refus, {nom}", sortie[-300:])
    faute = juges.refuse(nom, code, sortie, avant, juges.prete(m.executer(etat)[1]))
    if faute:
        raise Echec(f"{nom} : {faute}")


def attente_perimee(m):
    """Courant coupé après l'annonce de la version suivante, avant sa pose. La version saine doit rester."""
    avant = marque(m)
    m.executer("systemctl is-system-running --wait", 240)
    code, sortie = m.executer("bootc upgrade 2>&1 | tail -3; exit ${PIPESTATUS[0]}", 900)
    if code:
        raise Echec(f"mise à jour non préparée : {sortie}")
    prete = json.loads(m.executer("bootc status --format=json")[1])["status"]["staged"]["image"]["imageDigest"]
    # Ce que greenboot écrit à l'arrêt, juste avant qu'ostree pose la version. La coupure tombe entre les deux.
    code, sortie = m.executer("mount -o remount,rw /boot && grub2-editenv /boot/grub2/grubenv set fallback=1 "
                              f"greenboot_next_deployment_id={prete} && sync -f /boot && mount -o remount,bind,ro /boot")
    if code:
        raise Echec(f"annonce impossible : {sortie}")
    m.couper()
    m.demarrer()
    m.attendre(420)
    m.executer("systemctl is-system-running --wait", 240)
    dit = m.executer("journalctl -b --no-pager -o cat -u greenboot-healthcheck | grep -iE 'jamais posée|fallback|rollback' | tail -5")[1]
    redemarrer(m)
    if marque(m) != avant:
        raise Echec(f"une version saine a été quittée : {avant} vers {marque(m)} ; {dit}")
    if "jamais posée" not in dit:
        raise Echec(f"le cas n'a pas été provoqué, l'essai ne prouve rien : {dit}")
    etape("mise à jour annoncée jamais posée", f"{avant} gardée ; {dit}")


def enquete(m):
    return m.executer("cat /etc/abib-identites; ls -lZ /var/lib/abib/identites /etc/passwd; systemctl --no-pager status abib-identites-appliquer abib-identites-noter.path; "
                      "journalctl --no-pager -b -u 'abib-identites*' | tail -30; journalctl --no-pager -b | grep -iE 'cycle|avc.*(passwd|shadow|abib)' | tail -20")[1]


def identites(m):
    """STO-S5 : compte supprimé et mot de passe changé, puis retour à la version d'avant."""
    m.executer("useradd -m partant; echo 'root:premier' | chpasswd; sleep 3")
    avant = marque(m)
    yield avant
    m.executer("userdel -r partant; echo 'root:second' | chpasswd; sleep 3")
    attendu = m.executer("grep '^root:' /etc/shadow")[1]
    code, sortie = m.executer("bootc rollback 2>&1", 120)
    if code:
        raise Echec(f"retour refusé : {sortie}")
    redemarrer(m)
    revenu = marque(m)
    absent = m.executer("getent passwd partant")[0] != 0
    garde = m.executer("grep '^root:' /etc/shadow")[1] == attendu
    etape("retour choisi, comptes", {"version": revenu, "compte supprimé absent": absent, "nouveau mot de passe gardé": garde})
    if revenu != avant or not absent or not garde:
        etape("journal des comptes", enquete(m))
        raise Echec("le retour a ramené d'anciens comptes")


def casser(m):
    """MAJ-S3 : la version E ne montre jamais son écran de connexion. La machine doit revenir seule à C."""
    reseau(m)
    code, sortie = m.executer("bootc upgrade 2>&1", 900)
    if code:
        raise Echec(f"version cassée non préparée : {sortie[-500:]}")
    avant, compte = demarrage(m), int(m.executer("journalctl --list-boots -q | wc -l")[1])
    m.executer("useradd -M renvoye; echo 'root:troisieme' | chpasswd; sleep 3")
    m.executer("systemd-run --on-active=1 systemctl reboot")
    fin, vues, attendu = time.monotonic() + 900, [], ""
    while time.monotonic() < fin:
        time.sleep(5)
        try:
            if demarrage(m) in ("", avant):
                continue
            version = marque(m)
        except (Echec, OSError, ValueError):
            continue
        if vues[-1:] != [version]:
            vues.append(version)
        if version == "E" and not attendu:
            # STO-S5, retour automatique : la version cassée supprime un compte et change un mot de passe.
            try:
                m.executer("userdel renvoye; echo 'root:quatrieme' | chpasswd; sleep 3", 20)
                attendu = m.executer("grep '^root:' /etc/shadow", 5)[1]
            except (Echec, OSError):
                continue
        if version == "C":
            break
    essais = int(m.executer("journalctl --list-boots -q | wc -l")[1]) - compte - 1
    etape("retour après version cassée", {"versions vues": vues, "démarrages de E": essais})
    if vues[-1:] != ["C"] or essais != 3:
        raise Echec("la version cassée devait démarrer trois fois, puis laisser la place (MAJ-003)")
    absent = m.executer("getent passwd renvoye")[0] != 0
    garde = bool(attendu) and m.executer("grep '^root:' /etc/shadow")[1] == attendu
    etape("retour automatique, comptes", {"changés sous E": bool(attendu), "compte supprimé absent": absent, "nouveau mot de passe gardé": garde})
    if not absent or not garde:
        etape("journal des comptes", enquete(m))
        raise Echec("le retour automatique a ramené d'anciens comptes")


def sain(m):
    m.executer("systemctl is-system-running --wait", 240)
    return set(m.executer("systemctl --failed --no-legend --plain | cut -d' ' -f1")[1].split())


def coupures(m, version, nombre, graine):
    """Coupe à un instant tiré au sort, du premier octet téléchargé au bureau de la version suivante.

    Chaque coupure a sa version neuve, avec 64 Mo jamais vus : sans cela, tout serait déjà là et la coupure tomberait après."""
    hasard = random.Random(graine)

    def nouvelle(nom):
        preparer(version, nom, lest="64")
        publier(nom)
        lancer("podman", "rmi", "--force", f"localhost/essai:{nom}", stdout=subprocess.DEVNULL)

    base = sain(m)
    nouvelle("n0")
    debut = time.monotonic()
    mettre_a_jour(m, "n0")
    duree = time.monotonic() - debut
    courante, gardees, fautes, attendus = "n0", 0, [], {}
    for i in range(nombre):
        suivante = f"n{i + 1}"
        nouvelle(suivante)
        deposer(m, attendus, str(i), 200_000)
        m.executer("systemd-run --collect sh -c 'bootc upgrade && systemctl reboot'")
        attente = hasard.uniform(0, duree)
        time.sleep(attente)
        m.couper()
        m.demarrer()
        m.attendre(420)
        trouvee = marque(m)
        perdus = documents(m, attendus)
        nouvelles = sain(m) - base
        if trouvee not in (courante, suivante) or perdus or nouvelles:
            fautes.append({"coupure": i, "à": round(attente, 1), "avant": courante, "version": trouvee, "documents": perdus, "unités": sorted(nouvelles)})
            print("FAUTE", fautes[-1], flush=True)
        print(f"coupure {i} à {attente:.1f} s : {'ancienne' if trouvee == courante else 'nouvelle'} ({trouvee})", flush=True)
        gardees += trouvee == courante
        courante = trouvee
    # Un recul abusif ne se voit qu'au démarrage suivant : la dernière coupure a droit au sien.
    sain(m)
    redemarrer(m)
    if marque(m) != courante:
        fautes.append({"coupure": "après la dernière", "avant": courante, "version": marque(m)})
    etape("coupures", {"nombre": nombre, "fenêtre s": round(duree), "réveils sur l'ancienne": gardees,
                       "réveils sur la nouvelle": nombre - gardees, "fautes": fautes})
    if fautes:
        raise Echec(f"{len(fautes)} coupures avec faute")
    if not 0 < gardees < nombre:
        raise Echec("toutes les coupures tombent du même côté : la fenêtre est mal placée")


def allers(m, version, nombre, graine):
    """Passe d'une version à l'autre N fois. Chacune écrit, l'autre doit tout relire ; un compte change à chaque fois."""
    hasard = random.Random(graine)
    preparer(version, "B")
    base = sain(m)
    publier("B")
    mettre_a_jour(m, "B")
    m.executer("mkdir -p /var/lib/abib/banc")
    courante, fautes, durees, attendus = "B", [], [], {}
    for i in range(nombre):
        taille = hasard.choice((300, 60_000, 5_000_000))
        deposer(m, attendus, str(i), taille)
        script = (f"set -e; echo '{courante} {i}' >> /var/lib/abib/banc/registre; "
                  f"useradd -M essai{i}; echo 'essai{i}:passe{i}' | chpasswd; ")
        if i:
            script += f"userdel essai{i - 1}; "
        code, sortie = m.executer(script + "sync; sleep 3; bootc rollback 2>&1", 180)
        attendu = m.executer(f"grep '^essai{i}:' /etc/shadow")[1]
        if code:
            raise Echec(f"retour refusé : {sortie}")
        debut = time.monotonic()
        redemarrer(m)
        durees.append(time.monotonic() - debut)
        autre = "A" if courante == "B" else "B"
        courante = marque(m)
        perdus = documents(m, attendus)
        lignes = m.executer("wc -l < /var/lib/abib/banc/registre")[1]
        comptes = m.executer("grep -c '^essai' /etc/passwd")[1]
        garde = bool(attendu) and m.executer(f"grep '^essai{i}:' /etc/shadow")[1] == attendu
        nouvelles = sorted(sain(m) - base)
        if courante != autre or perdus or lignes != str(i + 1) or comptes != "1" or not garde or nouvelles:
            fautes.append({"aller": i, "version": courante, "documents": perdus, "registre": lignes, "comptes": comptes,
                           "mot de passe gardé": garde, "unités": nouvelles})
            print("FAUTE", fautes[-1], flush=True)
        print(f"aller {i} : version {courante}", flush=True)
    etape("allers-retours", {"nombre": nombre, "redémarrage s, médiane": round(sorted(durees)[len(durees) // 2]), "fautes": fautes})
    if fautes:
        raise Echec(f"{len(fautes)} allers-retours avec faute")


def main(version, mode="", nombre="20", graine="1"):
    exiger_jetable()
    ESSAI.mkdir(parents=True, exist_ok=True)
    registre.ouvrir()
    preparer(version, "A")
    publier("A")
    m = Machine(registre.installer("localhost/essai:A", ESSAI / "disque.raw"), ESSAI / "vm")
    try:
        m.demarrer()
        m.attendre(480)
        if mode:
            {"coupures": coupures, "allers": allers}[mode](m, version, int(nombre), int(graine))
            return
        bilan(m)
        sans_boucle(m)
        polices(m)
        time.sleep(15)
        m.photo(ESSAI / "ecran-A.png")
        for suivante in "BC":
            preparer(version, suivante)
        publier("B")
        mettre_a_jour(m, "B", oubli=150)
        comptes = identites(m)
        next(comptes)
        publier("C")
        mettre_a_jour(m, "C")
        next(comptes, None)
        mettre_a_jour(m, "C")
        preparer(version, "F")
        publier("F")
        attente_perimee(m)
        reseau(m)
        preparer(version, "D")
        publier("D", None)
        refus(m, "image non signée")
        publier("D", "etrangere")
        refus(m, "clé étrangère")
        preparer(version, "E", "oui")
        publier("E")
        casser(m)
        m.photo(ESSAI / "ecran-retour.png")
    except (Echec, OSError):
        try:
            m.photo(ESSAI / "ecran-echec.png")
        except (Echec, OSError):
            pass
        raise
    finally:
        m.couper()


if __name__ == "__main__":
    if len(sys.argv) not in (2, 5):
        sys.exit(__doc__)
    os.umask(0o022)
    try:
        main(*sys.argv[1:])
    except (Echec, subprocess.CalledProcessError) as e:
        sys.exit(f"ÉCHEC {e}")
