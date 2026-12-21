"""Act I signature wearables. Run from the project root in Blender 5.3.1.

blender -b --factory-startup --python-exit-code 1 -P tools/blender/build_equipment_act1_ext.py
Append -- --verify to check the shipped assets, --mesh to skip the sitting,
or --render to photograph the existing pack. --draft lowers Cycles samples.
Geometry is in socket-local millimetres. Export uses glTF metres and Y up.
"""
import ast
import json
import struct
import sys
import zlib
from math import cos, radians, sin
from pathlib import Path

import bpy
import numpy as np
from mathutils import Matrix, Vector as V
from mathutils.bvhtree import BVHTree

sys.dont_write_bytecode = True
HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
sys.path[:0] = [str(HERE), str(ROOT / "assets/blender"), str(ROOT / "tooling")]

import build_adr27_item_icons as icons
import build_dawnbreak_cast as loom
import build_wearable_sets_pack as cabinet
import check_coplanar
from build_dawnbreak_cast import BATCH, O, SIGNS, gem, kit, lathe, link, local, orb, ring, tube
from build_adr27_item_icons import (
    BARK, BRASS, BUD, CHALK, COPPER, CREAM, FACE, FACET, FOAM, FROST, GLINT, GOLD,
    JADE, LEAF, LIME, MAIZE, METAL, MOSS, OAK, PEARL, PETAL, PINE, REEF, RUSSET,
    SAND, SILVER, SOLAR, TEAL, TIDE, VERDANT, WAVE, bloom, braid, branch, disc,
    drape, quill, ray, ribbon, seal,
)
from export_heroes_bastion_astral import Hero

OUT = cabinet.OUT
PACK = OUT / "equipment_act1_ext_pack.glb"
META = OUT / "equipment_act1_ext_meta.json"
PLATE = OUT / "textures/equipment_act1_ext_preview.png"
LIMIT = int(1.8 * 1024**2)
SAP, HEART, SURF = "a61fe87", "aff1036", "a8edbe9"
SWATCHES = (MOSS, LEAF, BUD, LIME, BARK, OAK, RUSSET, MAIZE, REEF, WAVE, FOAM,
            SAP, HEART, SURF, *icons.GARNET)
# Art root, registry key, ADR code, logical socket, title, Order for the plate.
CATALOG = (
    ("head_thistledown_cap", "helm_thistledown", 21, "Head", "Thistledown Cap", "Galeblade"),
    ("head_amber_bough", "helm_amber_bough", 42, "Head", "Amber Bough", "Briarhex"),
    ("cloak_wake_silk", "cloak_wake_silk", 41, "Back", "Wake Silk", "Hearthdruid"),
    ("weapon_eddy_crook", "weapon_eddy_crook", 37, "WeaponR", "Eddy Crook", "Riftweaver"),
    ("weapon_canopy_maul", "weapon_canopy_maul", 45, "WeaponR", "Canopy Maul", "Golemsmith"),
    ("offhand_bark_sun", "offhand_bark_sun", 48, "WeaponL", "Bark Sun", "Aegiswarden"),
)
# Baked tool axes leave room for the wide hip and skirt silhouettes at rest.
ANGLES = {37: (26, 25, 9), 41: (26, 0, 0), 45: (23, 28, -1), 48: (0, 0, -6)}
HAIR = kit.COVERAGE["HAIR_UPPER"] | kit.COVERAGE["HAIR_SIDE"]


def thistledown():
    """An open rolled brim, pinched felt crown and a sheaf of cream feathers."""
    def turn(k, a):
        return 1, (12*sin(a+.45)+6*sin(3*a))*min(1, .52+.32*k)

    with local((0, -3, 0), (0, -4, 3), (1.66, 1.94, 1.62)):
        lathe([(-6, 70), (-11, 94), (-3, 101), (3, 102), (9, 94), (20, 67), (9, 66)],
              [MOSS, OAK, GLINT, BUD, LEAF, MOSS, OAK], 40, .54, turn, circuit=True)
        lathe([(6, 73), (22, 75), (42, 68), (70, 56, 55, 6, 2), (89, 39, 39, 18, 3),
               (99, 22, 21, 33, 6), (98, 8, 9, 51, 10), (89, 2, 2, 64, 13)],
              [MOSS, LEAF, LEAF, BUD, BUD, LIME, LEAF], 24, .69,
              lambda k, a: (1+.036*cos(a*8), 0))
        lathe([(15, 76), (19, 77), (36, 73), (40, 71), (37, 68), (15, 69)],
              [GOLD, RUSSET, MAIZE, BRASS, OAK, BRASS], 32, .58,
              lambda k, a: (1, 7*sin(a)), circuit=True)
        for i in range(3):
            branch((-31-i*6, -61, 31), 83-14*i, -17-21*i, (CHALK, PEARL, CREAM, SAND), -14)
        bloom((-34, -71, 33), 31, 7, PETAL, SOLAR)
        for a in range(12, 309, 22):
            with local(angles=(0, 0, a)):
                gem((0, -76, 26+7*sin(radians(a))), 4, 8, 3, METAL)
        # A scalloped leather sweatband finishes the underside at the temples.
        lathe([(-9, 67), (-6, 71), (10, 70), (11, 64), (-7, 64)],
              [GOLD, OAK, MOSS, BARK, OAK], 32, .55,
              lambda k, a: (1, -8*(1-cos(a))), circuit=True)


def antler():
    tube([(56, 0, 51), (97, -6, 74), (127, 2, 111), (120, 11, 157), (142, 13, 195)],
         [22, 18, 13, 8, 1], OAK, 10)
    tube([(122, 1, 105), (164, -4, 117), (183, -12, 158)], [13, 9, 1], GOLD, 8)
    tube([(99, -3, 78), (83, -11, 121), (92, -7, 152)], [14, 10, 1], GOLD)
    tube([(77, -19, 63), (103, -20, 85), (125, -10, 112), (121, 3, 155)],
         [4, 3, 2, .5], BRASS, 6)
    branch((118, 11, 132), 60, -26, VERDANT)
    branch((138, -7, 115), 55, 22, (MAIZE, GLINT, RUSSET, OAK))
    with local((92, -5, 72), (0, 54, 0)):
        ring(O, 19, 3.8, BRASS, n=12)
        gem((0, -22, 0), 6, 9, 4, SOLAR)


def amber():
    """Lift the original lining clear of the eyes and lengthen the temple guards."""
    def arch(k, a):
        return 1, (46, 43, 12, 0, 0, 0, 0)[k]*max(0, cos(a))**1.25

    with local((0, -3, -4), scale=(1.34, 1.48, 1.32)):
        lathe([(-43, 86, 102), (-34, 89, 106), (26, 89, 107), (55, 78, 93),
               (83, 56, 70), (101, 22, 38), (104, 7, 17)],
              [BRASS, icons.INK, OAK, RUSSET, OAK, GOLD], 24, .68, arch)
        for s in SIGNS:
            with local(scale=(s, 1, 1)):
                with local((78, -35, -8), (0, -9, 52)):
                    quill([(0, -13, -83, 2, 3), (0, -20, -35, 28, 12),
                           (0, -20, 36, 34, 15), (0, 2, 60, 16, 8)],
                          (RUSSET, GOLD, OAK, BARK))
                    gem((0, -34, -1), 10, 28, 6, METAL)
                tube([(0, -106, 1), (44, -91, 24), (72, -65, 21), (91, -29, 5)],
                     [12, 9, 9, 12], GOLD, 7)
                for i in range(3):
                    branch((10+i*21, -98+i*10, 26+i*5), 84-i*7, 21+i*18, VERDANT, -18)
                antler()
                disc((88, -61, 43), 20, 9, [BRASS, GOLD, MOSS], 10)
                seal((88, -72, 43), 12, SOLAR, METAL, 1.2)
                for a in (118, 148):
                    with local(angles=(0, 0, a)):
                        branch((0, -92, 0), 60, 43, VERDANT, -11)
        quill([(0, -112, -35, 2, 2), (0, -108, 13, 14, 9),
               (0, -101, 46, 26, 12), (0, -57, 123, 1, 1)], METAL)
        seal((0, -116, 41), 19, SOLAR, METAL, 1.68)
        for z, y, w in [(77, -78, 13), (94, -52, 9), (104, -23, 6)]:
            gem((0, y, z), w, 20, 10, METAL, (-50, 0, 0))


def tide_clasp():
    """Silver wings, a chased crescent and a suspended drop of tideglass."""
    for s in SIGNS:
        ribbon([(s*33, 2, 4), (s*54, -13, -85), (s*44-34, -9, -156),
                (s*57-77, 12, -206), (s*40-89, -4, -267)], 15, 5, (GOLD, FOAM, SILVER))
        seal((s*40-89, -9, -267), 15, FACET, METAL, 1.7)
        for j in range(3):
            ray((s*24, -4, -5+6*j), s*(106-21*j), 88-j*10, 13, FROST, -27*s)
        tube([(s*35, -6, 10), (s*91, 29, 25), (s*126, 53, 23), (s*161, 91, 10)],
             [6, 4, 3, 3], GOLD, 6)
    disc(O, 51, 17, [GOLD, GLINT, PINE], 12)
    seal((0, -21, 0), 34, FACET, FROST, 1.59)
    phase = np.linspace(-2.04, 2.04, 17)
    tube([(48*sin(t), -24, 5-48*cos(t)) for t in phase],
         [1+7*cos(.76*t)**2 for t in phase], PEARL, 7)
    tube([(0, -19, -42), (-9, -19, -87), (-25, -19, -119)], 4, GOLD)
    seal((-25, -19, -119), 15, FACET, METAL, 1.9)


def wake():
    # The collar is an open horseshoe. Its ends settle on the shoulders.
    with local((0, 27, -153), scale=(1.68, 1.86, 1.78)):
        cloth = drape([(66, 11, 111, 32, -19), (138, 29, 62, 77, -29),
                       (150, 48, -30, 42, 12), (164, 53, -142, 43, 46),
                       (188, 61, -222, 48, 77), (198, 71, -242, 45, 80),
                       (221, 88, -286, 43, 86), (218, 91, -297, 42, 84)],
                      [REEF, WAVE, REEF, REEF, FOAM, TEAL, GLINT, SILVER], 27, 46, 24)
        for j in range(3, 23, 3):
            x, y, z = cloth[125+j]
            gem((x, y+7, z-8), 8, 24, 10, PEARL, (0, -12, 0))
        drape([(90, 28, 116, 43, 0), (134, 58, 66, 74, -12),
               (172, 96, 27, 105, -14), (189, 113, -52, 103, 44),
               (197, 116, -69, 98, 50), (198, 120, -85, 95, 55),
               (199, 125, -94, 94, 56)], [TEAL, FOAM, JADE, PEARL, WAVE, GOLD, SILVER], 20, 3)
        rows = []
        for t in np.linspace(-1.85, 1.85, 25):
            rows.append([(w*sin(t), d*cos(t)-74, z+13*cos(t)) for w, d, z in
                         [(90, 92, 66), (100, 103, 108), (101, 100, 126),
                          (89, 91, 131), (79, 81, 124), (79, 79, 75)]])
        loom.grid(rows, lambda k, i: (WAVE, SILVER, FOAM, PEARL, PINE, TEAL)[i], .6)
        with local((0, 125, 3), (0, 0, 180)):
            tide_clasp()


def crook():
    """A narrow grip carries a broad wave curl. Both ends have inset tideglass."""
    lathe([(-605, 2), (-525, 31), (-498, 31), (-460, 19), (-170, 15), (-153, 24),
           (-130, 21), (145, 21), (173, 25), (185, 19), (430, 24), (498, 46)],
          [GOLD, GLINT, BRASS, TEAL, SILVER, GOLD, REEF, GOLD, SILVER, JADE, GOLD], 12)
    braid(21, -135, 147, 6, 4, FOAM, 61)
    for start, end in [(-456, -172), (184, 435)]:
        braid(19, start, end, 1.4, 6.5, SILVER, 30)
    seal((0, -29, -510), 21, FACET, FROST)
    with local(scale=(2.5,)*3):
        path = [(0, 0, 177), (-29, 0, 206), (-49, 0, 242), (-52, 0, 278),
                (-37, 0, 311), (-7, 0, 332), (35, 0, 332), (66, 0, 312),
                (77, 0, 278), (68, 0, 250), (43, 0, 236), (24, 0, 243), (21, 0, 259)]
        widths = [19, 21, 20, 19, 18, 17, 15, 14, 14, 12, 9, 7, 1]
        tube(path, widths, WAVE, 10)
        for s, metal in zip(SIGNS, (SILVER, GOLD)):
            rail = []
            for j, ((x, _, z), w) in enumerate(zip(path, widths)):
                tangent = V(path[min(j+1, len(path)-1)])-V(path[max(0, j-1)])
                normal = V((tangent.z, 0, -tangent.x)).normalized()
                rail.append(V((x, -w*.78, z))+s*w*.49*normal)
            tube(rail, [w*.27 for w in widths], metal, 6)
        with local((-23, -8, 204), (0, 0, 28)):
            for i in range(3):
                ray((0, -6, i*15), -97+i*23, 90-i*9, 17, TIDE, 29)
        orb((16, -3, 277), (23, 23, 23), SURF, 16)
        with local((16, -3, 277), (66, -17, 0)):
            ring(O, 24, 1.7, GOLD, n=20, sides=5)
            gem((0, -24, 0), 4, 8, 3, FACET)
        seal((0, -19, 193), 18, FACET, METAL)
        for i in range(2):
            ribbon([(6, i*8, 191-i*3), (33+i*12, 5+i*10, 157), (70+i*16, 6+i*10, 141+i*7),
                    (78+i*19, 3+i*8, 114), (63+i*23, -5+i*9, 72+i*20)], 9, 3, (GOLD, JADE, FOAM))


def heartwood():
    with local((0, 0, 203), (0, -90, 0)):
        lathe([(-158, 53), (-145, 68), (-124, 69), (-115, 59), (-64, 80),
               (75, 80), (93, 93), (108, 96), (118, 86), (141, 91),
               (151, 99), (167, 99), (179, 84), (181, 53)],
              [GOLD, MOSS, BRASS, OAK, RUSSET, OAK, GOLD, BRASS, MOSS,
               BRASS, GOLD, OAK, RUSSET], 10, 0, phase=.5)
        for i in range(10):
            with local(angles=(0, 0, i*36)):
                quill([(0, -57, -119, 6, 6), (0, -81, -61, 25, 16),
                       (0, -81, 44, 21, 10), (0, -89, 97, 8, 5)],
                      (RUSSET, GOLD, OAK, BARK))
                gem((0, -89, 128), 12, 17, 7, METAL)
                # Repeated germinating seed motif cut into the striking hoop.
                tube([(-17, -84, 121), (-9, -87, 136), (0, -91, 128),
                      (9, -87, 136), (17, -84, 121)], 2.2, SAP, 5)
                gem((0, -66, -135), 5, 10, 4, SAP)
        for r in (28, 51, 68):
            ring((0, 0, 181), r, 4, COPPER, n=10)
    for s in SIGNS:
        for i in range(3):
            branch((s*(16+14*i), -45+i*10, 265), 80-i*10, s*(12+24*i), VERDANT)
            ray((s*26, -76, 212-12*i), s*(63+27*i), 85-i*10, 14, METAL, -18*s)
        tube([(s*x, y, z) for x, y, z in
              [(53, -113, 207), (73, -96, 188), (83, -92, 207), (71, -94, 224)]],
             3, SAP, 6)
    disc((0, -98, 203), 63, 18, [BRASS, GLINT, MOSS], 10)
    seal((0, -121, 205), 39, SOLAR, METAL, 1.34)


def maul():
    # The lower hand owns the pivot. Leave a second bare span above the ferrule.
    lathe([(-311, 11), (-286, 39), (-243, 42), (-213, 22), (109, 22), (125, 35),
           (146, 34), (164, 23), (367, 24), (411, 58), (439, 62)],
          [GLINT, BRASS, GOLD, MOSS, GOLD, BRASS, GLINT, OAK, RUSSET, GOLD], 12)
    braid(22, -213, 108, 8, 5, LEAF, 72)
    braid(24, 166, 370, 2, 5, GOLD, 30)
    seal((0, -42, -264), 23, SOLAR, METAL)
    with local((0, 0, 157), scale=(1.8,)*3):
        heartwood()


def buckler():
    cabinet.handle(116, 76, OAK)
    for s in SIGNS:
        with local((s*75, -100, s*13), FACE):
            lathe([(-12, 24), (-2, 27), (12, 19)], [BRASS, GOLD], 10)
    with local((0, -126, 0), scale=(1.59,)*3):
        disc(O, 103, 28, [BARK, OAK, icons.CLARET], 12, 0)
        for i in range(12):
            with local(angles=(0, i*30, 0)):
                quill([(0, -16, 42, 13, 9), (0, -18, 83, 25, 16),
                       (11, -11, 117, 18, 9), (24, 1, 142+12*(i%2), 1, 1)],
                      METAL if i%2 else (icons.RED, GOLD, icons.CLARET, BRASS))
                quill([(1, -21, 86, 2, 2), (10, -23, 106, 6, 6),
                       (22, -9, 137, 1, 1)], (MAIZE, GLINT, RUSSET, OAK))
                ray((0, -32, 18), 13, 78, 13, (RUSSET, GOLD, OAK, BARK), -22)
        ring((0, -39, 0), 81, 5, HEART, FACE)
        ring((0, -39, 0), 88, 5, GOLD, FACE)
        cabinet.studs((0, -47, 0), 86, 12, 10, METAL, 15)
        # Recess the eight inner ray roots around the boss, each on its own seat.
        for j in range(8):
            with local(angles=(0, j*45, 0)):
                ray((0, -51, 22), 0, 58 if j%2 == 0 else 41, 12, METAL, 12)
        disc((0, -55, 0), 44, 13, [BRASS, GLINT, icons.CLARET], 12)
        seal((0, -70, 0), 36, icons.GARNET, METAL, 1.24)
        ring((0, 11, 0), 76, 6, BRASS, FACE, n=24)
        for a in range(0, 360, 30):
            with local(angles=(0, a, 0)):
                gem((0, 16, 76), 6, 9, 5, GOLD)
                gem((0, -48, 57), 3, 11, 3, HEART)


def sculpt():
    for row, build in zip(CATALOG, (thistledown, amber, wake, crook, maul, buckler), strict=True):
        roll = ANGLES.get(row[2], O)
        with local(angles=roll, actor=row[0]):
            build()


# Whole vertex islands in the shipped heroes, including integral default hats,
# crests and braid hardware. Each triple is (primitive, first, exclusive stop).
# Pin the position streams so a re-export cannot silently cover the wrong panel.
PANELS = {
    "Aegiswarden": (0x3AAA5101, [(0, 896, 1096), (1, 0, 317), (2, 0, 37)],
                    [(0, 1096, 1388)]),
    "Briarhex": (0x1B59B0FC, [(0, 814, 872), (0, 960, 1042), (0, 1086, 1144),
                 (0, 1188, 1314), (0, 1358, 1776), (0, 1802, 2220), (1, 0, 172), (2, 0, 52)],
                 [(0, 1042, 1086), (0, 1314, 1358), (0, 1776, 1802), (0, 2220, 2750)]),
    "Galeblade": (0x696D4581, [(0, 1399, 1675), (1, 0, 355)],
                  [(0, 1675, 2642), (1, 355, 407), (2, 0, 52)]),
    "Golemsmith": (0x60EDF92B, [(0, 750, 904), (0, 1706, 1983), (1, 104, 596),
                   (2, 32, 266)], [(0, 1116, 1160), (0, 1449, 1493)]),
    "Hearthdruid": (0x0A1AB16F, [(0, 750, 912), (0, 1250, 1353), (0, 1691, 1826),
                    (1, 82, 214), (1, 244, 408), (2, 64, 96)],
                    [(0, 912, 1250), (0, 1353, 1691), (1, 52, 82), (1, 214, 244)]),
    "Riftweaver": (0x1E354445, [(0, 0, 529), (0, 1195, 1221), (1, 266, 434),
                   (2, 164, 190)], [(0, 1221, 1641), (1, 434, 494)]),
}


def coverage():
    return dict(bits=kit.COVERAGE, ranges=["primitive", "first_vertex", "end_exclusive"],
                heroes={f"hero_{order.lower()}.glb":
                        dict(position_crc32=f"{crc:08x}", HAIR_UPPER=list(map(list, upper)),
                             HAIR_SIDE=list(map(list, side)))
                        for order, (crc, upper, side) in PANELS.items()})


def record(row, points, count):
    name, key, code, socket, title, _ = row
    tile = json.loads(icons.META.read_text())[key]
    entry = dict(node=name, item_id=key, item_code=code, display_name=title,
                 socket="Socket_"+socket, rig_socket="Socket_"+socket.replace("Weapon", "Hand"),
                 slot=tile["slot"], rarity=tile["rarity"], atlas_cell=[tile["col"], tile["row"]],
                 suppress_hair=socket == "Head", coverage_mask=HAIR if socket == "Head" else 0,
                 triangles=count, bounds=dict(min=points.min(0).tolist(), max=points.max(0).tolist()))
    if socket == "WeaponR":
        entry["two_handed"] = code == 45
        if entry["two_handed"]:
            point = kit.rotation(*ANGLES[code]) @ V((0, 0, .275))
            entry["support_grip"] = cabinet.basis([point])[0].tolist()
    return entry


def export():
    pack = loom.Pack()
    items = {}
    original = cabinet.PALETTE
    try:
        # Keep the original three embedded maps, material indices and tangent basis.
        cabinet.PALETTE = original + SWATCHES
        assert len(set(cabinet.PALETTE)) == len(cabinet.PALETTE) <= 64
        cabinet.maps(pack)
        # Tint the emission with the swatch itself, including ruby and emerald.
        pack.doc["materials"][2]["emissiveFactor"] = [.8, .8, .8]
        for i, row in enumerate(CATALOG):
            name, key = row[:2]
            batches = BATCH.pop(name)
            prims = [cabinet.primitive(pack, m, c, False) for m, c in sorted(batches.items())]
            pack.doc["meshes"].append(dict(name=name, primitives=prims))
            pts = cabinet.basis([p for corners in batches.values() for p, *_ in corners])
            entry = items[key] = record(row, (pts*.001).astype("f"), len(pts)//3)
            pack.node(name, mesh=i, translation=[0, 0, 0], extras=entry)
            print(name, entry["triangles"], "triangles")
    finally:
        cabinet.PALETTE = original
    pack.doc.update(scene=0, scenes=[dict(name="Act I", nodes=list(range(len(items))))],
                    buffers=[dict(byteLength=len(pack.binary))])
    doc = json.dumps(pack.doc, separators=(",", ":")).encode()
    doc += b" "*(-len(doc) % 4)
    size = 28+len(doc)+len(pack.binary)
    print(PACK.name, size, "bytes")
    assert size <= LIMIT
    PACK.write_bytes(struct.pack("<4sIII4s", b"glTF", 2, size, len(doc), b"JSON")+doc+
                     struct.pack("<I4s", len(pack.binary), b"BIN\0")+pack.binary)
    meta = dict(pack=PACK.name, rig_revision=kit.REVISION, bounds_space="socket-local glTF metres",
                atlas="textures/"+icons.ATLAS.name, grid=[4, 8], origin="top_left",
                items=items, coverage=coverage())
    META.write_text(json.dumps(meta, indent=2)+"\n")


def inspect_pack():
    raw = Hero(PACK)
    doc = raw.doc
    assert PACK.stat().st_size <= LIMIT
    assert doc["scenes"][doc["scene"]]["nodes"] == list(range(6))
    assert len(doc["nodes"]) == len(doc["meshes"]) == 6
    meta = json.loads(META.read_text())
    assert meta["coverage"] == coverage() and meta["rig_revision"] == kit.REVISION
    assert meta["pack"] == PACK.name and len(meta["items"]) == 6
    tris = check_coplanar.parse_glb_triangles(PACK)
    assert len({(name, tuple(sorted(face))) for name, *face in tris}) == len(tris)
    hits = check_coplanar.scan_triangles(tris)
    assert not hits, {key: pairs[:3] for key, pairs in hits.items()}
    for i, row in enumerate(CATALOG):
        name, key = row[:2]
        node, mesh = raw.nodes[i], doc["meshes"][i]
        assert node["mesh"] == i and node["name"] == mesh["name"] == name
        assert np.array_equal(check_coplanar.node_matrix(node), np.eye(4).ravel())
        assert not node.get("children") and "skin" not in node
        faces = np.array([t[1:] for t in tris if t[0] == name])
        a, b, c = faces.transpose(1, 0, 2)
        assert np.all(np.linalg.norm(np.cross(b-a, c-a), axis=1) > 1e-12)
        assert node["extras"] == meta["items"][key] == record(row, faces.reshape(-1, 3), len(faces))
        count = 0
        for primitive in mesh["primitives"]:
            attributes = primitive["attributes"]
            p, n, t, uv = [raw.read(attributes[k]) for k in ("POSITION", "NORMAL", "TANGENT",
                                                            "TEXCOORD_0")]
            assert len(p) == len(n) == len(t) == len(uv)
            assert np.allclose(np.linalg.norm(n, axis=1), 1, atol=1e-5)
            assert np.allclose((n*t[:, :3]).sum(1), 0, atol=1e-5)
            indices = raw.read(primitive["indices"])
            assert indices.max() < len(p)
            count += len(indices)
        assert count == len(faces)*3
        print(name, len(faces), "triangles, identity root")
    print(PACK.name, PACK.stat().st_size, "bytes,", len(tris), "triangles, 0 coplanar overlaps")


def load_pack():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.ops.import_scene.gltf(filepath=str(PACK))
    pieces = [bpy.data.objects[row[0]] for row in CATALOG]
    for obj in pieces:
        assert np.allclose(obj.matrix_world, np.eye(4)) and obj.parent is None
        assert obj["rig_socket"] in kit.SOCKETS
    return pieces


def attach(rig, pieces):
    for obj in pieces:
        kit.attach_equipment(rig, obj, obj["rig_socket"], obj["coverage_mask"])
    bpy.context.view_layer.update()
    assert all(np.allclose(obj.matrix_basis, np.eye(4)) for obj in pieces)


def kit_clips(rig, pieces):
    bind = [obj.matrix_world.copy() for obj in pieces]
    actions = kit.attach_actions(rig)
    count, maximum = 0, 0
    for name, action in actions.items():
        rig.animation_data.action = action
        rig.animation_data.action_slot = action.slots[0]
        for frame in range(kit.CLIPS[name].end+1):
            bpy.context.scene.frame_set(frame)
            for obj, rest in zip(pieces, bind):
                bone = rig.pose.bones[obj.parent.parent_bone]
                expected = bone.matrix @ bone.bone.matrix_local.inverted() @ rest
                delta = (obj.matrix_world.translation-expected.translation).length
                maximum = max(maximum, delta*1000)
                count += 1
    assert maximum <= 1
    print(rig["body"], len(actions), "kit actions,", count, "samples, max", f"{maximum:.6f} mm")


def standard(pieces, verify=False):
    for body, scale in kit.BODIES.items():
        rig = kit.build_rig(body)
        assert set(kit.sockets(rig)) == set(kit.SOCKETS) and len(rig.data.bones) == 24
        attach(rig, pieces)
        for obj in pieces:
            parent, offset, angles = kit.SOCKETS[obj["rig_socket"]]
            expected = kit.rotation(*angles).to_matrix().to_4x4()
            expected.translation = kit.rest_points(body)[parent]+V(offset)*(
                .001 if parent == "Head" else .001*scale)
            assert np.allclose(obj.matrix_world, expected, atol=1e-6)
        if verify:
            kit_clips(rig, pieces)
        for obj in pieces:
            obj.parent = None
        for obj in list(rig.children)+[rig]:
            bpy.data.objects.remove(obj, do_unlink=True)
        print(body, "24 joints, 6 sockets, 6 rigid fits")


def tag_panels(src, order, model):
    crc, upper, side = PANELS[order]
    streams = [src.read(p["attributes"]["POSITION"]) for p in src.prims]
    assert zlib.crc32(b"".join(v.tobytes() for v in streams)) == crc, order
    coords = np.empty((len(model.data.vertices), 3), "f")
    model.data.vertices.foreach_get("co", coords.ravel())
    assert np.allclose(cabinet.basis(coords), np.vstack(streams), atol=1e-6)
    starts = np.cumsum([0]+[len(v) for v in streams])
    panels = {}
    for key, ranges in (("HAIR_UPPER", upper), ("HAIR_SIDE", side)):
        indices = []
        for i, a, b in ranges:
            assert 0 <= a < b <= len(streams[i])
            indices.extend(range(starts[i]+a, starts[i]+b))
        assert indices and len(indices) == len(set(indices))
        panels[key] = indices
    kit.tag_coverage(model, panels)
    return panels


def check_masks(model, pieces, panels):
    # Compare the evaluated vertices, including positions, to the complement
    # of each mask. Restore the complete imported mesh before testing motion.
    original = np.array([tuple(v.co) for v in model.data.vertices])
    for mask in [1, 2, *(obj["coverage_mask"] for obj in pieces[:2]), 0]:
        kit.set_coverage(model, mask)
        bpy.context.view_layer.update()
        mesh = model.evaluated_get(bpy.context.evaluated_depsgraph_get()).data
        keep = np.ones(len(original), dtype=bool)
        for key, ids in panels.items():
            if mask & kit.COVERAGE[key]:
                keep[ids] = False
        points = np.empty((len(mesh.vertices), 3), "f")
        mesh.vertices.foreach_get("co", points.ravel())
        assert len(points) == keep.sum() and np.allclose(points, original[keep], atol=1e-6)
    assert all(obj["suppress_hair"] and obj["coverage_mask"] == HAIR for obj in pieces[:2])
    return sum(map(len, panels.values()))


def import_order(order):
    src = Hero(OUT / f"hero_{order.lower()}.glb")
    before = set(bpy.data.objects)
    bpy.ops.import_scene.gltf(filepath=str(src.path))
    imported = set(bpy.data.objects)-before
    model, = [o for o in imported if o.name.startswith("SunCourier")]
    rig = model.parent
    rig.data.pose_position = "REST"
    rig["rig_revision"] = kit.REVISION
    assert len(rig.data.bones) == 24 and set(rig.data.bones.keys()) == set(kit.JOINTS)
    for o in imported:
        if o.name.startswith("Socket_"):
            o["socket_id"] = o.name.split(".")[0]
            assert o.parent == rig and o.parent_type == "BONE"
            assert o.parent_bone == kit.SOCKETS[o["socket_id"]][0]
        if o.type == "MESH" and o != model:
            o.hide_render = True
    assert set(kit.sockets(rig)) == {"Socket_"+row[3].replace("Weapon", "Hand") for row in CATALOG}
    bpy.context.view_layer.update()
    return src, rig, model


TO_BLENDER = np.array([[1, 0, 0, 0], [0, 0, -1, 0], [0, 1, 0, 0], [0, 0, 0, 1]])


def bind_matrices(src, pieces):
    world = {}
    for i, node in enumerate(src.nodes):
        matrix = np.array(check_coplanar.node_matrix(node)).reshape(4, 4).T
        world[i] = world[src.parents[i]] @ matrix if i in src.parents else matrix
    skin, = src.doc["skins"]
    inverse = src.read(skin["inverseBindMatrices"]).reshape(24, 4, 4).transpose(0, 2, 1)
    assert np.allclose([world[i] for i in skin["joints"]], np.linalg.inv(inverse), atol=1e-6)
    ids = {node["name"]: i for i, node in enumerate(src.nodes)}
    anchors = [ids[obj["rig_socket"]] for obj in pieces]
    parents = [skin["joints"].index(src.parents[i]) for i in anchors]
    return np.array([world[i] for i in anchors]), parents


def measure(pieces, gltf):
    expected = TO_BLENDER @ gltf @ TO_BLENDER.T
    actual = np.array([np.array(obj.matrix_world) for obj in pieces])
    assert np.allclose(actual[:, :3, :3], expected[:, :3, :3], atol=1e-5)
    assert np.allclose(np.linalg.det(actual), 1, atol=1e-5)
    error = np.linalg.norm(actual[:, :3, 3]-expected[:, :3, 3], axis=1).max()*1000
    assert error <= 1, error
    return error


def check_animation(src, rig, pieces):
    rest, parents = bind_matrices(src, pieces)
    error = measure(pieces, rest)
    rig.data.pose_position = "POSE"
    data = rig.animation_data
    scene = bpy.context.scene
    frames = 0
    for clip in src.doc["animations"]:
        strip = data.nla_tracks[clip["name"]].strips[0]
        data.action, data.action_slot = strip.action, strip.action_slot
        times = src.read(clip["samplers"][0]["input"]).ravel()
        for frame, time in enumerate(times):
            tick = float(time)*scene.render.fps/scene.render.fps_base
            scene.frame_set(int(tick), subframe=tick % 1)
            palette, _ = src.palette(clip, frame)
            error = max(error, measure(pieces, palette[parents] @ rest))
            frames += 1
    rig.data.pose_position = "REST"
    bpy.context.view_layer.update()
    return frames, error


def surface(mesh, transform):
    points = [transform @ v.co for v in mesh.vertices]
    faces = [p.vertices[:] for p in mesh.polygons]
    tree = BVHTree.FromPolygons(points, faces, all_triangles=True)
    return tree, np.array(points)[faces]


def check_contact(model, pieces):
    """Test actual bind contacts in socket space, including the masked head."""
    for obj in pieces:
        kit.set_coverage(model, obj["coverage_mask"])
        view = model.evaluated_get(bpy.context.evaluated_depsgraph_get())
        body, faces = surface(view.data, obj.matrix_world.inverted() @ view.matrix_world)
        gear, _ = surface(obj.data, Matrix.Identity(4))
        hits = body.overlap(gear)
        assert hits, (model.name, obj.name, "floating")
        # Limit the body triangles touching equipment to the crown, shoulder
        # yoke or grip. The trailing hem and the weapon ends should stay free.
        centers = faces[[i for i, _ in hits]].mean(1)
        if obj["rig_socket"] == "Socket_Back":
            assert centers[:, 2].min() > -.18
        elif obj["rig_socket"] == "Socket_Head":
            assert centers[:, 2].min() > -.08
        else:
            assert np.linalg.norm(centers, axis=1).max() < .11
    kit.set_coverage(model, 0)


def fitting(pieces, animate):
    cast = []
    for order in PANELS:
        src, rig, model = import_order(order)
        attach(rig, pieces)
        count = check_masks(model, pieces, tag_panels(src, order, model))
        check_contact(model, pieces)
        if animate:
            frames, error = check_animation(src, rig, pieces)
        else:
            frames, error = 0, measure(pieces, bind_matrices(src, pieces)[0])
        print(order, "6 socket and contact checks,", count, "masked vertices,", frames, "frames, max",
              f"{error:.6f} mm", flush=True)
        cast.append((rig, model))
    return cast


def orient(rig, key, delta):
    bone = rig.pose.bones[key]
    matrix = delta.to_matrix().to_4x4() @ bone.bone.matrix_local
    matrix.translation = bone.head
    bone.matrix = matrix
    bpy.context.view_layer.update()


def reach(rig, side, goal, rotation):
    """Pose a two-link arm in the sitting. The equipment stays parented at identity."""
    upper, fore, hand = [name+side for name in ("UpperArm", "Forearm", "Hand")]
    a, b, c = [rig.data.bones[name].head_local.copy() for name in (upper, fore, hand)]
    socket = kit.sockets(rig)["Socket_Hand"+side]
    wrist = goal-rotation @ (socket.matrix_world.translation-c)
    axis = (wrist-a).normalized()
    length, u, v = (wrist-a).length, (b-a).length, (c-b).length
    assert abs(u-v) < length < u+v, (side, length, u+v)
    along = (u*u-v*v+length*length)/(2*length)
    pole = V((1 if side == "L" else -1, .2, -1))
    elbow = a+along*axis+(pole-pole.project(axis)).normalized()*(u*u-along*along)**.5
    orient(rig, upper, (b-a).rotation_difference(elbow-a))
    orient(rig, fore, (c-b).rotation_difference(wrist-elbow))
    orient(rig, hand, rotation)
    assert (socket.matrix_world.translation-goal).length < .001


def pose(rig, obj, code):
    if code not in (37, 45, 48):
        return
    rig.animation_data_clear()
    for bone in rig.pose.bones:
        bone.matrix_basis = Matrix.Identity(4)
    rig.data.pose_position = "POSE"
    bpy.context.view_layer.update()
    current = obj.matrix_world.to_quaternion().inverted()
    if code == 45:
        aim = kit.rotation(10, 62, -5) @ kit.rotation(*ANGLES[code]).inverted()
        reach(rig, "R", V((-.147, -.324, .742)), aim @ current)
        x, y, z = obj["support_grip"]
        target = obj.matrix_world @ V((x, -z, y))
        reach(rig, "L", target, kit.rotation(-42, -22, 5))
        error = (kit.sockets(rig)["Socket_HandL"].matrix_world.translation-target).length
        print(f"Maul support hand {1000*error:.6f} mm")
    elif code == 37:
        aim = kit.rotation(1, -26, -6) @ kit.rotation(6, 0, 9)
        aim = aim @ kit.rotation(*ANGLES[code]).inverted()
        reach(rig, "R", V((-.348, -.263, .846)), aim @ current)
        orient(rig, "Head", kit.rotation(3, -3, -5))
    else:
        reach(rig, "L", V((.19, -.372, .995)), kit.rotation(-6, 8, 12) @ current)
        orient(rig, "Head", kit.rotation(2, 1, 9))


def studio(draft):
    scene = bpy.context.scene
    scene.world = bpy.data.worlds.new("Winter sea")
    scene.world.color = (.34, .43, .6)
    scene.render.engine = "CYCLES"
    scene.cycles.samples = 4 if draft else 16
    scene.cycles.max_bounces = 5
    scene.cycles.diffuse_bounces = 2
    scene.cycles.use_denoising = True
    if sys.platform == "darwin":
        prefs = bpy.context.preferences.addons["cycles"].preferences
        devices = prefs.get_devices_for_type("METAL")
        if any(d.type == "METAL" for d in devices):
            prefs.compute_device_type = "METAL"
            for d in devices:
                d.use = d.type == "METAL"
            scene.cycles.device = "GPU"
    scene.render.film_transparent = True
    scene.render.resolution_percentage = 100
    scene.render.image_settings.file_format = "PNG"
    scene.render.image_settings.color_mode = "RGBA"
    scene.render.image_settings.color_depth = "8"
    scene.view_settings.view_transform = "AgX"
    scene.view_settings.look = "AgX - Very High Contrast"
    scene.view_settings.exposure = -.85
    scene.camera = link(bpy.data.cameras.new("Portrait"))
    scene.camera.data.type = "ORTHO"
    scene.camera.data.sensor_fit = "HORIZONTAL"
    for name in ("Aether", "Lantern"):
        shader = bpy.data.materials[name].node_tree.nodes["Principled BSDF"]
        shader.inputs["Emission Strength"].default_value = 1.55
    for pos, power, tint, extent in [
            ((-6, -8, 9), 3100, (1, .80, .61), 5.5), ((6, -6, 4), 1600, (.58, .81, 1), 5),
            ((-4, 4, 5), 3150, (.39, .9, 1), 4), ((5, 4, 7), 3700, (1, .66, .32), 4.4),
            ((1, -5, -5), 380, (1, .71, .56), 5)]:
        lamp = link(bpy.data.lights.new("Softbox", "AREA"))
        lamp.location = V(pos)+V((0, 0, 1))
        lamp.rotation_euler = V(pos).to_track_quat("Z", "Y").to_euler()
        lamp.data.energy, lamp.data.color, lamp.data.size = power, tint, extent
    return scene


# Orthographic width, camera azimuth and elevation, focus point in rig space.
SHOTS = (
    (.63, -15, 7, (-.067, -.11, 1.265)),
    (.555, 0, 7, (0, 0, 1.462)),
    (1.37, 161, 28, (.04, .25, .995)),
    (1.89, 11, 7, (-.251, -.1, .812)),
    (1.44, -23, 6, (.144, -.21, .868)),
    (1.1, 16, 7, (.08, -.16, 1.125)),
)
W, H, BAND, GAP, TOP = 704, 684, 112, 28, 146
WIDTH, HEIGHT = W*3+4*GAP, TOP+2*(H+BAND+GAP)
CREAM_INK, GILT = (255, 235, 198), (227, 173, 90)


def photograph(scene, i, cast, pieces, k):
    for _, model in cast:
        model.hide_render = True
    for obj in pieces:
        obj.hide_render = True
    _, _, code, _, _, order = CATALOG[i]
    rig, model = cast[list(PANELS).index(order)]
    obj = pieces[i]
    kit.set_coverage(model, obj["coverage_mask"])
    attach(rig, [obj])
    pose(rig, obj, code)
    model.hide_render = obj.hide_render = False
    width, yaw, pitch, focus = SHOTS[i]
    scene.view_settings.exposure = -1.32 if code == 41 else -.9
    camera = scene.camera
    rotation = kit.rotation(90-pitch, 0, yaw)
    camera.rotation_euler = rotation.to_euler()
    camera.location = V(focus)+rotation @ V((0, 0, 9))
    return cabinet.exposure(scene, PLATE, W*k, H*k, width)


def background(i, k):
    y, x = np.ogrid[:H*k, :W*k]
    x, y = x.astype("f")/k-W/2, y.astype("f")/k-H*.43
    r = np.hypot(x, y)
    angle = np.arctan2(y, x)
    colors = [(48, 84, 63), (83, 61, 43), (18, 83, 101),
              (20, 67, 103), (49, 80, 65), (96, 42, 44)]
    field = np.zeros((H*k, W*k, 3), "f")
    field[:] = [5, 16, 25]
    field += np.exp(-(r/300)**2)[:, :, None]*colors[i]
    for radius in (251, 261):
        field[np.abs(r-radius) < .54] += [36, 29, 17]
    field[(abs(np.sin(36*angle))*r < 30) & (abs(r-256) < 8)] += [68, 51, 24]
    field[(abs(np.sin(6*angle))*r < 8) & (abs(r-256) < 15)] += [119, 89, 46]
    field[:k] = (146, 104, 57)
    return field


def caption(card, i, k, atlas):
    _, key, code, _, title, order = CATALOG[i]
    tile = json.loads(icons.META.read_text())[key]
    slot = {21: "HEAD", 42: "HEAD", 41: "CLOAK", 37: "MAIN HAND",
            45: "TWO-HANDED", 48: "OFFHAND"}[code]
    y, x = tile["row"]*256, tile["col"]*256
    thumb = atlas[y:y+256, x:x+256, :3]
    if k == 1:
        thumb = thumb.reshape(128, 2, 128, 2, 3).mean(axis=(1, 3))
    card[H*k:] = (9, 25, 34)
    loom.rule(card, k, 0, W, H, (157, 111, 58))
    card[(H-30)*k:(H+98)*k, 18*k:146*k] = thumb
    loom.inscription(card, k, 417, H+38, title, 35, CREAM_INK)
    grade = tile["rarity"]
    dye = list(bytes.fromhex(icons.DYES[icons.GRADES.index(grade)]))
    loom.inscription(card, k, 417, H+80, f"{order}  /  {grade}  /  {slot}".upper(), 15, dye, False, 2)


def header(page, k):
    mid = WIDTH//2
    loom.inscription(page, k, mid, 56, "SOLVANE", 52, CREAM_INK, True, 13)
    loom.inscription(page, k, mid, 108, "ACT I   /   SIGNATURE EQUIPMENT", 18, GILT, False, 4)
    for s in SIGNS:
        left, right = sorted((mid+260*s, mid+(mid-55)*s))
        loom.rule(page, k, left, right, 56, (175, 123, 56))
        loom.star(page, k, mid+237*s, 56, 9, 18, GILT)
        loom.star(page, k, mid+(mid-39)*s, 56, 5, 9, GILT)


def showcase(cast, pieces, draft):
    scene = studio(draft)
    k = 1 if draft else 2
    atlas = icons.read_png(icons.ATLAS)
    page = np.empty((HEIGHT*k, WIDTH*k, 3), "f")
    page[:] = [4, 13, 21]
    header(page, k)
    for i, row in enumerate(CATALOG):
        print("Cycles", row[4], "on", row[5], flush=True)
        shot = photograph(scene, i, cast, pieces, k)
        x, y = (GAP+i%3*(W+GAP))*k, (TOP+i//3*(H+BAND+GAP))*k
        card = page[y:y+(H+BAND)*k, x:x+W*k]
        card[:H*k] = shot[:, :, :3]*255+background(i, k)*(1-shot[:, :, 3:])
        caption(card, i, k, atlas)
    pixels = page.reshape(HEIGHT, k, WIDTH, k, 3).mean(axis=(1, 3))
    proof = np.full((HEIGHT, WIDTH, 4), 255, "u1")
    proof[:, :, :3] = np.rint(pixels.clip(0, 255)).astype("u1")
    PLATE.write_bytes(cabinet.png(proof))


def hygiene(paths):
    for path in paths:
        raw = path.read_bytes()
        assert all(chr(n).encode() not in raw for n in (8211, 8212)), path
        if path == PLATE:
            assert struct.unpack_from(">IIBB", raw, 16) == (WIDTH, HEIGHT, 8, 6)
    tree = ast.parse(Path(__file__).read_text())
    lengths = [f.end_lineno-f.lineno+1 for f in ast.walk(tree)
               if isinstance(f, (ast.FunctionDef, ast.AsyncFunctionDef))]
    assert max(lengths) <= 85
    print(len(lengths), "functions, longest", max(lengths), "lines,",
          len(paths), "files with 0 forbidden dashes")


def main():
    args = sys.argv[sys.argv.index("--")+1:] if "--" in sys.argv else []
    verify = "--verify" in args
    if not verify and "--render" not in args:
        sculpt()
        export()
    inspect_pack()
    pieces = load_pack()
    standard(pieces, verify)
    cast = fitting(pieces, verify or "--draft" not in args)
    if verify:
        smith = cast[list(PANELS).index("Golemsmith")][0]
        attach(smith, [pieces[4]])
        pose(smith, pieces[4], 45)
    paths = [Path(__file__), PACK, META]
    if "--mesh" not in args:
        if not verify:
            showcase(cast, pieces, "--draft" in args)
        paths.append(PLATE)
    hygiene(paths)


if __name__ == "__main__":
    main()
