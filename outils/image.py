#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Verrouille, télécharge et construit l'image ABIB (IMG-001, IMG-002).

    image.py verrouiller          résout les paquets et réécrit image/verrous/
    image.py telecharger          remplit sortie/rpms/ et contrôle chaque empreinte
    image.py verrouiller-cle      résout ce que la clé d'installation ajoute, sans toucher aux autres verrous
    image.py telecharger-cle      remplit sortie/rpms/cle
    image.py construire VERSION   construit sans réseau
    image.py corriger PAQUET...   voie rapide : ces paquets seuls, sur la base figée (IMG-008, VUL-003)
"""
import base64
import contextlib
import hashlib
import json
import os
import re
import shutil
import subprocess
import sys
import tempfile
import urllib.error
import urllib.request
from pathlib import Path

RACINE = Path(__file__).resolve().parent.parent
IMAGE = RACINE / "image"
VERROUS = IMAGE / "verrous"
RPMS = RACINE / "sortie" / "rpms"
IDENTITE = RACINE / "sortie" / "identite"
ENSEMBLES = {"constructeur": "paquets-constructeur.txt", "systeme": "paquets.txt"}
DNF = "dnf -y --setopt=install_weak_deps=False --setopt=keepcache=False"
VERSION = re.compile(r"20\d\d\.(0[1-9]|1[0-2])\.\d+")
FORMAT_NEVRA = r"%{NAME}-%|EPOCH?{%{EPOCH}:}|%{VERSION}-%{RELEASE}.%{ARCH}"


class Echec(Exception):
    pass


def lignes_utiles(texte):
    return [l.strip() for l in texte.splitlines() if l.strip() and not l.startswith("#")]


BASE_SUIVIE = "quay.io/fedora/fedora-bootc:45"
BASE_COPIEE = "ghcr.io/abib17drame/abib-base"
DEPOT_APPLICATIONS = "https://dl.flathub.org/repo/flathub.flatpakrepo"
CLE_FLATHUB = "6E5C05D979C76DAF93C081354184DD4D907A7CAE"


def base():
    (reference,) = lignes_utiles((VERROUS / "base.txt").read_text(encoding="utf-8"))
    if not re.fullmatch(r"[\w./-]+@sha256:[0-9a-f]{64}", reference):
        raise Echec(f"base non figée par empreinte : {reference}")
    return reference


def lire_verrou(texte):
    """Rend {nevra: empreinte}. Refuse une ligne mal formée ou un doublon."""
    verrou = {}
    for ligne in lignes_utiles(texte):
        m = re.fullmatch(r"([0-9a-f]{64})  (\S+\.(?:x86_64|i686|noarch))", ligne)
        if not m or m[2] in verrou:
            raise Echec(f"verrou illisible ou en double : {ligne}")
        verrou[m[2]] = m[1]
    if not verrou:
        raise Echec("verrou vide")
    return verrou


def ecarts(verrou, trouves):
    """Compare le verrou aux paquets présents, tous deux {nevra: empreinte}."""
    problemes = [f"absent : {n}" for n in sorted(verrou.keys() - trouves.keys())]
    problemes += [f"non verrouillé : {n}" for n in sorted(trouves.keys() - verrou.keys())]
    problemes += [f"empreinte différente : {n}" for n in sorted(verrou.keys() & trouves.keys()) if verrou[n] != trouves[n]]
    return problemes


def lancer(*args):
    subprocess.run(args, check=True)


def dans_la_base(script, *montages, reseau=True):
    options = [o for source, cible in montages for o in ("-v", f"{source}:{cible}")]
    lancer("podman", "run", "--rm", *options, *([] if reseau else ["--network=none"]), base(), "bash", "-euc", script)


def paquets_de(dossier):
    """Les seuls paquets, dans de vrais fichiers. Tout autre contenu arrête la construction."""
    trouves = sorted(dossier.iterdir())
    intrus = [f.name for f in trouves if f.is_symlink() or not f.is_file() or not re.fullmatch(r"[\w.+~^:%-]+\.rpm", f.name)]
    if intrus:
        raise Echec(f"fichiers inattendus dans {dossier.name} : " + ", ".join(intrus))
    return trouves


def ranger(sortie, dossier):
    """Rend {nevra: empreinte}. Deux fichiers pour un même paquet : lequel serait installé ?"""
    trouves = {}
    for ligne in lignes_utiles(sortie):
        fichier, nevra = ligne.rsplit(" ", 1)
        if nevra in trouves:
            raise Echec(f"paquet en double : {nevra}")
        trouves[nevra] = hashlib.sha256((dossier / fichier).read_bytes()).hexdigest()
    return trouves


@contextlib.contextmanager
def figes(nom):
    """Une copie que nul autre n'ouvre, contrôlée après la copie : ce qui est vérifié est ce qui s'installe."""
    verrou = lire_verrou((VERROUS / f"{nom}.txt").read_text(encoding="utf-8"))
    with tempfile.TemporaryDirectory(prefix="figes-", dir=RACINE / "sortie") as lieu:
        for f in paquets_de(RPMS / nom):
            shutil.copyfile(f, Path(lieu, f.name), follow_symlinks=False)
        problemes = ecarts(verrou, inventorier(Path(lieu)))
        if problemes:
            raise Echec(f"{nom} :\n" + "\n".join(problemes))
        yield lieu


def inventorier(dossier):
    paquets_de(dossier)
    sortie = subprocess.run(
        ["podman", "run", "--rm", "--network=none", "-v", f"{dossier}:/rpms:ro", base(), "bash", "-euc",
         f"rpm -qp --nosignature --qf '%{{NAME}}\\t{FORMAT_NEVRA}\\n' /rpms/*.rpm > /dev/null; "
         f"for f in /rpms/*.rpm; do echo \"$(basename $f) $(rpm -qp --nosignature --qf '{FORMAT_NEVRA}' $f)\"; done"],
        check=True, capture_output=True, text=True).stdout
    return ranger(sortie, dossier)


def preparer(dossier):
    dossier.mkdir(parents=True, exist_ok=True)
    for f in [*dossier.glob("*.rpm"), dossier / "liste"]:
        f.unlink(missing_ok=True)


def construire_identite(version):
    preparer(IDENTITE)
    with figes("constructeur") as rpms:
        dans_la_base(
            f"dnf -y --disablerepo='*' install /rpms/*.rpm >/dev/null; "
            f"ABIB_VERSION={version} SOURCE_DATE_EPOCH={date_source()} bash /source/image/etapes/identite.sh",
            (rpms, "/rpms:ro"), (RACINE, "/source:ro"), (IDENTITE, "/identite"), reseau=False)


def verrouiller_base():
    """La base du jour, copiée chez nous puis figée par son empreinte (ADR-031).

    Fedora efface ses anciennes bases en un jour : sans copie, une version publiée ne se reconstruirait plus.
    """
    brut = json.loads(lire_registre("--raw", f"docker://{BASE_SUIVIE}"))
    (empreinte,) = [m["digest"] for m in brut["manifests"] if m["platform"]["architecture"] == "amd64"]
    source = f"{BASE_SUIVIE.rpartition(':')[0]}@{empreinte}"
    version = json.loads(lire_registre(f"docker://{source}"))["Labels"].get("org.opencontainers.image.version", "inconnue")
    if not re.fullmatch(r"[\w.-]+", version):
        raise Echec(f"version de base illisible : {version}")
    lancer("skopeo", "copy", "--preserve-digests", f"docker://{source}", f"docker://{BASE_COPIEE}:{version}")
    (VERROUS / "base.txt").write_text(f"# Copie de {BASE_SUIVIE}, version {version}\n{BASE_COPIEE}@{empreinte}\n", encoding="utf-8")
    print(f"base : {version}")


def lire_registre(*arguments):
    return subprocess.run(["skopeo", "inspect", *arguments], check=True, capture_output=True, text=True).stdout


def verrouiller_applications():
    """Le dépôt des applications, avec sa clé publique. Son empreinte est écrite ici : une autre clé arrête tout."""
    with urllib.request.urlopen(DEPOT_APPLICATIONS, timeout=60) as reponse:
        depot = reponse.read().decode()
    ligne = next(l for l in depot.splitlines() if l.startswith("GPGKey="))
    vue = subprocess.run(["gpg", "--show-keys", "--with-colons"], input=base64.b64decode(ligne[7:]), check=True, capture_output=True).stdout
    empreintes = [l.split(":")[9] for l in vue.decode().splitlines() if l.startswith("fpr")]
    if CLE_FLATHUB not in empreintes:
        raise Echec(f"clé inattendue : {empreintes}")
    (VERROUS / "flathub.flatpakrepo").write_text(depot, encoding="utf-8")
    absentes = []
    for nom in lignes_utiles((IMAGE / "racine/usr/share/abib/applications-origine").read_text(encoding="utf-8")):
        try:
            with urllib.request.urlopen(f"https://flathub.org/api/v2/appstream/{nom}", timeout=60) as reponse:
                fiche = json.load(reponse)
            print(f"{nom} : {fiche['name']}, {fiche.get('project_license')}")
        except (urllib.error.HTTPError, KeyError, TypeError) as e:
            absentes.append(f"{nom} ({e})")
    if absentes:
        raise Echec("absentes de Flathub : " + ", ".join(absentes))


def verrouiller():
    verrouiller_base()
    verrouiller_applications()
    for nom, liste in ENSEMBLES.items():
        paquets = " ".join(lignes_utiles((IMAGE / liste).read_text(encoding="utf-8")))
        dossier = RPMS / nom
        preparer(dossier)
        montages, options, extra = [(dossier, "/rpms")], "", ""
        if nom == "systeme":
            construire_identite("2000.01.0")
            montages.append((IDENTITE, "/identite:ro"))
            options, extra = "--allowerasing", "/identite/*.rpm"
        dans_la_base(
            f"{DNF} install {options} --store=/tmp/t {paquets} {extra}; "
            f"find /tmp/t -name '*.rpm' ! -name 'abib-*' -exec mv -t /rpms {{}} +", *montages)
        trouves = inventorier(dossier)
        corps = "".join(f"{e}  {n}\n" for n, e in sorted(trouves.items()))
        (VERROUS / f"{nom}.txt").write_text(f"# Écrit par outils/image.py verrouiller. Ne pas éditer.\n{corps}", encoding="utf-8")
        print(f"{nom} : {len(trouves)} paquets verrouillés")
    resoudre_cle()


def verrouiller_cle():
    """Par-dessus le système verrouillé : la clé et le disque installé portent les mêmes versions."""
    telecharger()
    construire_identite("2000.01.0")
    resoudre_cle()


def resoudre_cle():
    dossier = RPMS / "cle"
    preparer(dossier)
    paquets = " ".join(lignes_utiles((IMAGE / "paquets-cle.txt").read_text(encoding="utf-8")))
    dans_la_base(
        f"dnf -y --disablerepo='*' --setopt=install_weak_deps=False install --allowerasing /systeme/*.rpm /identite/*.rpm > /dev/null; "
        f"{DNF} install --enablerepo=updates-archive --store=/tmp/t {paquets}; find /tmp/t -name '*.rpm' -exec mv -t /rpms {{}} +",
        (RPMS / "systeme", "/systeme:ro"), (IDENTITE, "/identite:ro"), (dossier, "/rpms"))
    trouves = inventorier(dossier)
    corps = "".join(f"{e}  {n}\n" for n, e in sorted(trouves.items()))
    (VERROUS / "cle.txt").write_text(f"# Écrit par outils/image.py verrouiller-cle. Ne pas éditer.\n{corps}", encoding="utf-8")
    print(f"cle : {len(trouves)} paquets verrouillés")


def identite_rpm(nevra):
    """`openssl-libs-1:3.5.4-2.fc45.x86_64` : le nom et l'architecture, sans la version."""
    reste, _, architecture = nevra.rpartition(".")
    return reste.rsplit("-", 2)[0], architecture


def corrige(verrou, nouveaux, demandes):
    """Le verrou avec les seuls paquets corrigés. Refuse un correctif qui n'apporte pas ce qu'on a demandé."""
    absents = set(demandes) - {identite_rpm(n)[0] for n in nouveaux}
    if absents:
        raise Echec("aucun correctif chez Fedora pour : " + ", ".join(sorted(absents)))
    remplaces = {identite_rpm(n) for n in nouveaux}
    return {n: e for n, e in verrou.items() if identite_rpm(n) not in remplaces} | nouveaux


def corriger(*demandes):
    """La base et les autres verrous ne bougent pas. Le diff du verrou montre tout ce que le correctif emporte."""
    if any(not re.fullmatch(r"[A-Za-z0-9][\w.+-]*", d) for d in demandes):
        raise Echec("nom de paquet illisible")
    telecharger()
    construire_identite("2000.01.0")
    dossier = RPMS / "correctif"
    preparer(dossier)
    dans_la_base(
        "dnf -y --disablerepo='*' --setopt=install_weak_deps=False install --allowerasing /systeme/*.rpm /identite/*.rpm > /dev/null; "
        f"{DNF} upgrade --store=/tmp/t {' '.join(demandes)}; find /tmp/t -name '*.rpm' -exec mv -t /rpms {{}} +",
        (RPMS / "systeme", "/systeme:ro"), (IDENTITE, "/identite:ro"), (dossier, "/rpms"))
    nouveaux = inventorier(dossier) if any(dossier.glob("*.rpm")) else {}
    chemin = VERROUS / "systeme.txt"
    neuf = corrige(lire_verrou(chemin.read_text(encoding="utf-8")), nouveaux, demandes)
    corps = "".join(f"{e}  {n}\n" for n, e in sorted(neuf.items()))
    chemin.write_text(f"# Écrit par outils/image.py corriger. Ne pas éditer.\n{corps}", encoding="utf-8")
    print("correctif : " + ", ".join(sorted(nouveaux)))


def telecharger_cle():
    telecharger(("cle",))


def telecharger(noms=tuple(ENSEMBLES)):
    for nom in noms:
        verrou, dossier = lire_verrou((VERROUS / f"{nom}.txt").read_text(encoding="utf-8")), RPMS / nom
        dossier.mkdir(parents=True, exist_ok=True)
        if not any(dossier.glob("*.rpm")) or ecarts(verrou, inventorier(dossier)):
            preparer(dossier)
            (dossier / "liste").write_text("\n".join(verrou), encoding="utf-8")
            dans_la_base("xargs -n 200 dnf -y download --enablerepo=updates-archive --destdir=/rpms < /rpms/liste", (dossier, "/rpms"))
            (dossier / "liste").unlink()
        problemes = ecarts(verrou, inventorier(dossier))
        if problemes:
            raise Echec(f"{nom} :\n" + "\n".join(problemes))
        print(f"{nom} : {len(verrou)} paquets conformes au verrou")


def date_source():
    return subprocess.run(["git", "-C", str(RACINE), "log", "-1", "--format=%ct"], check=True, capture_output=True, text=True).stdout.strip()


def construire(version):
    if not VERSION.fullmatch(version):
        raise Echec(f"version attendue sous la forme 2027.06.1, reçu {version}")
    composants = RACINE / "sortie" / "composants"
    if not (composants / "abib-barre").exists():
        raise Echec("composants absents : lancer outils/composants.py d'abord, sans droits d'administration")
    revision = subprocess.run(["git", "-C", str(RACINE), "rev-parse", "HEAD"], check=True, capture_output=True, text=True).stdout.strip()
    construire_identite(version)
    with figes("systeme") as rpms:
        lancer(
            "podman", "build", "--network=none", "--pull=missing", "--timestamp", date_source(),
            "--build-arg", f"BASE={base()}", "--build-arg", f"ABIB_VERSION={version}", "--build-arg", f"SOURCE_DATE_EPOCH={date_source()}",
            "--build-arg", f"ABIB_REVISION={revision}",
            "--label", f"org.opencontainers.image.version={version}", "--label", f"org.opencontainers.image.revision={revision}",
            "-v", f"{rpms}:/run/rpms:ro", "-v", f"{IDENTITE}:/run/identite:ro",
            "-v", f"{composants}:/run/composants:ro", "-v", f"{RACINE / 'image/racine'}:/run/racine:ro",
            "-t", f"localhost/abib:{version}", "-f", str(IMAGE / "Containerfile"), str(RACINE))


def main(args):
    commandes = {"verrouiller": (verrouiller, 0), "verrouiller-cle": (verrouiller_cle, 0), "telecharger-cle": (telecharger_cle, 0), "telecharger": (telecharger, 0), "construire": (construire, 1)}
    if args[:1] == ["corriger"] and len(args) > 1:
        commandes["corriger"] = (corriger, len(args) - 1)
    if not args or args[0] not in commandes or len(args) - 1 != commandes[args[0]][1]:
        print(__doc__, file=sys.stderr)
        return 2
    try:
        commandes[args[0]][0](*args[1:])
    except (Echec, subprocess.CalledProcessError) as e:
        print(f"ÉCHEC {e}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    os.umask(0o022)
    sys.exit(main(sys.argv[1:]))
