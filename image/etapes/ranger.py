# SPDX-License-Identifier: GPL-3.0-or-later
"""Écrire dans un fichier de l'image sans toucher à ceux qui lui sont liés.

Les paquets et la construction lient les fichiers identiques. Écrire sur place dans « clair par défaut » a rendu clair le
thème sombre, qui contenait le même mot : le Terminal restait blanc la nuit (GOU-001).
"""


def poser(chemin, texte):
    """Écrit à côté, puis remplace. Les droits d'un fichier déjà là restent."""
    neuf = chemin.with_name(f".{chemin.name}.neuf")
    neuf.write_text(texte, encoding="utf-8")
    neuf.chmod(chemin.stat().st_mode & 0o7777 if chemin.exists() else 0o644)
    neuf.replace(chemin)
