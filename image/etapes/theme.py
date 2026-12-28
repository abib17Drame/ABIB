#!/usr/bin/python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Les applications de COSMIC prennent les couleurs, la police, les coins et les icônes d'ABIB (ADR-079, JET-001).

Leur code ne change pas : elles lisent leur thème dans des fichiers. Chaque gris de COSMIC devient le ton d'ABIB de même
clarté, et chaque couleur d'accent la nôtre. Les verts et les oranges qui disent un état restent.
"""
import re

import ranger

# Comparé à specs/03-design/jetons.md par outils/essais/test_theme.py.
JETONS = {
    "Light": {"fond": "#CBD5DA", "plan": "#EEF2F4", "champ": "#FFFFFF", "encre": "#0D1B24", "encre-2": "#41525D", "trait": "#5C6D77",
              "sort": "#0B4FC4", "irreversible": "#B3121D"},
    "Dark": {"fond": "#0A1217", "plan": "#15212A", "barre-forme": "#1B2D39", "champ": "#0E181F", "encre": "#E9EFF2", "encre-2": "#A3B3BD",
             "trait": "#667A87", "ici": "#F5C400", "sur-ici": "#0D1B24", "sort": "#7DB0FF", "irreversible": "#FF8A84"},
}
# Clarté du gris de COSMIC, jeton d'ABIB. Entre deux, on mélange.
ECHELLE = {
    "Light": ((0x00, "encre"), (0x16, "encre"), (0x5C, "encre-2"), (0x80, "trait"), (0xC4, "fond"), (0xD7, "plan"), (0xF5, "champ"), (0xFF, "champ")),
    "Dark": ((0x00, "fond"), (0x1B, "plan"), (0x2E, "barre-forme"), (0x80, "trait"), (0x9E, "encre-2"), (0xDE, "encre"), (0xFF, "encre")),
}
# L'action principale est encre le jour. Le soufre seul n'y ressort pas assez : 1,5 (jetons.md, « piège connu »).
ACCENT = {"Light": ("encre", "champ"), "Dark": ("ici", "sur-ici")}
ETATS = ("success", "warning")
# Une couleur pleine, et le texte posé dessus.
PLEINS = ("accent", "accent_button", "destructive", "destructive_button")
# Du texte nu, sans aplat dessous. Le soufre dit « tu es ici » : écrit sur chaque menu, il ne dirait plus rien.
NUS = ("link_button", "text_button")
COULEUR = re.compile(r'"#([0-9A-F]{6})([0-9A-F]{2})"')
# Survolé ou pressé, un aplat va un peu vers la couleur de son texte.
APPUIS = {"hover": 0.12, "selected": 0.12, "pressed": 0.24}
COINS = {"radius_xs": 4, "radius_s": 4, "radius_m": 10, "radius_l": 10, "radius_xl": 4}
POLICE = '(family: "{}", weight: Normal, stretch: Normal, style: Normal)'
CONTRASTE = 4.5


def octets(couleur):
    return [int(couleur.lstrip("#")[i:i + 2], 16) for i in (0, 2, 4)]


def clarte(couleur):
    vus = [v / 12.92 if v <= 0.04045 else ((v + 0.055) / 1.055) ** 2.4 for v in (o / 255 for o in octets(couleur))]
    return 0.2126 * vus[0] + 0.7152 * vus[1] + 0.0722 * vus[2]


def contraste(une, autre):
    haut, bas = sorted((clarte(une), clarte(autre)), reverse=True)
    return (haut + 0.05) / (bas + 0.05)


def melange(une, autre, part):
    return "".join(f"{round(x + (y - x) * part):02X}" for x, y in zip(octets(une), octets(autre)))


def gris(valeur, mode):
    echelle = ECHELLE[mode]
    for (bas, a), (haut, b) in zip(echelle, echelle[1:]):
        if valeur <= haut:
            return melange(JETONS[mode][a], JETONS[mode][b], (valeur - bas) / (haut - bas))
    raise ValueError(valeur)


# « Ta couleur » (GOU-008). Les valeurs d'`abib-jetons`, comparées par outils/essais/test_theme.py.
TEINTES = {"soufre": "#F5C400", "orange": "#FF8A3C", "vert": "#3FD08F", "turquoise": "#33CFD6", "rose": "#F58AC0", "lilas": "#C9B6FF", "zinc": "#B4C2CB"}
DEPOLIS = ("windows", "system_interface", "panel", "applets", "maximized_apps")
MARQUE_TEINTE = "// Écrit par ABIB. Change cette ligne pour garder ton propre ton."


def traduire(texte, nom, mode, teinte=None):
    """Un fichier du thème de COSMIC, aux couleurs d'ABIB. La transparence de chaque couleur reste."""
    jetons = {**JETONS[mode], "ici": teinte or TEINTES["soufre"]}
    fort, sur = ("irreversible", "champ") if nom.startswith("destructive") else ACCENT[mode]
    plein = nom in PLEINS

    def une(ligne):
        cle = ligne.split(":")[0].strip()

        def couleur(m):
            composantes = octets(m[1])
            if plein and cle in ("on", "on_disabled", "divider"):
                neuve = jetons[sur].lstrip("#")
            elif max(composantes) - min(composantes) <= 8:
                neuve = gris(composantes[1], mode)
            elif nom in NUS and cle == "on":
                neuve = jetons["encre"].lstrip("#")
            else:
                neuve = melange(jetons[fort], jetons[sur], APPUIS.get(cle, 0) if plein else 0)
            return f'"#{neuve}{m[2]}"'

        return COULEUR.sub(couleur, ligne)

    if nom == "palette" or nom.startswith(ETATS):
        # Les noms des couleurs vives gardent leur sens. Seuls les gris bougent.
        return re.sub(r'((?:gray|neutral)_\d+:\s*)"#([0-9A-F]{6})', lambda m: f'{m[1]}"#{gris(octets(m[2])[1], mode)}', texte)
    return "\n".join(une(ligne) for ligne in texte.split("\n"))


def illisibles(texte, nom=""):
    """Les couples texte et fond d'un même bloc qui se lisent mal, quand les deux sont opaques."""
    # Dans une couleur pleine, `selected_text` sert ailleurs, sur le fond de la fenêtre.
    textes = "on" if nom in PLEINS else "on|selected_text"
    rates, fonds = [], [None]
    for ligne in texte.split("\n"):
        if m := re.search(r'\bbase:\s*"#([0-9A-F]{6})FF"', ligne):
            fonds[-1] = m[1]
        elif (m := re.search(rf'\b({textes}):\s*"#([0-9A-F]{{6}})FF"', ligne)) and fonds[-1] and contraste(m[2], fonds[-1]) < CONTRASTE:
            rates.append(f"{m[1]} {m[2]} sur {fonds[-1]}")
        if re.search(r"\w+:\s*\($", ligne):
            fonds.append(None)
        elif re.match(r"\s*\),?$", ligne) and len(fonds) > 1:
            fonds.pop()
    return rates


# Le Terminal garde ses propres couleurs. Chaque thème porte son fond avec son texte : l'un ne change jamais sans l'autre.
ANSI = {
    "Light": {"red": "#B3121D", "green": "#1B6430", "yellow": "#6A5A00", "blue": "#0B4FC4", "magenta": "#8A1FB8", "cyan": "#0B6470"},
    "Dark": {"red": "#FF8A84", "green": "#97D5A0", "yellow": "#F5C400", "blue": "#7DB0FF", "magenta": "#D68EFF", "cyan": "#6CCFDC"},
}


def terminal(mode):
    j = JETONS[mode]
    sombre, clair = ("fond", "encre") if mode == "Dark" else ("encre", "encre-2")
    couleurs = {"black": j[sombre], **ANSI[mode], "white": j[clair]}
    vives = {**couleurs, "black": j["encre-2"], "white": j["encre"]}
    bloc = lambda c: "(" + ", ".join(f'{n}: "{v}"' for n, v in c.items()) + ")"  # noqa: E731
    return (f'{{0: (name: "ABIB", foreground: "{j["encre"]}", background: "{j["champ"]}", cursor: "{j["encre"]}", '
            f'bright_foreground: "{j["encre"]}", dim_foreground: "{j["encre-2"]}", normal: {bloc(couleurs)}, bright: {bloc(vives)}, dim: {bloc(couleurs)})}}')


# Les noms que libadwaita rend publics. Un nom disparu laisse sa couleur d'origine, qui reste lisible (GOU-002).
GTK = {"window": ("plan", "encre"), "headerbar": ("plan", "encre"), "sidebar": ("plan", "encre"), "secondary-sidebar": ("plan", "encre"),
       "view": ("champ", "encre"), "card": ("champ", "encre"), "thumbnail": ("champ", "encre"), "dialog": ("plan", "encre"), "popover": ("champ", "encre"),
       "overview": ("fond", "encre"), "accent": ("ici", "sur-ici"), "destructive": ("irreversible", "champ")}
MARQUE = "/* Écrit par ABIB. Change cette ligne pour garder ton propre fichier. */"
COINS_GTK = {"fenetre": 20, "travail": 13}


def gtk():
    """La feuille des applications GNOME. Les deux thèmes y sont : GTK passe de l'un à l'autre sans la relire."""
    jetons = {"Light": {**JETONS["Light"], "ici": JETONS["Dark"]["ici"], "sur-ici": JETONS["Dark"]["sur-ici"]}, "Dark": JETONS["Dark"]}

    def bloc(mode):
        j = jetons[mode]
        lignes = [f"--{nom}-{quoi}-color: {j[valeur]};" for nom, paire in GTK.items() for quoi, valeur in zip(("bg", "fg"), paire)]
        lignes += [f"--headerbar-backdrop-color: {j['plan']};", f"--sidebar-backdrop-color: {j['plan']};", f"--secondary-sidebar-backdrop-color: {j['plan']};",
                   f"--accent-color: {j['encre']};", f"--destructive-color: {j['irreversible']};", f"--window-radius: {COINS_GTK['fenetre']}px;"]
        return ":root {\n  " + "\n  ".join(lignes) + "\n}"

    # Un aplat de la couleur « tu es ici », et de l'encre dessus : jamais un gris pâle (style de Goutte).
    choisi = ("row:selected, .navigation-sidebar > row:selected, listview > row:selected, columnview row:selected, gridview > child:selected {\n"
              "  background-color: var(--accent-bg-color);\n  color: var(--accent-fg-color);\n}\n"
              "headerbar windowtitle .title, headerbar .title { font-weight: 800; }\n"
              "window:backdrop headerbar .title { opacity: 0.72; }\n"
              f".card, .boxed-list {{ border-radius: {COINS_GTK['travail']}px; }}")
    return f"{MARQUE}\n{bloc('Light')}\n@media (prefers-color-scheme: dark) {{\n{bloc('Dark')}\n}}\n{choisi}\n"


def ecrire(cosmic):
    """Refuse de construire si COSMIC a changé de forme : un thème à moitié traduit mélangerait deux styles."""
    for mode in ("Light", "Dark"):
        versions = sorted((cosmic / f"com.system76.CosmicTheme.{mode}").glob("v*"), key=lambda v: int(v.name[1:]))
        dossier = versions[-1]
        if dossier.name != "v2" or not (dossier / "background").exists():
            raise SystemExit(f"thème {mode} de COSMIC : {dossier.name}, v2 attendue")
        for fichier in (f for f in sorted(dossier.iterdir()) if f.is_file()):
            origine = fichier.read_text(encoding="utf-8")
            texte = traduire(origine, fichier.name, mode)
            if mode == "Dark" and texte != traduire(origine, fichier.name, mode, TEINTES["rose"]):
                for nom, teinte in TEINTES.items():
                    ailleurs = cosmic.parent / "abib/couleurs" / nom / fichier.name
                    ailleurs.parent.mkdir(parents=True, exist_ok=True)
                    ranger.poser(ailleurs, f"{MARQUE_TEINTE}\n{traduire(origine, fichier.name, mode, teinte)}")
            if not fichier.name.startswith(ETATS) and (rates := illisibles(texte, fichier.name)):
                raise SystemExit(f"thème {mode}, {fichier.name} : {rates}")
            # Deux fichiers identiques peuvent être liés : écrit sur place, le second serait traduit deux fois.
            fichier.unlink()
            ranger.poser(fichier, texte)
        coins = ", ".join(f"{n}: ({', '.join([f'{float(r)}'] * 4)})" for n, r in {"radius_0": 0, **COINS}.items())
        for nom, valeur in {"corner_radii": f"({coins})", "icon_theme": '"ABIB"', "font": POLICE.format("Noto Sans"),
                            "mono_font": POLICE.format("Noto Sans Mono"), "name": f'"ABIB {mode}"',
                            # Les menus et les boutons de l'en-tête prennent cette couleur.
                            "accent_text": f'Some("{JETONS[mode]["encre"]}FF")',
                            # GOU-021, GOU-024 : aucun verre dépoli. Il brouillerait tout ce que couvre la surface de la Barre.
                            **{f"frosted_{ou}": "false" for ou in DEPOLIS}}.items():
            (dossier / nom).unlink(missing_ok=True)
            ranger.poser(dossier / nom, valeur)
    term = cosmic / "com.system76.CosmicTerm/v1"
    term.mkdir(parents=True, exist_ok=True)
    for mode, nom in (("Light", "light"), ("Dark", "dark")):
        ranger.poser(term / f"color_schemes_{nom}", terminal(mode))
        ranger.poser(term / f"syntax_theme_{nom}", '"ABIB"')
    # COSMIC poserait sa feuille GTK par-dessus la nôtre. Elle ne contient qu'un des deux thèmes.
    boite = cosmic / "com.system76.CosmicTk/v1"
    boite.mkdir(parents=True, exist_ok=True)
    (boite / "apply_theme_global").unlink(missing_ok=True)
    ranger.poser(boite / "apply_theme_global", "false")
    feuille = cosmic.parent / "abib/gtk.css"
    feuille.parent.mkdir(parents=True, exist_ok=True)
    ranger.poser(feuille, gtk())
