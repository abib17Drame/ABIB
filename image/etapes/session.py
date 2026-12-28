#!/usr/bin/python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""La session d'ABIB remplace celle de COSMIC : raccourcis, ordres du système et réglages d'origine (session.md)."""
import re
import shutil
from pathlib import Path

import icones
import ranger
import theme

MINIATURES = Path("/usr/share/thumbnailers")
COSMIC = Path("/usr/share/cosmic")
BARRE = "/usr/libexec/abib-barre"
ORDRES = {"Launcher": f"{BARRE} basculer", "AppLibrary": f"{BARRE} basculer", "PowerOff": f"{BARRE} arret", "LogOut": f"{BARRE} arret",
          "LockScreen": "/usr/libexec/abib-verrouiller"}
# Le réglage d'origine de chaque compte. La personne le change ; ce fichier reste ce à quoi « Rétablir » revient.
ORIGINE = {
    "com.system76.CosmicTheme.Mode/v1/is_dark": "false",
    "com.system76.CosmicTheme.Mode/v1/auto_switch": "false",
    # L'heure sur 24 h, comme la Barre, dans les applications de COSMIC.
    "com.system76.CosmicAppletTime/v1/military_time": "true",
    # cosmic-bg garde un fond par thème. abib-fond y écrit ensuite l'image du moment (ADR-085).
    **{f"com.system76.CosmicBackground.{theme}/v1/{cle}": valeur for theme, ciel in (("Light", "jour"), ("Dark", "nuit")) for cle, valeur in (
        ("same-on-all", "true"),
        ("all", f'(output: "all", source: Path("/usr/share/backgrounds/abib/{ciel}.jpg"), filter_by_theme: false, '
            "rotation_frequency: 3600, filter_method: Lanczos, scaling_mode: Zoom, sampling_method: Alphanumeric)"))},
    # Au-dessus de 1 Mo, Fichiers confie l'image au bac d'ABIB au lieu de la décoder lui-même (MEN-002, ADR-057).
    "com.system76.CosmicFiles/v1/thumb_cfg": "(jobs: 4, max_mem_mb: 2000, max_size_mb: 1)",
}


def rediriger(texte):
    for action, commande in ORDRES.items():
        texte, n = re.subn(rf'(?m)^(\s*{action}:\s*)"[^"]*"', rf'\1"{commande}"', texte)
        if n != 1:
            raise SystemExit(f"{action} : {n} ligne(s) dans les ordres de COSMIC, une attendue")
    return texte


def une_seule_porte(dossier):
    """Fichiers essaie toutes les fiches d'un même type. Une seule sans bac suffirait à une image piégée."""
    for fiche in dossier.glob("*.thumbnailer"):
        if not fiche.name.startswith("abib"):
            fiche.unlink()
    if not list(dossier.glob("abib*.thumbnailer")):
        raise SystemExit("les miniatures d'ABIB manquent")


def theme_absent_du_bac(themes):
    """COSMIC demande « adw-gtk3-dark » aux applications GTK 3 dès qu'il le trouve ici. Il n'est pas dans leur bac à sable :
    GTK se rabat sur le thème clair, avec des icônes prévues pour la nuit. Sans lui, elles prennent leur thème sombre."""
    retires = [shutil.rmtree(d) for d in sorted(themes.glob("adw-gtk3*"))]
    if not retires:
        raise SystemExit("adw-gtk3 a disparu de l'image : cette étape ne sert plus")


def origines(cosmic):
    for nom, valeur in ORIGINE.items():
        chemin = cosmic / nom
        chemin.parent.mkdir(parents=True, exist_ok=True)
        ranger.poser(chemin, valeur)


def main():
    une_seule_porte(MINIATURES)
    theme_absent_du_bac(Path("/usr/share/themes"))
    raccourcis = COSMIC / "com.system76.CosmicSettings.Shortcuts/v1"
    ordres = raccourcis / "system_actions"
    ranger.poser(ordres, rediriger(ordres.read_text(encoding="utf-8")))
    ranger.poser(raccourcis / "defaults", Path("/etapes/raccourcis.ron").read_text(encoding="utf-8"))
    origines(COSMIC)
    icones.ecrire()
    theme.ecrire(COSMIC)
    for mode, sombre in (("Light", "false"), ("Dark", "true")):
        if (COSMIC / f"com.system76.CosmicTheme.{mode}/v2/is_dark").read_text(encoding="utf-8").strip() != sombre:
            raise SystemExit(f"le thème {mode} se trompe de camp : le Terminal garderait l'autre")
    # Une seule session proposée. Celle de COSMIC n'a pas la Barre et n'en dirait rien.
    for session in Path("/usr/share/wayland-sessions").glob("cosmic*.desktop"):
        session.unlink()
    # L'accueil d'ABIB passe avant l'écran de connexion tant que personne n'a de compte.
    porte = Path("/etc/greetd/cosmic-greeter.toml")
    texte, n = re.subn(r'(?m)^command = "[^"]*cosmic-greeter-start"', 'command = "/usr/libexec/abib-porte"', porte.read_text(encoding="utf-8"))
    if n != 1:
        raise SystemExit("la commande de l'écran de connexion a changé de forme")
    ranger.poser(porte, texte)
    # L'assistant de COSMIC s'ouvrirait par-dessus abib-accueil.
    for depart in Path("/etc/xdg/autostart").glob("*InitialSetup*.desktop"):
        depart.unlink()


if __name__ == "__main__":
    main()
