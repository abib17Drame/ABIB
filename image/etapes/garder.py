# SPDX-License-Identifier: GPL-3.0-or-later
"""Remet nos fichiers après les paquets (IMG-001). Ils sont posés avant, car des paquets lisent nos réglages en s'installant.
Un paquet qui porte le même chemin écrase alors le nôtre sans rien dire : la question de l'appareil photo était restée en anglais."""
import shutil
import sys
from pathlib import Path


def remettre(source, cible):
    """Les chemins qu'un paquet avait changés, maintenant les nôtres."""
    repris = []
    for notre in sorted(f for f in source.rglob("*") if f.is_file() or f.is_symlink()):
        ici = cible / notre.relative_to(source)
        if notre.is_symlink():
            if ici.is_symlink() and ici.readlink() == notre.readlink():
                continue
        elif ici.is_file() and not ici.is_symlink() and ici.read_bytes() == notre.read_bytes():
            continue
        ici.parent.mkdir(parents=True, exist_ok=True)
        # Un lien partagé garderait le contenu du voisin : le chemin repart neuf.
        ici.unlink(missing_ok=True)
        shutil.copy2(notre, ici, follow_symlinks=False)
        repris.append(str(ici))
    return repris


if __name__ == "__main__":
    for chemin in remettre(Path(sys.argv[1]), Path("/")):
        print(f"repris à un paquet : {chemin}")
