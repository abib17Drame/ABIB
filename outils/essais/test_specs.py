# SPDX-License-Identifier: GPL-3.0-or-later
"""Ce que les specs marquent « lint » et qui se lit dans le dépôt : dessins, interfaces, services, paquets."""
import math
import re
import sys
import unittest
import xml.etree.ElementTree as ET
from pathlib import Path

RACINE = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(RACINE / "outils"))
sys.path.insert(0, str(RACINE / "image/etapes"))
import image  # noqa: E402
import regles  # noqa: E402

ICONES = sorted((RACINE / "design/icones").glob("*.svg"))
# Les six qu'icones.md nomme : une seule pièce.
UNE_PIECE = {"ajouter", "fermer", "lecture", "enregistrement", "nuit", "invite"}
SVG = "{http://www.w3.org/2000/svg}"
UNITES = RACINE / "image/racine/usr/lib/systemd"


def points(trace):
    """Les points par où passe un tracé SVG : bouts de segments, et arcs suivis de près."""
    mots = re.findall(r"[a-zA-Z]|-?(?:\d+\.?\d*|\.\d+)", trace)
    i, ici, depart, commande, passes = 0, (0.0, 0.0), (0.0, 0.0), "", []

    def nombres(n):
        nonlocal i
        lus = [float(v) for v in mots[i:i + n]]
        i += n
        return lus

    while i < len(mots):
        if mots[i].isalpha():
            commande = mots[i]
            i += 1
        relatif, c = commande.islower(), commande.upper()
        ox, oy = ici if relatif else (0.0, 0.0)
        if c == "Z":
            ici = depart
            continue
        if c == "H":
            but = (nombres(1)[0] + ox, ici[1])
        elif c == "V":
            but = (ici[0], nombres(1)[0] + oy)
        elif c in "MLT":
            x, y = nombres(2)
            but = (x + ox, y + oy)
        elif c in "CSQ":
            # Une courbe reste dans l'enveloppe de ses points de contrôle.
            lus = nombres({"C": 6, "S": 4, "Q": 4}[c])
            passes += [(x + ox, y + oy) for x, y in zip(lus[0::2], lus[1::2])]
            but = passes[-1]
        elif c == "A":
            # Les deux drapeaux d'un arc s'écrivent parfois collés au nombre qui suit : « 0 015 3 ».
            rx, ry, _ = nombres(3)
            drapeaux = []
            while len(drapeaux) < 2:
                drapeaux.append(int(mots[i][0]))
                mots[i:i + 1] = [mots[i][1:]] if len(mots[i]) > 1 else []
            x, y = nombres(2)
            but = (x + ox, y + oy)
            passes += arc(ici, but, rx, ry, *drapeaux)
        else:
            raise AssertionError(f"commande inconnue : {commande}")
        if c == "M":
            depart, commande = but, "l" if relatif else "L"
        passes.append(but)
        ici = but
    return passes


def arc(a, b, rx, ry, grand, sens):
    """SVG 1.1, annexe F.6 : le centre, puis des points tous les cinq degrés au plus."""
    dx, dy = (a[0] - b[0]) / 2, (a[1] - b[1]) / 2
    trop = (dx / rx) ** 2 + (dy / ry) ** 2
    if trop > 1:
        rx, ry = rx * math.sqrt(trop), ry * math.sqrt(trop)
    bas = (rx * dy) ** 2 + (ry * dx) ** 2
    k = math.sqrt(max(0.0, (rx * ry) ** 2 - bas) / bas) * (-1 if grand == sens else 1)
    cx, cy = k * rx * dy / ry, -k * ry * dx / rx
    debut, fin = math.atan2((dy - cy) / ry, (dx - cx) / rx), math.atan2((-dy - cy) / ry, (-dx - cx) / rx)
    tour = (fin - debut) % (2 * math.pi) if sens else -((debut - fin) % (2 * math.pi))
    mx, my = cx + (a[0] + b[0]) / 2, cy + (a[1] + b[1]) / 2
    return [(mx + rx * math.cos(debut + tour * n / 72), my + ry * math.sin(debut + tour * n / 72)) for n in range(73)]


def dessins(icone):
    """Les éléments qui se voient. Un masque découpe le jour de la barre oblique : il ne se peint pas."""
    racine = ET.parse(icone).getroot()
    for parent in list(racine.iter()):
        for enfant in list(parent):
            if enfant.tag == f"{SVG}mask":
                parent.remove(enfant)
    return list(racine.iter())


def rust(essais=False):
    """Chaque fichier Rust à nous : son code, ou ses seuls modules d'essai."""
    for f in sorted([*RACINE.glob("composants/*/src/**/*.rs"), *RACINE.glob("bibliotheques/*/src/**/*.rs")]):
        texte = f.read_text(encoding="utf-8")
        code = regles.sans_tests_rust(texte)
        yield f.relative_to(RACINE), re.sub(r"(?m)^\s*//.*$", "", texte[len(code):] if essais else code)


def paquets(nom="paquets.txt"):
    return [l for l in (RACINE / "image" / nom).read_text(encoding="utf-8").splitlines() if l and not l.startswith("#")]


class Icones(unittest.TestCase):
    def test_ico_001_une_piece_tient_une_piece_bouge(self):
        self.assertGreaterEqual(len(ICONES), 71)
        for f in ICONES:
            classes = set(re.findall(r'class="([a-z ]+)"', f.read_text(encoding="utf-8")))
            manque = {"ancre", "detache"} - set(" ".join(classes).split())
            self.assertTrue(not manque or f.stem in UNE_PIECE, f"{f.stem} : {manque}")

    def test_ico_002_ni_contour_ni_degrade_ni_couleur(self):
        for f in ICONES:
            for e in dessins(f):
                self.assertIn(e.tag.removeprefix(SVG), {"svg", "g", "path"}, f.stem)
                self.assertFalse({"stroke", "style", "filter", "opacity"} & set(e.attrib), f.stem)
                self.assertIn(e.get("fill", "currentColor"), {"currentColor", "none"}, f.stem)

    def test_ico_006_aucun_dessin_ne_sort_du_cadre(self):
        for f in ICONES:
            self.assertEqual(ET.parse(f).getroot().get("viewBox"), "0 0 16 16", f.stem)
            for piece in dessins(f):
                for x, y in points(piece.get("d", "")):
                    # Un arc arrondi au centième déborde d'un vingtième de pixel au plus : invisible.
                    self.assertTrue(-0.05 <= x <= 16.05 and -0.05 <= y <= 16.05, f"{f.stem} : ({x:.2f}, {y:.2f})")


class Identite(unittest.TestCase):
    def test_ide_001_le_logo_n_a_que_ses_trois_couleurs(self):
        for f in sorted((RACINE / "design/logo").glob("*.svg")):
            texte = f.read_text(encoding="utf-8")
            couleurs = {c.upper() for c in re.findall(r"#[0-9A-Fa-f]{3,8}\b", texte)}
            self.assertLessEqual(couleurs, {"#0D1B24", "#E9EFF2", "#F5C400"}, f.name)
            if "#F5C400" in couleurs:
                self.assertIn("#E9EFF2", couleurs, f"{f.name} : le soufre ne va qu'avec le zinc clair")

    def test_ide_003_le_signe_ne_descend_pas_sous_16_px(self):
        dessin = (RACINE / "composants/abib-barre/src/dessin.rs").read_text(encoding="utf-8")
        taille = re.search(r"fn cran\(.*?let u = ([\d.]+) / 24\.0;", dessin, re.S)
        self.assertGreaterEqual(float(taille[1]), 16)


class Ecriture(unittest.TestCase):
    def test_ecr_005_une_majuscule_au_premier_mot_seulement(self):
        fautes = []
        for langue in ("fr", "en"):
            for f in (RACINE / "textes" / langue).glob("*.ftl"):
                for n, _, cle, valeur in regles.messages_fluent(f.read_text(encoding="utf-8")):
                    mots = [m for m in re.findall(r"[^\W\d_][\w'’-]*", re.sub(r"\{[^{}]*\}", "", valeur)) if len(m) > 3]
                    # Un titre À L'Anglaise met une capitale partout. Un nom propre seul n'en est pas un.
                    # Des mots séparés, chacun seul à l'écran, et des noms de services.
                    if not cle.startswith(("mot-", "dns-")) and len(mots) > 2 and all(m[0].isupper() for m in mots):
                        fautes.append(f"{f.name}:{n} {cle} : {valeur}")
        self.assertEqual(fautes, [])

    def test_lng_001_la_police_a_tous_les_caracteres(self):
        polices = [*(RACINE / "design/polices").glob("*.ttf"), *(RACINE / "bibliotheques/abib-widgets/polices").glob("*.ttf")]
        self.assertEqual(len(polices), 5)
        voulus = "".join(chr(c) for c in range(33, 127)) + "àâäæçéèêëîïôœùûüÿÀÂÄÆÇÉÈÊËÎÏÔŒÙÛÜŸ«»“”‘’…–·€°½×\u00a0"
        for textes in (RACINE / "textes").rglob("*.ftl"):
            for _, _, cle, valeur in regles.messages_fluent(textes.read_text(encoding="utf-8")):
                voulus += "" if cle.startswith("m-") else valeur
        # Les flèches et l'espace fine viennent de Noto, que la Barre garde pour elles (image/etapes/polices.sh).
        voulus = sorted(set(voulus) - set("\n\t\u202f←↑→↓↗"))
        for f in polices:
            absents = [c for c in voulus if ord(c) not in caracteres(f)]
            self.assertEqual(absents, [], f.name)


def caracteres(police):
    """Les points de code d'une police, lus dans sa table « cmap » (formats 4 et 12)."""
    o = police.read_bytes()
    u16, u32 = lambda p: int.from_bytes(o[p:p + 2], "big"), lambda p: int.from_bytes(o[p:p + 4], "big")
    tables = {o[p:p + 4]: u32(p + 8) for p in range(12, 12 + 16 * u16(4), 16)}
    debut, connus = tables[b"cmap"], set()
    for i in range(u16(debut + 2)):
        t = debut + u32(debut + 4 + 8 * i + 4)
        if u16(t) == 12:
            for g in range(u32(t + 12)):
                connus.update(range(u32(t + 16 + 12 * g), u32(t + 20 + 12 * g) + 1))
        elif u16(t) == 4:
            n = u16(t + 6)
            for s in range(0, n, 2):
                fin, premier = u16(t + 14 + s), u16(t + 16 + n + s)
                delta, place = u16(t + 16 + 2 * n + s), t + 16 + 3 * n + s
                for c in range(premier, min(fin, 0xFFFE) + 1):
                    glyphe = u16(place + u16(place) + 2 * (c - premier)) if u16(place) else c
                    if glyphe and (glyphe + delta) & 0xFFFF:
                        connus.add(c)
    return connus


class Services(unittest.TestCase):
    def test_ctr_002_chaque_interface_porte_son_numero(self):
        contrats = [f.stem for f in (RACINE / "contrats").glob("*.xml")]
        self.assertTrue(contrats)
        for nom in contrats:
            self.assertRegex(nom, r"^sn\.abib\.[A-Z][a-z]+\d+$")
        for f, code in rust():
            for nom in re.findall(r'interface\(?[^\n]*?"(sn\.abib\.[^"]+)"', code):
                if "{" not in nom:
                    self.assertIn(nom, contrats, str(f))

    def test_ctr_004_chaque_appel_a_un_delai(self):
        for f, code in rust():
            self.assertNotRegex(code, r"\bConnection::(?:session|system)\(\)", f"{f} : un appel attendrait sans fin")
            for suite in re.findall(r"connection::Builder::(?:session|system)\(\)([^;]*)", code):
                if f.name != "services.rs" or "abib-reglages" not in f.parts:
                    self.assertTrue(suite.lstrip().startswith(".method_timeout("), f"{f} : délai absent")

    def test_arc_002_aucune_fenetre_ne_tourne_en_administrateur(self):
        fenetres = r"/usr/(?:libexec/abib-(?:barre|reglages|session)|bin/cosmic-)"
        # La clé d'installation n'a que root : cage y tient la seule fenêtre, et rien d'installé n'en dépend.
        for f in (UNITES / "system").rglob("*.service"):
            texte = f.read_text(encoding="utf-8")
            if re.search(rf"^Exec\w+=.*{fenetres}", texte, re.M):
                self.assertRegex(texte, r"(?m)^User=(?!root)", f.name)

    def test_sto_006_aucun_echange_sur_un_disque(self):
        for f in (RACINE / "composants/abib-accueil/essais").glob("*.ks"):
            self.assertNotRegex(f.read_text(encoding="utf-8"), r"\bswap\b", f.name)
        self.assertEqual([f.name for f in UNITES.rglob("*.swap")], [])
        texte = (UNITES / "zram-generator.conf").read_text(encoding="utf-8")
        self.assertNotIn("writeback", texte, "zram écrirait en clair sur un disque")

    def test_sai_002_aucun_agencement_de_l_amont_n_est_change(self):
        self.assertEqual([f for f in (RACINE / "image/racine").rglob("*") if "xkb" in str(f).lower()], [])


class Paquets(unittest.TestCase):
    # Le bureau COSMIC et ce qui l'accompagne. Une application de plus demande un ADR.
    FENETRES = {"cosmic-files", "cosmic-settings", "cosmic-store", "cosmic-term", "fcitx5", "orca"}

    def test_iso_001_les_applications_sont_des_flatpak(self):
        connues = r"firefox|libreoffice|thunderbird|chromium|vlc|mpv|totem|gimp|inkscape|evolution|nautilus|dolphin|konsole|" \
                  r"gnome-(?!keyring)|kde-|cosmic-(?:edit|player|reader)|steam|wine|loupe|papers|evince"
        self.assertEqual([p for p in paquets() if re.match(connues, p) and p not in self.FENETRES], [])
        origine = (RACINE / "image/racine/usr/share/abib/applications-origine").read_text(encoding="utf-8")
        self.assertIn("org.mozilla.firefox", origine)

    def test_pub_007_la_provenance_nomme_la_revision_et_la_base(self):
        import provenance
        fiche = provenance.decrire("2027.01.1", "a" * 40, "ghcr.io/x/base@sha256:" + "b" * 64, RACINE / "image/verrous")
        sources = fiche["predicate"]["buildDefinition"]["resolvedDependencies"]
        self.assertEqual((sources[0]["digest"], sources[1]["digest"]), ({"gitCommit": "a" * 40}, {"sha256": "b" * 64}))
        self.assertIn("systeme.txt", [s.get("name") for s in sources])
        with self.assertRaises(SystemExit):
            provenance.decrire("2027.01.1", "inconnue", "x@sha256:" + "b" * 64, RACINE / "image/verrous")
        recette = (RACINE / "image/Containerfile").read_text(encoding="utf-8")
        self.assertIn("python3 /etapes/provenance.py", recette)

    def test_img_s2_un_correctif_n_emporte_que_lui(self):
        verrou = {"openssl-libs-1:3.5.1-1.fc45.x86_64": "a", "bash-5.3-1.fc45.x86_64": "b", "glibc-2.44-3.fc45.i686": "c", "glibc-2.44-3.fc45.x86_64": "d"}
        neuf = image.corrige(verrou, {"openssl-libs-1:3.5.4-2.fc45.x86_64": "z", "glibc-2.44-4.fc45.x86_64": "y"}, ["openssl-libs"])
        self.assertEqual(neuf, {"openssl-libs-1:3.5.4-2.fc45.x86_64": "z", "bash-5.3-1.fc45.x86_64": "b",
                                "glibc-2.44-3.fc45.i686": "c", "glibc-2.44-4.fc45.x86_64": "y"})
        with self.assertRaises(image.Echec):
            image.corrige(verrou, {}, ["openssl-libs"])

    def test_vul_001_on_sait_ou_signaler(self):
        fiche = (RACINE / ".well-known/security.txt").read_text(encoding="utf-8")
        lignes = dict(l.split(": ", 1) for l in fiche.splitlines() if not l.startswith("#"))
        self.assertLessEqual({"Contact", "Expires"}, set(lignes))
        self.assertIn(lignes["Contact"], (RACINE / "SECURITY.md").read_text(encoding="utf-8"))


class Essais(unittest.TestCase):
    def test_tst_007_aucun_essai_ne_sort_sur_internet_ni_ne_lit_l_heure(self):
        for f, code in rust(essais=True):
            self.assertNotRegex(code, r"(?:Local|Utc)::now\(\)", f"{f} : heure réelle")
            for hote in re.findall(r'TcpStream::connect\(\(?"([^"]+)"', code):
                self.assertRegex(hote, r"^(127\.|localhost|\[::1\])", str(f))

    def test_maj_s5_la_fenetre_et_le_service_disent_les_memes_mots(self):
        """« Revenir » envoyait un nom de version là où le service attend « precedente » ou « courante »."""
        def lire(chemin):
            return (RACINE / chemin).read_text(encoding="utf-8")
        permis = re.search(r'fn choisir_demarrage.*?\n    }', lire("composants/abib-majd/src/main.rs"), re.S)[0]
        envoyes = set()
        for f in ("reglages.rs", "retour.rs", "ouvrier.rs"):
            envoyes |= set(re.findall(r'Demarrer\("(\w+)"\)', lire(f"composants/abib-reglages/src/{f}")))
        self.assertTrue(envoyes)
        for mot in envoyes:
            self.assertIn(f'"{mot}"', permis)

    def test_ctr_002_aucun_tableau_ne_part_sur_le_bus(self):
        """« [&str; 0] » s'écrit comme un octet : le service des avis refusait alors tous ceux des Réglages."""
        fautifs = [str(f) for d in ("composants", "bibliotheques") for f in (RACINE / d).glob("*/src/**/*.rs")
                   if re.search(r": \[[^\]\n]+; 0\] =", f.read_text(encoding="utf-8"))]
        self.assertEqual(fautifs, [])


if __name__ == "__main__":
    unittest.main()
