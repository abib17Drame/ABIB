#!/usr/bin/python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Nos icônes dans les fenêtres venues de COSMIC et de GTK, sous les noms que freedesktop leur donne (ICO-005).

Un nom sans dessin chez nous garde celui de COSMIC. Un sens approchant n'est jamais emprunté : mieux vaut leur icône
juste que la nôtre fausse.
"""
from pathlib import Path

THEME = Path("/usr/share/icons/ABIB")
DESSINS = Path("/etapes/icones")
# Notre dessin : les noms qu'il porte ailleurs, sans leur fin « -symbolic ».
NOMS = {
    "fermer": "window-close",
    "agrandir": "window-maximize view-fullscreen",
    "reduire": "view-restore window-restore",
    "ajouter": "list-add tab-new",
    "valider": "object-select emblem-ok",
    "precedent": "media-skip-backward",
    "suivant": "media-skip-forward",
    "recherche": "system-search edit-find",
    "reglages": "preferences-system emblem-system",
    "retour": "go-previous",
    "copier": "edit-copy",
    "coller": "edit-paste",
    "renommer": "document-edit edit",
    "corbeille": "user-trash edit-delete",
    "document": "text-x-generic",
    "dossier": "folder",
    "fil": "edit-undo",
    "heure": "document-open-recent",
    "ejecter": "media-eject",
    "disque": "drive-harddisk",
    "cle-usb": "drive-removable-media",
    "reseau": "network-workgroup",
    "partage": "emblem-shared",
    "trier": "view-sort-descending",
    "filtrer": "view-filter",
    "epingler": "pin view-pin",
    "applications": "view-app-grid",
    "recevoir": "folder-download",
    "lecture": "media-playback-start",
    "pause": "media-playback-pause",
    "enregistrement": "media-record",
    "son": "audio-volume-high audio-volume-medium audio-volume-low",
    "son-coupe": "audio-volume-muted",
    "micro": "audio-input-microphone",
    "micro-coupe": "microphone-sensitivity-muted",
    "camera": "camera-web",
    "casque": "audio-headphones",
    "wifi": "network-wireless network-wireless-signal-excellent",
    "wifi-coupe": "network-wireless-disabled network-wireless-offline",
    "cable": "network-wired",
    "verrou": "system-lock-screen changes-prevent",
    "ouvert": "changes-allow",
    "veille": "system-suspend",
    "eteindre": "system-shutdown",
    "redemarrer": "system-reboot",
    "calendrier": "x-office-calendar",
    "lumiere": "display-brightness",
    "nuit": "weather-clear-night night-light",
    "clavier": "input-keyboard",
    "souris": "input-mouse",
    "ecran": "video-display",
    "telephone": "phone",
    "impression": "printer document-print",
    "impression-absente": "printer-error",
    "compte": "avatar-default system-users",
    "langue": "preferences-desktop-locale",
    "accessibilite": "preferences-desktop-accessibility",
    "avis": "preferences-system-notifications",
    "avis-coupe": "notifications-disabled",
}


# Le même dessin, retourné : les deux flèches voisines se répondent.
MIROIRS = {"retour": "go-next", "fil": "edit-redo"}


def ecrire(theme=THEME, dessins=DESSINS):
    ici = theme / "scalable/actions"
    ici.mkdir(parents=True, exist_ok=True)
    for dessin, nom in MIROIRS.items():
        texte = (dessins / f"{dessin}.svg").read_text(encoding="utf-8")
        fichier = ici / f"{nom}-symbolic.svg"
        fichier.write_text(texte.replace("<g ", '<g transform="matrix(-1 0 0 1 16 0)" ', 1), encoding="utf-8")
        fichier.chmod(0o644)
    for dessin, noms in NOMS.items():
        texte = (dessins / f"{dessin}.svg").read_text(encoding="utf-8")
        premier, *autres = (f"{nom}-symbolic.svg" for nom in noms.split())
        (ici / premier).write_text(texte, encoding="utf-8")
        (ici / premier).chmod(0o644)
        for autre in autres:
            (ici / autre).unlink(missing_ok=True)
            (ici / autre).symlink_to(premier)
