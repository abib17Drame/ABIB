# SPDX-License-Identifier: GPL-3.0-or-later
"""Essai G1 du fond vivant, dans la machine sans carte graphique (GOU-027, ADR-085). Les seuils sont écrits dans l'ADR."""
import re
import time

THEME = "$HOME/.config/cosmic/com.system76.CosmicTheme.Mode/v1"
DISQUE = (860, 470)


def _dans(m, session, ordre, delai=60):
    """L'ordre lit $HOME dans la machine : il passe entre guillemets simples."""
    return m.executer(f"{session} bash -c '{ordre}'", delai)


def _regler(m, session, chemin, valeur):
    _dans(m, session, f"mkdir -p {chemin.rsplit('/', 1)[0]}; printf {valeur} > {chemin}.neuf; mv {chemin}.neuf {chemin}")


def _rafale(m, ici, nom, combien):
    for i in range(combien):
        m.photo(ici / f"ecran-12-{nom}-{i:02}.png")


def _repos(m, unite):
    """Centièmes de seconde de calcul en dix secondes, et mémoire à lui seul en Mio."""
    p = f"p=$(pgrep -u essai -x {unite} | head -1); "
    calcul = "$(cut -d\" \" -f14,15 /proc/$p/stat | tr \" \" +)"
    vu = m.executer(f"{p} a=$(({calcul})); sleep 10; b=$(({calcul})); echo $((b-a)) $(awk '/^(RssAnon|RssShmem)/{{s+=$2}} END{{print int(s/1024)}}' /proc/$p/status)")[1]
    return [int(v) for v in vu.split()] if re.fullmatch(r"\d+ \d+", vu) else [9999, 9999]


def _tirer(m, session, ici, seuil):
    m.pointer(*DISQUE)
    time.sleep(1)
    m.photo(ici / "ecran-12-pointeur.png")
    m.bouton(True)
    for i in range(1, 31):
        m.pointer(DISQUE[0] + i * 8, DISQUE[1] - i * 5)
        time.sleep(0.02)
    m.photo(ici / "ecran-12-tenu.png")
    m.bouton(False)
    time.sleep(2)
    m.photo(ici / "ecran-12-pose.png")
    # La Barre courbe cette image, et l'écran de verrouillage la montre : le disque ne reste pas à son ancienne place.
    nomme = _dans(m, session, "cat $HOME/.config/cosmic/com.system76.CosmicBackground.Dark/v1/all")[1]
    seuil("GOU-027 la pièce posée se voit dans la Barre", nomme, "/pose-" in nomme)


def fond_vivant(m, session, ici, seuil, etape):
    unite = f"{session} systemctl --user"
    # Une fenêtre posée sur le logo prendrait le geste à sa place.
    m.touches("meta_l", "h")
    time.sleep(1)
    etape("fond, avant", m.executer(f"{unite} is-active abib-fond abib-secours-fond")[1])
    _dans(m, session, "d=/run/user/$(id -u)/systemd/user/abib-fond.service.d; mkdir -p $d; printf \"[Service]\\nEnvironment=ABIB_FOND_MESURE=1\\n\" > $d/mesure.conf")
    m.executer(f"{unite} daemon-reload; {unite} restart abib-fond")
    _rafale(m, ici, "montage", 6)
    time.sleep(3)
    m.photo(ici / "ecran-12-jour.png")
    _regler(m, session, f"{THEME}/is_dark", "true")
    _rafale(m, ici, "vague", 8)
    time.sleep(3)
    m.photo(ici / "ecran-12-nuit.png")
    _tirer(m, session, ici, seuil)
    # Les couches partent douze secondes après le dernier geste.
    time.sleep(13)
    calcul, memoire = _repos(m, "abib-fond")
    seuil("G1 fond : centièmes de calcul en 10 s de repos", calcul, calcul == 0)
    seuil("G1 fond : mémoire au repos (Mio)", memoire, memoire <= 60)
    mesures = m.executer("journalctl -b --no-pager -o cat _SYSTEMD_USER_UNIT=abib-fond.service | grep fond_mesure")[1]
    etape("G1 fond : chaque mouvement", mesures)
    vitesses = [int(v) for n, v in re.findall(r"fond_mesure (\d+) images, (\d+) par", mesures) if int(n) >= 10]
    seuil("G1 fond : images par seconde", vitesses, bool(vitesses) and min(vitesses) >= 30)
    _regler(m, session, f"{THEME}/is_dark", "false")
    time.sleep(3)
    m.executer("for i in 1 2 3 4; do pkill -KILL -u essai -x abib-fond; sleep 1.5; done; sleep 3")
    seuil("GOU-S15 tombé, une image fixe le remplace", *(lambda s: (s, s.split()[-1:] == ["active"]))(
        m.executer(f"{unite} is-active abib-fond abib-secours-fond")[1]))
    m.photo(ici / "ecran-12-secours.png")
    etape("cosmic-bg au repos, pour comparer (calcul, Mio)", _repos(m, "cosmic-bg"))
    m.executer(f"{unite} reset-failed; {unite} start abib-fond; sleep 3")
    seuil("le fond vivant reprend sa place", *(lambda s: (s, s.split() == ["active", "inactive"]))(
        m.executer(f"{unite} is-active abib-fond abib-secours-fond")[1]))
