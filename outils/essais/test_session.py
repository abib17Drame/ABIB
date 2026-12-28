# SPDX-License-Identifier: GPL-3.0-or-later
"""SES-001 : la session n'attend jamais un programme qui l'attend. systemd couperait la boucle au hasard."""
import collections
import re
import sys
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


def lire_mot(texte, cle):
    return {v for ligne in re.findall(rf"^{cle}=(.*)$", texte, re.MULTILINE) for v in ligne.split()}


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

    def test_ses_s1_la_barre_laisse_barre_recherche_et_avis(self):
        relais = lire_mot(self.textes["abib-barre.service"], "OnFailure")
        self.assertEqual(relais, {f"abib-secours-{n}.service" for n in ("barre", "recherche", "avis", "dire")})
        for nom in relais:
            self.assertIn(nom, self.textes)
        # Les remplaçants partent quand la Barre revient, et le nom des avis se libère avant.
        self.assertLessEqual({"abib-secours-barre.service", "abib-secours-recherche.service"}, lire_mot(self.textes["abib-barre.service"], "Conflicts"))
        self.assertIn("abib-secours-avis.service", lire_mot(self.textes["abib-avis.service"], "Conflicts"))
        # Sans cet ordre, systemd arrêterait l'un et lancerait l'autre en même temps.
        self.assertIn("abib-avis.service", lire_mot(self.textes["abib-secours-avis.service"], "After"))

    def test_cpt_003_le_verrou_vit_dans_la_session(self):
        # Lancé par une unité, il écouterait la session du gestionnaire systemd et ne se fermerait jamais (ADR-073).
        self.assertFalse([n for n, texte in self.textes.items() if "ExecStart=/usr/bin/cosmic-greeter" in texte])
        libexec = UNITES.parents[2] / "libexec"
        self.assertIn("/usr/libexec/abib-verrou &", (libexec / "abib-session").read_text().splitlines())
        # Sans « exec » : le parent de cosmic-greeter reste ce script.
        self.assertRegex((libexec / "abib-verrou").read_text(), r"(?m)^  systemd-cat -t abib-verrou /usr/bin/cosmic-greeter$")

    def test_ses_s2_une_perte_se_dit_avant_la_connexion(self):
        self.assertIn("abib-perte.service", lire_mot(self.textes["abib-compositeur.service"], "OnFailure"))
        self.assertIn("touch /run/abib-perte/%U", self.textes["abib-perte.service"])
        porte = (UNITES.parents[2] / "libexec/abib-porte").read_text()
        # La marque part avant l'écran, et l'écran avant la connexion.
        ordre = [porte.index(m) for m in ("rm -f /run/abib-perte/*", "abib-montrer perte", "exec cosmic-greeter-start")]
        self.assertEqual(ordre, sorted(ordre))
        # Un écran suivi d'un autre rend toujours la main : cosmic-comp seul pouvait rester sur un fond gris.
        # Le journal de l'épreuve 52180178265 l'a montré sur « Essayer ABIB » : aucun écran n'y échappe, clé comprise.
        cle = (UNITES.parents[5] / "image/cle/racine/usr/libexec/abib-porte-cle").read_text()
        for texte in (porte, cle):
            ecrans = re.findall(r"cosmic-comp (\S+)", texte)
            self.assertGreaterEqual(len(ecrans), 3)
            self.assertEqual(set(ecrans), {"/usr/libexec/abib-montrer"})

    def test_la_boucle_du_bureau_vide_se_voit(self):
        cible = self.textes["abib-session.target"]
        self.textes["abib-session.target"] = cible.replace(
            "Before=graphical-session.target xdg-desktop-autostart.target", "Before=graphical-session.target"
        )
        self.assertIn("xdg-desktop-autostart.target", boucle(self.textes))


class Fond(unittest.TestCase):
    IMAGES = UNITES.parents[3] / "share/backgrounds/abib"

    def test_gou_s1_les_deux_themes_ont_leur_ciel_des_le_compte_neuf(self):
        sys.path.insert(0, str(UNITES.parents[5] / "image/etapes"))
        import session
        for theme, ciel in (("Light", "jour"), ("Dark", "nuit")):
            self.assertIn(f"abib/{ciel}.jpg", session.ORIGINE[f"com.system76.CosmicBackground.{theme}/v1/all"])
            self.assertTrue((self.IMAGES / f"{ciel}.jpg").exists())

    def test_gou_020_chaque_ambiance_livree_a_toutes_ses_couches(self):
        """Une couche absente ferait tomber le fond au premier changement d'heure."""
        ambiances = {p.name.split("-")[0] for p in self.IMAGES.glob("*-*.jpg")}
        self.assertIn("abib", ambiances)
        voulues = {f"{a}-{m}{c}.jpg" for a in ambiances for m in ("aube", "jour", "soir", "nuit") for c in ("", "-teinte", "-decor")}
        self.assertEqual({p.name for p in self.IMAGES.glob("*-*.jpg")}, voulues)
        for commune in ("pieces.png", "ombres.png"):
            self.assertTrue((self.IMAGES / commune).exists(), commune)

    def test_gou_s15_le_secours_ne_tourne_jamais_avec_le_fond(self):
        self.assertIn("OnFailure=abib-secours-fond.service", (UNITES / "abib-fond.service").read_text(encoding="utf-8"))
        self.assertIn("Conflicts=abib-fond.service", (UNITES / "abib-secours-fond.service").read_text(encoding="utf-8"))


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
