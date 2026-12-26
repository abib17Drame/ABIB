#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Gardes du harness (specs/07-agents/harness.md).

    gardes.py specs|secrets|commande|commit|fin-de-tour   lit l'événement JSON sur l'entrée
    gardes.py message FICHIER                             contrôle un message de commit (lefthook)

Sortie 0 : laisse faire. Sortie 2 : refuse, la raison est sur l'erreur standard.
"""
import json
import re
import shlex
import subprocess
import sys
from pathlib import Path

RACINE = Path(__file__).resolve().parents[2]
SI_ERREUR = "Si cette garde se trompe, dis-le au fondateur avec cette sortie. Ne la contourne pas."

SECRETS = {
    "clé privée": r"-----BEGIN (?:[A-Z0-9]+ )*PRIVATE KEY(?: BLOCK)?-----",
    "jeton GitHub": r"\bgh[pousr]_[A-Za-z0-9]{36,}|\bgithub_pat_[A-Za-z0-9_]{50,}",
    "clé AWS": r"\bAKIA[0-9A-Z]{16}\b",
    "clé d'API": r"\bsk-[A-Za-z0-9_-]{32,}",
    "mot de passe": r"(?i)\b(?:password|passwd|mot_?de_?passe|secret|token)\s*[:=]\s*[\"'][^\"'{}$<\s]{8,}[\"']",
}
DISQUE = {"dd", "parted", "sfdisk", "fdisk", "gdisk", "sgdisk", "cryptsetup", "wipefs", "blkdiscard", "shred", "sudo", "doas"}
PREFIXES = {"env", "nohup", "time", "exec", "command", "nice", "timeout", "xargs"}
TYPES = "feat|fix|test|docs|chore|ci|refactor|perf|build"
AVEC_IDENTIFIANT = {"feat", "fix"}
ATTRIBUTION = re.compile(r"^(?:co-authored-by|claude-session|generated (?:with|by)|🤖)", re.I | re.M)


def refuser(quoi, faire):
    return f"Refusé : {quoi}\nÀ faire : {faire}\n{SI_ERREUR}"


def relatif(chemin):
    try:
        return Path(chemin).resolve().relative_to(RACINE)
    except ValueError:
        return None


def specs(outil):
    chemin = relatif(outil.get("file_path", ""))
    if chemin is None:
        return None
    if chemin.parts[:2] in {("essais", "acceptation"), ("essais", "images")}:
        return refuser(f"{chemin} est protégé (TST-003).", "corrige le code, ou explique au fondateur pourquoi l'attendu est faux.")
    if chemin.parts[:1] == ("specs",) and (RACINE / chemin).is_file():
        texte = (RACINE / chemin).read_text(encoding="utf-8")
        if re.search(r"^Statut : (?:Validée|Implémentée|adoptée)", texte, re.M):
            return refuser(f"{chemin} est validée.", "propose le changement au fondateur, ou écris un ADR dans decisions.md.")
    return None


def secrets(outil):
    texte = "\n".join(str(v) for c, v in outil.items() if c in {"content", "new_string", "command"})
    for nom, motif in SECRETS.items():
        if re.search(motif, texte):
            return refuser(f"le texte semble contenir : {nom}. Il n'est pas recopié ici.", "retire-le. Un secret vit hors du dépôt, chez une personne.")
    return None


def commandes_simples(ligne):
    """Découpe une ligne de shell en commandes simples, sans le contenu des documents joints."""
    ligne = re.sub(r"<<-?\s*(['\"]?)(\w+)\1([^\n]*)\n.*?^\s*\2\s*$", r"\3", ligne, flags=re.S | re.M)
    # Un retour à la ligne sépare deux commandes, sauf à l'intérieur de guillemets.
    lexeur = shlex.shlex(ligne, posix=True, punctuation_chars=";&|()\n")
    lexeur.whitespace = " \t\r"
    lexeur.whitespace_split = True
    lexeur.commenters = ""
    try:
        mots = list(lexeur)
    except ValueError:
        mots = re.sub(r"([;&|()\n]+)", r" \1 ", ligne).split(" ")
    courante = []
    for mot in [*mots, ";"]:
        if set(mot) <= set(";&|()\n"):
            if courante:
                yield courante
            courante = []
        else:
            courante.append(mot)


def commande_interdite(ligne):
    for mots in commandes_simples(ligne):
        while mots and (re.match(r"\w+=", mots[0]) or Path(mots[0]).name in PREFIXES or re.fullmatch(r"-\w+|\d+\w?", mots[0])):
            mots = mots[1:]
        if not mots:
            continue
        nom, reste = Path(mots[0]).name, mots[1:]
        if nom in {"bash", "sh"} and "-c" in reste[:-1]:
            trouve = commande_interdite(reste[reste.index("-c") + 1])
            if trouve:
                return trouve
        if nom in DISQUE or nom.startswith("mkfs"):
            return nom
        if nom == "bootc" and reste[:1] and reste[0] in {"install", "switch"}:
            return f"bootc {reste[0]}"
        if nom == "git":
            if "--no-verify" in reste or ("commit" in reste and "-n" in reste):
                return "git --no-verify"
            if "push" in reste and {"--force", "-f"} & set(reste):
                return "git push --force"
    return None


def commande(outil):
    trouve = commande_interdite(outil.get("command", ""))
    if not trouve:
        return None
    if trouve.startswith("git"):
        return refuser(trouve, "corrige ce que le contrôle signale. Pour l'historique, demande au fondateur.")
    return refuser(f"{trouve} peut détruire des données sur cette machine.", "les commandes de disque vivent dans la machine virtuelle, par `just image`.")


def message(texte):
    texte = "\n".join(l for l in texte.splitlines() if not l.startswith("#")).strip()
    titre = texte.splitlines()[0] if texte else ""
    m = re.fullmatch(rf"({TYPES})(\([a-z0-9-]+\))?: (\S.*)", titre)
    if ATTRIBUTION.search(texte):
        return refuser("le message porte une ligne d'attribution (ADR-014).", "enlève-la.")
    if not m:
        return refuser(f"titre de commit hors format : {titre}", "écris `feat(maj): T03 refuse une image non signée (MAJ-S2)`.")
    if m[1] in AVEC_IDENTIFIANT and not re.search(r"\([^()]*\b[A-Z][A-Z0-9]{2}-(?:S\d+|\d{3})\b[^()]*\)$", titre):
        return refuser("un commit feat ou fix cite son scénario ou son exigence.", "termine le titre par (MAJ-S2) ou (IMG-001).")
    return None


def commit(outil):
    """Contrôle `git commit -m` avant qu'il parte ; lefthook refait le contrôle pour tous."""
    for mots in commandes_simples(outil.get("command", "")):
        if mots[:1] == ["git"] and "commit" in mots:
            for i, mot in enumerate(mots[:-1]):
                if re.fullmatch(r"-[a-z]*m|--message", mot):
                    return message(mots[i + 1])
    return None


def fin_de_tour(evenement):
    r = subprocess.run(["just", "verifier"], cwd=RACINE, capture_output=True, text=True)
    if r.returncode == 0:
        return None
    sortie = (r.stdout + r.stderr)[-3000:]
    if evenement.get("stop_hook_active"):
        print(json.dumps({"systemMessage": f"`just verifier` échoue encore :\n{sortie}"}))
        return None
    return refuser(f"`just verifier` échoue :\n{sortie}", "corrige, ou explique pourquoi tu t'arrêtes là.")


GARDES = {"specs": specs, "secrets": secrets, "commande": commande, "commit": commit}


def main(args):
    if args[:1] == ["message"] and len(args) == 2:
        raison = message(Path(args[1]).read_text(encoding="utf-8"))
    elif args == ["fin-de-tour"]:
        raison = fin_de_tour(json.load(sys.stdin))
    elif len(args) == 1 and args[0] in GARDES:
        raison = GARDES[args[0]](json.load(sys.stdin).get("tool_input", {}))
    else:
        print(__doc__, file=sys.stderr)
        return 1
    if raison:
        print(raison, file=sys.stderr)
        return 2
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
