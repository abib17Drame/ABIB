# SPDX-License-Identifier: GPL-3.0-or-later
"""Chaque signe écrit par nos écrans existe dans Mona Sans, la police qu'ils portent : sinon, un trou au milieu d'une phrase."""
import re
import struct
import unittest
from pathlib import Path

RACINE = Path(__file__).resolve().parents[2]


def signes(police):
    """Les caractères d'une police TrueType, lus dans sa table `cmap` (format 4)."""
    d = police.read_bytes()
    tables = (struct.unpack(">4sIII", d[12 + 16 * i:28 + 16 * i]) for i in range(struct.unpack(">H", d[4:6])[0]))
    debut = next(t[2] for t in tables if t[0] == b"cmap")
    trouves = set()
    for i in range(struct.unpack(">H", d[debut + 2:debut + 4])[0]):
        s = debut + struct.unpack(">I", d[debut + 8 + 8 * i:debut + 12 + 8 * i])[0]
        if struct.unpack(">H", d[s:s + 2])[0] == 4:
            n = struct.unpack(">H", d[s + 6:s + 8])[0] // 2
            fins = struct.unpack(f">{n}H", d[s + 14:s + 14 + 2 * n])
            debuts = struct.unpack(f">{n}H", d[s + 16 + 2 * n:s + 16 + 4 * n])
            for a, b in zip(debuts, fins):
                trouves.update(range(a, b + 1))
    return trouves


class Polices(unittest.TestCase):
    def test_lng_001_aucun_signe_ne_manque(self):
        polices = sorted((RACINE / "bibliotheques/abib-widgets/polices").glob("*.ttf"))
        connus = set.intersection(*map(signes, polices))
        self.assertGreater(len(connus), 300)
        # L'espace fine insécable s'écrit sans dessin : un manque n'y laisse pas de trou.
        connus |= {0x202F, 0x0A}
        textes = {f: [ligne for ligne in f.read_text(encoding="utf-8").split("\n") if not ligne.startswith("#")] for f in (RACINE / "textes").glob("*/*.ftl")}
        for f in (*(RACINE / "composants/abib-barre/src").glob("*.rs"), *(RACINE / "bibliotheques/abib-widgets/src").glob("*.rs")):
            code = "\n".join(ligne for ligne in f.read_text(encoding="utf-8").split("#[cfg(test)]")[0].split("\n") if not ligne.lstrip().startswith("//"))
            textes[f] = re.findall(r'"((?:[^"\\]|\\.)*)"', code)
        trous = {str(f.relative_to(RACINE)): sorted({c for t in ts for c in t if ord(c) > 126 and ord(c) not in connus}) for f, ts in textes.items()}
        self.assertEqual({f: t for f, t in trous.items() if t}, {})
