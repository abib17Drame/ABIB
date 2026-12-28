#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Contrôle les règles d'ABIB que clippy ne connaît pas. Chaque constat nomme l'exigence.

    regles.py [fichier ...]     sans argument : tous les fichiers suivis par git
"""
import re
import subprocess
import sys
from pathlib import Path

RACINE = Path(__file__).resolve().parent.parent

SPDX = "SPDX-License-Identifier:"
AVEC_SPDX = {".rs", ".py", ".sh", ".toml", ".yml", ".yaml", ".ftl", ".spec", ".service", ".target", ".timer", ".preset", ".c", ".xml"}
IO_INTERDITES = r"\b(std::(?:fs|net|process|env|time::(?:Instant|SystemTime))|tokio|zbus|libcosmic|cosmic|iced|rusqlite|rustix|nix)\b(?=\s*(?:::|;|,|\}| as ))"
NOMS_VAGUES = {"utils", "helpers", "manager", "handler", "util", "helper"}

EMOJI = re.compile("[\U0001F000-\U0001FAFF\u2600-\u27BF\u2B00-\u2BFF]")
BOUTONS_SEULS = {"ok", "valider", "continuer", "continue", "submit", "confirm", "commencer", "explorer", "en savoir plus", "get started", "learn more"}
LEXIQUE = re.compile(
    r"\b(oups|oops|lib[ée]rez|plongez|sans couture|seamless(?:ly)?|propuls[ée] par|powered by|repens[ée]|parfait|"
    r"contactez votre administrateur|veuillez|unleash|effortless(?:ly)?|succ[èe]s|successfully)\b", re.I)
SAUVEGARDE_FIL = re.compile(r"\b(sauvegardes?|backups?)\b", re.I)


def finir(texte, position):
    return texte.count("\n", 0, position) + 1


def sans_tests_rust(texte):
    """Retire les modules `#[cfg(test)]` de fin de fichier et les fichiers d'essai entiers."""
    if re.search(r"^#!\[cfg\(test\)\]", texte, re.M):
        return ""
    return re.split(r"^#\[cfg\(test\)\]\s*\nmod ", texte, maxsplit=1, flags=re.M)[0]


def rust(chemin, texte):
    code = sans_tests_rust(texte)
    nu = re.sub(r"//.*", "", code)
    if "abib-jetons" not in chemin.parts:
        for m in re.finditer(r"#[0-9A-Fa-f]{6}\b|\b(?:Color|Srgba?)::(?:new|from_\w+)\b", nu):
            yield finir(nu, m.start()), "JET-001", f"couleur hors des jetons : {m[0]}"
    if "domaine" in chemin.parts or chemin.name == "domaine.rs":
        for m in re.finditer(IO_INTERDITES, nu):
            yield finir(nu, m.start()), "COD-001", f"le domaine dépend de {m[0]}"
    for m in re.finditer(r"Command::new\(\s*(?!\"/)([^)]*)\)", nu):
        yield finir(nu, m.start()), "COD-005", f"commande sans chemin absolu : {m[1].strip()}"
    for m in re.finditer(r"#!?\[allow\((?![^\]]*reason\s*=)", nu):
        yield finir(nu, m.start()), "COD-003", "#[allow] sans raison écrite"
    if "abib-temoind" not in chemin.parts:
        for m in re.finditer(r"\bunsafe\b(?!_)", nu):
            yield finir(nu, m.start()), "COD-004", "unsafe hors de abib-temoind"


def messages_fluent(texte):
    """Rend (ligne, commentaire, clé, valeur) ; une valeur peut tenir sur plusieurs lignes."""
    commentaire, courant = "", None
    for n, ligne in enumerate(texte.splitlines(), 1):
        if ligne.startswith("#"):
            if courant:
                yield courant
                courant, commentaire = None, ""
            commentaire += ligne.lstrip("# ") + " "
        elif m := re.match(r"(-?[a-z][a-z0-9-]*) *= *(.*)", ligne):
            if courant:
                yield courant
                commentaire = ""
            courant = (n, commentaire.strip(), m[1], m[2])
        elif courant and (ligne.startswith((" ", "}")) or not ligne.strip()):
            courant = (*courant[:3], f"{courant[3]}\n{ligne.strip()}")
        elif not ligne.strip():
            commentaire = ""
    if courant:
        yield courant


def fluent(chemin, texte):
    francais, vues = "fr" in chemin.parts, set()
    for n, commentaire, cle, valeur in messages_fluent(texte):
        if cle in vues:
            yield n, "ECR", f"{cle} : déjà plus haut, un des deux textes ne se verra jamais"
        vues.add(cle)
        nu = re.sub(r"\{[^{}]*\}", "x", valeur)
        if "SPDX" in commentaire:
            commentaire = commentaire.split("later")[-1].strip()
        if not commentaire:
            yield n, "ECR", f"{cle} : commentaire absent (où, longueur, variables)"
        if "!" in nu or EMOJI.search(nu):
            yield n, "ECR-004", f"{cle} : exclamation ou émoji"
        if "—" in nu or ";" in nu:
            yield n, "ECR-009", f"{cle} : tiret cadratin ou point-virgule"
        if m := LEXIQUE.search(nu):
            yield n, "ECR-004", f"{cle} : « {m[0]} » est sur la liste noire"
        if nu.strip().lower().rstrip(".") in BOUTONS_SEULS:
            yield n, "ECR-002", f"{cle} : « {nu.strip()} » seul ne dit pas l'effet"
        for phrase in re.split(r"[.?\n]", nu):
            if len(re.findall(r"[\w'’%-]+", phrase)) >= 20:
                yield n, "ECR-003", f"{cle} : phrase de 20 mots ou plus"
        if francais and re.search(r"(?<![\u00a0\u202f\s])[:?%](?=\s|$)| [:?%](?=\s|$)|\d \d{3}\b", nu):
            yield n, "ECR-006", f"{cle} : espace insécable attendue"
        if cle.startswith("fil-") and SAUVEGARDE_FIL.search(nu):
            yield n, "FIL-010", f"{cle} : le Fil n'est pas une sauvegarde"


def script(chemin, texte):
    if chemin.suffix == ".sh" and len(texte.splitlines()) > 50:
        yield 51, "COD", "script de plus de 50 lignes : le réécrire en Python ou en Rust"


# Les services qui ne tiennent pas le bac d'ISO-006, et pourquoi (ADR-066). Tout nouveau service le tient, ou s'explique ici.
FENETRE = "montre une fenêtre : la carte graphique et ses pilotes demandent trop d'appels"
AMONT = "programme de l'amont : à lui de dire ses appels"
LANCE = "lance d'autres programmes, qui hériteraient du bac"
COMPTES = "écrit dans /etc, et restorecon change de domaine SELinux, ce que NoNewPrivileges interdit"
SANS_BAC = {
    "abib-accueil@": "useradd et restorecon changent de domaine SELinux, ce que NoNewPrivileges interdit",
    "abib-identites-appliquer": COMPTES, "abib-identites-noter": COMPTES,
    "abib-majd": "bootc change de domaine SELinux et monte des disques",
    "abib-entree-secours": "écrit dans /boot, remonté pour lui seul",
    "abib-applications-origine": "Flatpak enferme ses propres outils avec bwrap, qui monte",
    "abib-installation@": "partitionne et installe", "abib-support": "lit et marque la clé d'installation",
    "abib-secours@": "monte, répare et réinstalle", "abib-secours-terminal": "un terminal de dernier recours",
    "abib-assistant": "enferme le modèle avec bwrap, qui monte", "abib-portail": "tient un bac plus étroit, avec une fenêtre",
    "abib-abimes": FENETRE, "abib-accord": FENETRE, "abib-ecran": FENETRE, "abib-famille-page": FENETRE,
    "abib-cles": LANCE, "abib-corbeille": LANCE, "abib-materiel": LANCE, "abib-versions": LANCE, "abib-barre": LANCE,
    "abib-applications": LANCE, "abib-miniatures": LANCE, "abib-miniatures@": LANCE, "abib-saisie": LANCE,
    "abib-bouton": AMONT, "abib-clavier-ecran": AMONT, "abib-compositeur": AMONT, "abib-espaces": AMONT, "abib-secours-fond": AMONT,
    "abib-osd": AMONT, "abib-perte": AMONT, "abib-reglages-cosmic": AMONT, "abib-saisie-complexe": AMONT,
    "abib-secours-avis": AMONT, "abib-secours-barre": AMONT, "abib-secours-recherche": AMONT, "abib-veille": AMONT,
}


def bac(chemin, texte):
    """ISO-006. Une session n'écrit déjà pas dans le système : là, seuls les appels et les droits se bornent (ADR-066)."""
    if not chemin.name.startswith("abib-") or chemin.stem in SANS_BAC:
        return
    voulus = ["NoNewPrivileges=yes", "SystemCallFilter="]
    if chemin.parent.name == "system":
        voulus += ["ProtectSystem=strict", "PrivateTmp=yes"]
    for voulu in voulus:
        if not re.search(f"^{voulu}", texte, re.M):
            yield 1, "ISO-006", f"{voulu} absent : l'ajouter, ou dire pourquoi dans SANS_BAC"


def unite(chemin, texte):
    """SES-001 : mémoire bornée, durcissement et relance déclarés dans chaque unité à nous."""
    # Un nom de service pour D-Bus n'est pas une unité : il renvoie vers l'unité, qui porte les limites.
    if "[D-BUS Service]" in texte and "SystemdService=" in texte:
        return
    if chemin.parent.name.endswith(".d") or "essais" in chemin.parts:
        return
    for voulu, motif in (("limite de mémoire", r"^Memory(High|Max)="), ("durcissement", r"^(SystemCallArchitectures|NoNewPrivileges)="),
                         ("relance", r"^(Restart=|Type=oneshot)")):
        if not re.search(motif, texte, re.M):
            yield 1, "SES-001", f"{voulu} absent"
    yield from bac(chemin, texte)


PAR_SUFFIXE = {".service": unite, ".rs": rust, ".ftl": fluent, ".sh": script}


def controler(chemin, texte):
    """Constats d'un fichier. `chemin` est relatif à la racine du dépôt."""
    if chemin.parts[0] in {"specs", "design"}:
        return
    if chemin.suffix in AVEC_SPDX and SPDX not in "\n".join(texte.splitlines()[:3]):
        yield 1, "LIC-001", "identifiant SPDX absent des trois premières lignes"
    if chemin.stem.lower() in NOMS_VAGUES:
        yield 1, "COD", f"nom vague : {chemin.name}"
    if chemin.parts[0] == "essais" and "racine" in chemin.parts:
        for trouve in re.finditer(r"\b[A-Z]{3}-\d{3}\b", texte):
            yield texte.count("\n", 0, trouve.start()) + 1, "COD", f"{trouve.group()} tenue par une couche d'essai : sa place est dans image/"
    if chemin.suffix == ".py":
        # Une épreuve qui ne tourne que chez GitHub ne doit pas y découvrir une faute de frappe.
        try:
            compile(texte, str(chemin), "exec", dont_inherit=True)
        except SyntaxError as e:
            yield e.lineno or 1, "COD", f"ce fichier ne se lance pas : {e.msg}"
    if chemin.suffix in PAR_SUFFIXE:
        yield from PAR_SUFFIXE[chemin.suffix](chemin, texte)


def langues(racine):
    """C7 : chaque clé existe en français et en anglais."""
    def cles(langue):
        return {(f.name, m[2]) for f in (racine / "textes" / langue).glob("*.ftl") for m in messages_fluent(f.read_text(encoding="utf-8"))}
    fr, en = cles("fr"), cles("en")
    for f, c in sorted(fr ^ en):
        yield Path("textes") / ("en" if (f, c) in fr else "fr") / f, 1, "C7", f"clé absente : {c}"


def genere(racine):
    """ASS-009 : la réponse d'un modèle porte la mention « généré », posée juste avant elle."""
    page = racine / "composants/abib-reglages/src/enligne.rs"
    if not re.search(r'page\.note\(&dire\("genere"\)\);\s*page\.texte\(&self\.reponse\);', page.read_text(encoding="utf-8")):
        yield page.relative_to(racine), 1, "ASS-009", "une réponse s'affiche sans la mention « généré »"
    for langue, mot in (("fr", "généré"), ("en", "generated")):
        fichier = racine / "textes" / langue / "enligne.ftl"
        dits = {m[2]: m[3] for m in messages_fluent(fichier.read_text(encoding="utf-8"))}
        if mot not in dits.get("genere", "").lower():
            yield fichier.relative_to(racine), 1, "ASS-009", f"la mention ne dit pas « {mot} »"


def suivis():
    sortie = subprocess.run(["git", "-C", str(RACINE), "ls-files", "-co", "--exclude-standard", "-z"], check=True, capture_output=True, text=True).stdout
    return [Path(p) for p in sortie.split("\0") if p]


def main(args):
    chemins = [Path(a).resolve().relative_to(RACINE) for a in args] or suivis()
    constats = []
    for c in chemins:
        if not (RACINE / c).is_file():
            continue
        try:
            texte = (RACINE / c).read_text(encoding="utf-8")
        except UnicodeDecodeError:
            continue
        constats += [(c, *x) for x in controler(c, texte)]
    constats += langues(RACINE)
    constats += genere(RACINE)
    for c, n, regle, message in constats:
        print(f"{c}:{n} {regle} {message}")
    print(f"{len(chemins)} fichiers, {len(constats)} constat(s)")
    return 1 if constats else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
