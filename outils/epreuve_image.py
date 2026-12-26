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

from image import RACINE
from machine import Echec, Machine, exiger_jetable

ESSAI = RACINE / "sortie" / "essai"
DEPOT = "10.0.2.2:5000/abib"
REGISTRE = "docker.io/library/registry@sha256:a3d8aaa63ed8681a604f1dea0aa03f100d5895b6a58ace528858a7b332415373"
MESURES = {}


def lancer(*args, **options):
    print("+", *args, flush=True)
    subprocess.run([str(a) for a in args], check=True, **options)


def etape(nom, valeur):
    MESURES[nom] = valeur
    print(f"=== {nom} : {valeur}", flush=True)
    (ESSAI / "mesures.json").write_text(json.dumps(MESURES, ensure_ascii=False, indent=2), encoding="utf-8")


def confiance():
    """Clé éphémère, créée ici et détruite avec la machine. Aucun lien avec une clé de publication."""
    racine = ESSAI / "confiance"
    for d in ("etc/containers/registries.d", "etc/containers/registries.conf.d", "usr/share/abib-essai"):
        (racine / d).mkdir(parents=True, exist_ok=True)
    (ESSAI / "phrase").write_text("")
    for nom in ("bonne", "etrangere"):
        lancer("skopeo", "generate-sigstore-key", "--output-prefix", ESSAI / nom, "--passphrase-file", ESSAI / "phrase")
    (racine / "usr/share/abib-essai/essai.pub").write_bytes((ESSAI / "bonne.pub").read_bytes())
    regle = [{"type": "sigstoreSigned", "keyPath": "/usr/share/abib-essai/essai.pub", "signedIdentity": {"type": "matchRepository"}}]
    politique = {"default": [{"type": "reject"}], "transports": {"docker": {DEPOT: regle}}}
    (racine / "etc/containers/policy.json").write_text(json.dumps(politique))
    attaches = f"docker:\n  {DEPOT}:\n    use-sigstore-attachments: true\n"
    (racine / "etc/containers/registries.d/essai.yaml").write_text(attaches)
    (racine / "etc/containers/registries.conf.d/essai.conf").write_text(f'[[registry]]\nlocation = "{DEPOT.split("/", maxsplit=1)[0]}"\ninsecure = true\n')
    os.makedirs("/etc/containers/registries.d", exist_ok=True)
    lancer("cp", racine / "etc/containers/registries.d/essai.yaml", "/etc/containers/registries.d/")


def preparer(version, marque, casse="non"):
    lancer("podman", "build", "-q", "--build-arg", f"ORIGINE=localhost/abib:{version}", "--build-arg", f"MARQUE={marque}",
           "--build-arg", f"CASSE={casse}", "-t", f"localhost/essai:{marque}", "-f", RACINE / "essais/machine/Containerfile", RACINE)


def publier(marque, cle="bonne"):
    signature = ["--sign-by-sigstore-private-key", ESSAI / f"{cle}.private", "--sign-passphrase-file", ESSAI / "phrase"] if cle else []
    lancer("skopeo", "copy", "-q", "--dest-tls-verify=false", *signature, f"containers-storage:localhost/essai:{marque}", f"docker://{DEPOT}:stable")


def installer(marque):
    disque = ESSAI / "disque.raw"
    lancer("truncate", "-s", "20G", disque)
    lancer("podman", "run", "--rm", "--privileged", "--pid=host", "--network=host", "--security-opt", "label=type:unconfined_t",
           "-v", "/dev:/dev", "-v", "/var/lib/containers:/var/lib/containers", "-v", f"{ESSAI}:/essai", f"localhost/essai:{marque}",
           "bootc", "install", "to-disk", "--via-loopback", "--generic-image", "--source-imgref", f"docker://{DEPOT}:stable",
           "--target-imgref", f"{DEPOT}:stable", "--enforce-container-sigpolicy", "--karg", "console=ttyS0", "/essai/disque.raw")
    return disque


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


def mettre_a_jour(m, attendue):
    debut = time.monotonic()
    code, sortie = m.executer("bootc upgrade 2>&1 | tail -5; exit ${PIPESTATUS[0]}", 900)
    if code:
        raise Echec(f"mise à jour vers {attendue} : {sortie}")
    redemarrer(m)
    if marque(m) != attendue:
        raise Echec(f"attendu {attendue}, trouvé {marque(m)}")
    etape(f"mise à jour vers {attendue}", f"{time.monotonic() - debut:.0f} s")


def refus(m, nom):
    code, sortie = m.executer("bootc upgrade 2>&1 | tail -3; exit ${PIPESTATUS[0]}", 600)
    if code == 0:
        raise Echec(f"{nom} : l'image a été acceptée")
    etape(f"refus, {nom}", sortie[-300:])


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
        raise Echec("le retour a ramené d'anciens comptes")


def casser(m):
    """MAJ-S3 : la version E ne montre jamais son écran de connexion. La machine doit revenir seule à C."""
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
    # Sans démarrage de E, revenir à C ne prouverait rien.
    if vues[-1:] != ["C"] or essais < 1:
        raise Echec("la version cassée n'a pas été essayée puis abandonnée")
    absent = m.executer("getent passwd renvoye")[0] != 0
    garde = bool(attendu) and m.executer("grep '^root:' /etc/shadow")[1] == attendu
    etape("retour automatique, comptes", {"changés sous E": bool(attendu), "compte supprimé absent": absent, "nouveau mot de passe gardé": garde})
    if not absent or not garde:
        raise Echec("le retour automatique a ramené d'anciens comptes")


def sain(m):
    m.executer("systemctl is-system-running --wait", 240)
    return set(m.executer("systemctl --failed --no-legend --plain | cut -d' ' -f1")[1].split())


def coupures(m, version, nombre, graine):
    """Coupe à un instant tiré au sort, de la première couche téléchargée au bureau de la version suivante."""
    hasard = random.Random(graine)
    preparer(version, "B")
    base = sain(m)
    publier("B")
    debut = time.monotonic()
    mettre_a_jour(m, "B")
    duree = time.monotonic() - debut
    m.executer("mkdir -p /home/temoins")
    versions, courante, fautes = {"A": 0, "B": 0}, "B", []
    for i in range(nombre):
        autre = "A" if courante == "B" else "B"
        publier(autre)
        m.executer(f"head -c 200000 /dev/urandom > /home/temoins/{i}; sync /home/temoins/{i}; "
                   f"cd /home/temoins; sha256sum {i} >> liste; sync liste /home/temoins")
        m.executer("systemd-run --collect sh -c 'bootc upgrade && systemctl reboot'")
        attente = hasard.uniform(0, duree)
        time.sleep(attente)
        m.couper()
        m.demarrer()
        m.attendre(420)
        courante = marque(m)
        code, perdus = m.executer("cd /home/temoins && sha256sum --quiet -c liste 2>&1 | tail -5; exit ${PIPESTATUS[0]}")
        nouvelles = sain(m) - base
        if courante not in versions or code or nouvelles:
            fautes.append({"coupure": i, "à": round(attente, 1), "version": courante, "documents": perdus, "unités": sorted(nouvelles)})
            print("FAUTE", fautes[-1], flush=True)
        versions[courante] = versions.get(courante, 0) + 1
        print(f"coupure {i} à {attente:.1f} s : version {courante}", flush=True)
    etape("coupures", {"nombre": nombre, "fenêtre s": round(duree), "versions au réveil": versions, "fautes": fautes})
    if fautes:
        raise Echec(f"{len(fautes)} coupures avec faute")


def allers(m, version, nombre, graine):
    """Passe d'une version à l'autre N fois. Chacune écrit, l'autre doit tout relire ; un compte change à chaque fois."""
    hasard = random.Random(graine)
    preparer(version, "B")
    base = sain(m)
    publier("B")
    mettre_a_jour(m, "B")
    m.executer("mkdir -p /home/temoins /var/lib/abib/banc")
    courante, fautes, durees = "B", [], []
    for i in range(nombre):
        taille = hasard.choice((300, 60_000, 5_000_000))
        script = (f"head -c {taille} /dev/urandom > /home/temoins/{i}; echo '{courante} {i}' >> /var/lib/abib/banc/registre; "
                  f"cd /home/temoins; sha256sum {i} >> liste; useradd -M essai{i}; echo 'essai{i}:passe{i}' | chpasswd; ")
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
        perdus = m.executer("cd /home/temoins && sha256sum --quiet -c liste 2>&1 | tail -5")[1]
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
    confiance()
    # 10.0.2.2 est l'hôte vu de la machine virtuelle. La signature porte le nom du dépôt : un seul nom des deux côtés.
    lancer("ip", "address", "replace", "10.0.2.2/32", "dev", "lo")
    lancer("podman", "run", "-d", "--name", "registre", "--network=host", REGISTRE)
    preparer(version, "A")
    publier("A")
    m = Machine(installer("A"), ESSAI / "vm")
    try:
        m.demarrer()
        m.attendre(480)
        if mode:
            {"coupures": coupures, "allers": allers}[mode](m, version, int(nombre), int(graine))
            return
        bilan(m)
        time.sleep(15)
        m.photo(ESSAI / "ecran-A.png")
        for suivante in "BC":
            preparer(version, suivante)
        publier("B")
        mettre_a_jour(m, "B")
        comptes = identites(m)
        next(comptes)
        publier("C")
        mettre_a_jour(m, "C")
        next(comptes, None)
        mettre_a_jour(m, "C")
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
