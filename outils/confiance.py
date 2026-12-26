#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Écrit et signe la liste de confiance et l'état des versions (PUB-004, PUB-012, ADR-059).

    confiance.py liste NUMERO DATE JOURS image:NOM:CLE.pub etat:NOM:CLE.pub ... > liste.json
    confiance.py versions NUMERO DATE stable=2027.01.1@sha256:... > versions.json
    confiance.py signer FICHIER NOM CLE_PRIVEE

La liste se signe deux fois, par deux personnes, chacune sur sa machine hors ligne. Cet outil appartient aux
humains : aucun agent et aucune construction ne reçoivent une vraie clé (PUB-005). Les essais créent les leurs.
"""
import datetime
import json
import re
import subprocess
import sys
import tempfile
from pathlib import Path

ROLES = ("image", "etat")
VIE = 184


def jour(texte, plus=0):
    return (datetime.date.fromisoformat(texte) + datetime.timedelta(days=plus)).strftime("%Y-%m-%dT00:00:00Z")


def liste(numero, date, jours, *cles):
    if not 0 < int(jours) <= VIE:
        raise ValueError(f"une liste vit {VIE} jours au plus")
    lues = []
    for mot in cles:
        role, nom, chemin = mot.split(":", 2)
        pem = Path(chemin).read_text(encoding="utf-8").strip()
        if role not in ROLES or not pem.startswith("-----BEGIN PUBLIC KEY-----"):
            raise ValueError(f"ni rôle connu ni clé publique : {role}:{nom}")
        lues.append({"nom": nom, "role": role, "pem": pem + "\n"})
    if {c["role"] for c in lues} != set(ROLES):
        raise ValueError("il faut une clé d'image et une clé d'état")
    return {"genre": "abib-confiance", "numero": int(numero), "date": jour(date), "expire": jour(date, int(jours)), "cles": lues}


def versions(numero, date, *canaux):
    lus = {}
    for mot in canaux:
        canal, nom, empreinte = re.fullmatch(r"(\w+)=([\d.]+)@(sha256:\S+)", mot).groups()
        lus[canal] = {"nom": nom, "empreinte": empreinte}
    return {"genre": "abib-versions", "numero": int(numero), "date": jour(date), "canaux": lus}


def signer(fichier, nom, cle):
    chemin = Path(fichier)
    lu = json.loads(chemin.read_text(encoding="utf-8"))
    # Le premier signataire fige le texte. Le second signe les mêmes octets, il ne les réécrit pas.
    enveloppe = lu if "signatures" in lu else {"texte": json.dumps(lu, ensure_ascii=False), "signatures": {}}
    print(enveloppe["texte"], file=sys.stderr)
    with tempfile.NamedTemporaryFile() as texte:
        texte.write(enveloppe["texte"].encode())
        texte.flush()
        rendu = subprocess.run(["openssl", "pkeyutl", "-sign", "-rawin", "-inkey", cle, "-in", texte.name], check=True, capture_output=True)
    enveloppe["signatures"][nom] = rendu.stdout.hex()
    chemin.write_text(json.dumps(enveloppe, ensure_ascii=False, indent=1) + "\n", encoding="utf-8")


def main():
    ordres = {"liste": liste, "versions": versions, "signer": signer}
    if len(sys.argv) < 4 or sys.argv[1] not in ordres:
        sys.exit(__doc__)
    rendu = ordres[sys.argv[1]](*sys.argv[2:])
    if rendu:
        print(json.dumps(rendu, ensure_ascii=False))


if __name__ == "__main__":
    main()
