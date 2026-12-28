# SPDX-License-Identifier: GPL-3.0-or-later
"""GOU-020 : les fonds d'ABIB, calculés dans Blender. Le logo affleure dans un bain de matière, éclairé par la lumière de l'heure.

    fonds.py AMBIANCE MOMENT DOSSIER [LARGEUR] [ECHANTILLONS]     avec le module bpy (ADR-084)
    fonds.py couches DOSSIER [LARGEUR]                            les couches communes à toutes les ambiances

Par ambiance et par moment, trois images :
- la base, avec un disque noir, et la teinte, ce qu'un disque blanc ajoute. La couleur d'une personne se pose par un calcul
  exact : base + couleur x teinte, en lumière linéaire. C'est l'image finale, celle qu'on voit à l'arrêt ;
- le décor : le même bain, sans le logo.
Communes à toutes, car la forme ne change pas : « pieces » (une pièce par canal), « ombres » (ce que chaque pièce emmène avec
elle : son pied, son ombre et l'onde qui l'entoure) et « relief » (la pente de la surface, pour déplacer la lumière).
"""
import math
import sys
from pathlib import Path

import bpy
import numpy as np

# Reflets, corps la nuit et le jour, métal, rugosité, pellicule irisée en nanomètres, force des rides, grain de dune, braise.
AMBIANCES = {
    "abib": {"c1": "#6F94A8", "c2": "#DCE5EA", "nuit": "#3A5160", "jour": "#C3D0D7", "metal": 0.55, "rugueux": 0.34, "film": 0, "rides": 0.7, "dune": 0, "feu": 0},
    "huile": {"c1": "#3F5A58", "c2": "#F2EDE4", "nuit": "#1B2426", "jour": "#A9B8B4", "metal": 1.0, "rugueux": 0.10, "film": 430, "rides": 1.1, "dune": 0, "feu": 0},
    "nacre": {"c1": "#E9C3D6", "c2": "#FFFFFF", "nuit": "#5C526F", "jour": "#F1E7EF", "metal": 0.45, "rugueux": 0.24, "film": 360, "rides": 0.8, "dune": 0, "feu": 0},
    "braise": {"c1": "#8A3A22", "c2": "#FFC58A", "nuit": "#2A1510", "jour": "#D9A182", "metal": 0.75, "rugueux": 0.30, "film": 0, "rides": 1.2, "dune": 0, "feu": 1},
    "abysse": {"c1": "#2F63E0", "c2": "#BFE9F2", "nuit": "#0E2560", "jour": "#9DB9EA", "metal": 0.9, "rugueux": 0.08, "film": 0, "rides": 1.4, "dune": 0, "feu": 0},
    "mercure": {"c1": "#A9C4E6", "c2": "#E2E8F2", "nuit": "#8E98A6", "jour": "#D9DEE5", "metal": 1.0, "rugueux": 0.13, "film": 0, "rides": 1.0, "dune": 0, "feu": 0},
    "sahel": {"c1": "#C9805A", "c2": "#F3DDB8", "nuit": "#5A3A28", "jour": "#E3C39A", "metal": 0.25, "rugueux": 0.52, "film": 0, "rides": 0.5, "dune": 1, "feu": 0},
}
# Côté de la lampe (-1 à gauche, 1 à droite), hauteur, chaleur, force, ciel.
MOMENTS = {
    "aube": {"cote": -1.0, "haut": 0.35, "lampe": (1.0, 0.80, 0.66), "force": 0.75, "reponse": (0.62, 0.70, 0.95), "ciel": (0.62, 0.64, 0.74), "fond": 0.42, "corps": "jour", "lueur": 0.0},
    "jour": {"cote": -0.35, "haut": 0.85, "lampe": (1.0, 0.98, 0.94), "force": 0.27, "reponse": (0.80, 0.88, 1.0), "ciel": (0.80, 0.86, 0.92), "fond": 0.62, "corps": "jour", "lueur": 0.0},
    "soir": {"cote": 1.0, "haut": 0.30, "lampe": (1.0, 0.66, 0.42), "force": 0.40, "reponse": (0.34, 0.44, 0.80), "ciel": (0.20, 0.23, 0.32), "fond": 0.16, "corps": "nuit", "lueur": 0.24},
    "nuit": {"cote": 0.80, "haut": 0.45, "lampe": (0.66, 0.78, 1.0), "force": 0.085, "reponse": (0.46, 0.56, 0.86), "ciel": (0.26, 0.31, 0.40), "fond": 0.20, "corps": "nuit", "lueur": 0.46},
}
GRILLE = 2400
# Ce que la couleur de la personne peut atteindre dans l'image : gauche, bas, droite, haut.
FENETRE = (0.44, 0.0, 0.86, 0.80)


def lineaire(hexa):
    c = np.array([int(hexa[i:i + 2], 16) for i in (1, 3, 5)]) / 255
    return np.where(c <= 0.04045, c / 12.92, ((c + 0.055) / 1.055) ** 2.4)


def demi(x, y, r):
    return np.where(x > 0, np.maximum(np.hypot(x, y) - r, -x), np.hypot(x, np.maximum(np.abs(y) - r, 0)))


def pieces(x, y):
    """Les trois pièces du logo : demi-disque, barre, demi-disque. Distance signée, négative dedans."""
    qx, qy = np.abs(x) - 0.135, np.abs(y) - 0.945
    barre = np.hypot(np.maximum(qx, 0), np.maximum(qy, 0)) + np.minimum(np.maximum(qx, qy), 0)
    return demi(-(x + 0.27), y - 0.27, 0.68), barre, demi(x - 0.27, y + 0.27, 0.68)


def flou(h, n):
    noyau = np.exp(-np.linspace(-2.5, 2.5, 2 * n + 1) ** 2)
    noyau /= noyau.sum()
    for axe in (0, 1):
        h = np.apply_along_axis(lambda v: np.convolve(np.pad(v, n, "edge"), noyau, "valid"), axe, h)
    return h


def relief(x, y, a, logo=True):
    """Une seule surface. La matière remonte contre chaque pièce, puis l'onde s'éloigne et se calme."""
    d = pieces(x, y)
    bain = 0.034 * np.sin(1.3 * x + 0.9 * y + 0.7) + 0.024 * np.sin(-0.8 * x + 1.7 * y + 2.1) + 0.006 * np.sin(2.9 * x - 0.7 * y)
    haut = bain.copy()
    if not logo:
        return flou(haut, 5), d
    k = 0.10
    # Le vent d'une dune : des rides serrées, qui s'effacent près des pièces.
    dune = a["dune"] * 0.010 * np.sin(24 * (y + 0.22 * np.sin(1.7 * x) + 0.10 * np.sin(4.1 * x + y)))
    proche = -k * np.log(sum(np.exp(-np.clip(v, -0.5, 6) / k) for v in d))
    dehors = np.maximum(proche, 0)
    haut += a["rides"] * 0.020 * np.cos(2 * math.pi * dehors / 0.38) * np.exp(-dehors / 0.34)
    haut += dune * np.clip(dehors / 0.35, 0, 1)
    for v, niveau in zip(d, (0.17, 0.21, 0.19)):
        t = np.clip(-v / 0.15, 0, 1)
        bombe = niveau * np.sqrt(np.clip(1 - (1 - t) ** 2, 0, 1)) + 0.05 * np.clip(-v / 0.6, 0, 1)
        # Adoucie à part : l'arête du milieu disparaît, le pied reste net.
        # Le passage du bain à la pièce se fait sur quelques mailles : coupé net, il laisse des perles sur les arcs.
        dedans = np.clip(0.5 - v / 0.014, 0, 1)
        pied = haut + niveau * 0.18 * np.exp(-np.maximum(v, 0) / 0.05)
        haut = pied + (niveau * 0.18 - pied) * dedans * dedans * (3 - 2 * dedans) + flou(bombe, 13)
    return flou(haut, 5), d


def surface(a, disque, cote, logo=True):
    xs, ys = np.linspace(-3.1, 3.1, GRILLE), np.linspace(-2.1, 2.1, GRILLE * 21 // 31)
    x, y = np.meshgrid(xs, ys)
    z, d = relief(x, y, a, logo)
    n, m = len(xs), len(ys)
    maille = bpy.data.meshes.new("bain")
    coin = (np.arange(m - 1)[:, None] * n + np.arange(n - 1)[None, :]).ravel()
    faces = np.stack([coin, coin + 1, coin + n + 1, coin + n], 1)
    maille.vertices.add(n * m)
    maille.vertices.foreach_set("co", np.stack([x, y, z], -1).astype(np.float32).ravel())
    maille.loops.add(faces.size)
    maille.loops.foreach_set("vertex_index", faces.astype(np.int32).ravel())
    maille.polygons.add(len(faces))
    maille.polygons.foreach_set("loop_start", np.arange(0, faces.size, 4, dtype=np.int32))
    maille.update(calc_edges=True)
    maille.shade_smooth()
    # Le creux des rides, de 0 à 1 : la braise y rougeoie.
    creux = maille.attributes.new("creux", "FLOAT", "POINT")
    creux.data.foreach_set("value", np.clip((-0.012 - z) / 0.05, 0, 1).astype(np.float32).ravel())
    part = maille.attributes.new("disque", "FLOAT", "POINT")
    part.data.foreach_set("value", (np.clip(0.5 - (d[2] - 0.022) / 0.012, 0, 1) * logo).astype(np.float32).ravel())
    # Le disque s'éclaire comme une laque épaisse : plus clair vers la lampe, plus profond à l'opposé.
    eclat = maille.attributes.new("eclat", "FLOAT", "POINT")
    pente = ((x - 0.55) * 0.6 * cote + (y + 0.27) * 0.8) / 0.68
    eclat.data.foreach_set("value", np.clip(0.9 + 0.55 * pente, 0.3, 1.6).astype(np.float32).ravel())
    # Chaque point du bain suit la pièce la plus proche, de moins en moins quand on s'en éloigne. La somme des trois vaut 1 au
    # pied du logo : les couches assemblées au repos redonnent l'image finale.
    parts = np.stack([np.exp(-np.clip(v, -0.5, 6) / 0.03) for v in d])
    loin = np.clip((np.maximum(np.min(np.stack(d), 0), 0) - 0.30) / 0.60, 0, 1)
    poids = parts / parts.sum(0) * (1 - loin * loin * (3 - 2 * loin))
    pleins = np.stack([np.clip(0.5 - (v - 0.022) / 0.012, 0, 1) for v in d])
    gx, gy = np.gradient(z, xs, axis=1), np.gradient(z, ys, axis=0)
    pente = np.stack([0.5 + gx / 3, 0.5 + gy / 3, np.clip(z / 0.5 + 0.2, 0, 1)])
    for nom, trois in (("pieces", pleins), ("ombres", poids), ("relief", np.clip(pente, 0, 1))):
        couche = maille.attributes.new(nom, "FLOAT_COLOR", "POINT")
        couche.data.foreach_set("color", np.concatenate([trois, np.ones((1, *z.shape))]).transpose(1, 2, 0).astype(np.float32).ravel())
    objet = bpy.data.objects.new("bain", maille)
    maille.materials.append(disque)
    bpy.context.collection.objects.link(objet)
    return objet


def matiere(a, corps, h):
    """La matière de l'ambiance partout, une laque profonde sur le disque."""
    m = bpy.data.materials.new("matiere")
    m.use_nodes = True
    n, lien = m.node_tree.nodes, m.node_tree.links
    n.clear()
    sortie, melange = n.new("ShaderNodeOutputMaterial"), n.new("ShaderNodeMixShader")
    part, metal, laque = n.new("ShaderNodeAttribute"), n.new("ShaderNodeBsdfPrincipled"), n.new("ShaderNodeBsdfPrincipled")
    part.attribute_name = "disque"
    face, teintes = n.new("ShaderNodeLayerWeight"), n.new("ShaderNodeValToRGB")
    face.inputs["Blend"].default_value = 0.35
    teintes.color_ramp.elements[0].color = (*lineaire(corps), 1)
    teintes.color_ramp.elements[1].color = (*lineaire(a["c2"]), 1)
    teintes.color_ramp.elements.new(0.55).color = (*lineaire(a["c1"]), 1)
    lien.new(face.outputs["Facing"], teintes.inputs[0])
    lien.new(teintes.outputs[0], metal.inputs["Base Color"])
    metal.inputs["Metallic"].default_value = a["metal"]
    metal.inputs["Coat Weight"].default_value = 0 if a["dune"] else 0.35
    metal.inputs["Coat Roughness"].default_value = 0.12
    metal.inputs["Thin Film Thickness"].default_value = a["film"]
    metal.inputs["Thin Film IOR"].default_value = 1.45
    if a["feu"]:
        creux, feu = n.new("ShaderNodeAttribute"), n.new("ShaderNodeValToRGB")
        creux.attribute_name = "creux"
        feu.color_ramp.elements[0].color, feu.color_ramp.elements[1].color = (0, 0, 0, 1), (1.0, 0.24, 0.03, 1)
        feu.color_ramp.elements.new(0.5).color = (0.30, 0.02, 0.003, 1)
        lien.new(creux.outputs["Fac"], feu.inputs[0])
        lien.new(feu.outputs[0], metal.inputs["Emission Color"])
        metal.inputs["Emission Strength"].default_value = 0.9 if h["corps"] == "nuit" else 0.35
    metal.inputs["Roughness"].default_value = a["rugueux"]
    laque.name = "laque"
    laque.inputs["Roughness"].default_value = 0.42
    eclat, lueur = n.new("ShaderNodeAttribute"), n.new("ShaderNodeMath")
    eclat.attribute_name, lueur.operation, lueur.inputs[1].default_value = "eclat", "MULTIPLY", h["lueur"]
    lien.new(eclat.outputs["Fac"], lueur.inputs[0])
    lien.new(lueur.outputs[0], laque.inputs["Emission Strength"])
    laque.inputs["Coat Weight"].default_value = 0.6
    laque.inputs["Coat Roughness"].default_value = 0.10
    lien.new(part.outputs["Fac"], melange.inputs[0])
    lien.new(metal.outputs[0], melange.inputs[1])
    lien.new(laque.outputs[0], melange.inputs[2])
    lien.new(melange.outputs[0], sortie.inputs[0])
    return m, laque


def aire(nom, place, taille, couleur, force):
    lampe = bpy.data.lights.new(nom, "AREA")
    lampe.shape, (lampe.size, lampe.size_y) = "RECTANGLE", taille
    lampe.color, lampe.energy = couleur, force
    objet = bpy.data.objects.new(nom, lampe)
    objet.location = place
    bpy.context.collection.objects.link(objet)
    vise = objet.constraints.new("TRACK_TO")
    vise.target, vise.track_axis, vise.up_axis = bpy.data.objects["centre"], "TRACK_NEGATIVE_Z", "UP_Y"


def scene(ambiance, moment, largeur, echantillons):
    bpy.ops.wm.read_factory_settings(use_empty=True)
    a, h = AMBIANCES[ambiance], MOMENTS[moment]
    centre = bpy.data.objects.new("centre", None)
    bpy.context.collection.objects.link(centre)
    m, laque = matiere(a, a[h["corps"]], h)
    corps, nu = surface(a, m, h["cote"]), surface(a, m, h["cote"], logo=False)
    s, cote, haut = bpy.context.scene, h["cote"], h["haut"]
    # Une grande lampe : celle de l'heure. Une bande étroite lui répond en face, plus faible.
    aire("heure", (5.5 * cote, 2.2 + 2.5 * haut, 2.2 + 3.2 * haut), (6.5, 2.2), h["lampe"], 520 * h["force"])
    aire("reponse", (-4.6 * cote, -1.6, 3.4), (4.5, 1.4), h["reponse"], 300 * h["force"])
    monde = bpy.data.worlds.new("ciel")
    s.world = monde
    monde.use_nodes = True
    n, lien = monde.node_tree.nodes, monde.node_tree.links
    ou, sep, rampe = n.new("ShaderNodeTexCoord"), n.new("ShaderNodeSeparateXYZ"), n.new("ShaderNodeValToRGB")
    lien.new(ou.outputs["Generated"], sep.inputs[0])
    lien.new(sep.outputs["Y"], rampe.inputs[0])
    # Bas sombre, horizon clair, haut moyen : c'est ce que le métal montre.
    r, sombre = rampe.color_ramp, tuple(c * 0.12 for c in h["ciel"])
    r.elements[0].color, r.elements[1].color = (*sombre, 1), (*h["ciel"], 1)
    r.elements.new(0.42).color = (*(c * 0.75 for c in h["ciel"]), 1)
    r.elements.new(0.58).color = (*(c * 0.35 for c in h["ciel"]), 1)
    lien.new(rampe.outputs[0], n["Background"].inputs[0])
    n["Background"].inputs[1].default_value = h["fond"] * 2.2
    oeil = bpy.data.cameras.new("oeil")
    oeil.lens = 62
    objet = bpy.data.objects.new("oeil", oeil)
    objet.location = (0.0, -1.42, 6.0)
    objet.rotation_euler = (math.atan2(1.35, 5.9), 0, 0)
    bpy.context.collection.objects.link(objet)
    s.camera = objet
    s.render.engine = "CYCLES"
    s.cycles.device, s.cycles.samples, s.cycles.seed = "CPU", echantillons, 7
    s.cycles.use_denoising = True
    s.render.resolution_x, s.render.resolution_y = largeur, largeur * 9 // 16
    s.render.image_settings.file_format = "OPEN_EXR"
    s.render.image_settings.color_depth = "32"
    s.view_settings.view_transform = "Raw"
    return laque, corps, nu


def calculer(laque, blanc, chemin, fenetre=(0, 0, 1, 1)):
    r = bpy.context.scene.render
    r.use_border, (r.border_min_x, r.border_min_y, r.border_max_x, r.border_max_y) = fenetre != (0, 0, 1, 1), fenetre
    for entree in ("Base Color", "Emission Color"):
        laque.inputs[entree].default_value = (blanc, blanc, blanc, 1)
    bpy.context.scene.render.filepath = str(chemin)
    bpy.ops.render.render(write_still=True)
    image = bpy.data.images.load(str(chemin))
    image.colorspace_settings.name = "Non-Color"
    points = np.empty(len(image.pixels), np.float32)
    image.pixels.foreach_get(points)
    large, haut = image.size
    chemin.unlink()
    return points.reshape(haut, large, 4)[::-1, :, :3].astype(np.float64)


def doubler(p):
    for axe in (0, 1):
        voisin = np.concatenate([np.take(p, range(1, p.shape[axe]), axe), np.take(p, [-1], axe)], axe)
        p = np.stack([0.75 * p + 0.25 * voisin, 0.25 * p + 0.75 * voisin], axe + 1).reshape(*(2 * n if i == axe else n for i, n in enumerate(p.shape)))
    return p


def ecrire(points, chemin):
    from PIL import Image
    p = np.clip(points, 0, 1)
    p = np.where(p <= 0.0031308, p * 12.92, 1.055 * p ** (1 / 2.4) - 0.055) * 255
    # Un grain d'un demi-niveau : sans lui, les longs dégradés sombres se voient en marches.
    grain = np.random.default_rng(7).uniform(-0.5, 0.5, p.shape[:2])[..., None]
    Image.fromarray(np.clip(p + grain + 0.5, 0, 255).astype(np.uint8)).save(chemin, quality=90, subsampling=0, optimize=True)


def montrer(objet, autre):
    objet.hide_render, autre.hide_render = False, True


def main(ambiance, moment, dossier, largeur=2560, echantillons=64):
    dossier = Path(dossier).resolve()
    dossier.mkdir(parents=True, exist_ok=True)
    laque, corps, nu = scene(ambiance, moment, int(largeur), int(echantillons))
    brut = dossier / f"{ambiance}-{moment}.exr"
    montrer(corps, nu)
    noir = calculer(laque, 0.0, brut)
    # La couleur ne va pas plus loin que le disque, son pied et le flanc de la barre.
    cadre = np.zeros((*noir.shape[:2], 1))
    g, b, d, h = FENETRE
    cadre[round((1 - h) * len(cadre)):round((1 - b) * len(cadre)), round(g * cadre.shape[1]):round(d * cadre.shape[1])] = 1
    blanc = calculer(laque, 1.0, brut, FENETRE) * cadre + noir * (1 - cadre)
    montrer(nu, corps)
    # Le bain nu est lisse : la moitié des points suffit.
    bpy.context.scene.render.resolution_percentage = 50
    decor = doubler(calculer(laque, 0.0, brut))
    # Les éclats se courbent au lieu de se couper : un métal brûlé n'a plus de matière.
    for nom, image in (("", noir), ("-decor", decor)):
        ecrire(np.where(image > 0.7, 0.7 + 0.3 * (1 - np.exp(-(np.maximum(image, 0.7) - 0.7) / 0.3)), image), dossier / f"{ambiance}-{moment}{nom}.jpg")
    ecrire(np.maximum(blanc - noir, 0), dossier / f"{ambiance}-{moment}-teinte.jpg")


def couches(dossier, largeur=2560):
    """La forme seule, vue du même oeil. Des valeurs, pas des couleurs : ni lumière, ni débruitage."""
    from PIL import Image
    dossier = Path(dossier).resolve()
    dossier.mkdir(parents=True, exist_ok=True)
    laque, corps, nu = scene("mercure", "jour", int(largeur), 16)
    montrer(corps, nu)
    bpy.context.scene.cycles.use_denoising = False
    m = bpy.data.materials.new("valeurs")
    m.use_nodes = True
    n, lien = m.node_tree.nodes, m.node_tree.links
    n.clear()
    part, lueur, sortie = n.new("ShaderNodeAttribute"), n.new("ShaderNodeEmission"), n.new("ShaderNodeOutputMaterial")
    lien.new(part.outputs["Color"], lueur.inputs[0])
    lien.new(lueur.outputs[0], sortie.inputs[0])
    corps.data.materials[0] = m
    for nom in ("pieces", "ombres", "relief"):
        part.attribute_name = nom
        p = calculer(laque, 0.0, dossier / f"{nom}.exr")
        Image.fromarray((np.clip(p, 0, 1) * 255 + 0.5).astype(np.uint8)).save(dossier / f"{nom}.png", optimize=True)


if __name__ == "__main__":
    couches(*sys.argv[2:]) if sys.argv[1] == "couches" else main(*sys.argv[1:])
