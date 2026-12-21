"""Solvane | The second cabinet. Run from the project root with Blender 5.3.1.

Blender -b --factory-startup --python-exit-code 1 -P tools/blender/build_adr27_item_icons.py
Append -- --verify to inspect the delivered PNGs and registry without rendering.
The two 4 x 4 sittings use the lighting, gilding and lens of the original icons.
"""
import ast
import json
import re
import struct
import sys
from math import cos, pi, radians, sin, tau
from pathlib import Path

import bpy
import numpy as np
import OpenImageIO as oiio
from mathutils import Matrix, Vector as V

sys.dont_write_bytecode = True
HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
sys.path.insert(0, str(HERE))

import build_wearable_sets_pack as cabinet
from build_dawnbreak_cast import (
    BATCH, O, SIGNS, SURFACES, body, feather, gem, grid, inscription, kit, lathe,
    link, local, orb, ring, star, tube,
)
from build_wearable_sets_pack import (
    AQUA, BRASS, CHALK, CLARET, CLAY, COPPER, CORAL, CREAM, FACE,
    FACET, FLAME, FROST, GLINT, GOLD, HONEY, ICE, INDIGO, INK, IRON, JADE, LIGHT,
    METAL, MINT, NAVY, PEARL, PINE, RED, RUBY, SAND, SEA, SILVER, SOLAR, STEEL,
    TEAL, braid, disc, drape, quill, ray, ribbon, seal, studs,
)

REGISTRY = ROOT / "crates/server-db/src/registry.rs"
META = cabinet.OUT / "item_icons_adr27_meta.json"
ATLAS = cabinet.ICONS.with_name("item_icons_adr27_atlas.png")
PREVIEW = ATLAS.with_name("adr27_icons_preview.png")
COLS, ROWS, CELL = 4, 8, 256
SLOTS = "head cloak main_hand offhand amulet breastplate belt boots ring1 ring2 charm".split()
GRADES = "common uncommon rare mythic legendary epic relic".split()
DYES = ("d8d5c8", "3ad29f", "4ea8ff", "f59e0b", "fbbf24", "f43f5e", "c084fc")

MOSS, LEAF, BUD, LIME = "144333", "399443", "93cd47", "e0fa83"
BARK, OAK, RUSSET, MAIZE = "512133", "8e4220", "db7735", "ffd35a"
PLUM, IRIS, LILAC, VIOLET = "31165f", "7047d2", "c68cff", "j9b26ff"
REEF, WAVE, FOAM = "064481", "109ede", "92fff0"
VERDANT = (BUD, LIME, LEAF, MOSS)
TIDE = (FOAM, PEARL, WAVE, REEF)
PETAL = (CHALK, GLINT, MAIZE, RUSSET)
AMETHYST = ("affd6ff", "aaf47ff", "j6021d0", "jdc61ff")
GARNET = ("affb99a", "aff174d", "j8d022c", "jff1743")


def registry():
    source = REGISTRY.read_text()
    entries = re.findall(
        r'entry!\(\s*(\d+),\s*"(\w+)",\s*"([^"]+)",\s*(\d+),\s*'
        r'(?:true|false),\s*\d+,\s*(\d+),', source)
    items = {key: (name, SLOTS[int(slot)], GRADES[int(grade)])
             for _, key, name, slot, grade in entries}
    original = json.loads(cabinet.META.read_text())["items"]
    assert len(items) == len(entries) == 44
    assert len(items.keys() & original.keys()) == 12
    return {key: v for key, v in items.items() if key not in original}


def metadata(items):
    assert set(items) == POSES.keys() and len(items) == COLS * ROWS
    return {key: dict(atlas=ATLAS.name, col=i % COLS, row=i // COLS, cols=COLS, rows=ROWS,
                      rarity=items[key][2], slot=items[key][1])
            for i, key in enumerate(POSES)}


def bloom(p, radius, petals, enamel, heart):
    with local(p):
        for i in range(petals):
            with local(angles=(0, 360*i/petals, 0), scale=(radius,)*3):
                quill([(0, 0, .08, .08, .08), (0, -.09, .53, .32, .19),
                       (0, -.04, .83, .23, .13), (0, .08, 1, .05, .02)], enamel)
        disc((0, -radius*.18, 0), radius*.45, radius*.18, [COPPER, GOLD, GLINT], 10)
        gem((0, -radius*.38, 0), radius*.31, radius*.32, radius*.22, heart)


def oval(p, radii, width, color, angles=O, n=24):
    with local(p, angles):
        a, b = radii
        tube([(a*cos(t), 0, b*sin(t)) for t in np.arange(n)*tau/n],
             width, color, 7, loop=True)


def branch(p, length, angle, foliage, bend=5):
    with local(p, (0, angle, 0)):
        ray(O, 0, length, .22*length, foliage, bend, length*.115)
        tube([(0, -3, 0), (0, -length*.116, length*.35),
              (bend*.32, -length*.082, length*.7), (bend, 1, length*.98)],
             [1, length*.032, length*.024, .35], GLINT, 5)


def helm_thistledown():
    # The turned-up brim is pinched at the stem and curls away from the face.
    def brim(k, a):
        return 1, (12*sin(a+.45)+6*sin(3*a))*min(1, k*.4+.5)
    lathe([(-6, 40), (-11, 94), (-3, 101), (3, 102), (9, 94), (20, 67)],
          [MOSS, OAK, GLINT, BUD, LEAF], 32, .54, brim)
    lathe([(6, 73), (22, 75), (42, 68), (70, 56, 55, 6, 2), (89, 39, 39, 18, 3),
           (99, 22, 21, 33, 6), (98, 8, 9, 51, 10), (89, 2, 2, 64, 13)],
          [MOSS, LEAF, LEAF, BUD, BUD, LIME, LEAF], 16, .69,
          lambda k, a: (1+.036*cos(a*8), 0))
    lathe([(15, 76), (19, 77), (36, 73), (40, 71)], [GOLD, RUSSET, MAIZE], 24, .58,
          lambda k, a: (1, 7*sin(a)))
    for i in range(3):
        branch((-31-i*6, -61, 31), 83-14*i, -17-21*i, (CHALK, PEARL, CREAM, SAND), -14)
    bloom((-34, -71, 33), 31, 7, PETAL, SOLAR)
    for a in range(12, 125, 22):
        with local(angles=(0, 0, a)):
            gem((0, -76, 26+7*sin(radians(a))), 4, 8, 3, METAL)


# Footwear. The sole tapers beneath the arch, the tongue continues into the shin.
def last(hide, toe, rim, binding):
    lathe([(0, 31, 33, 0, 11), (6, 34, 36, 0, 11), (22, 35, 38, 0, 10)],
          [rim, BARK], 12, .78)

    def instep(k, a):
        arch = max(0, 1-abs(cos(a)-.13)*2)
        return 1+.115*cos(a), (arch*10 + 7*cos(a)**6) * (1 if k < 5 else .3)

    lathe([(1, 37, 79, 0, -35), (7, 42, 85, 0, -35), (16, 43, 86, 0, -35),
           (20, 42, 85, 0, -35), (33, 41, 82, 0, -34), (45, 39, 73, 0, -28),
           (58, 34, 51, 0, -13), (79, 32, 36), (97, 30, 34)],
          [BARK, rim, binding, hide, hide, hide, hide, hide], 20, .64, instep)
    lathe([(17, 40, 31, 0, -89), (23, 45, 36, 0, -89), (35, 43, 36, 0, -88),
           (48, 34, 28, 0, -85), (52, 18, 18, 0, -79)],
          [rim, toe, toe, binding], 14, .6)
    for side in SIGNS:
        tube([(side*36, -65, 33), (side*30, -73, 48), (0, -76, 55)],
             [3, 4, 3], binding, 6)
    lathe([(60, 33, 41), (64, 38, 43), (75, 38, 41), (79, 35, 39)],
          [rim, binding, rim], 14, .68)


def shaft(height, hide, lip, rim, flare=1):
    r = 51*flare
    lathe([(63, 33, 39), (81, 35, 38), (height*.62, 40, 43), (height*.81, 44, 48),
           (height-19, 43, 47), (height-25, r+4, r+6), (height-18, r+5, r+7),
           (height+1, r, r+2), (height+6, r-2, r), (height+5, r-10, r-8),
           (height-33, r-16, r-15)],
          [hide, hide, hide, hide, BARK, rim, lip, rim, lip, INK], 16, .72,
          lambda k, a: (1, (8*cos(a)+6*sin(a)) if k >= 4 else 0))


def pair(style, height, turn=-49):
    for side in SIGNS:
        with local((side*57, -side*33, -side*14), (0, 0, turn+side*7)):
            style(height)


def hopstep(h):
    last(OAK, RUSSET, BARK, MAIZE)
    shaft(h, OAK, BUD, GOLD, 1.07)
    for i in range(3):
        branch((42, 2+i*10, h-16), 65-10*i, 38+i*21, VERDANT, 11)
    for s in SIGNS:
        for i in range(2):
            tube([(s*18, -36-i*5, 85+i*19), (-s*18, -42-i*4, 105+i*19)],
                 3.5, CREAM, 6)
    bloom((47, -29, h-12), 23, 6, PETAL, SOLAR)


def dawn(h):
    last(CLARET, GOLD, BRASS, RED)
    shaft(h, RED, CLARET, GOLD)
    with local((44, -15, h-37), (0, 0, 58)):
        for j in range(3):
            ray((0, -5, 0), 26+j*29, 86-10*j, 16, PETAL, -25)
        seal((0, -15, -3), 18, SOLAR, METAL)
    greave(h, (RED, GLINT, CORAL, CLARET), SOLAR, GOLD)


def greave(h, plates, stone, metal):
    for i in range(3):
        z = 66+(h-62)*i/3
        y = -37-6*i
        w = 32+4*i
        quill([(0, y-12, z-9, 4, 5), (0, y, z+15, w, 21),
               (0, y+1, z+(h-62)/3+9, w+3, 14)], plates)
        tube([(-w, y, z+15), (0, y-19, z-9), (w, y, z+15)], 3.5, metal, 5)
        gem((0, y-21, z+20), 5, 11, 5, metal)
    seal((0, -68, h-5), 21, stone, metal, 1.55)
    for z, y, w in [(45, -92, 29), (56, -67, 28)]:
        quill([(0, y-23, z-7, 5, 4), (0, y-4, z+3, w, 12),
               (0, y+18, z+6, w+1, 5)], plates)
    with local((38, -7, 76), (0, 0, 82)):
        disc(O, 16, 6, metal, 10)
        gem((0, -7, 0), 9, 12, 5, stone)


def mender(h):
    last(PLUM, SILVER, STEEL, TEAL)
    shaft(h, INDIGO, PEARL, SILVER, 1.13)
    for i in range(3):
        lathe([(84+i*20, 41+i*2, 45+i*2), (98+i*20, 43+i*2, 47+i*2)],
              MINT if i == 1 else TEAL, 14, .52, lambda k, a: (1, 8*sin(a)))
    with local((43, -30, h-8), (0, 0, 53)):
        disc(O, 26, 10, [STEEL, SILVER, PINE], 8)
        for a in (0, 90):
            gem((0, -11, 0), 7, 21, 6, AQUA, (0, a, 0))
        ribbon([(12, 2, -15), (22, 4, -59), (34, 12, -84)], 9, 4, FROST)
    for i in range(2):
        ray((40, -17+i*14, h-9), 39+i*34, 52, 13, FROST, -21)


def vanguard(h):
    last(BARK, STEEL, IRON, BRASS)
    shaft(h, IRON, GOLD, BRASS)
    greave(h, (STEEL, GLINT, SILVER, IRON), SOLAR, GOLD)
    for a in (0, 1, 2):
        z = h-55-39*a
        with local((40-a*3, 1, z), (0, 0, 74)):
            quill([(0, -2, -35, 4, 4), (0, -9, -6, 36, 11),
                   (0, -5, 25, 39, 9), (0, 0, 42, 6, 4)], (SILVER, GOLD, STEEL, BRASS))
            gem((0, -20, 6), 7, 10, 5, METAL)
    for j in (0, 1):
        ray((39, -21, h-38), 27+32*j, 66-15*j, 14, METAL)


def salt_skip(h):
    last(REEF, WAVE, SILVER, FOAM)
    shaft(h, TEAL, FOAM, SILVER, 1.14)
    with local((44, -15, h-27), (0, 0, 62)):
        for j in range(4):
            ray(O, 12+30*j, 95-j*11, 17, TIDE, 28, 11)
        seal((0, -9, -1), 23, FACET, FROST)
    for i in range(2):
        lathe([(84+i*26, 43, 45), (93+i*26, 43, 46)], FOAM, 16, .55,
              lambda k, a: (1, 12*sin(2*a)))


# Belts. The keepers and rivets follow the tangent of the oval leather strap.
def belt(hide, panel, metal, lining, h=32):
    profile = [(-h, 116, 88), (-h-2, 128, 99), (-h+5, 131, 102),
               (-h+10, 130, 101), (h-10, 130, 101), (h-5, 131, 102),
               (h+2, 128, 99), (h, 116, 88), (h-5, 113, 85), (-h+5, 113, 85)]
    lathe(profile, [hide, metal, panel, hide, panel, metal, lining, hide, lining, hide],
          40, .78, circuit=True)
    for s in SIGNS:
        for i in range(3):
            a = s*radians(29+i*18)
            with local((130*sin(a), -102*cos(a), 0), (0, 0, s*(25+i*18))):
                if i != 1:
                    lathe([(-h-5, 7, 9), (-h, 10, 13), (h, 10, 13), (h+5, 7, 9)],
                          [metal, panel, metal], 8, .83)
                    gem((0, -13, 0), 6, 11, 4, metal)
                else:
                    for z in (-h*.54, h*.54):
                        orb((0, -2, z), (5, 4, 5), metal, 8)
                    oval(O, (6, 6), 2, metal, n=10)
                    disc((0, -1, 0), 4, 3, INK, 10)


def buckle(w, h, metal, shade, skew=0):
    outline = [(-w+9, -h), (w-9, -h), (w, -h+9), (w, h-9),
               (w-9, h), (-w+9, h), (-w, h-9), (-w, -h+9)]
    with local((0, -110, 0), (0, skew, 0)):
        rows = [[(x*s, y, z*s) for x, z in outline]
                for s, y in ((1, 7), (1.03, -3), (.97, -9), (.8, -9), (.73, -4), (.73, 7))]
        grid(rows, [shade, metal, metal, shade, shade, shade], 0, circuit=True)
        tube([(-w, -10, 0), (-w+12, -14, 0), (8, -12, 0), (w*.5, -12, 0)],
             [7, 9, 6, 1], metal, 7)
        for s in SIGNS:
            for t in SIGNS:
                gem((s*(w-8), -11, t*(h-8)), 4, 5, 4, GLINT)


def belt_pollen():
    belt(LEAF, BUD, GOLD, MOSS, 26)
    buckle(48, 34, GOLD, BRASS)
    for i in (0, 1):
        ribbon([(43, -106, 5), (53+i*20, -108, -40),
                (54+i*39, -112, -77+16*i), (38+i*54, -108, -95+16*i)],
               13, 5, (GOLD, MAIZE if i else BUD, CREAM))
    for a in (27, 74, 143):
        branch((42, -117, -4), 52, a, VERDANT)
    bloom((32, -132, 0), 37, 8, PETAL, SOLAR)


def belt_crypt():
    belt(INDIGO, STEEL, SILVER, INK, 35)
    buckle(45, 45, SILVER, STEEL, 45)
    with local((0, -127, 0)):
        disc(O, 37, 9, [STEEL, SILVER, PINE], 8)
        oval((0, -12, 2), (21, 21), 4, SEA)
        gem((0, -14, 3), 12, 19, 9, FACET)
        for s in SIGNS:
            ray((24*s, -6, -7), 120*s, 41, 12, FROST, -s*17)
    for i in range(7):
        a = i*pi/6
        oval((-74-54*i/6, -89+63*i/6, -21-27*sin(a)), (8, 11),
             2.8, SILVER, (0, -60*cos(a), 30*(-1)**i), 12)
    seal((-102, -65, -67), 11, FACET, FROST)


def belt_vanguard():
    belt(BARK, OAK, BRASS, RUSSET, 40)
    buckle(53, 46, GOLD, COPPER)
    for s in SIGNS:
        for j in range(2):
            ray((s*34, -112, 6-21*j), s*(62+j*13), 53-11*j, 13, METAL, -16*s)
    disc((9, -127, 0), 33, 12, [COPPER, GOLD, IRON], 8)
    seal((9, -143, 0), 21, SOLAR, METAL, 1.24)
    with local((99, -76, -24), (0, 0, 42)):
        lathe([(-41, 21, 11), (-33, 29, 17), (22, 27, 16), (37, 22, 10)],
              [BRASS, OAK, BARK], 8)
        quill([(0, -18, -17, 7, 3), (0, -19, 6, 30, 7), (0, -7, 40, 27, 6)],
              (RUSSET, GLINT, OAK, BARK))
        disc((0, -27, -4), 7, 4, GOLD, 8)


def belt_sun_graft():
    belt(MOSS, RUSSET, GOLD, OAK)
    for s in SIGNS:
        for j in range(3):
            with local((s*(43+23*j), -101+j*12, 0), (0, 0, s*(22+14*j))):
                branch(O, 54, 51*s, VERDANT, -13*s)
                branch(O, 42, 127*s, (MAIZE, GLINT, RUSSET, OAK))
    buckle(46, 37, GOLD, OAK)
    for i in range(12):
        ray((0, -126, 0), i*30, 47+i%2*13, 12, METAL, 14)
    disc((0, -137, 0), 35, 10, [BRASS, GLINT, MOSS])
    seal((0, -151, 0), 23, SOLAR, METAL)
    oval((0, -138, -53), (6, 11), 3, GOLD)
    seal((0, -138, -69), 10, SOLAR, METAL)


# Rings stand on edge. The shanks thicken under each individual setting.
def shank(base, shoulder, trim, width, twist=0):
    rows = []
    for a in np.arange(48)*tau/48:
        crown = ((1+cos(a))*.5)**4
        w = width*(.74+.68*crown)
        r = 83+10*crown+twist*sin(3*a)
        rows.append([(u*sin(a), v*w, u*cos(a)) for u, v in
                     ((63, -.8), (67, -1), (r-4, -1), (r, -.78), (r, .78),
                      (r-4, 1), (67, 1), (63, .8))])
    colors = [trim, base, trim, shoulder, trim, base, trim, base]
    grid(rows, lambda k, i: colors[i], .67, circuit=True)
    for s in SIGNS:
        for i in range(3):
            a = radians(33+i*19)
            with local((s*76*sin(a), -width*(.74+.68*((1+cos(a))*.5)**4), 76*cos(a)),
                       (0, s*(33+i*19), 0)):
                gem(O, 7-i, 9-i, 5, trim if i != 1 else shoulder)


def signet(metal, base, stone, w, n, tilt=-53):
    with local((0, 0, 93), (tilt, 0, 0)):
        disc(O, w, 17, [base, metal, base], n, 0)
        ring((0, -16, 0), w*.79, w*.09, metal, FACE, n)
        gem((0, -18, 0), w*.71, w*.77, w*.49, stone)
        for s in SIGNS:
            for t in SIGNS:
                orb((s*w*.49, -19, t*w*.49), (5, 6, 5), metal, 8)


def ring_first_chime():
    shank(GOLD, BRASS, GLINT, 18)
    with local((0, 0, 93), (-53, 0, 0)):
        for s in SIGNS:
            branch((s*9, 1, -8), 63, 86*s, VERDANT, 18*s)
        bloom(O, 51, 6, PETAL, SOLAR)
    oval((43, -26, 60), (11, 17), 4, GOLD)
    with local((43, -34, 33), (0, 16, 0)):
        lathe([(-9, 19), (-5, 20), (1, 16), (17, 13), (21, 6)],
              [GOLD, BRASS, GOLD, GLINT], 12)
        orb((0, 0, -12), (8, 8, 8), HONEY)


def ring_echo():
    shank(STEEL, INDIGO, SILVER, 28)
    with local((0, 0, 94), (-54, 0, 0)):
        disc(O, 51, 16, [IRON, SILVER, INK], 12)
        for r, col in ((46, SILVER), (35, SEA), (25, SILVER)):
            ring((0, -13, 0), r, 4, col, FACE)
        gem((0, -19, 0), 15, 20, 13, FACET)
        for s in SIGNS:
            for j in range(2):
                ray((35*s, -7, -15+j*19), s*(99-j*23), 41, 11, FROST, s*22)


def ring_foam_seal():
    shank(SILVER, SEA, PEARL, 19)
    with local((0, -5, 85), (-49, 0, 0)):
        for i in range(-4, 5):
            ray((0, 0, -24), i*18, 91-abs(i)*7, 17, TIDE if i%2 else FROST, i*2, 14)
        disc((0, -10, 0), 37, 11, [TEAL, GLINT, SEA], 14)
        orb((0, -27, 2), (28, 27, 28), PEARL, 16)
        for i in (-2, -1, 0, 1, 2):
            orb((i*15, -20, -29+3*i*i), (7, 7, 7), AQUA if i%2 else GOLD)


def ring_ebb_loop():
    shank(TEAL, REEF, GOLD, 13, 5)
    for s in SIGNS:
        path = []
        for a in np.arange(56)*tau/56:
            r = 77+11*sin(3*a+s*pi/2)
            path.append((r*sin(a), -15+s*10*sin(3*a), r*cos(a)))
        tube(path, 7, GOLD if s < 0 else SEA, 7, loop=True)
    signet(GOLD, PINE, FACET, 49, 6)
    with local((0, 0, 93), (-53, 0, 0)):
        for s in SIGNS:
            with local(angles=(0, 90+s*90, 0)):
                quill([(26, -8, -62, 3, 5), (41, -11, -32, 13, 11),
                       (48, -11, 0, 15, 11), (31, -15, 38, 12, 10), (6, -21, 56, 1, 1)], TIDE)


def ring_stillness():
    shank(CLARET, RED, GOLD, 27)
    for s in SIGNS:
        with local(scale=(s, 1, 1)):
            for j in range(3):
                ray((29+8*j, -27, 61-9*j), 18+18*j, 68-10*j, 13,
                    METAL if j != 1 else (CORAL, GOLD, RED, CLARET), 18)
    signet(GOLD, CLARET, GARNET, 53, 8, -48)
    with local((0, 0, 93), (-48, 0, 0)):
        for s in SIGNS:
            tube([(s*26, -32, 3), (s*12, -38, 13), (0, -35, 29)], [1, 2, 1], GLINT)
        gem((0, -44, 1), 6, 14, 4, LIGHT)
    with local((0, -11, 54)):
        oval(O, (10, 13), 4, GOLD)
        lathe([(-34, 8), (-27, 14), (-21, 7), (-6, 6)], [GLINT, BRASS, GOLD], 10)
        crystal((0, 0, -39), 19, 16, GARNET)
        ring((0, 0, -39), 16, 2.5, GOLD, n=10)
        gem((0, -15, -39), 6, 11, 6, "aff0638")


# Fitted cuirasses. Stack the overlapping faulds beneath a convex chest and gorget.
def cuirass(enamel, lining, trim, crest, stone, style):
    lathe([(-116, 72, 48), (-106, 77, 52), (-38, 70, 53), (2, 91, 56),
           (52, 86, 54), (95, 98, 47), (110, 50, 37)],
          [trim, lining, lining, lining, lining, lining], 16)
    for i in range(3):
        z = -98+27*i
        lathe([(z, 92-i*3, 63), (z+6, 94-i*3, 66), (z+31, 78-i*2, 57)],
              [trim, enamel if i != 1 else lining], 16, .69,
              lambda k, a: (1, -24*max(0, cos(a))**4))
    lathe([(-21, 75, 58), (-12, 86, 68), (24, 108, 80), (54, 105, 78),
           (90, 91, 52), (106, 55, 39)], [trim, enamel, enamel, enamel, lining], 16, .83,
          lambda k, a: (1, (-43 if k < 2 else -16)*max(0, cos(a))**4))
    lathe([(79, 74, 56), (89, 74, 56), (112, 52, 43), (126, 54, 45),
           (131, 53, 44), (131, 43, 36), (93, 39, 31)],
          [trim, lining, enamel, trim, trim, INK], 20, .58,
          lambda k, a: (1, (-38 if k < 2 else -13)*cos(a)))
    for s in SIGNS:
        with local(scale=(s, 1, 1)):
            for j in range(2):
                tube([(7, -77, -34+j*36), (52, -64-j*6, -6+j*35),
                      (81, -45-j*6, 37+j*27), (84, -24, 84+j*12)],
                     [2, 5, 6, 3], trim, 6)
            with local((102, 3, 74), (0, 27, 0)):
                lathe([(-33, 54, 65), (-26, 56, 68), (1, 48, 65), (7, 58, 74),
                       (16, 57, 72), (39, 41, 54), (51, 15, 24)],
                      [trim, lining, lining, trim, enamel, enamel], 12, .76)
                gem((6, -74, 12), 10, 22, 8, crest)
                if style == "wood":
                    for j in range(3):
                        branch((25, -10-19*j, 18), 83-j*12, 12+j*23, VERDANT, -12)
                elif style == "archon":
                    for j in range(2):
                        ray((15, -12-18*j, 9), 10+j*22, 87-j*19, 16, METAL, 17)
                else:
                    oval((0, -6, 22), (42, 63), 4, SILVER, (90, 0, 0))
            for j in range(3):
                ray((14, -83, 4+j*9), 66-16*j, 76-5*j, 12, crest, -19)
            if style == "wood":
                branch((22, -69, -76), 75, 39, VERDANT)
            else:
                gem((36, -62, -75), 6, 19, 5, trim, (0, 19, 0))
                tube([(7, -59, 41), (42, -58, 60), (61, -42, 86), (70, -21, 103)],
                     [3, 5, 4, 3], trim)
                for j in range(3):
                    gem((76+j*22, -69, 92-j*10), 5, 11, 5, trim, (0, 23, 0))
    if style == "echo":
        for i in range(3):
            ring((0, -82, 19), 30+10*i, 3.6, SEA if i == 1 else SILVER, FACE)
    if style == "archon":
        for i in range(-2, 3):
            gem((i*16, -80, 57-i*i*3), 9, 41-abs(i)*7, 7, METAL, (0, 12*i, 0))
    quill([(0, -70, -103, 1, 2), (0, -78, -52, 15, 9),
           (0, -86, -7, 22, 10), (0, -87, 30, 2, 4)], crest)
    seal((0, -94, 21), 29, stone, crest, 1.53)


def necklace(metal, gem_color):
    # Alternating oblique links are cut to the same arc length on both sides.
    for s in SIGNS:
        for i in range(10):
            t = i/9
            p = (s*(4+90*t-13*t*t), 5+16*t*t, 48+89*t+26*t*t)
            a = s*(46-21*t)
            oval(p, (6, 12), 3.5, metal, (-7, a, 55 if i%2 else -9), 14)
            if i in (3, 7):
                seal((p[0], p[1]-7, p[2]), 11, gem_color, metal, 1.44)
    oval((0, 2, 38), (11, 19), 5, metal)


def amulet_sun_dew():
    necklace(GOLD, FACET)
    with local((0, 0, -29)):
        for i in range(16):
            ray(O, i*22.5, 98 if i%2 == 0 else 76, 11, METAL, 13)
        disc(O, 67, 13, [BRASS, GOLD, TEAL], 16)
        ring((0, -11, 0), 55, 6, GLINT, FACE)
        studs((0, -15, 0), 55, 8, 7, SEA, 22.5)
        for i in range(8):
            ray((0, -16, 0), i*45, 50, 13, PETAL)
        with local((0, -29, -7)):
            lathe([(-35, 10), (-26, 25), (-6, 31), (11, 24), (45, 2)],
                  lambda k, i: FACET[(i+k//2)%4], 8, 0)
        oval((0, -12, -82), (6, 14), 3, GOLD)
        seal((0, -13, -105), 15, FACET, METAL, 1.8)


def heart_cut():
    rim = [(0, 12), (13, 26), (31, 26), (44, 13), (44, -5), (34, -18),
           (0, -47), (-34, -18), (-44, -5), (-44, 13), (-31, 26), (-13, 26)]
    front = [(x, -82, z) for x, z in rim]
    points = front + [(0, -110, -3), (0, -60, -3)]
    facets = [IRIS, LILAC, "ae89cff", VIOLET, PLUM, "aa318ff",
              "j7720fc", VIOLET, LILAC, "afceaff", "aad2bff", PLUM]
    faces = []
    for i, tint in enumerate(facets):
        j = (i+1) % len(front)
        faces.extend([((i, j, 12), tint), ((j, i, 13), VIOLET)])
    body(points, faces)
    tube(front, 4.5, GOLD, loop=True)
    gem((-18, -101, 9), 5, 11, 5, "affdfff")


def wisp(p, radius):
    with local(p):
        gem(O, radius*.32, radius, radius*.3, "aeeccff")
        gem(O, radius*.74, radius*.19, radius*.18, "ace68ff")


def amulet_unrung_heart():
    necklace(GOLD, AMETHYST)
    with local((0, 0, -33)):
        ring(O, 85, 6, GOLD, FACE, 32)
        ring(O, 74, 3, "a9b25ff", FACE, 32)
        for s in SIGNS:
            for j in range(3):
                ray((s*61, -2, -3+j*17), (41+j*15)*s, 76-11*j, 12,
                    METAL if j != 1 else (LILAC, GLINT, VIOLET, PLUM), -s*15)
            for a in (41, 118):
                with local(angles=(0, a*s, 0)):
                    seal((0, -7, 85), 11, AMETHYST, METAL)
        # Everted lip, gold ribs and a suspended heart-cut amethyst clapper.
        lathe([(-42, 72), (-34, 79), (-23, 74), (-18, 63), (-2, 52), (34, 45),
               (53, 31), (60, 19), (71, 13)],
              [BRASS, GOLD, GLINT, IRIS, PLUM, IRIS, GOLD, GLINT], 16, .78)
        for i in range(12):
            with local(angles=(0, 0, i*30)):
                quill([(0, -73, -25, 10, 7), (0, -53, -1, 4, 5),
                       (0, -45, 34, 5, 5), (0, -29, 55, 9, 4)], METAL)
                gem((0, -78, -32), 5, 8, 4, VIOLET)
        heart_cut()
        for s in SIGNS:
            wisp((99*s, 0, -42), 16)
            wisp((85*s, 0, -65), 7)
        lathe([(-68, 11), (-52, 8), (-39, 9)], [GLINT, GOLD], 10)
        seal((0, -8, -81), 19, AMETHYST, METAL, 1.57)


def charm_watch_knot():
    oval((0, 0, 94), (22, 29), 7, GOLD)
    for s in SIGNS:
        with local((s*26, 0, -73), (0, -s*14, 0)):
            for j in range(5):
                x = (j-2)*7
                tube([(0, 0, 9), (x*.51, 0, -16), (x, j%2*4, -51+abs(j-2)*4)],
                     [3, 5, 3], TEAL if j%2 else JADE, 6)
            lathe([(-21, 13), (-17, 15), (-4, 11), (4, 6)], [GLINT, BRASS, GOLD], 10)
    for strand, col in ((-1, MOSS), (1, GOLD)):
        path = []
        for a in np.arange(144)*tau/144:
            r = 62+29*cos(4*a)+strand*8
            path.append((r*sin(3*a), 16*sin(4*a), 5+r*cos(3*a)))
        tube(path, 10 if strand < 0 else 6, col, 7, loop=True)
    disc((0, -26, 5), 46, 14, [BRASS, GOLD, PINE], 8)
    for s in SIGNS:
        for a in (0, 1):
            branch((s*12, -43, 2), 47, s*(26+94*a), VERDANT)
    seal((0, -52, 4), 22, SOLAR, METAL, 1.76)


# Solmere. A spiral wave crest, suspended pearls and silk with a foam-white selvedge.
def weapon_eddy_crook():
    lathe([(-242, 1), (-210, 14), (-199, 14), (-184, 10), (-68, 8), (-61, 13),
           (-52, 12), (58, 12), (69, 14), (74, 11), (172, 12), (199, 21)],
          [GOLD, GLINT, BRASS, TEAL, SILVER, GOLD, REEF, GOLD, SILVER, JADE, GOLD], 10)
    braid(12, -55, 59, 5, 2.4, FOAM, 48)
    for start, end in [(-181, -68), (73, 178)]:
        braid(10, start, end, 1.4, 4, SILVER, 26)
    # The outer edge rolls inwards, like a breaking wave.
    path = [(0, 0, 177), (-29, 0, 206), (-49, 0, 242), (-52, 0, 278),
            (-37, 0, 311), (-7, 0, 332), (35, 0, 332), (66, 0, 312),
            (77, 0, 278), (68, 0, 250), (43, 0, 236), (24, 0, 243), (21, 0, 259)]
    widths = [19, 21, 20, 19, 18, 17, 15, 14, 14, 12, 9, 7, 1]
    tube(path, widths, WAVE, 9)
    for s, metal in zip(SIGNS, (SILVER, GOLD)):
        tube([(x+s*w*.56, -w*.71, z) for (x, _, z), w in zip(path, widths)],
             [w*.29 for w in widths], metal, 6)
    with local((-23, -8, 204), (0, 0, 28)):
        for i in range(3):
            ray((0, -6, i*15), -97+i*23, 90-i*9, 17, TIDE, 29)
    orb((16, -3, 277), (23, 23, 23), PEARL, 14)
    seal((0, -19, 193), 18, FACET, METAL)
    for i in range(2):
        ribbon([(6, 0, 191), (33+i*9, 5, 157), (70+i*11, 6, 141+i*7),
                (78+i*17, 3, 114), (63+i*23, -5, 72+i*20)], 9, 3, (GOLD, JADE, FOAM))
    seal((0, -13, -204), 9, FACET, FROST)


def cloak_wake_silk():
    fabric = drape([(66, 11, 111, 32, -19), (138, 29, 62, 77, -29),
                    (150, 43, -30, 75, 12), (164, 53, -142, 64, 46),
                    (188, 61, -222, 48, 77), (198, 71, -242, 45, 80),
                    (221, 88, -286, 43, 86), (218, 91, -297, 42, 84)],
                   [REEF, WAVE, REEF, REEF, FOAM, TEAL, GLINT, SILVER], 35, 65, 24)
    for j in range(3, 23, 3):
        x, y, z = fabric[125+j]
        gem((x, y+7, z-8), 8, 24, 10, PEARL, (0, -12, 0))
    drape([(79, 10, 98, 40, -21), (140, 70, 76, 80, -26),
           (172, 96, 27, 105, -14), (189, 113, -52, 103, 44),
           (197, 116, -69, 98, 50), (198, 120, -85, 95, 55),
           (199, 125, -94, 94, 56)], [GLINT, FOAM, JADE, PEARL, WAVE, GOLD, SILVER], 20, 3)
    lathe([(87, 85, 62), (118, 94, 71), (137, 83, 68), (136, 65, 47), (103, 61, 42)],
          [WAVE, SILVER, FOAM, PINE], 20, .58, lambda k, a: (1, 16*cos(a)))
    lathe([(102, 61, 42), (106, 62, 44)], PINE, 20, .58)
    with local((0, 132, 43), (0, 0, 180)):
        for s in SIGNS:
            ribbon([(s*33, 2, 4), (s*54, -13, -85), (s*44-34, -9, -156),
                    (s*57-77, 12, -206), (s*40-89, -4, -267)], 15, 5, (GOLD, FOAM, SILVER))
            seal((s*40-89, -9, -267), 15, FACET, METAL, 1.7)
            for j in range(3):
                ray((s*24, -4, -5+6*j), s*(106-21*j), 88-j*10, 13, FROST, -27*s)
            tube([(s*35, -6, 10), (s*91, 29, 25), (s*126, 53, 23),
                  (s*161, 91, 10)], [6, 4, 3, 3], GOLD, 6)
        disc(O, 51, 17, [GOLD, GLINT, PINE], 12)
        seal((0, -21, 0), 34, FACET, FROST, 1.59)
        tube([(0, -19, -42), (-9, -19, -87), (-25, -19, -119)], 4, GOLD)
        seal((-25, -19, -119), 15, FACET, METAL, 1.9)


# Aethelwood. Bark, layered leaves and golden sap.
def helm_amber_bough():
    lathe([(-43, 83, 95), (-34, 88, 98), (26, 89, 107), (55, 78, 93),
           (83, 56, 70), (101, 22, 38), (104, 7, 17)],
          [BRASS, INK, OAK, RUSSET, OAK, GOLD], 16, .68)
    for s in SIGNS:
        with local(scale=(s, 1, 1)):
            with local((73, -35, -8), (0, -9, 52)):
                quill([(0, -13, -83, 2, 3), (0, -20, -35, 28, 12),
                       (0, -20, 36, 34, 15), (0, 2, 60, 16, 8)],
                      (RUSSET, GOLD, OAK, BARK))
                gem((0, -34, -1), 10, 28, 6, METAL)
            tube([(0, -106, 1), (44, -91, 24), (72, -65, 21),
                  (91, -29, 5)], [12, 9, 9, 12], GOLD, 7)
            for i in range(3):
                branch((10+i*21, -98+i*10, 26+i*5), 84-i*7, 21+i*18, VERDANT, -18)
            tube([(56, 0, 51), (97, -6, 74), (127, 2, 111), (120, 11, 157),
                  (142, 13, 195)], [22, 18, 13, 8, 1], OAK, 8)
            tube([(122, 1, 105), (164, -4, 117), (183, -12, 158)],
                 [13, 9, 1], GOLD, 7)
            tube([(99, -3, 78), (83, -11, 121), (92, -7, 152)], [14, 10, 1], GOLD)
            branch((118, 11, 132), 60, -26, VERDANT)
            branch((138, -7, 115), 55, 22, (MAIZE, GLINT, RUSSET, OAK))
            disc((88, -61, 43), 20, 9, [BRASS, GOLD, MOSS], 10)
    quill([(0, -103, -66, 2, 2), (0, -108, 13, 14, 9),
           (0, -101, 46, 26, 12), (0, -57, 123, 1, 1)], METAL)
    seal((0, -116, 41), 19, SOLAR, METAL, 1.68)
    for z, y, w in [(77, -78, 13), (94, -52, 9), (104, -23, 6)]:
        gem((0, y, z), w, 20, 10, METAL, (-50, 0, 0))


def plate_heartwood():
    cuirass(OAK, MOSS, GOLD, VERDANT, SOLAR, "wood")
    for s in SIGNS:
        with local(scale=(s, 1, 1)):
            for j in range(2):
                quill([(40+j*19, -53, -46, 2, 3), (53+j*21, -64+j*12, 2, 14, 9),
                       (65+j*14, -58+j*14, 41, 12, 11), (55+j*16, -38, 89, 2, 2)],
                      (RUSSET, MAIZE, OAK, BARK))
            branch((32, -55, 52), 66, 30, VERDANT, 18)
            gem((100, -73, 68), 9, 17, 5, SOLAR)
    for i in range(3):
        gem((0, -90, -39-21*i), 7-i, 13-i, 5, METAL)


def weapon_canopy_maul():
    lathe([(-256, 7), (-241, 22), (-219, 24), (-202, 15), (-32, 16), (-23, 22),
           (-11, 21), (1, 16), (119, 22), (145, 35), (156, 37)],
          [GLINT, BRASS, GOLD, MOSS, GOLD, BRASS, GLINT, OAK, RUSSET, GOLD], 10)
    braid(16, -201, -31, 7, 4, LEAF, 60)
    braid(19, 2, 139, 2, 6, GOLD, 26)
    seal((0, -24, -230), 14, SOLAR, METAL)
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
        for r in (28, 51, 68):
            ring((0, 0, 181), r, 4, COPPER, n=10)
    for s in SIGNS:
        for i in range(3):
            branch((s*(16+14*i), -45+i*10, 265), 80-i*10, s*(12+24*i), VERDANT)
            ray((s*26, -76, 200), s*(63+27*i), 85-i*10, 14, METAL, -18*s)
    disc((0, -98, 203), 63, 18, [BRASS, GLINT, MOSS], 10)
    seal((0, -121, 205), 39, SOLAR, METAL, 1.34)


def crystal(p, h, width, colors, tilt=0):
    with local(p, (0, tilt, 0), (width, width, h)):
        lathe([(-1, .01), (-.54, .83), (.53, 1), (.72, .68), (1, .01)],
              lambda k, i: colors[(i+(k if k != 1 else 0))%len(colors)], 7, 0, phase=.24)


def charm_resonance_shard():
    oval((0, 0, 2), (86, 108), 4, GOLD, (0, 23, 0))
    for j in range(3):
        gem((-64+j*17, -4, 55+j*19), 5, 12, 5, LIGHT)
    crystal((0, 0, 14), 129, 47, (HONEY, MAIZE, RUSSET, FLAME, LIGHT, RUBY, RUSSET), 7)
    for s in SIGNS:
        crystal((45*s, 0, -26), 77, 25, (JADE, MINT, MOSS, BUD), 32*s)
        branch((s*11, -25, -102), 107, s*52, VERDANT)
        branch((s*8, -39, -97), 82, s*33, METAL)
        tube([(0, -43, -77), (s*38, -53, -27), (s*60, -36, 3),
              (s*59, -23, 29)], [8, 6, 4, 1], GOLD)
    seal((0, -51, -72), 23, SOLAR, METAL, 1.82)
    gem((7, -49, 48), 9, 39, 7, LIGHT, (0, 7, 0))


def charm_tideglass():
    # Three tilted meridians turn an elongated crystal into a tiny astrolabe.
    for angles, r, metal in [((90, 0, 0), 102, GOLD), ((58, 29, -22), 97, IRIS),
                             ((136, 0, 27), 107, GOLD)]:
        with local(angles=angles):
            ring(O, r, 4.5, metal, n=36)
            for j in range(6):
                a = j*pi/3
                orb((r*sin(a), r*cos(a), 0), (7, 7, 7), GOLD if j%2 else LILAC, 8)
    crystal(O, 143, 50, (IRIS, "a9b12ff", LILAC, VIOLET, PLUM, "ae677ff", IRIS))
    for s in SIGNS:
        with local(angles=(0, 90+s*90, 0)):
            for j in SIGNS:
                with local(scale=(j, 1, 1)):
                    quill([(0, -4, 134, 1, 1), (29, -19, 92, 12, 10),
                           (50, -19, 65, 9, 8), (73, -21, 53, 1, 1)], METAL)
                    ray((76, 0, 61), 15, 48, 9, AMETHYST, 19)
            seal((0, -44, 98), 21, AMETHYST, METAL, 1.53)
        gem((s*119, 0, 0), 11, 27, 10, AMETHYST)
    gem((3, -54, 6), 13, 48, 9, ("affdfff", LILAC, VIOLET, ICE))
    for s in SIGNS:
        wisp((78*s, 0, -90*s), 15)
        wisp((94*s, 0, -77*s), 6)


def offhand_bark_sun():
    # A scalloped buckler of red heartwood with flame-shaped rays.
    disc(O, 103, 28, [BARK, OAK, CLARET], 12, 0)
    for i in range(12):
        with local(angles=(0, i*30, 0)):
            quill([(0, -16, 42, 13, 9), (0, -18, 83, 25, 16),
                   (11, -11, 117, 18, 9), (24, 1, 142+12*(i%2), 1, 1)],
                  METAL if i%2 else (RED, GOLD, CLARET, BRASS))
            quill([(1, -21, 86, 2, 2), (10, -23, 106, 6, 6),
                   (22, -9, 137, 1, 1)], (MAIZE, GLINT, RUSSET, OAK))
            ray((0, -32, 18), 13, 78, 13, (RUSSET, GOLD, OAK, BARK), -22)
    ring((0, -39, 0), 81, 5, "aff1036", FACE)
    ring((0, -39, 0), 88, 5, GOLD, FACE)
    studs((0, -47, 0), 86, 12, 10, METAL, 15)
    for j in range(8):
        ray((0, -51, 0), j*45, 80 if j%2 == 0 else 61, 13, METAL, 17)
    disc((0, -55, 0), 44, 13, [BRASS, GLINT, CLARET], 12)
    seal((0, -70, 0), 36, GARNET, METAL, 1.24)


def weapon_practice_mallet():
    lathe([(-183, 9), (-174, 19), (-159, 19), (-154, 13), (-21, 13), (-10, 17),
           (2, 17), (8, 13), (99, 18), (182, 16), (199, 19), (204, 13)],
          [BRASS, OAK, GOLD, BARK, RUSSET, BRASS, OAK, RUSSET, OAK, BRASS, GOLD], 10)
    braid(13, -153, -19, 7, 3.4, RUSSET, 64)
    with local((0, 0, 137), (0, -90, 0)):
        lathe([(-113, 48), (-101, 60), (-86, 60), (-81, 65), (-64, 65), (-59, 59),
               (59, 59), (64, 65), (81, 65), (86, 60), (101, 60), (113, 48)],
              [SAND, RUSSET, BRASS, STEEL, BRASS, RUSSET, BRASS, STEEL, BRASS, RUSSET, SAND],
              10, 0, phase=.5)
        for j in range(10):
            with local(angles=(0, 0, j*36)):
                for s in SIGNS:
                    orb((0, -62, s*72), (6, 5, 6), GOLD, 8)
                tube([(-12, -56, -60), (-13, -56, -6), (-6, -56, 32), (-8, -56, 60)],
                     [2, 2.4, 1.3, .5], OAK, 4)
        ring((0, 0, 113), 31, 3, OAK, n=10)
        ring((0, 0, 113), 20, 2, OAK, n=10)
    for z in range(54, 91, 8):
        ring((0, 0, z), 17, 5, SAND if z%3 else CREAM, n=12)
    disc((0, -56, 137), 21, 10, [OAK, BRASS, STEEL], 6)
    gem((0, -65, 137), 11, 11, 4, SILVER)


def weapon_reed_rod():
    lathe([(-240, 6), (-224, 13), (-213, 11), (-112, 9), (-105, 13),
           (-94, 10), (28, 8), (35, 12), (43, 9), (139, 12), (162, 18)],
          [GOLD, OAK, LEAF, MAIZE, OAK, RUSSET, OAK, GOLD, BUD, OAK], 10)
    braid(10, -93, 27, 8, 3.4, CREAM, 64)
    for z in (60, 127, 141):
        ring((0, 0, z), 12, 3, BRASS, n=10)
    for j in range(6):
        with local(angles=(0, 0, 60*j)):
            quill([(0, -8, 146, 8, 7), (0, -30, 183, 18, 10),
                   (0, -39, 201, 15, 6), (0, -41, 234+26*(j%2), 1, 1)], VERDANT)
    branch((-6, 0, 123), 105, -42, VERDANT, -16)
    branch((8, 0, 119), 75, 58, VERDANT, -21)
    orb((0, 0, 232), (32, 32, 43), HONEY, 14)
    gem((0, -29, 240), 11, 25, 9, LIGHT)
    for j in range(4):
        ring((0, 0, 148+6*j), 18+j*2, 4, SAND, n=12)
    with local((12, -20, 156), (0, -26, 0)):
        quill([(0, 0, 0, 7, 5), (21, -6, -45, 14, 6), (-6, -2, -92, 12, 4),
               (1, 0, -129, 10, 4), (13, 0, -151, 1, 1)], (TEAL, GLINT, JADE, MOSS))


def weapon_ferry_knife():
    lathe([(-132, 8), (-118, 24), (-105, 21), (-98, 15), (10, 16), (21, 22)],
          [BRASS, GOLD, OAK, TEAL, BRASS], 10)
    braid(15, -100, 11, 6, 4.5, PINE, 48)
    blade = [(0, 0, 21, 27, 11), (-7, 0, 55, 37, 15), (-19, 0, 119, 43, 17),
             (-23, 0, 163, 46, 16), (-16, 0, 209, 39, 13),
             (4, 0, 256, 27, 8), (51, 0, 310, 1, 1)]
    feather(blade, (SILVER, PEARL, STEEL, STEEL, PEARL, STEEL))
    tube([(x, -d, z) for x, y, z, w, d in blade], [4, 6, 6, 5, 4, 2, .5], GOLD, 5)
    for s in SIGNS:
        with local((0, -3, 25), (0, 90+s*90, 0)):
            quill([(0, 0, -13, 10, 9), (33, 0, -1, 26, 13),
                   (56, 0, 19, 17, 8), (69, 0, 53, 1, 1)], METAL)
    disc((0, -19, 26), 31, 11, [BRASS, GLINT, PINE], 10)
    seal((0, -32, 26), 19, FACET, METAL)
    oval((0, 0, -141), (13, 17), 5, GOLD)
    ribbon([(0, -3, -148), (-36, 0, -159), (-77, -2, -143), (-111, 3, -152)],
           10, 6, (TEAL, JADE, MINT))


def offhand_pier_board():
    # Six separate staves fitted to a circular rim. Inlaid mooring anchor.
    disc(O, 110, 14, [OAK, BRASS, BARK], 20, 0)
    for i in range(6):
        x = (i-2.5)*32
        h = (105**2-x*x)**.5
        with local((x, -18, 0)):
            lathe([(-h, 15, 8), (h, 15, 8)], RUSSET if i%2 else CLAY, 8, 0, phase=.5)
            tube([(-7, -7, -h), (-7, -8, -26), (-1, -8, 13),
                  (-5, -8, 47), (-4, -7, h)], [1, 1.6, 1, 2, 1], OAK, 4)
    for r, w, col in ((109, 9, BRASS), (100, 11, STEEL), (91, 4, GOLD)):
        ring((0, -23, 0), r, w, col, FACE, n=24)
    studs((0, -34, 0), 101, 12, 7, GLINT, 15)
    for z in (-54, 54):
        tube([(-84, -26, z), (84, -26, z)], 8, BARK, 6)
        for x in (-65, 65):
            orb((x, -33, z), (6, 4, 6), BRASS, 8)
    oval((0, -40, 50), (16, 16), 6, GOLD)
    tube([(0, -41, -62), (0, -41, 34)], [10, 7], SILVER, 7)
    tube([(-32, -40, 21), (32, -40, 21)], 6, GOLD, 7)
    for s in SIGNS:
        tube([(0, -41, -59), (35*s, -41, -42), (57*s, -41, -15)],
             [11, 9, 6], SILVER, 7)
        gem((s*56, -40, -15), 14, 23, 8, METAL, (0, 23*s, 0))
    gem((0, -50, -57), 13, 18, 8, METAL)


def material(index):
    name, metal, rough, emit = SURFACES[index]
    mat = bpy.data.materials.new(name)
    nodes = mat.node_tree.nodes
    surface = nodes["Principled BSDF"].inputs
    pigment = nodes.new("ShaderNodeVertexColor")
    pigment.layer_name = "Enamel"
    mat.node_tree.links.new(pigment.outputs["Color"], surface["Base Color"])
    surface["Metallic"].default_value = metal
    surface["Roughness"].default_value = rough
    if emit:
        mat.node_tree.links.new(pigment.outputs["Color"], surface["Emission Color"])
        surface["Emission Strength"].default_value = 3.6
    return mat


def cast(name, corners, finish):
    vertices = {}
    indices = [vertices.setdefault(vertex, len(vertices)) for vertex in corners]
    positions, normals, colors, _ = zip(*vertices)
    mesh = bpy.data.meshes.new(name)
    mesh.from_pydata(positions, [], np.asarray(indices).reshape(-1, 3).tolist())
    mesh.update()
    mesh.polygons.foreach_set("use_smooth", np.ones(len(mesh.polygons), dtype=bool))
    mesh.normals_split_custom_set_from_vertices(normals)
    ink = mesh.color_attributes.new(name="Enamel", type="FLOAT_COLOR", domain="POINT")
    rgba = np.ones((len(colors), 4), dtype="f")
    rgba[:, :3] = np.asarray(colors)/255
    ink.data.foreach_set("color", rgba.ravel())
    mesh.materials.append(finish)
    return link(mesh)


def arrange(key, i, finishes):
    build, turn, tip, roll = POSES[key]
    with local(actor=key):
        build()
    rotation = kit.rotation(0, roll, 0) @ kit.rotation(tip, 0, 0) @ kit.rotation(0, 0, turn)
    objects = [cast(key, corners, finishes[mat]) for mat, corners in BATCH.pop(key).items()]
    points = np.array([rotation @ v.co for obj in objects for v in obj.data.vertices])
    lo, hi = points.min(axis=0), points.max(axis=0)
    # Keep diagonal ferrules clear of the gilded corner lozenges.
    span = {"weapon_eddy_crook": 1.54, "weapon_reed_rod": 1.61}.get(key, 1.68)
    scale = span/max((hi-lo)[[0, 2]])
    center = V((2*(i%4)-3, 0, 3-2*(i//4))) - V((lo+hi)*.5)*scale
    for obj in objects:
        obj.matrix_world = Matrix.LocRotScale(center, rotation, V((scale,)*3))
    return objects


def chase_light(shot, k, rarity):
    """Pool light from the cut stones in recesses and just outside the silhouette."""
    red, green, blue, alpha = shot.transpose(2, 0, 1)
    if rarity == "relic":
        mask = np.minimum(blue-green, blue-.66*red)*blue
        tint = (176, 38, 255)
    else:
        mask = np.minimum(red-green*1.65, red-.72*blue)*red
        tint = (221, 5, 39)
    hot = np.clip(mask*2.7, 0, 1)
    aura = cabinet.soften(hot, k*14, 3) + .58*cabinet.soften(hot, k*5, 2)
    edge = np.minimum(np.arange(CELL*k), np.arange(CELL*k)[::-1])/k
    gate = np.clip((np.minimum.outer(edge, edge)-13)/15, 0, 1)
    return (aura*gate*(1-.79*alpha))[:, :, None]*tint


def develop(shot, frame, k, rarity):
    alpha = shot[:, :, 3]
    y, x = np.where(alpha > .02)
    assert min(y.min(), x.min()) > 12*k and max(y.max(), x.max()) < 244*k
    rgb = cabinet.composite(frame, shot, k)
    if rarity in ("relic", "epic"):
        rgb += chase_light(shot, k, rarity)
    pixels = rgb.reshape(CELL, k, CELL, k, 3).mean(axis=(1, 3))
    return np.clip(np.rint(pixels), 0, 255).astype("u1")


def render(items, draft):
    # Reuse the studio as a read-only template, leaving the legacy GLB off camera.
    scene = cabinet.studio(draft)
    for obj in scene.objects:
        if obj.type == "MESH":
            obj.hide_render = True
    finishes = [material(i) for i in range(len(SURFACES))]
    k = 1 if draft else 3
    frame = cabinet.backdrop(k)
    output = np.full((ROWS*CELL, COLS*CELL, 4), 255, "u1")
    for start in range(0, len(POSES), 16):
        keys = list(POSES)[start:start+16]
        models = [obj for i, key in enumerate(keys) for obj in arrange(key, i, finishes)]
        # Reuse the owned contact sheet path as the Cycles exposure between sittings.
        shot = cabinet.exposure(scene, PREVIEW, 1024*k, 1024*k, 8)
        for i, key in enumerate(keys):
            y, x = (i//4)*CELL, (i%4)*CELL
            tile = shot[y*k:(y+CELL)*k, x*k:(x+CELL)*k]
            top = y+start//4*CELL
            output[top:top+CELL, x:x+CELL, :3] = develop(tile, frame, k, items[key][2])
        for obj in models:
            obj.hide_render = True
    return output


# Each sitting is laid out in registry code order, with independent camera poses.
POSES = {
    "helm_thistledown": (helm_thistledown, 5, 22, -9),
    "boots_hopstep": (lambda: pair(hopstep, 152), 0, 18, 8),
    "belt_pollen": (belt_pollen, -17, 26, -10),
    "ring_first_chime": (ring_first_chime, 24, 27, -24),
    "boots_dawnbreak": (lambda: pair(dawn, 201, -40), 0, 19, 9),
    "amulet_sun_dew": (amulet_sun_dew, 13, 11, -9),
    "belt_crypt": (belt_crypt, 16, 29, 8),
    "ring_echo": (ring_echo, -23, 34, 24),
    "boots_mender": (lambda: pair(mender, 177, -39), 0, 17, -5),
    "plate_resonance": (lambda: cuirass(INDIGO, TEAL, SILVER, FROST, FACET, "echo"), -18, 16, 8),
    "belt_vanguard": (belt_vanguard, -20, 25, -13),
    "boots_vanguard": (lambda: pair(vanguard, 226, -31), 0, 19, 5),
    "charm_watch_knot": (charm_watch_knot, -9, 10, -8),
    "plate_carillon": (lambda: cuirass(NAVY, CLARET, GOLD, METAL, SOLAR, "archon"), 16, 15, -6),
    "amulet_unrung_heart": (amulet_unrung_heart, -8, 8, 6),
    "ring_stillness": (ring_stillness, 16, 27, -20),
    "weapon_eddy_crook": (weapon_eddy_crook, -9, 8, 41),
    "boots_salt_skip": (lambda: pair(salt_skip, 170, -45), 0, 17, 7),
    "ring_foam_seal": (ring_foam_seal, 21, 28, -21),
    "ring_ebb_loop": (ring_ebb_loop, -25, 30, 21),
    "cloak_wake_silk": (cloak_wake_silk, 162, 14, -5),
    "helm_amber_bough": (helm_amber_bough, -22, 12, 4),
    "plate_heartwood": (plate_heartwood, -13, 14, 5),
    "belt_sun_graft": (belt_sun_graft, 15, 26, 10),
    "weapon_canopy_maul": (weapon_canopy_maul, -19, 16, 33),
    "charm_resonance_shard": (charm_resonance_shard, -9, 10, 14),
    "charm_tideglass": (charm_tideglass, 6, 10, -14),
    "offhand_bark_sun": (offhand_bark_sun, -14, 16, -12),
    "weapon_practice_mallet": (weapon_practice_mallet, -25, 15, 33),
    "weapon_reed_rod": (weapon_reed_rod, -9, 10, 39),
    "weapon_ferry_knife": (weapon_ferry_knife, 14, 9, 36),
    "offhand_pier_board": (offhand_pier_board, -22, 8, 13),
}


# The contact sheet keeps every cell at native resolution. Only the type is supersampled.
PAGE_W, STRIDE, TOP, PITCH = 1200, 286, 128, 327
PAGE_H = TOP + ROWS*PITCH + 12


def cell(i):
    x, y = i%COLS*CELL, i//COLS*CELL
    return np.s_[y:y+CELL, x:x+CELL]


def proof_cell(i):
    x = PAGE_W//2 + (2*(i%COLS)-3)*STRIDE//2
    y = TOP + i//COLS*PITCH
    return x, y, np.s_[y:y+CELL, x-CELL//2:x+CELL//2]


def contact_sheet(icons, items):
    k = 2
    gold, cream = (226, 173, 90), (255, 235, 198)
    page = np.empty((PAGE_H*k, PAGE_W*k, 3), "f")
    page[:] = [5, 16, 25]
    y, x = np.ogrid[:TOP*k, :PAGE_W*k]
    halo = np.exp(-((x/k-PAGE_W/2)/365)**2 - (y/k/88)**2)
    page[:TOP*k] += halo[:, :, None]*[9, 45, 50]
    inscription(page, k, 600, 51, "SOLVANE", 41, cream, True, 9)
    inscription(page, k, 600, 91, "ACT I   /   PANOPLIES & RELICS", 16, gold, False, 3)
    for s in SIGNS:
        star(page, k, 600+178*s, 51, 6, 12, gold)
        a, b = sorted((600+195*s, 600+546*s))
        page[51*k:51*k+1, a*k:b*k] = gold
        star(page, k, 600+557*s, 51, 4, 7, gold)
    for i, key in enumerate(POSES):
        name, slot, grade = items[key]
        x, y, _ = proof_cell(i)
        size = 21 if len(name) <= 21 else 19
        inscription(page, k, x, y+277, name, size, cream)
        ink = list(bytes.fromhex(DYES[GRADES.index(grade)]))
        label = "Ring" if slot == "ring1" else slot.replace("_", " ")
        inscription(page, k, x, y+301, f"{grade}   /   {label}".upper(), 13, ink, False, 2)
    pixels = page.reshape(PAGE_H, k, PAGE_W, k, 3).mean(axis=(1, 3))
    proof = np.full((PAGE_H, PAGE_W, 4), 255, "u1")
    proof[:, :, :3] = np.rint(pixels).astype("u1")
    for i in range(len(POSES)):
        proof[proof_cell(i)[2]] = icons[cell(i)]
    return proof


def read_png(path):
    src = oiio.ImageInput.open(str(path))
    try:
        return src.read_image(format=oiio.UINT8)
    finally:
        src.close()


def verify(items):
    mapping = json.loads(META.read_text())
    original = json.loads(cabinet.META.read_text())["items"]
    assert mapping == metadata(items)
    assert not mapping.keys() & original.keys()
    assert len(set((row["col"], row["row"]) for row in mapping.values())) == 32
    assert ATLAS.stat().st_size <= 2.2*1024**2
    for path, w, h in ((ATLAS, COLS*CELL, ROWS*CELL), (PREVIEW, PAGE_W, PAGE_H)):
        assert struct.unpack_from(">IIBB", path.read_bytes(), 16) == (w, h, 8, 6)
        print(f"{path.name} {w}x{h} RGBA8 {path.stat().st_size:,} bytes")
    atlas, proof = read_png(ATLAS), read_png(PREVIEW)
    assert np.all(atlas[:, :, 3] == 255)
    assert len({atlas[cell(i)].tobytes() for i in range(len(mapping))}) == len(mapping)
    # Compare against the original outer rails. Shadows vary with the silhouette.
    old = read_png(cabinet.ICONS)
    y, x = np.indices((CELL, CELL))
    border = np.minimum.reduce([x, y, CELL-1-x, CELL-1-y]) < 12
    reference = np.median([old[cell(i)][border, :3] for i in range(16)], axis=0)
    for i, key in enumerate(POSES):
        tile = atlas[cell(i)]
        assert np.mean(np.abs(tile[border, :3]-reference)) < .2, key
        assert np.array_equal(tile, proof[proof_cell(i)[2]]), key
        assert (tile[24:-24, 24:-24, :3].max(axis=2) > 160).sum() > 900, key
    script = Path(__file__)
    for path in (script, META, ATLAS, PREVIEW):
        data = path.read_bytes()
        assert all(chr(n).encode() not in data for n in (8211, 8212)), path
    functions = [node for node in ast.walk(ast.parse(script.read_text()))
                 if isinstance(node, (ast.FunctionDef, ast.AsyncFunctionDef))]
    longest = max(node.end_lineno-node.lineno+1 for node in functions)
    assert longest <= 85
    print(f"{len(functions)} functions, longest {longest} lines, 0 forbidden dashes in 4 files")
    print("44/44 gear IDs covered, 12 original + 32 new, 0 missing, 0 overlaps")
    print("32 unique cells, 32 original frame matches, 32 native-size proof matches")


def main():
    items = registry()
    if "--verify" not in sys.argv:
        mapping = metadata(items)
        atlas = render(items, False)
        ATLAS.write_bytes(cabinet.png(atlas))
        META.write_text(json.dumps(mapping, indent=2)+"\n")
        PREVIEW.write_bytes(cabinet.png(contact_sheet(atlas, items)))
    verify(items)


if __name__ == "__main__":
    main()
