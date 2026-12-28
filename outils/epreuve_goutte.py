# SPDX-License-Identifier: GPL-3.0-or-later
"""Essai G1 et G2 de la matière, dans la machine sans carte graphique : la Barre courbe le fond (GOU-021), une fenêtre
rentre dans son icône (GOU-013), et rien ne se calcule au repos (GOU-005)."""
import time

from essai_cle import voir
from epreuve_fond import THEME, _rafale, _regler, _repos

GESTES = (("recherche", "basculer"), ("reglages", "reglages"), ("agenda", "agenda"))


def _mouvement(m):
    """Combien d'images la Barre a peintes, et le calcul qu'elles ont coûté, en huit ouvertures."""
    p = "p=$(pgrep -u essai -x abib-barre | head -1); "
    calcul = "$(cut -d\" \" -f14,15 /proc/$p/stat | tr \" \" +)"
    images = "$(grep repos_apres /home/essai/barre.log 2>/dev/null | awk '{s+=$2} END{print s+0}')"
    debut = m.executer(f"{p}echo $(({calcul})) {images}")[1]
    t = time.monotonic()
    for _ in range(4):
        m.touches("meta_l")
        time.sleep(0.8)
        m.touches("esc")
        time.sleep(0.8)
    duree = time.monotonic() - t
    return f"{debut} puis {m.executer(f'{p}echo $(({calcul})) {images}')[1]} (centièmes, images) en {duree:.1f} s"


def matiere(m, session, ici, seuil, etape):
    barre = f"{session} /usr/libexec/abib-barre"
    for moment, sombre in (("jour", "false"), ("nuit", "true")):
        _regler(m, session, f"{THEME}/is_dark", sombre)
        time.sleep(5)
        m.photo(ici / f"ecran-13-{moment}-barre.png")
        for nom, geste in GESTES:
            m.executer(f"{barre} {geste}")
            time.sleep(1.5)
            m.photo(ici / f"ecran-13-{moment}-{nom}.png")
            m.touches("esc")
            time.sleep(0.8)
    m.executer(f"{barre} basculer")
    _rafale(m, ici, "matiere-sortie", 6)
    m.touches("esc")
    _rafale(m, ici, "matiere-rentree", 6)
    for matiere_, teinte in (("mercure", "rose"), ("abib", "soufre")):
        _regler(m, session, "$HOME/.config/abib/ambiance", matiere_)
        _regler(m, session, "$HOME/.config/abib/couleur", teinte)
        m.executer(f"{barre} apparence")
        time.sleep(6)
        m.photo(ici / f"ecran-13-{matiere_}-{teinte}.png")
    etape("G1 Barre : huit mouvements", _mouvement(m))
    time.sleep(3)
    calcul, memoire = _repos(m, "abib-barre")
    # Une minute qui passe pendant la mesure repeint l'heure : cinq centièmes au plus.
    seuil("GOU-S4 Barre : centièmes de calcul en 10 s de repos", calcul, calcul <= 5)
    seuil("BUR-009 Barre : mémoire au repos (Mio)", memoire, memoire <= 60)
    m.executer(f"{session} systemd-run --user --unit=goutte-fichiers /usr/bin/cosmic-files")
    time.sleep(8)
    m.photo(ici / "ecran-13-fenetre.png")
    m.touches("meta_l", "h")
    _rafale(m, ici, "matiere-reduite", 8)
    time.sleep(1)
    m.photo(ici / "ecran-13-reduite.png")
    # Entre le logo et la première icône, la bande est unie. Un trait jaune y restait dans trois épreuves de suite.
    l, _, points = voir(m, ici / "reduite.ppm")
    bande = [points[(745 * l + x) * 3:(745 * l + x) * 3 + 3] for x in range(80, 545)]
    traits = sum(max(abs(a - b) for a, b in zip(p, bande[0], strict=True)) > 12 for p in bande)
    seuil("GOU-013 rien ne reste où la matière est passée (points)", traits, traits == 0)
    m.executer(f"{session} systemctl --user stop goutte-fichiers")
