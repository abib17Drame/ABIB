#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""La sauvegarde, pour de vrai : restic, un bus privé, deux machines jetables (SAU-S1 à SAU-S4).

    epreuve_sauvegarde.py      après `cargo build --workspace`, avec /usr/bin/restic 0.17 ou plus
"""
import hashlib
import json
import os
import random
import re
import shlex
import shutil
import signal
import subprocess
import sys
import tempfile
import time
from pathlib import Path

RACINE = Path(__file__).resolve().parent.parent
CIBLE = Path(os.environ.get("CARGO_TARGET_DIR", RACINE / "target")) / "debug"
RATES = []


def seuil(quoi, valeur, bon):
    print(f"{'tenu ' if bon else 'RATÉ '} {quoi} : {valeur}")
    if not bon:
        RATES.append(quoi)


def empreintes(dossier):
    return {str(p.relative_to(dossier)): hashlib.sha256(p.read_bytes()).hexdigest() for p in sorted(dossier.rglob("*")) if p.is_file()}


class Machine:
    """Un compte neuf, son bus et ses services."""

    def __init__(self, lieu, bus):
        self.maison = Path(lieu)
        self.maison.mkdir(parents=True, exist_ok=True)
        self.milieu = {"PATH": "/usr/bin", "HOME": str(lieu), "LANG": "fr_FR.UTF-8", "DBUS_SESSION_BUS_ADDRESS": bus}
        self.services = [subprocess.Popen([CIBLE / n, *a], env=self.milieu) for n, a in (("abib-avis", []), ("abib-fil", ["sauvegarde"]))]
        for _ in range(50):
            if self.lire("Etat") is not None:
                return
            time.sleep(0.1)
        raise SystemExit("le service ne répond pas")

    def appeler(self, methode, *arguments, nom="Sauvegarde1"):
        demande = ["busctl", "--user", "--json=short", "--timeout=60", "--", "call", f"sn.abib.{nom}", f"/sn/abib/{nom}", f"sn.abib.{nom}", methode]
        demande += arguments
        r = subprocess.run(demande, env=self.milieu, capture_output=True, text=True)
        return (json.loads(r.stdout)["data"] if r.stdout.strip() else [] if r.returncode == 0 else None), r.stderr.strip()

    def lire(self, *a, **k):
        return self.appeler(*a, **k)[0]

    def etat(self):
        lignes = self.lire("Etat")[0]
        return dict(zip(("id", "nom", "genre", "presence", "cause", "terminee", "echantillon", "complete", "echecs"), lignes[0]))

    def attendre(self, delai=120):
        fin = time.monotonic() + delai
        while time.monotonic() < fin:
            if self.etat()["presence"] != "en-cours":
                return self.etat()
            time.sleep(0.05)
        raise SystemExit("opération sans fin")

    def arreter(self):
        for s in self.services:
            s.terminate()
            s.wait(5)


def documents(maison, nombre=1000):
    hasard = random.Random(7)
    for i in range(nombre):
        d = maison / "Documents" / f"dossier {i % 20} [é]"
        d.mkdir(parents=True, exist_ok=True)
        (d / f"note {i} $a*b.txt").write_bytes(hasard.randbytes(hasard.randint(1, 60_000)))
    for chemin in (".cache/jetable", ".local/share/Trash/files/vieux", ".config/reglage"):
        (maison / chemin).parent.mkdir(parents=True, exist_ok=True)
        (maison / chemin).write_text("x")


def cle_et_retour(a, disque, neuve):
    """SAU-S1 : la machine est volée."""
    _, erreur = a.appeler("Ajouter", "sssa{ss}", "partage", "Vide", str(disque / "absent"), "0")
    seuil("destination absente : refusée", erreur, "absente" in erreur)
    ident, cle = a.lire("Ajouter", "sssa{ss}", "partage", "Disque bleu", str(disque), "0")
    seuil("SAU-003 : forme de la clé", re.sub(r"[A-Z2-9]", "x", cle), re.fullmatch(r"([A-Z2-9]{5}-){5}[A-Z2-9]{5}", cle) is not None)
    seuil("SAU-003 : clé illisible aux autres", oct((a.maison / f".local/state/abib/sauvegarde/{ident}.cle").stat().st_mode & 0o777),
          (a.maison / f".local/state/abib/sauvegarde/{ident}.cle").stat().st_mode & 0o077 == 0)
    seuil("SAU-003 : rien avant la clé retapée", a.appeler("Sauvegarder", "s", ident)[1], "non-confirmee" in a.appeler("Sauvegarder", "s", ident)[1])
    seuil("SAU-003 : une autre clé est refusée", "", "sauvegarde-cle" in a.appeler("ConfirmerCle", "ss", ident, cle[:-1] + ("A" if cle[-1] != "A" else "B"))[1])
    a.lire("ConfirmerCle", "ss", ident, cle.lower().replace("-", " "))
    t = time.monotonic()
    a.lire("Sauvegarder", "s", ident)
    e = a.attendre()
    seuil("SAU-004 : 1 000 fichiers copiés et un échantillon relu, s", round(time.monotonic() - t, 1), e["terminee"] and e["echantillon"] and not e["cause"])
    seuil("SAU-005 : « tout relu » reste vide", e["complete"], e["complete"] == 0)

    avant = empreintes(a.maison / "Documents")
    b = Machine(*neuve)
    try:
        _, erreur = b.appeler("Rouvrir", "sssa{ss}s", "partage", "Disque bleu", str(disque), "0", "mauvaise")
        seuil("une mauvaise clé n'ouvre rien", erreur, "sauvegarde-cle" in erreur)
        (autre,) = b.lire("Rouvrir", "sssa{ss}s", "partage", "Disque bleu", str(disque), "0", cle)
        ((version, *_),) = b.lire("Versions", "s", autre)[0]
        noms = {l[0] for l in b.lire("Contenu", "sss", autre, version, "")[0]}
        seuil("SAU-007 : caches et corbeille absents", sorted(noms), ".cache" not in noms and "Documents" in noms)
        seuil("un chemin qui sort est refusé", "", "sauvegarde-chemin" in b.appeler("Restaurer", "ssass", autre, version, "1", "../x", "manquants")[1])
        seuil("une option glissée est refusée", "", "sauvegarde-chemin" in b.appeler("Contenu", "sss", autre, "--help", "")[1])
        b.lire("Restaurer", "ssass", autre, version, "0", "manquants")
        b.attendre()
        apres = empreintes(b.maison / "Documents")
        seuil("SAU-S1 : empreintes identiques sur la machine neuve", f"{len(apres)} fichiers", apres == avant and len(apres) == 1000)
        seuil("SAU-S1 : les réglages reviennent", "", (b.maison / ".config/reglage").exists())

        # SAU-008 : trois façons, et rien d'écrasé sans le dire.
        un = next(p for p in (b.maison / "Documents").rglob("*") if p.is_file())
        chemin = str(un.relative_to(b.maison))
        un.write_text("travail neuf")
        b.lire("Restaurer", "ssass", autre, version, "1", chemin, "manquants")
        b.attendre()
        seuil("SAU-008 : « manquants » n'écrase pas", un.read_text(), un.read_text() == "travail neuf")
        _, dossier = b.lire("Restaurer", "ssass", autre, version, "1", chemin, "a-cote")
        b.attendre()
        rendus = empreintes(Path(dossier))
        seuil("SAU-008 : à côté, ce fichier et lui seul", Path(dossier).name, list(rendus) == [chemin] and rendus[chemin] == avant[chemin.removeprefix("Documents/")])
        b.lire("Restaurer", "ssass", autre, version, "1", chemin, "remplacer")
        b.attendre()
        seuil("SAU-008 : remplacé sur demande", "", empreintes(b.maison / "Documents")[chemin.removeprefix("Documents/")] == avant[chemin.removeprefix("Documents/")])
        derniere = b.lire("Versions", "s", autre)[0][0][0]
        _, dossier = b.lire("Restaurer", "ssass", autre, derniere, "1", chemin, "a-cote")
        b.attendre()
        seuil("SAU-008 : l'état remplacé est gardé", "", (Path(dossier) / chemin).read_text() == "travail neuf")
    finally:
        b.arreter()
    return ident, cle, avant


def commandes_de_la_feuille(texte):
    """Les trois commandes imprimées, découpées sans interpréteur. Une de moins, et la feuille ne sauve plus personne."""
    lues = [shlex.split(c)[1:] for c in re.findall(r"^restic -r.*$", texte.split("\n---\n")[0], re.M)]
    voulues = ["snapshots", "restore", "check"]
    if [next((m for m in c if m in voulues), None) for c in lues] != voulues:
        raise SystemExit(f"la feuille n'a pas ses trois commandes : {lues}")
    return lues


def restic(arguments, cle, dans, lieu):
    return subprocess.run(["/usr/bin/restic", *arguments], cwd=dans, capture_output=True, text=True,
                          env={"PATH": "/usr/bin", "HOME": str(lieu), "RESTIC_PASSWORD": cle})


def sans_abib(disque, cle, lieu, attendu):
    """SAU-002 : la procédure imprimée, suivie à la lettre avec l'outil d'origine."""
    dossier = disque / "Sauvegarde ABIB"
    sortie = lieu / "sans-abib"
    for i, c in enumerate(commandes_de_la_feuille((dossier / "LISEZ-MOI.txt").read_text())):
        r = restic([m.replace("Documents-retrouves", str(sortie)) for m in c], cle, dossier, lieu)
        seuil(f"SAU-002 : commande {i + 1} de la feuille", r.stderr[-200:], r.returncode == 0)
    rendus = empreintes(sortie / "Documents") if sortie.exists() else {}
    seuil("SAU-002 : chaque document rendu est le bon", len(rendus), rendus == attendu)


def exclus_epargnes(a, ident, cle, disque, lieu):
    """SAU-008 : une vieille version a ce que la copie d'avant laisse. « Remplacer » n'y touche pas."""
    conteneur = a.maison / ".local/share/containers/travail"
    conteneur.parent.mkdir(parents=True)
    conteneur.write_text("vieux")
    r = restic(["-r", str(disque / "Sauvegarde ABIB/depot"), "backup", "--host", "abib", "."], cle, a.maison, lieu)
    conteneur.write_text("travail d'aujourd'hui")
    version = a.lire("Versions", "s", ident)[0][0][0]
    a.lire("Restaurer", "ssass", ident, version, "0", "remplacer")
    cause = a.attendre()["cause"]
    seuil("SAU-008 : tout remplacer laisse ce qui n'est pas copié", cause, r.returncode == 0 and not cause and conteneur.read_text() == "travail d'aujourd'hui")
    a.lire("Restaurer", "ssass", ident, version, "1", ".local/share", "remplacer")
    cause = a.attendre()["cause"]
    seuil("SAU-008 : le choisir est refusé", cause, cause == "erreur-sauvegarde-ecraserait" and conteneur.read_text() == "travail d'aujourd'hui")
    a.lire("Sauvegarder", "s", ident)
    a.attendre()


def remplir(fichier, graine):
    """600 Mo par morceaux : Python 3.12 refuse un tirage de plus de 256 Mo."""
    tirage = random.Random(graine)
    with fichier.open("wb") as f:
        for _ in range(6):
            f.write(tirage.randbytes(100_000_000))


def interruption(a, ident, disque):
    """SAU-S4 : le disque part en plein travail."""
    gros = a.maison / "Documents/film.bin"
    remplir(gros, 1)
    paquets = disque / "Sauvegarde ABIB/depot/data"
    poids = lambda: sum(p.stat().st_size for p in paquets.rglob("*") if p.is_file())
    depart = poids()
    a.lire("Sauvegarder", "s", ident)
    while poids() - depart < 240_000_000:
        time.sleep(0.02)
    date = a.etat()["terminee"]
    parti = disque.with_name("parti")
    disque.rename(parti)
    e = a.attendre()
    seuil("SAU-S4 : la cause est nommée", e["cause"], e["cause"] == "erreur-sauvegarde-debranchee")
    seuil("SAU-S3 : l'échec garde la date du dernier succès", e["echecs"], e["terminee"] == date and e["echecs"] == 1)
    if disque.exists():
        shutil.rmtree(disque)
    parti.rename(disque)
    n = len(a.lire("Versions", "s", ident)[0])
    avant = e["terminee"]
    t = time.monotonic()
    a.lire("Sauvegarder", "s", ident)
    e = a.attendre()
    seuil("SAU-S4 : la suivante reprend, s", round(time.monotonic() - t, 1), e["terminee"] > avant and e["echecs"] == 0)
    seuil("SAU-S4 : octets en trop après reprise, Mo", round((poids() - depart - 600e6) / 1e6), poids() - depart < 700e6)
    seuil("SAU-006 : versions d'avant présentes", n, n >= 1 and len(a.lire("Versions", "s", ident)[0]) >= n)
    remplir(gros, 2)
    (op,) = a.lire("Sauvegarder", "s", ident)
    time.sleep(0.6)
    t = time.monotonic()
    a.lire("Annuler", "u", str(op))
    e = a.attendre()
    seuil("CTR-005 : annulée, s", round(time.monotonic() - t, 2), time.monotonic() - t < 2 and e["echecs"] == 0)
    gros.unlink()


def disque_menteur(a, ident, disque):
    """SAU-S2 : une altération que l'échantillon ne voit pas."""
    a.lire("Sauvegarder", "s", ident)
    a.attendre()
    t = time.monotonic()
    a.lire("Verifier", "s", ident)
    e = a.attendre()
    seuil("SAU-005 : tout relu, s", round(time.monotonic() - t, 1), e["complete"] > 0)
    paquet = min((p for p in (disque / "Sauvegarde ABIB/depot/data").rglob("*") if p.is_file() and p.stat().st_size > 10**6), key=lambda p: p.stat().st_mtime)
    paquet.chmod(0o600)
    with paquet.open("r+b") as f:
        f.seek(5_000)
        f.write(b"mensonge" * 4)
    complete = e["complete"]
    time.sleep(1.1)
    a.lire("Verifier", "s", ident)
    e = a.attendre()
    abimes = a.lire("Abimes", "s", ident)[0]
    seuil("SAU-S2 : la date « tout relu » n'avance pas", e["cause"], e["complete"] == complete and e["cause"] == "erreur-sauvegarde-abimee")
    seuil("SAU-S2 : les fichiers touchés sont nommés", f"{len(abimes)}, dont {abimes[:1]}", 1 <= len(abimes) <= 3 and all(x.startswith(("Documents/", ".config/")) for x in abimes))
    a.lire("Sauvegarder", "s", ident)
    seuil("SAU-S2 : une copie de plus n'efface pas l'alerte", "", a.attendre()["cause"] == "erreur-sauvegarde-abimee")
    avis = json.dumps(a.lire("Lister", nom="Avis1"), ensure_ascii=False)
    seuil("SAU-S2 : un avis important", "", "fichiers abîmés" in avis)
    return avis


def machine_allumee(a, ident):
    """« Remplacer » n'écrase pas le disque d'une machine virtuelle allumée : la copie d'avant ne l'a pas (SAU-008)."""
    images = a.maison / ".local/share/libvirt/images"
    images.mkdir(parents=True)
    (images / "windows.qcow2").write_text("avant")
    a.lire("Sauvegarder", "s", ident)
    a.attendre()
    version = a.lire("Versions", "s", ident)[0][0][0]
    with (images / "windows.qcow2").open("w") as tenu:
        tenu.write("travail en cours")
        tenu.flush()
        refus = [a.appeler("Restaurer", "ssass", ident, version, str(len(c)), *c, "remplacer")[1] for c in ([], [".local/share"], [".local/share/libvirt/images/windows.qcow2"])]
        seuil("machine allumée : « remplacer » refuse", refus[0], all("sauvegarde-machine" in r for r in refus))
        seuil("machine allumée : son disque est intact", "", (images / "windows.qcow2").read_text() == "travail en cours")
        ailleurs = a.appeler("Restaurer", "ssass", ident, version, "1", ".config", "remplacer")[1]
        a.attendre()
        seuil("machine allumée : le reste se remplace", ailleurs, not ailleurs and not a.etat()["cause"])


def cle_perdue(a, disque):
    """Le papier est perdu : le même disque sert encore, et l'ancienne sauvegarde reste."""
    _, erreur = a.appeler("Ajouter", "sssa{ss}", "partage", "Disque bleu", str(disque), "0")
    seuil("une sauvegarde déjà là se dit", erreur, "deja-la" in erreur)
    ident, cle = a.lire("Ajouter", "sssa{ss}", "partage", "Disque bleu", str(disque), "1", "a-cote", "1")
    a.lire("Retirer", "s", ident)
    (rouverte,) = a.lire("Rouvrir", "sssa{ss}s", "partage", "Disque bleu", str(disque), "0", cle)
    seuil("la clé dit laquelle ouvrir", len(list(disque.glob("*/depot/config"))), len(list(disque.glob("*/depot/config"))) == 2)
    a.lire("Retirer", "s", rouverte)


def sans_procedure(a, lieu):
    """SAU-002 : la feuille ne s'écrit pas. La sauvegarde se refuse, au lieu de naître sans son mode d'emploi."""
    disque = lieu / "refus"
    (disque / "Sauvegarde ABIB/LISEZ-MOI.txt/pris").mkdir(parents=True)
    _, erreur = a.appeler("Ajouter", "sssa{ss}", "partage", "Disque sans feuille", str(disque), "0")
    seuil("SAU-002 : sans la feuille, pas de sauvegarde", erreur, bool(erreur) and not (disque / "Sauvegarde ABIB/depot").exists() and a.lire("Etat")[0] == [])


def registre_abime(a):
    """Le registre est vide après une coupure : la copie le remplace, le service ne s'arrête pas."""
    registre = a.maison / ".local/state/abib/sauvegarde/registre.json"
    registre.write_text("")
    a.arreter()
    b = Machine(a.maison, a.milieu["DBUS_SESSION_BUS_ADDRESS"])
    seuil("registre vide : les destinations reviennent", b.etat()["nom"], b.etat()["nom"] == "Disque bleu")
    seuil("registre vide : l'abîmé est mis de côté", "", len(list(registre.parent.glob("registre.abime-*"))) == 1)
    return b


def main():
    with tempfile.TemporaryDirectory() as lieu:
        lieu = Path(lieu)
        disque = lieu / "disque"
        disque.mkdir()
        documents(lieu / "awa")
        bus = []
        for i in range(2):
            r = subprocess.Popen(["dbus-daemon", "--session", "--nofork", "--print-address"], stdout=subprocess.PIPE, text=True)
            bus.append((r, r.stdout.readline().strip()))
        a = Machine(lieu / "awa", bus[0][1])
        try:
            ident, cle, avant = cle_et_retour(a, disque, (lieu / "neuve", bus[1][1]))
            # L'autre machine a sauvegardé son propre état en dernier : la feuille demande la dernière version.
            a.lire("Sauvegarder", "s", ident)
            a.attendre()
            sans_abib(disque, cle, lieu, avant)
            exclus_epargnes(a, ident, cle, disque, lieu)
            interruption(a, ident, disque)
            machine_allumee(a, ident)
            disque_menteur(a, ident, disque)
            a = registre_abime(a)
            a.lire("Retirer", "s", ident)
            seuil("retirer n'efface pas les sauvegardes", "", (disque / "Sauvegarde ABIB/depot/config").exists() and a.lire("Etat")[0] == [])
            cle_perdue(a, disque)
            sans_procedure(a, lieu)
        finally:
            a.arreter()
            for r, _ in bus:
                r.send_signal(signal.SIGTERM)
                r.wait(5)
    print(f"{len(RATES)} raté(s)")
    return bool(RATES)


if __name__ == "__main__":
    sys.exit(main())
