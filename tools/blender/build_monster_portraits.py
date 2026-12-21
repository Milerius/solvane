"""Solvane bestiary. Run in Blender 5.3.1 from the repository root.

Blender -b -t 10 --factory-startup --python-exit-code 1 -P tools/blender/build_monster_portraits.py
Append -- --verify to audit existing files. Use -- --draft for a preview only.
Use -- --proof to re-typeset the sheet from an existing atlas and metadata.
"""
import ast
import json
import re
import struct
import sys
from collections import defaultdict
from math import cos, pi, sin, tau
from pathlib import Path
from typing import NamedTuple

import bmesh
import bpy
import numpy as np
from mathutils import Matrix, Vector as V

sys.dont_write_bytecode = True
HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
sys.path.insert(0, str(HERE))

import build_adr27_item_icons as icons
import build_wearable_sets_pack as cabinet
from build_dawnbreak_cast import (
    BATCH, O, SIGNS, gem, inscription, kit, lathe, link, local, orb, ring, star, tube,
)
from build_wearable_sets_pack import (
    AQUA, BRASS, CHALK, CLARET, COPPER, CORAL, CREAM, FACE, FACET, GLINT, GOLD,
    ICE, INK, LIGHT, METAL, NAVY, PEARL, RED, RUBY, SOLAR, disc, quill, seal,
)

OUT = ROOT / "assets/runtime"
ATLAS = OUT / "textures/monster_portraits_atlas.png"
PREVIEW = ATLAS.with_name("monster_portraits_preview.png")
META = OUT / "monster_portraits_meta.json"
CELL, COLS, ROWS = 256, 4, 6
SHELL = ("Hollow_Bell", "Undertow", "Meridian", "Countertone")
# Mesh indices follow hero/scenery.rs. Latchback uses world prop 5.
MODELS = {
    "BellHound": ("Mob_BellHound",),
    "TideSentinel": ("Mob_TideSentinel",),
    "ThornWisp": ("Mob_ThornWisp",),
    "HollowEcho": SHELL,
    "EchoWisp": ("Mob_ThornWisp",),
    "ThornSprout": ("Mob_ThornWisp",),
    "Briarback": ("Mob_BellHound",),
    "BellPup": ("Mob_BellHound",),
    "WildBellHound": ("Mob_BellHound",),
    "ChalkBeetle": ("Mob_TideSentinel",),
    "CloisterSentinel": ("Mob_TideSentinel",),
    "Latchback": ("Mob_BellArchon",),
    "BellArchon": ("Mob_BellArchon_Boss",),
    "BronzeSentinel": ("Mob_BronzeSentinel",),
    "TideLurker": ("Mob_TideLurker",),
    "ThornStalker": ("Mob_ThornStalker",),
    "BelfryEcho": SHELL,
}


class Entry(NamedTuple):
    id: int
    kind: int
    species: str
    name: str
    family_id: str
    family: str
    archmonster: int


def roster():
    crates = ROOT / "crates"
    guide = (crates / "server-zone/src/auth_http/discovery.rs").read_text()
    combat = crates / "sim-core/src/world/combat"
    packs = (combat / "packs.rs").read_text()
    species = (combat / "species.rs").read_text()
    index = (crates / "server-db/src/achievements.rs").read_text()
    locale = (crates / "i18n/locales/en.ftl").read_text()
    kinds = re.findall(r"Self::(\w+)", packs.split("const ALL:")[1].split("];")[0])
    families = re.findall(r'\("(\w+)",\s*"([^"]+)"', guide.split("const FAMILIES:")[1].split("];")[0])
    groups = json.loads(index.split("const FAMILY_BY_KIND:")[1].split("=")[1].split(";")[0])
    champions = re.findall(r'\("([^"]+)",\s*MobKind::(\w+)\)', guide.split("const CHAMPIONS:")[1].split("];")[0])
    keys = dict(re.findall(r'Self::(\w+)\s*=>\s*"(mob_\w+)"', species))
    en = dict(re.findall(r"^(mob_\w+) = (.+)$", locale, re.M))
    assert kinds == list(MODELS) and len(kinds) == len(groups) == 17
    assert len(champions) == 5 and "16+usize::from(champion)" in guide.replace(" ", "")
    rows = [(en[keys[s]], s) for s in kinds] + champions
    records = []
    for i, (name, s) in enumerate(rows):
        kind = kinds.index(s)
        records.append(Entry(i, kind, s, name, *families[groups[kind]], max(0, i-16)))
    return records


def metadata(records):
    mapping = {
        str(e.id): dict(atlas=ATLAS.name, col=e.id % COLS, row=e.id // COLS, cols=COLS,
                        rows=ROWS, name=e.name, family_id=e.family_id,
                        is_archmonster=bool(e.archmonster))
        for e in records
    }
    mapping["by_kind"] = {str(e.kind): mapping[str(e.id)] for e in records if not e.archmonster}
    return mapping


# Angle around the subject, camera elevation, portrait roll, relative height.
POSES = [
    (-27, 8, -5, 1), (21, -6, 6, 1), (-19, 9, -9, 1), (18, -9, 8, 1),
    (26, -5, 11, 1.05), (-14, 10, -4, .77), (49, 12, 4, .89), (-4, 7, -9, 1),
    (-37, 6, -12, 1.05), (12, 10, -8, .83), (-21, -8, -6, 1.13), (21, 6, 5, 1),
    (-12, -6, -3, 1), (17, 7, 4, 1), (-31, 24, 6, 1.1), (26, 10, 1, 1),
    (-25, -12, -10, .91), (30, 8, 6, 1), (13, 1, 4, 1), (-17, -6, -9, .98),
    (47, 4, 6, 1), (-22, -9, -5, 1),
]


class Light(NamedTuple):
    rim: tuple
    accent: tuple
    halo: tuple
    badge: tuple


LIGHTS = {
    "sun_meadow": Light((1, .53, .07), (1, .83, .25), (61, 43, 4), (255, 207, 97)),
    "briar_thorn": Light((.05, 1, .34), (1, .41, .05), (0, 40, -20), (142, 228, 123)),
    "hollow": Light((.08, .73, 1), (.59, .11, 1), (49, -19, 74), (180, 161, 255)),
    "clockwork": Light((1, .08, .025), (1, .52, .08), (88, -37, -28), (255, 138, 99)),
    "salt_reef": Light((.01, 1, .69), (.04, .52, 1), (-8, 21, 53), (89, 231, 220)),
}


def studio(draft):
    bpy.ops.wm.read_factory_settings(use_empty=True)
    for pack in ("monsters_pack", "dawnbreak_cast_pack", "act1_cast_pack", "world_npcs_and_altars"):
        bpy.ops.import_scene.gltf(filepath=str(OUT / (pack + ".glb")))
    scene = bpy.context.scene
    scene.frame_set(0)
    for obj in scene.objects:
        obj.hide_render = True
    scene.world = bpy.data.worlds.new("Sky")
    scene.world.color = (.32, .42, .61)
    scene.render.engine = "CYCLES"
    scene.cycles.device = "CPU"
    scene.cycles.samples = 4 if draft else 24
    scene.cycles.max_bounces = 5
    scene.cycles.diffuse_bounces = 2
    scene.cycles.use_denoising = True
    scene.render.film_transparent = True
    scene.render.resolution_percentage = 100
    scene.render.image_settings.file_format = "PNG"
    scene.render.image_settings.color_mode = "RGBA"
    scene.render.image_settings.color_depth = "8"
    scene.view_settings.view_transform = "AgX"
    scene.view_settings.look = "AgX - Very High Contrast"
    scene.view_settings.exposure = -.83
    scene.camera = link(bpy.data.cameras.new("Portrait"))
    scene.camera.data.type = "ORTHO"
    scene.camera.location = (0, -28, 0)
    scene.camera.rotation_euler.x = pi/2
    lamps = []
    for pos, power, tint, extent in [
            ((-6, -8, 9), 3100, (1, .80, .61), 5.5), ((6, -6, 4), 1600, (.58, .81, 1), 5),
            ((1, -5, -5), 380, (1, .71, .56), 5), ((-5, 4, 3), 3650, (1, 1, 1), 3.2),
            ((5, 4, 5), 3960, (1, 1, 1), 3.5)]:
        lamp = link(bpy.data.lights.new("Softbox", "AREA"))
        lamp.location = V(pos)
        lamp.rotation_euler = V(pos).to_track_quat("Z", "Y").to_euler()
        lamp.data.energy, lamp.data.color, lamp.data.size = power, tint, extent
        lamps.append(lamp.data)
    return scene, lamps


def light(lamps, e):
    tint = LIGHTS[e.family_id]
    lamps[-2].color = tint.rim
    lamps[-1].color = (1, .53, .09) if e.archmonster else tint.accent
    lamps[-1].energy = 5400 if e.archmonster else 3960
    lamps[0].color = (1, .72, .38) if e.archmonster else (1, .80, .61)


def rgb(code):
    return [v/255 for v in bytes.fromhex(code)]


# Shadow, midtone and ivory for each glazed skin. Preserve the underlying UV relief.
DYES = {
    4: ("11094a", "5a3bc5", "bcf9ff"), 5: ("372220", "68a126", "fffeba"),
    6: ("0d332a", "349345", "def97b"), 7: ("572338", "d06822", "fff5c3"),
    8: ("310b21", "b63217", "ffb550"), 9: ("332538", "ad7542", "fffadc"),
    10: ("150d41", "57429e", "d2ccff"), 11: ("140e39", "5051ad", "acf5ff"),
    16: ("341329", "b32b1b", "ffcf52"), 17: ("482135", "d58a27", "fffddc"),
    18: ("370724", "9e112d", "ffe4a1"), 19: ("100941", "422093", "fbd1ff"),
    20: ("101b43", "3864af", "ffcb64"), 21: ("08193b", "007791", "9cfff0"),
}
EYES = [
    "ff520d", "04ffe1", "61ff6e", "45efff", "8ff9ff", "ffac15", "f4ff11", "ffb220",
    "ff4609", "54ffd1", "d037ff", "ad52ff", "6be9ff", "ff5809", "1cffff", "aaff20",
    "ff4b11", "fff666", "ffe628", "ff71ff", "ffa306", "6dfff5",
]


def tint_surface(mat, socket, i, colors, weight):
    tree = mat.node_tree
    source = socket.links[0].from_socket
    ramp = tree.nodes.new("ShaderNodeValToRGB")
    tree.links.new(source, ramp.inputs[0])
    stops = ramp.color_ramp.elements
    stops[0].position, stops[1].position = .002, .69
    stops.new(.087 if i in (7, 8, 17) else .16)
    for stop, code in zip(stops, colors):
        stop.color = [*(v**2.2 for v in rgb(code)), 1]
    blend = tree.nodes.new("ShaderNodeMixRGB")
    blend.inputs[0].default_value = weight
    tree.links.new(source, blend.inputs[1])
    tree.links.new(ramp.outputs[0], blend.inputs[2])
    tree.links.new(blend.outputs[0], socket)


def finish(source, e):
    mat = source.copy()
    inputs = mat.node_tree.nodes["Principled BSDF"].inputs
    name = source.name.split(".")[0]
    if name in ("Aether", "Lantern", "Sap"):
        color = "ff4706" if name == "Lantern" else EYES[e.id]
        socket = inputs["Emission Color"]
        for wire in list(socket.links):
            mat.node_tree.links.remove(wire)
        # Preserve facets in the large UV-mapped crystals as well as tiny eye slits.
        if e.kind in (0, 1, 2, 4, 5, 6, 7, 8, 9, 10, 11):
            high = color if e.kind in (0, 2, 4, 5, 6, 8) else "efffff"
            tint_surface(mat, inputs["Base Color"], e.id, ("030622", color, high), .91)
            node = inputs["Base Color"].links[0].from_socket
            mat.node_tree.links.new(node, socket)
            inputs["Emission Strength"].default_value = 1.55
        else:
            socket.default_value = [*(x**2.2 for x in rgb(color)), 1]
            inputs["Emission Strength"].default_value = 3.4
    elif name == "Ormolu":
        if e.archmonster or e.id in (4, 10, 11, 16):
            colors = ("462135", "db730f", "fff183") if e.archmonster else DYES[e.id]
            tint_surface(mat, inputs["Base Color"], e.id, colors, .9 if e.archmonster else .73)
    elif e.id in DYES:
        tint_surface(mat, inputs["Base Color"], e.id, DYES[e.id], .94)
    return mat


def islands(mesh, points):
    """Join split UV seams by position to find complete sculpted pieces."""
    labels = [tuple(row) for row in np.round(points, 3)]
    parents = {}

    def root(key):
        while key in parents:
            key = parents[key]
        return key

    for edge in mesh.edges:
        a, b = [root(labels[i]) for i in edge.vertices]
        if a != b:
            parents[a] = b
    groups = defaultdict(list)
    for i, key in enumerate(labels):
        groups[root(key)].append(i)
    return groups.values()


def reshape(mesh, e):
    """Keep the engraved plates intact while changing the silhouette of a shared rig."""
    points = np.array([v.co for v in mesh.vertices], "f")*1000
    omit = []
    for group in islands(mesh, points):
        part = points[group]
        x, y, z = part.min(axis=0)
        right, back, top = part.max(axis=0)
        if e.kind in (0, 6, 7, 8) and y < -350 and z > 500 and back < -110:
            # The mask is turned independently of the spine. Enlarge it as a unit.
            scale = {7: 1.64, 6: 1.24, 8: 1.28}.get(e.kind, 1.4)
            pivot = np.array([-24, -410, 770])
            part = (part-pivot)*scale+pivot
            if e.kind == 7:
                part[:, 1] = (part[:, 1]+410)*.79-410
                if top < 766 and y > -710:
                    omit.extend(group)
            points[group] = part
        if e.kind in (4, 5) and z > 1080 and (top > 1310 or abs(x+right) > 400):
            omit.extend(group)
        if e.kind == 9 and (z > 1420 or y > 45 and top > 1300 or abs(x+right) > 654):
            omit.extend(group)
    mesh.vertices.foreach_set("co", (points*.001).ravel())
    mesh.update()
    if omit:
        edit = bmesh.new()
        edit.from_mesh(mesh)
        edit.verts.ensure_lookup_table()
        bmesh.ops.delete(edit, geom=[edit.verts[j] for j in set(omit)], context="VERTS")
        edit.to_mesh(mesh)
        edit.free()


LEAVES = ("58bf35", "e3ff75", "1a813c", "124031")
SAGE = ("0b803f", "bcf448", "2e9b18", "054138")
ROSE = (CORAL, "ff8b89", RED, CLARET)
VIOLET = ("j9a50ef", "jdebeff", "j57209a", "j242066")
SUNSET = ("e93e18", "ffca43", "9c1020", "530f23")
PLUMES = (CREAM, CHALK, GOLD, COPPER)


def spray(p, angle, length, width, colors, bend=0):
    with local(p, (0, angle, 0)):
        quill([(0, 0, 0, width*.27, width*.36), (0, -13, length*.39, width, width*.5),
               (bend*.26, 0, length*.67, width*.76, width*.35),
               (bend, 19, length, 2, 1)], colors)


def wing(p, length, palette, tip):
    with local(p, scale=(length/500,)*3):
        for j in range(5):
            spray((j*32, j*11, -j*35), 43+j*14, 499-j*58, 64-j*5, palette, -112)
        for j in range(3):
            spray((23+j*20, -45, -j*24), 42+j*23, 303-j*50, 57, tip, -67)
        seal((63, -87, -13), 48, SOLAR)


def coronet(p, size, stone=SOLAR):
    with local(p, scale=(size/100,)*3):
        lathe([(-30, 94), (-21, 104), (4, 97), (19, 108)], [BRASS, GOLD, GLINT], 16)
        for j in range(8):
            with local(angles=(0, 0, 45*j)):
                tall = 119 if j == 0 else (92 if j%2 == 0 else 55)
                quill([(0, -99, 0, 46, 9), (0, -107, 27, 38, 16),
                       (0, -126, tall, 2, 1)], METAL)
                orb((0, -126, tall), (10, 10, 12), LIGHT, 8)
        seal((0, -127, 20), 32, stone)


def pup(gilded):
    # A shortened muzzle, rounded amber irises and two separate softbox glints.
    for s in SIGNS:
        with local(scale=(s, 1, 1)):
            with local((96, -142, 792), (0, 0, 24)):
                orb(O, (57, 55, 60), INK, 16)
                orb((0, -24, -2), (46, 45, 50), "j087f8d" if gilded else "jb44211", 16)
                orb((0, -44, 2), (33, 33, 42), "j100b23", 16)
                orb((-12*s, -74, 16), (12, 9, 15), ICE, 10)
                orb((18*s, -68, -14), (6, 6, 7), LIGHT)
            orb((46, -243, 680), (57, 54, 46), CREAM, 14)
            for x, z in ((69, 683), (51, 674), (76, 667)):
                orb((x, -292, z), (3, 4, 3), "874130", 6)
    orb((0, -201, 652), (93, 82, 45), INK, 14)
    orb((0, -262, 622), (42, 42, 53), "ff5461", 14)
    tube([(0, -304, 629), (0, -300, 608), (0, -291, 591)], [2, 2, .5], CLARET, 5)
    if gilded:
        coronet((0, -64, 968), 91, FACET)
    else:
        icons.bloom((-117, -23, 914), 55, 7, PLUMES, SOLAR)


def hounds(e):
    if e.kind == 7:
        with local((-24, -410, 770), scale=(1.64, 1.64*.79, 1.64)):
            with local(angles=(0, 0, -12)):
                with local((0, 0, -770)):
                    pup(e.archmonster)
        if e.archmonster:
            for s in SIGNS:
                with local(scale=(s, 1, 1)):
                    wing((165, -145, 720), 536, PLUMES, METAL)
        else:
            with local((0, -246, 538), (5, 0, -12)):
                lathe([(-84, 192), (-43, 254), (33, 249), (91, 220)],
                      [CLARET, RED, CORAL], 16)
                with local((166, -14, 5), (0, 90, 0)):
                    quill([(0, 0, 0, 35, 18), (26, -6, 94, 50, 23),
                           (-28, 8, 217, 51, 29), (-23, 35, 371, 11, 6)], ROSE)
    elif e.id == 6:
        for i in range(4):
            for s in SIGNS:
                with local((s*78, -130+i*145, 702-i*42), (-37, s*(36-i*6), 0)):
                    spray(O, 0, 440-i*31, 126, LEAVES if i%2 else SAGE, -25*s)
                    spray((s*60, -35, -39), s*26, 298, 77, SAGE, -20*s)
            tube([(0, -153+i*145, 798-i*32), (0, -120+i*145, 956-i*41),
                  (0, 10+i*145, 1167-i*59)], [88, 65, 3], [COPPER, GOLD], 7)
        with local((-261, -141, 823), (0, 0, -60)):
            icons.bloom(O, 116, 8, ROSE, SOLAR)
    elif e.id == 8:
        for s in SIGNS:
            with local(scale=(s, 1, 1)):
                for j in range(5):
                    with local((133, -188+j*39, 788-j*65), (-49-j*12, 0, 0)):
                        spray(O, 32, 481-j*27, 100, SUNSET if j%2 == 0 else ROSE, -100)
        for j in range(4):
            with local((0, 40+j*111, 809-28*j), (-45, 0, 0)):
                spray(O, 0, 411-j*63, 75, SUNSET)
    elif e.id == 20:
        with local((-24, -410, 1005), (0, 0, -12)):
            coronet(O, 139)
        with local((0, 233, 789), (0, 0, -36)):
            clock(510)


def clock(r):
    ring(O, r, 26, GOLD, FACE, n=48)
    ring(O, r-58, 12, GLINT, FACE, n=48)
    for j in range(12):
        with local(angles=(0, 30*j, 0)):
            gem((0, 0, r+9), 46, 91, 37, METAL)
            gem((0, -32, r+7), 24, 50, 18, LIGHT)
            tube([(0, 0, 0), (0, 0, r-58)], 11, BRASS, 6)


def wisps(e):
    if e.id == 5:
        for s in SIGNS:
            with local(scale=(s, 1, 1)):
                spray((0, -67, 1170), 41 if s == 1 else 71, 433, 123, LEAVES, -91)
                spray((129, -87, 1150), 78, 239, 79, SAGE, -10)
                spray((131, -137, 799), 134, 274, 90, SAGE, -35)
        with local((-112, -156, 1286), (5, -12, -9)):
            icons.bloom(O, 158, 7, (CORAL, CREAM, "e64024", CLARET), SOLAR)
    elif e.id == 4:
        # A pearl moon surrounded by swept, translucent-looking spines.
        for s in SIGNS:
            with local(scale=(s, 1, 1)):
                quill([(0, 0, 1152, 65, 53), (110, -30, 1220, 79, 49),
                       (141, -25, 1358, 41, 28), (98, -56, 1446, 2, 2)], FACET)
                spray((144, 0, 1098), 63, 337, 84, VIOLET, -98)
                spray((159, -36, 1074), 74, 240, 56, FACET, -42)
        gem((0, -111, 1341), 46, 99, 39, (ICE, AQUA, "j443acc", PEARL))
    elif e.id == 18:
        coronet((0, -114, 1229), 134, ("aff5433", RUBY, CLARET, CORAL))
        for s in SIGNS:
            with local(scale=(s, 1, 1)):
                for j in range(3):
                    spray((96+79*j, -54, 1189+j*53), 32+19*j, 281-j*24, 71, METAL, -60)
                with local((290, -78, 1340), (0, 0, 15)):
                    icons.bloom(O, 125, 9, ROSE, SOLAR)
                    icons.bloom((0, -35, 0), 85, 6, ROSE, SOLAR)
                for j in range(3):
                    spray((102+j*41, -128, 846-60*j), 104+24*j, 181, 47, METAL, -19)
    elif e.id == 19:
        coronet((0, -99, 1216), 151, icons.AMETHYST)
        for s in SIGNS:
            with local(scale=(s, 1, 1)):
                wing((118, 63, 1095), 516, VIOLET, METAL)
                tube([(286, -51, 1085), (291, -68, 998), (323, -79, 908)], 6, GLINT, 6)
                seal((323, -82, 886), 35, icons.AMETHYST)
        ring((0, 216, 1158), 340, 16, GOLD, FACE, n=40, start=49, span=262)


def scarab():
    # Ivory elytra close around the original guardian core. A forked horn and six legs.
    for s in SIGNS:
        with local(scale=(s, 1, 1)):
            with local((306, 7, 828), (0, 18, 0)):
                orb(O, (284, 312, 543), CREAM, 14)
                quill([(0, -51, -503, 13, 47), (-28, -219, -238, 140, 101),
                       (18, -279, 43, 217, 91), (19, -212, 292, 134, 58),
                       (8, -79, 486, 2, 1)], (CHALK, GLINT, CREAM, BRASS))
                for j in range(3):
                    gem((22, -369, 64-96*j), 49-j*8, 61-j*9, 20, METAL)
            for j in range(3):
                y = 44-130*j
                x, z = 695+61*sin(j*pi/2), 340*j+221
                tube([(384, y, 709), (x, y, z+142), (x+106, y-74, z+107),
                      (x+171, y-122, z-42)], [71, 58, 49, 5], [INK, GOLD, INK], 7)
                orb((x, y, z+142), (79, 88, 85), BRASS)
            tube([(0, -181, 1322), (0, -185, 1534), (108, -136, 1632),
                  (162, -216, 1748)], [83, 74, 51, 4], [BRASS, GOLD, GLINT], 8)
            orb((122, -153, 1256), (79, 81, 77), INK, 12)
            orb((122, -203, 1258), (50, 51, 52), "j20adbb", 12)
            orb((122, -249, 1264), (29, 22, 38), INK, 10)
            orb((107, -270, 1277), (10, 10, 12), ICE, 8)
    seal((0, -289, 1401), 70, FACET)


def guards(e):
    if e.id == 9:
        scarab()
    elif e.id == 10:
        for s in SIGNS:
            with local(scale=(s, 1, 1)):
                quill([(331, 132, 249, 4, 9), (449, 142, 656, 225, 58),
                       (324, 121, 1060, 213, 72), (39, 101, 1463, 73, 91)],
                      (NAVY, GLINT, "6c3dc0", INK))
                for j in range(3):
                    spray((454+j*49, 27, 1196-j*58), 25+12*j, 346-j*64, 82, VIOLET, -107)
                tube([(286, 21, 1361), (255, -12, 1517), (0, 20, 1734)],
                     [46, 38, 4], [GOLD, GLINT])
        seal((0, -181, 1575), 92, icons.AMETHYST)
    elif e.id == 21:
        coronet((0, -42, 1421), 192, FACET)
        for s in SIGNS:
            with local(scale=(s, 1, 1)):
                for j in range(3):
                    a, b = 381+j*112, 1212-j*38
                    tube([(a, 21, b), (a+29, -11, b+184), (a+112, 7, b+265),
                          (a+139, 34, b+445-51*j)], [71, 48, 36, 9], [RED, CORAL, GLINT])
                    tube([(a+25, -5, b+176), (a-31, -53, b+270), (a-62, -51, b+344)],
                         [39, 33, 5], [CORAL, GOLD])
                for j in range(6):
                    orb((289+j*64, -151, 1104+67*sin(.74*j)), (36, 34, 36), PEARL, 10)
                spray((419, -35, 1150), 56, 503, 68, METAL, -72)


def belfry(e):
    if e.id == 16:
        for s in SIGNS:
            with local(scale=(s, 1, 1)):
                wing((221, 78, 819), 441, SUNSET, METAL)
        seal((0, -205, 971), 87, SOLAR)
    elif e.id == 11:
        ring((0, -343, 1176), 125, 35, GOLD, FACE, n=18)
        disc((0, -412, 1030), 199, 61, [COPPER, GOLD, GLINT], n=8, smooth=0)
        disc((0, -474, 1030), 152, 15, [GOLD, BRASS, BRASS], n=8)
        orb((0, -496, 1063), (54, 17, 55), NAVY, 12)
        gem((0, -495, 997), 36, 84, 22, NAVY)
        gem((0, -518, 1063), 27, 35, 16, "ac747ff")
    elif e.id == 12:
        for s in SIGNS:
            with local(scale=(s, 1, 1)):
                for j in range(3):
                    spray((174+j*107, 95, 2508-j*84), 18+j*16, 634-98*j, 104-j*14,
                          SUNSET if j == 1 else METAL, -99)
        seal((0, -241, 2788), 124, SOLAR, aspect=2.2)


def costume(e):
    if e.kind in (0, 6, 7, 8):
        hounds(e)
    elif e.kind in (2, 4, 5):
        wisps(e)
    elif e.kind in (1, 9, 10):
        guards(e)
    else:
        belfry(e)


def assemble(e, finishes):
    objects = []
    names = MODELS[e.species]
    for name in names:
        mesh = bpy.data.objects[name].data.copy()
        for j, mat in enumerate(list(mesh.materials)):
            mesh.materials[j] = finish(mat, e)
        if e.kind in (0, 4, 5, 6, 7, 8, 9):
            reshape(mesh, e)
        if name in SHELL:
            mesh.transform(bpy.data.objects[name].matrix_world)
        if name in SHELL or e.kind in (12, 13, 14, 15):
            mesh.transform(Matrix.Rotation(pi, 4, "Z"))
        objects.append(link(mesh))
    with local(actor="Regalia"):
        costume(e)
    for mat, corners in BATCH.pop("Regalia", {}).items():
        obj = icons.cast("Regalia", corners, finishes[mat])
        obj.data.transform(Matrix.Scale(.001, 4))
        objects.append(obj)
    return objects


def pose(objects, e):
    turn, tip, roll, height = POSES[e.id]
    angle = kit.rotation(0, roll, 0) @ kit.rotation(tip, 0, 0) @ kit.rotation(0, 0, turn)
    shape = Matrix.Diagonal((1, 1, height))
    transform = angle.to_matrix() @ shape
    points = np.array([transform @ v.co for obj in objects for v in obj.data.vertices])
    lo, hi = points.min(axis=0), points.max(axis=0)
    span = 1.55 if e.archmonster else (1.65 if e.id == 15 else 1.69)
    scale = span/max((hi-lo)[[0, 2]])
    for obj in objects:
        obj.matrix_world = Matrix.LocRotScale(-V((lo+hi)*.5)*scale, angle,
                                               V((1, 1, height))*scale)


def cell(i):
    x, y = i%COLS*CELL, i//COLS*CELL
    return np.s_[y:y+CELL, x:x+CELL]


def filigree(frame, x, y):
    """Second chased rail, mirrored scrolls, corner leaves and four compass jewels."""
    gild = np.array([207, 135, 36]) + np.cos((x+y)*.052)[:, :, None]*[43, 62, 33]
    high = np.minimum(gild + [43, 57, 55], 255)
    u, v = np.maximum(abs(x), abs(y)), np.minimum(abs(x), abs(y))
    edge = np.maximum(u, (u+v+26)*.5)
    paint = cabinet.paint
    paint(frame, (abs(edge-121.7) < 1.65) & (v < 91), high)
    paint(frame, abs(edge-115) < 1.25, gild)
    paint(frame, abs(edge-111.5) < .57, high)
    # The repeated hook curls back into each corner lozenge.
    curl = np.hypot(u-104, v-72)
    paint(frame, (abs(curl-7.5) < 1.08) & ((u > 102) | (v > 71)), gild)
    paint(frame, (abs(curl-4.8) < .6) & (v > 72), high)
    paint(frame, (u-98)**2+(v-71)**2 < 5, high)
    stem = 108 - 6*np.sin((v-27)*pi/38)
    paint(frame, (v > 27) & (v < 65) & (abs(u-stem) < .85), gild)
    paint(frame, (abs(u-107)+abs(v-46)*.32 < 2.4), high)
    paint(frame, (abs(u-v)+abs(u+v-209)*.49 < 10), gild)
    paint(frame, (abs(u-v)+abs(u+v-209)*.49 < 5.9), [89, 39, 19])
    paint(frame, (abs(u-v)+abs(u+v-209)*.49 < 3.2), high)
    paint(frame, abs(u-114)+.36*v < 8, gild)
    paint(frame, abs(u-114)+.46*v < 5, [82, 30, 18])
    paint(frame, abs(u-114)+.5*v < 3.5, [255, 242, 138])


def setting(frame, e, k):
    plate = frame.copy()
    y, x = np.indices(plate.shape[:2], dtype="f")
    x, y = (x+.5)/k-128, (y+.5)/k-128
    r = np.hypot(x, y)
    theta = np.arctan2(y, x)
    gate = np.clip((111-r)/20, 0, 1)
    pool = np.exp(-((x-2)**2+(y+17)**2)/12500)*gate
    tint = LIGHTS[e.family_id]
    plate += pool[:, :, None]*tint.halo
    if e.archmonster:
        rays = (.5+.5*np.cos(32*theta))**5
        halo = gate*(.49+.26*np.cos(8*theta)+.36*rays)*np.exp(-((r-73)/40)**2)
        plate += halo[:, :, None]*[139, 57, 2]
        cabinet.paint(plate, abs(r-98) < .46, [209, 137, 54])
        filigree(plate, x, y)
    # Small suspended motes stay inside the astrolabe and off the subject.
    rng = np.random.default_rng(59+e.id)
    ink = [255, 220, 115] if e.archmonster else tint.badge
    for j in range(34 if e.archmonster else 19):
        t, d = rng.uniform(0, tau), rng.uniform(63, 96)
        size = 3.9 if j%7 == 0 else rng.uniform(.65, 1.9)
        star(plate, k, 128+d*cos(t), 128+d*sin(t), size*.56, size,
             np.array(ink)*(1 if j%7 == 0 else rng.uniform(.42, .79)))
    return plate


def develop(shot, frame, e, k):
    mask = shot[:, :, 3]
    y, x = np.where(mask > .02)
    pad = min(y.min(), x.min(), CELL*k-1-y.max(), CELL*k-1-x.max()) / k
    diagonal = np.max(abs(x+.5-128*k)+abs(y+.5-128*k))/k
    print(f"{e.id:02} {e.name}, clearance {pad:.1f} px, corner extent {diagonal:.1f}", flush=True)
    assert pad > 15 and diagonal < (189 if e.archmonster else 196)
    plate = setting(frame, e, k)
    soft = cabinet.soften(mask, 11*k, 3)
    glow = [199, 98, 3] if e.archmonster else np.array(LIGHTS[e.family_id].badge)*.31
    border = np.minimum(np.arange(CELL*k), np.arange(CELL*k)[::-1])/k
    gate = np.clip((np.minimum.outer(border, border)-15)/15, 0, 1)
    plate += (gate*soft)[:, :, None]*glow
    layer = cabinet.composite(plate, shot, k)
    pixels = layer.reshape(CELL, k, CELL, k, 3).mean(axis=(1, 3))
    return np.clip(np.rint(pixels), 0, 255)


def render(records, draft):
    scene, lamps = studio(draft)
    finishes = [icons.material(j) for j in range(len(icons.SURFACES))]
    k = 1 if draft else 3
    frame = cabinet.backdrop(k)
    output = np.zeros((ROWS*CELL, COLS*CELL, 4), "u1")
    for e in records:
        light(lamps, e)
        objects = assemble(e, finishes)
        pose(objects, e)
        shot = cabinet.exposure(scene, PREVIEW, CELL*k, CELL*k, 2)
        tile = output[cell(e.id)]
        tile[:, :, :3] = develop(shot, frame, e, k)
        tile[:, :, 3] = 255
        for obj in objects:
            bpy.data.objects.remove(obj, do_unlink=True)
    return output


PAGE_W, TOP, PITCH, STRIDE = 1200, 130, 337, 286
PAGE_H = TOP + ROWS*PITCH + 12
PAPER, GILT = (255, 235, 198), (230, 177, 92)


def proof_cell(i):
    x = PAGE_W//2 + (2*(i%COLS)-3)*STRIDE//2
    y = TOP + i//COLS*PITCH
    return x, y, np.s_[y:y+CELL, x-CELL//2:x+CELL//2]


def thumbnail_cell(i):
    row, col = divmod(i, 8)
    x = 886+(col-4)*68+2+(68 if row == 2 else 0)
    y = TOP + 5*PITCH + 65 + row*68
    return np.s_[y:y+64, x:x+64]


def thumbnail(tile):
    return np.rint(tile.reshape(64, 4, 64, 4, 4).mean(axis=(1, 3))).astype("u1")


def badge(page, k, x, y, e):
    tint = np.array(LIGHTS[e.family_id].badge)
    width = 121 if e.family_id == "clockwork" else 94
    v, u = np.indices((24*k, 2*width*k), dtype="f")
    cut = np.maximum(abs(u/k-width)+abs(v/k-12)-width+1, abs(v/k-12)-11)
    patch = page[(y-12)*k:(y+12)*k, (x-width)*k:(x+width)*k]
    cabinet.paint(patch, cut < 0, tint*.44)
    cabinet.paint(patch, cut < -.7, tint*.089+[3, 10, 18])
    inscription(page, k, x, y, e.family.upper(), 13, tint, False, 1)
    for s in SIGNS:
        star(page, k, x+(width-3)*s, y, 3, 4, tint)


def contact_sheet(atlas, records):
    k = 2
    page = np.empty((PAGE_H*k, PAGE_W*k, 3), "f")
    page[:] = [5, 16, 25]
    y, x = np.ogrid[:TOP*k, :PAGE_W*k]
    halo = np.exp(-((x/k-PAGE_W/2)/365)**2 - (y/k/88)**2)
    page[:TOP*k] += halo[:, :, None]*[9, 45, 50]
    inscription(page, k, 600, 51, "SOLVANE", 41, PAPER, True, 9)
    inscription(page, k, 600, 91, "BESTIARY   /   THE BROKEN CHORUS", 16, GILT, False, 3)
    for s in SIGNS:
        star(page, k, 600+178*s, 51, 6, 12, GILT)
        a, b = sorted((600+195*s, 600+546*s))
        page[51*k:51*k+1, a*k:b*k] = GILT
        star(page, k, 600+557*s, 51, 4, 7, GILT)
    for e in records:
        x, y, _ = proof_cell(e.id)
        ink = (255, 206, 113) if e.archmonster else PAPER
        inscription(page, k, x, y+277, e.name, 19 if len(e.name) > 21 else 21, ink)
        badge(page, k, x, y+306, e)
    y = TOP + 5*PITCH
    inscription(page, k, 886, y+30, "PORTRAITS   /   64 PX", 16, GILT, False, 3)
    inscription(page, k, 886, y+300, "17 SPECIES    +    5 ARCHMONSTERS", 14, PAPER, False, 2)
    for s in SIGNS:
        star(page, k, 886+143*s, y+30, 5, 9, GILT)
    pixels = page.reshape(PAGE_H, k, PAGE_W, k, 3).mean(axis=(1, 3))
    proof = np.full((PAGE_H, PAGE_W, 4), 255, "u1")
    proof[:, :, :3] = np.rint(pixels).astype("u1")
    for e in records:
        tile = atlas[cell(e.id)]
        proof[proof_cell(e.id)[2]] = tile
        proof[thumbnail_cell(e.id)] = thumbnail(tile)
    return proof


def verify_files():
    for path, w, h in ((ATLAS, COLS*CELL, ROWS*CELL), (PREVIEW, PAGE_W, PAGE_H)):
        assert struct.unpack_from(">IIBB", path.read_bytes(), 16) == (w, h, 8, 6)
        print(f"{path.name} {w}x{h} RGBA8 {path.stat().st_size:,} bytes")
    assert ATLAS.stat().st_size <= 2.2*1024**2
    script = Path(__file__)
    for path in (script, META, ATLAS, PREVIEW):
        data = path.read_bytes()
        assert all(chr(n).encode() not in data for n in (8211, 8212)), path
    functions = [node for node in ast.walk(ast.parse(script.read_text()))
                 if isinstance(node, (ast.FunctionDef, ast.AsyncFunctionDef))]
    longest = max(node.end_lineno-node.lineno+1 for node in functions)
    assert longest <= 85
    print(f"{len(functions)} functions, longest {longest} lines, 0 forbidden dashes in 4 files")


def verify(records):
    verify_files()
    mapping = json.loads(META.read_text())
    assert mapping == metadata(records)
    by_kind = mapping.pop("by_kind")
    assert set(mapping) == set(map(str, range(22)))
    assert by_kind == {str(j): mapping[str(j)] for j in range(17)}
    assert len({(row["col"], row["row"]) for row in mapping.values()}) == 22
    atlas, proof = icons.read_png(ATLAS), icons.read_png(PREVIEW)
    assert not np.any(atlas[cell(22)]) and not np.any(atlas[cell(23)])
    assert len({atlas[cell(i)].tobytes() for i in range(22)}) == 22
    assert len({thumbnail(atlas[cell(i)]).tobytes() for i in range(22)}) == 22
    y, x = np.indices((CELL, CELL))
    edge = np.minimum.reduce([x, y, CELL-1-x, CELL-1-y]) < 12
    reference = icons.read_png(icons.ATLAS)[cell(0)][edge, :3].astype(float)
    for e in records:
        tile = atlas[cell(e.id)]
        assert np.all(tile[:, :, 3] == 255)
        assert np.array_equal(tile, proof[proof_cell(e.id)[2]]), e.name
        assert np.array_equal(thumbnail(tile), proof[thumbnail_cell(e.id)]), e.name
        assert (tile[24:-24, 24:-24, :3].max(axis=2) > 160).sum() > 900, e.name
        difference = np.mean(abs(tile[edge, :3]-reference))
        assert (difference > 3 if e.archmonster else difference < .5), (e.name, difference)
    print("22/22 Bestiary IDs, 17/17 kind fallbacks, 0 missing, 0 overlaps, 2 transparent cells")
    print("17 ADR27 frame matches, 5 gilded frames, 22 native and 22 thumbnail proof matches")


def main():
    records = roster()
    if "--proof" in sys.argv:
        assert json.loads(META.read_text()) == metadata(records)
        PREVIEW.write_bytes(cabinet.png(contact_sheet(icons.read_png(ATLAS), records)))
    elif "--verify" not in sys.argv:
        assert bpy.app.version == (5, 3, 1)
        draft = "--draft" in sys.argv
        atlas = render(records, draft)
        if not draft:
            ATLAS.write_bytes(cabinet.png(atlas))
            META.write_text(json.dumps(metadata(records), indent=2)+"\n")
        PREVIEW.write_bytes(cabinet.png(contact_sheet(atlas, records)))
        if draft:
            return
    verify(records)


if __name__ == "__main__":
    main()
