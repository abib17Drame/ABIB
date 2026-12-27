# SPDX-License-Identifier: GPL-3.0-or-later
"""SES-001 : la session n'attend jamais un programme qui l'attend. systemd couperait la boucle au hasard."""
import collections
import re
import unittest
from pathlib import Path

UNITES = Path(__file__).resolve().parents[2] / "image/racine/usr/lib/systemd/user"
VEUT = ("Wants", "Requires", "BindsTo")
# Ce que systemd écrit seul pour chaque programme lancé d'office.
DOFFICE = "app@autostart.service"
AMONT = {
    "xdg-desktop-autostart.target": {"Wants": {DOFFICE}},
    DOFFICE: {"After": {"graphical-session.target"}},
}


def lire(nom, textes):
    unite = collections.defaultdict(set)
    for cle, valeur in re.findall(r"^(After|Before|Wants|Requires|BindsTo)=(.*)$", textes.get(nom, ""), re.MULTILINE):
        unite[cle] |= set(valeur.split())
    for cle, valeur in AMONT.get(nom, {}).items():
        unite[cle] |= valeur
    return unite


def boucle(textes, depart="abib-compositeur.service"):
    """Le premier cercle d'attentes, ou rien."""
    unites, reste = {}, [depart]
    while reste:
        nom = reste.pop()
        if nom not in unites:
            unites[nom] = lire(nom, textes)
            reste += [voulue for cle in VEUT for voulue in unites[nom][cle]]
    attend = {nom: unite["After"] & unites.keys() for nom, unite in unites.items()}
    for nom, unite in unites.items():
        for suivante in unite["Before"] & unites.keys():
            attend[suivante].add(nom)
    # Une cible attend tout ce qu'elle veut, sauf ordre contraire écrit.
    for nom in filter(lambda n: n.endswith(".target"), unites):
        attend[nom] |= {v for cle in VEUT for v in unites[nom][cle] if nom not in attend[v]}

    def suivre(nom, chemin):
        if nom in chemin:
            return [*chemin[chemin.index(nom) :], nom]
        return next(filter(None, (suivre(n, [*chemin, nom]) for n in sorted(attend[nom]))), None)

    return next(filter(None, (suivre(nom, []) for nom in sorted(unites))), None)


class Session(unittest.TestCase):
    def setUp(self):
        self.textes = {f.name: f.read_text() for f in UNITES.glob("*.*") if f.is_file()}

    def test_la_session_ne_s_attend_pas_elle_meme(self):
        self.assertIsNone(boucle(self.textes))

    def test_la_boucle_du_bureau_vide_se_voit(self):
        cible = self.textes["abib-session.target"]
        self.textes["abib-session.target"] = cible.replace(
            "Before=graphical-session.target xdg-desktop-autostart.target", "Before=graphical-session.target"
        )
        self.assertIn("xdg-desktop-autostart.target", boucle(self.textes))


class Memoire(unittest.TestCase):
    """SES-005 : sans tranche écrite, systemd range un service parmi les applications, que `systemd-oomd` ferme."""

    def test_ses_005_chaque_service_dit_sa_tranche(self):
        muets = [u.name for u in UNITES.glob("*.service") if not re.search(r"^Slice=(session|background|app)\.slice$", u.read_text(encoding="utf-8"), re.MULTILINE)]
        self.assertEqual(muets, [])

    def test_ce_qui_porte_la_session_n_est_jamais_candidat(self):
        for nom in ("barre", "compositeur", "avis", "echeance", "fil", "sauvegarde", "accord"):
            self.assertNotIn("Slice=app.slice", (UNITES / f"abib-{nom}.service").read_text(encoding="utf-8"), nom)


if __name__ == "__main__":
    unittest.main()
