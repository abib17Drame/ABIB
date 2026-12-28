#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Compare l'inventaire de l'image aux avis de sécurité de Fedora (VUL-002, ADR-059).

    vulnerabilites.py                      la dernière version étiquetée, sinon les verrous d'ici. Demande podman
    vulnerabilites.py inventaire.spdx.json l'inventaire livré dans une image, /usr/share/abib/

Un avis dit quelle version corrige. Une faille que Fedora n'a pas encore corrigée ne se voit donc pas ici.
"""
import gzip
import hashlib
import itertools
import json
import lzma
import re
import subprocess
import sys
import urllib.request
import xml.etree.ElementTree as ET

import image

DEPOT = "https://dl.fedoraproject.org/pub/fedora/linux/updates/{}/Everything/x86_64/"
FEDORA = re.compile(r"\.fc(\d+)$")
# Les délais de specs/02-securite/vulnerabilites.md : ceux-ci ne peuvent pas attendre la version de la semaine.
PRESSANTES = ("Critical", "Important")
GRAVITES = {"Critical": "critique", "Important": "élevée", "Moderate": "moyenne", "Low": "faible"}


def comparer(a, b):
    """L'ordre de rpm : morceaux de chiffres ou de lettres, « ~ » avant tout, « ^ » juste après rien."""
    morceaux = [re.findall(r"\d+|[a-zA-Z]+|~|\^", x) for x in (a, b)]
    for x, y in itertools.zip_longest(*morceaux):
        if x == y:
            continue
        for signe, sens in (("~", -1), ("^", 1)):
            if x == signe or y == signe:
                if signe == "^" and None not in (x, y):
                    sens = -1
                return sens if x == signe else -sens
        if x is None or y is None:
            return -1 if x is None else 1
        if x.isdigit() and y.isdigit():
            if int(x) != int(y):
                return -1 if int(x) < int(y) else 1
        elif x.isdigit() != y.isdigit():
            return 1 if x.isdigit() else -1
        else:
            return -1 if x < y else 1
    return 0


def plus_ancienne(a, b):
    """a et b sont (époque, version, révision)."""
    if int(a[0]) != int(b[0]):
        return int(a[0]) < int(b[0])
    return (comparer(a[1], b[1]) or comparer(a[2], b[2])) < 0


def evr(texte):
    epoque, _, reste = texte.rpartition(":")
    version, _, revision = reste.rpartition("-")
    return (epoque or "0", version, revision)


def la_plus_basse(paires):
    """Un paquet peut être là deux fois, pour deux architectures ou deux noyaux. Celui qui date le plus parle pour tous."""
    trouves = {}
    for nom, version in paires:
        if nom not in trouves or plus_ancienne(version, trouves[nom]):
            trouves[nom] = version
    return trouves


def du_spdx(texte):
    return la_plus_basse((p["name"], evr(p["versionInfo"])) for p in json.loads(texte)["packages"])


def du_verrou(texte):
    trouves = []
    for nevra in image.lire_verrou(texte):
        nom, version, revision = nevra.rpartition(".")[0].rsplit("-", 2)
        trouves.append((nom, evr(f"{version}-{revision}")))
    return la_plus_basse(trouves)


def failles(inventaire, xml):
    """Rend {(gravité, paquet): (corrigée par, avis, date)}, l'avis le plus haut pour chaque gravité."""
    trouvees = {}
    for avis in ET.fromstring(xml).iterfind("update[@type='security']"):
        gravite = avis.findtext("severity") or ""
        date = avis.find("issued")
        for p in avis.iterfind("pkglist/collection/package"):
            nom, corrige = p.get("name"), (p.get("epoch") or "0", p.get("version"), p.get("release"))
            if nom not in inventaire or not plus_ancienne(inventaire[nom], corrige):
                continue
            deja = trouvees.get((gravite, nom))
            if deja is None or plus_ancienne(deja[0], corrige):
                trouvees[gravite, nom] = (corrige, avis.findtext("id"), date.get("date") if date is not None else "?")
    return trouvees


def lire(adresse):
    with urllib.request.urlopen(adresse, timeout=120) as reponse:
        return reponse.read()


def avis_de_fedora(numero):
    depot = DEPOT.format(numero)
    espace = "{http://linux.duke.edu/metadata/repo}"
    donnee = ET.fromstring(lire(depot + "repodata/repomd.xml")).find(f"{espace}data[@type='updateinfo']")
    if donnee is None:
        raise image.Echec("Fedora ne donne plus ses avis sous cette forme")
    lieu, somme = donnee.find(f"{espace}location").get("href"), donnee.find(f"{espace}checksum")
    brut = lire(depot + lieu)
    if hashlib.new(somme.get("type"), brut).hexdigest() != somme.text:
        raise image.Echec("avis de Fedora abîmés en route")
    if lieu.endswith(".zst"):
        return subprocess.run(["zstd", "-dc"], input=brut, check=True, capture_output=True).stdout
    return {"gz": gzip.decompress, "xz": lzma.decompress}[lieu.rpartition(".")[2]](brut)


def git(*mots):
    return subprocess.run(["git", "-C", str(image.RACINE), *mots], check=False, capture_output=True, text=True).stdout


def de_la_version():
    """Une version ne contient que la base et les paquets verrouillés (IMG-001) : son étiquette suffit à la décrire."""
    etiquettes = [e for e in git("tag", "--sort=-creatordate").split() if image.VERSION.fullmatch(e)]
    source = etiquettes[0] if etiquettes else "HEAD"
    print(f"inventaire : {source}" + ("" if etiquettes else ", aucune version n'est encore publiée"))
    (base,) = image.lignes_utiles(git("show", f"{source}:image/verrous/base.txt"))
    rendu = subprocess.run(
        ["podman", "run", "--rm", "--network=none", base, "rpm", "-qa", "--qf", "%{NAME} %{EPOCHNUM}:%{VERSION}-%{RELEASE}\n"],
        check=True, capture_output=True, text=True).stdout
    trouves = la_plus_basse((nom, evr(version)) for nom, version in map(str.split, rendu.splitlines()))
    return trouves | du_verrou(git("show", f"{source}:image/verrous/systeme.txt"))


def main():
    if len(sys.argv) > 1:
        with open(sys.argv[1], encoding="utf-8") as f:
            inventaire = du_spdx(f.read())
    else:
        inventaire = de_la_version()
    numeros = [m[1] for _, _, r in inventaire.values() if (m := FEDORA.search(r))]
    if not numeros:
        raise image.Echec("aucun paquet de Fedora dans cet inventaire")
    trouvees = failles(inventaire, avis_de_fedora(max(numeros, key=numeros.count)))
    rang = [*GRAVITES, ""]
    for (gravite, nom), (corrige, avis, date) in sorted(trouvees.items(), key=lambda x: (rang.index(x[0][0]) if x[0][0] in rang else 9, x[0][1])):
        a, b = ("{1}-{2}".format(*v) for v in (inventaire[nom], corrige))
        print(f"{GRAVITES.get(gravite, 'non classée')} : {nom} {a}, corrigé en {b} le {date[:10]} ({avis})")
    pressantes = sum(g in PRESSANTES for g, _ in trouvees)
    print(f"{len(inventaire)} paquets, {len(trouvees)} faille(s) corrigée(s) par Fedora, dont {pressantes} pressante(s)")
    if pressantes:
        sys.exit(1)


if __name__ == "__main__":
    try:
        main()
    except image.Echec as e:
        sys.exit(f"échec : {e}")
