#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Confirme qu'un test échoue, et par son assertion (TST-002).

    rouge.py MAJ-S3      cherche les tests maj_s3_*
"""
import re
import subprocess
import sys


def juger(code, sortie):
    """Rend (bon, phrase). Un test qui ne compile pas ou n'existe pas n'est pas rouge."""
    if re.search(r"^error(\[E\d+\])?:.*(could not compile|\[E\d+\])|error: could not compile", sortie, re.M):
        return False, "le code ne compile pas : ce n'est pas l'échec attendu"
    lances = sum(int(n) for n in re.findall(r"^running (\d+) tests?$", sortie, re.M))
    if not lances:
        return False, "aucun test ne porte cet identifiant"
    if code == 0:
        return False, "le test passe déjà : il ne prouve rien"
    raison = re.search(r"panicked at .*?:\n(.*?)(?:\nnote:|\n\n|\Z)", sortie, re.S)
    if not raison:
        return False, "échec sans assertion : arrêt brutal ou outil en panne"
    return True, f"rouge, par : {raison[1].strip()}"


def main(args):
    if len(args) != 1 or not re.fullmatch(r"[A-Z][A-Z0-9]{2}-(S\d+|\d{3})", args[0]):
        print(__doc__, file=sys.stderr)
        return 2
    prefixe = args[0].lower().replace("-", "_") + "_"
    r = subprocess.run(["cargo", "test", "--workspace", "--no-fail-fast", prefixe], capture_output=True, text=True)
    sortie = r.stderr + r.stdout
    bon, phrase = juger(r.returncode, sortie)
    if not bon:
        print(sortie[-3000:])
    print(f"{args[0]} : {phrase}")
    return 0 if bon else 1


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
