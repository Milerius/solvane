"""Solvane | The seals of the Six Orders. Blender 5.3.1, from the project root.

blender -b --factory-startup --python-exit-code 1 -P tools/blender/build_spell_medallions_72.py
Append -- --verify to check the published files without rendering.
Append -- --draft for a faster proof in the same four-file workspace.
"""
import ast
import json
import re
import struct
import sys
from math import cos, radians, sin, tau
from pathlib import Path

import bpy
import numpy as np
from mathutils import Vector

sys.dont_write_bytecode = True
HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
sys.path.insert(0, str(HERE))

import build_adr27_item_icons as atelier
import build_wearable_sets_pack as cabinet
from build_dawnbreak_cast import (
    BATCH, O, SIGNS, SURFACES, body, gem, grid, inscription, lathe, local, orb, star, tube,
)
from build_wearable_sets_pack import (
    BRASS, GLINT, GOLD, METAL, PEARL, SILVER, disc, quill, ray, seal,
)

ATLAS = cabinet.OUT / "textures/spells_72_atlas.png"
PREVIEW = ATLAS.with_name("spells_72_preview.png")
META = cabinet.OUT / "spells_72_meta.json"
WAYS = ROOT / "crates/sim-core/src/world/combat/ways.rs"
NAMES = ROOT / "crates/client-web/static/css/ways.svg"
ORDERS = "Aegiswarden Riftweaver Hearthdruid Golemsmith Briarhex Galeblade".split()
ELEMENTS = "Solar Tide Gale Root Utility".split()
COLS, ROWS, CELL, BAR = 12, 6, 128, 44
LIMIT = 2_306_867

# Each enamel lists the two planes, a fine cutting edge and a shadow return.
SUN = ("fff9614", "fffff85", "jff4311", "m930f29")
FIRE = ("jff350c", "fffa721", "jcb052a", "m6a1238")
SEA = ("a29daff", "ac8ffff", "j1679fa", "j152a82")
SURF = ("a63fff4", "affffed", "j0cbbda", "j1051af")
WIND = ("ab28aff", "af6dbff", "j7931fa", "j300d95")
MINT = ("a7ef5d4", "adffff2", "j23cba9", "j057d88")
LEAF = ("a6de27f", "ad8ff87", "j0db961", "j036146")
FERN = ("j0cbd65", "a83fa7b", "j008652", "j044433")
IVORY = ("jf4d89e", "fffffda", "mffa839", "m9e4b22")
BARK = ("mca6731", "mffcd60", "m834127", "m471c29")
NIGHT = ("s184661", "s4ca6b8", "s122846", "s090e25")
HOT, WHITE, INK = "fffffa9", "affffff", "s071634"
AMBER, ICE, LIME = "fffb84d", "a4fd8ff", "aafff62"
SEAFOAM = "a7ef5d4"


def pose(x=0, z=0, turn=0, h=0, scale=1, tilt=0, twist=0):
    """The drawing plane is XZ. Height comes out of the enamel towards the lens."""
    return local((x, -h, z), (tilt, turn, twist), (scale,)*3)


def cut(x, z, w, length, colors, h=0, turn=0):
    gem((x, -h, z), w, length, max(.6, w*.54), colors, (0, turn, 0))


def cab(x, z, r, colors, h=0, aspect=1.1):
    seal((x, -h, z), r, colors, METAL, aspect)


def gleam(x, z, r=7, col=WHITE, h=39):
    cut(x, z, .24*r, r, col, h)
    cut(x, z, .83*r, .19*r, col, h)


def stroke(path, widths, color, h=0):
    tube([(x, -h, z) for x, z in path], widths, color, 8, .51)


def arc(x, z, rx, rz, width, col, h=0, start=0, span=360, turn=0):
    n = max(8, round(abs(span)/8))
    with pose(x, z, turn, h):
        t = [radians(start+span*i/n) for i in range(n+int(abs(span) != 360))]
        tube([(rx*sin(a), 0, rz*cos(a)) for a in t], width, col,
             8, .5, abs(span) == 360)


def sweep(path, paint, h=0, depth=.60, edge=.17):
    """Forge a tapered, ridged ribbon along a series of (x, z, half width) knots."""
    rows = []
    section = ((0, 1), (.99-edge, .46), (1, 0), (0, -.62), (-1, 0), (edge-.99, .42))
    for i, (x, z, w) in enumerate(path):
        a, b = path[max(i-1, 0)], path[min(i+1, len(path)-1)]
        dx, dz = Vector((b[1]-a[1], a[0]-b[0])).normalized()
        rows.append([(x+w*u*dx, -h-w*v*depth, z+w*u*dz) for u, v in section])
    light, lip, mid, back = paint
    colors = (light, lip, back, back, lip, mid)
    grid(rows, lambda k, i: colors[i], 0)


def curl(x, z, r, start, span, w, paint, h=0, end=None, ratio=1):
    end = r if end is None else end
    path = []
    for t in np.linspace(0, 1, max(9, int(abs(span)/10))):
        a = radians(start+span*t)
        d = r+(end-r)*t
        path.append((x+d*sin(a), z+ratio*d*cos(a), .45+w*sin(t*3.08)**.76*(.55+t*.7)))
    sweep(path, paint, h)


def plaque(points, colors, h=0, bevel=.84, relief=6, center=(0, 0)):
    """Bevel a star-shaped polygon and fold the polished faces up to the boss."""
    cx, cz = center
    rows = [[(cx+(x-cx)*s, -h-d, cz+(z-cz)*s) for x, z in points]
            for s, d in ((.93, -5), (1, -2), (bevel, 1.5))]
    n = len(points)
    pts = sum(rows, []) + [(cx, -h-relief, cz), (cx, -h+5, cz)]
    polys = []
    for i, (x, z) in enumerate(points):
        j = (i+1) % n
        lit = x+points[j][0]-2*cx < .42*(z+points[j][1]-2*cz)
        polys += [((i, j, j+n, i+n), colors[3]),
                  ((i+n, j+n, j+2*n, i+2*n), colors[1 if lit else 0]),
                  ((i+2*n, j+2*n, 3*n), colors[0 if lit else 2]),
                  ((j, i, 3*n+1), colors[3])]
    body(pts, polys)


def boss(x, z, r, colors, h=0, sides=24):
    disc((x, -h, z), r, r*.45, [colors[3], colors[1], colors[2]], sides)
    orb((x, -h-.37*r, z), (.74*r, .45*r, .74*r), colors[0], sides, .65)
    gleam(x-r*.29, z+r*.32, r*.38, colors[1], h+r)


def lancet(x, z, length, width, angle, colors, h=0, bend=0):
    ray((x, -h, z), angle, length, width, colors, bend, width*.6)


def leaf(x, z, length, width, angle, colors=LEAF, h=0, bend=0):
    with pose(x, z, angle, h):
        quill([(0, 0, 0, 1, 1), (0, -1, .32*length, width*.84, width*.56),
               (.17*bend, 0, .54*length, width, width*.6),
               (.52*bend, 0, .76*length, .71*width, width*.36),
               (bend, 0, length, .6, .6)], colors)
        tube([(0, -2, 0), (0, -width*.63-1, .32*length),
              (.17*bend, -width*.67, .54*length), (.84*bend, -1.5, .92*length)],
             [1.5, 1.25, 1, .28], GLINT, 6)


def drop(x, z, r, paint=SEA, h=0, turn=0):
    with pose(x, z, turn, h, r/20):
        lathe([(-20, 3), (-16, 13), (-8, 19), (2, 20), (12, 16),
               (23, 8), (38, .45)], [paint[1], paint[0], paint[2],
                                      paint[2], paint[0], paint[0]], 14, .52)
        stroke([(-14, -4), (-13, 4), (-8, 13), (-2, 23)],
               [1, 3.1, 2.4, .45], paint[1], 16)
        cut(7, -9, 5, 7, paint[1], 16, 24)


def flash(x, z, r, paint, h=0, angle=0, n=4, waist=.31):
    with pose(x, z, angle, h):
        edges = [r*(waist if i%2 else 1) for i in range(2*n)]
        plaque([(d*sin(i*tau/(2*n)), d*cos(i*tau/(2*n))) for i, d in enumerate(edges)],
               paint, bevel=.83, relief=r*.43)


def spokes(x, z, r, count, palette, angle=0, h=-8, bend=0):
    for i in range(count):
        with pose(x, z, angle+i*360/count, h):
            lancet(0, .37*r, .63*r, 1.66*r/count, 0, palette[i % len(palette)], bend=bend)


def cross(x, z, r, paint=IVORY, h=15):
    with pose(x, z, h=h):
        w = r*.34
        plaque([(-w, r), (w, r), (w, w), (r, w), (r, -w), (w, -w),
                (w, -r), (-w, -r), (-w, -w), (-r, -w), (-r, w), (-w, w)], paint)


def shield(paint, shape, inset=NIGHT):
    plaque(shape, paint, bevel=.82, relief=9)
    plaque([(x*.76, z*.76) for x, z in shape], inset, 8, .91, 6)


def comet(paint, h=-8):
    sweep([(-36, -32, .6), (-16, -24, 4), (0, -7, 9), (12, 13, 14)], paint, h)
    sweep([(-44, -15, .6), (-25, -10, 4), (-12, 1, 6), (0, 20, 1)], paint, h)
    sweep([(-15, -43, .6), (5, -31, 4), (18, -13, 8), (20, 10, 2)], paint, h)


# Aegiswarden. Cast bronze, vaulted arches and the four-pointed watch star.
def cinder_bell():
    with pose(turn=18, tilt=-9):
        arc(0, 32, 7, 9, 3.5, GOLD)
        lathe([(-21, 32), (-16, 33), (-12, 27), (-5, 23), (13, 20),
               (21, 16), (26, 8), (28, 7)],
              [FIRE[2], HOT, GOLD, AMBER, GOLD, GLINT, BRASS], 24, .65)
        arc(0, -21, 30, 5, 2, HOT, 1)
        boss(0, -27, 9, FIRE, 9)
        flash(0, 0, 15, FIRE, 25)
        gleam(0, 0, 8, HOT, 33)
        for s in SIGNS:
            curl(0, 2, 39, s*39, s*75, 4, SUN)


def stone_vow():
    shield(LEAF, [(0, 44), (38, 29), (34, -9), (24, -25), (0, -44),
                  (-24, -25), (-34, -9), (-38, 29)])
    stroke([(-15, -12), (-15, 11), (0, 23), (15, 11), (15, -12)],
           [4, 5, 6, 5, 4], GOLD, 15)
    cut(0, -5, 8, 18, LEAF, 18)
    gleam(-14, 11, 6)


def crosswind_bash():
    with pose(turn=-10):
        for i in SIGNS:
            sweep([(-41, 15*i, 1), (-17, 15*i, 5), (1, 21*i, 6),
                   (-6, 34*i, .4)], WIND, -4)
        sweep([(-50, 0, .6), (-30, 0, 5), (4, 0, 11), (31, 0, 6)], MINT)
        plaque([(-2, 36), (49, 0), (-2, -36), (12, 0)], WIND, 8, .76, 11, (24, 0))
        cut(25, 0, 5, 16, MINT, 19, 90)


def keep_watch():
    shield(BARK, [(0, 45), (34, 24), (34, -19), (0, -46), (-34, -19), (-34, 24)])
    for s in SIGNS:
        sweep([(-46, 1, .6), (-24, s*17, 6), (0, s*21, 7),
               (25, s*16, 6), (46, 1, .6)], IVORY, 17)
    boss(0, 0, 16, IVORY, 16)
    cut(0, 0, 6, 13, NIGHT, 31)
    cut(0, 35, 7, 12, IVORY, 16)


def kiln_arc():
    with pose(turn=39):
        sweep([(-10, -48, .6), (-17, -23, 7), (-17, 2, 15), (-12, 24, 17),
               (0, 39, 12), (18, 46, .5)], SUN)
        sweep([(-29, -33, .6), (-36, -8, 4), (-34, 12, 5), (-21, 36, .5)], FIRE)
        for j in range(3):
            lancet(-15, 17-11*j, 43-6*j, 8-j, 115+5*j, FIRE, -6, -6)
        gleam(-17, 18, 11, HOT)


def gate_weight():
    for s in SIGNS:
        sweep([(s*32, -31, 7), (s*32, 16, 9), (s*18, 29, 8), (0, 36, 7)], FERN)
        cut(s*32, -24, 11, 9, METAL, 4)
    cab(0, 33, 13, LEAF, 7)
    for i in range(-1, 2):
        cut(i*15, 1, 7, 25-abs(i)*6, LEAF, 0)
    sweep([(-26, -8, 1), (0, -9, 6), (26, -8, 1)], METAL, 8)
    plaque([(-24, -17), (0, -24), (24, -17), (0, -45)], LEAF, 9, center=(0, -30))


def rebuff():
    with pose(turn=9):
        sweep([(37, -31, 1), (35, -8, 7), (25, 10, 11), (9, 13, 13),
               (-17, 9, 11)], WIND)
        plaque([(-9, 38), (-49, 5), (-8, -24), (-13, 7)], MINT, 7, .72, 10, (-25, 6))
        sweep([(42, 3, 1), (32, 21, 4), (6, 32, .5)], MINT)
        gleam(-23, 6, 8)


def rallying_step():
    arc(-14, -15, 26, 13, 3, GOLD, -4, turn=45)
    arc(-20, -21, 23, 10, 1.6, HOT, -6, turn=45)
    with pose(turn=43):
        sweep([(0, -48, .4), (0, -16, 10), (0, 20, 7)], IVORY)
        plaque([(-27, 2), (0, 49), (27, 2), (0, 11)], IVORY, 7, center=(0, 23))
        cut(0, 20, 5, 15, NIGHT, 13)
        cab(0, -3, 9, MINT, 10)


def resonant_furnace():
    arc(0, -15, 43, 16, 2.8, AMBER, -12)
    for s in SIGNS:
        sweep([(0, -35, 4), (s*23, -22, 10), (s*31, -1, 7),
               (s*29, 24, .4)], FIRE)
    sweep([(0, -36, 3), (0, -15, 23), (5, 6, 15), (-5, 27, 9), (0, 47, .6)], SUN, 4)
    flash(0, -10, 21, (HOT, WHITE, AMBER, GOLD), 17, waist=.38)
    gleam(0, -10, 15, WHITE)


def keystone():
    for s in SIGNS:
        lancet(25*s, 4, 29, 6, s*161, LEAF, -3)
        lancet(25*s, 10, 24, 5, s*23, FERN, -4)
    with pose(0, -2):
        plaque([(-36, 12), (-20, 30), (20, 30), (36, 12), (0, -40)], LEAF, relief=15)
        stroke([(-34, 12), (0, 11), (34, 12)], [2, 3, 2], GOLD, 13)
        for s in SIGNS:
            stroke([(s*16, 11), (0, -37)], [2, 1], GLINT, 13)
        cut(0, 2, 12, 26, LEAF, 16)
        gleam(-13, 11, 9)


def high_reversal():
    for a in (15, 195):
        with pose(turn=a):
            curl(0, 0, 36, -43, 137, 7.6, WIND)
            plaque([(14, 6), (36, -23), (49, 11), (33, 1)],
                   MINT, 5, center=(33, -5))
    flash(0, 0, 21, WIND, 6, 12)
    cut(0, 0, 5, 14, MINT, 16, 12)


def last_rampart():
    for i in (-1, 1, 0):
        with pose(i*26, -8*abs(i), h=-8*abs(i), scale=.76 if i else 1):
            plaque([(-18, 28), (18, 28), (18, -21), (0, -38), (-18, -21)], IVORY)
            for x in (-13, 0, 13):
                cut(x, 30, 8, 12, IVORY, 5)
            stroke([(-20, 20), (20, 20)], 3, BRASS, 6)
    flash(0, -3, 19, NIGHT, 9)
    cut(0, -3, 5, 12, IVORY, 18)


# Riftweaver. Off-axis orbits, folded space, stars and water lenses.
def astral_thread():
    sweep([(-39, -28, .5), (-17, -28, 4), (-6, -20, 7), (-6, -3, 9),
           (0, 10, 10), (15, 17, 7)], SEA)
    sweep([(-38, -20, .5), (-21, -16, 3), (-16, -3, 4), (-18, 12, 1)], SURF)
    drop(19, 18, 18, SEA, 7, -132)
    arc(18, 18, 26, 11, 1.8, ICE, 20, turn=-55)
    gleam(-26, 16, 10)
    gleam(22, 23, 8)


def slip_horizon():
    arc(-4, 1, 25, 41, 5, WIND[2], -3, turn=23)
    arc(-4, 1, 21, 36, 1.8, SEAFOAM, 2, turn=23)
    for i in (-1, 1):
        lancet(-16+i*7, 11*i, 28, 4, -90, WIND)
    sweep([(-49, 0, .6), (-9, 0, 8), (31, 0, 6)], MINT, 7)
    plaque([(11, 23), (48, 0), (12, -23), (21, 0)], WIND, 10, center=(30, 0))
    gleam(28, 0, 7)


def glass_spark():
    comet(FIRE)
    with pose(8, 7, 39):
        plaque([(0, 39), (16, 4), (0, -30), (-16, 4)], SUN, 1, .84, 11)
        cut(0, 5, 6, 23, FIRE, 11)
        flash(0, 6, 22, SUN, 15, waist=.21)
        gleam(0, 6, 16, WHITE, 26)
    cut(-19, 23, 5, 13, SUN, 4, 40)
    cut(32, -14, 4, 12, SUN, 3, 34)


def still_point():
    shield(IVORY, [(0, 43), (37, 22), (37, -22), (0, -43), (-37, -22), (-37, 22)])
    for a in range(0, 360, 90):
        with pose(turn=a):
            arc(0, 0, 21, 21, 2, GOLD, 15, 12, 66)
            cut(0, 25, 5, 12, IVORY, 17)
    boss(0, 0, 12, MINT, 16)


def moon_current():
    curl(5, 10, 28, 14, -224, 10, SEA, 0, 30)
    curl(4, 10, 28, 14, -195, 3, SURF, 5, 20)
    gleam(15, 15, 12)
    sweep([(-41, -21, .5), (-22, -31, 5), (0, -28, 8),
           (23, -19, 5), (43, -15, .5)], SURF, 7)
    lancet(4, -32, 27, 4, 66, SEA)


def fold_inward():
    for s in SIGNS:
        with local(scale=(s, 1, 1)):
            sweep([(35, 32, 1), (30, 19, 9), (16, 0, 11),
                   (30, -19, 9), (35, -32, 1)], WIND)
            cut(36, 0, 5, 13, MINT, 0, 90)
    cut(0, 0, 5, 44, MINT, 9)
    gleam(0, 0, 9)


def binary_flare():
    arc(0, 0, 43, 21, 2.4, FIRE[0], -6, turn=-35)
    for s in SIGNS:
        x, z = s*16, s*12
        radius = 26+5*s
        flash(x, z, radius, SUN, 0, 8, waist=.44)
        boss(x, z, radius*.41, SUN, 11)
        gleam(x, z, .43*radius, WHITE)


def far_door():
    with pose(-2, 1):
        arc(0, -29, 34, 11, 2.8, GOLD, -3)
        arc(0, -29, 43, 16, 1.2, HOT, -3)
        plaque([(-23, -28), (-23, 32), (23, 32), (23, -28)], IVORY)
        plaque([(-18, -27), (-18, 26), (18, 26), (18, -27)], NIGHT, 7)
        with pose(-7, 0, h=16):
            plaque([(-13, 30), (10, 40), (10, -37), (-13, -28)], IVORY)
            cab(3, -3, 4, WIND, 8)
        gleam(13, 5, 10, SEAFOAM)


def tidal_lens():
    drop(0, -10, 29)
    arc(0, -9, 43, 15, 3, ICE, 27)
    arc(0, -9, 47, 19, 1.2, SILVER, -10)
    boss(0, -9, 13, NIGHT, 27)
    gleam(0, -8, 11, WHITE, 42)
    for s in SIGNS:
        cut(37*s, 12, 3, 9, SURF, 5)


def orbital_fault():
    arc(0, 0, 34, 34, 5, WIND[2], -12)
    arc(0, 0, 46, 14, 2.6, SEAFOAM, -6, turn=-25)
    for a in (0, 180):
        with pose(turn=a):
            plaque([(17, 47), (-24, -6), (0, -5), (14, 2), (-2, 5)],
                   WIND, 2, center=(-3, 10))
            cut(-26, 20, 5, 12, MINT, 6, 14)
    flash(0, 0, 25, MINT, 12, 16, waist=.27)
    gleam(0, 0, 12, WHITE, 25)


def corona():
    spokes(0, 0, 46, 12, [SUN, FIRE], bend=6)
    disc(O, 26, 7, [FIRE[3], GOLD, FIRE[2]], 32)
    arc(0, 0, 23, 23, 5, AMBER, 8)
    arc(0, 0, 18, 18, 1.8, HOT, 10)
    gleam(-15, 15, 10, HOT)


def parallax():
    for i in range(3):
        with pose(0, -17+15*i, h=i*8):
            plaque([(-41, 0), (0, 23), (41, 0), (0, -23)],
                   [BARK, METAL, IVORY][i], bevel=.78)
    cut(0, 13, 11, 25, NIGHT, 23, 90)
    cut(0, 13, 6, 15, MINT, 30, 90)
    gleam(0, 13, 7)


# Hearthdruid. Buds open from a low cup. Mending magic carries a golden pulse.
def ember_seed():
    with pose(turn=29):
        sweep([(-14, -43, .5), (1, -28, 4), (0, -9, 6), (0, 7, 3)], SUN)
        for s in SIGNS:
            leaf(0, -12, 41, 12, 53*s, FIRE, bend=5*s)
        drop(0, 19, 16, SUN, 2, 180)
        gleam(-3, 21, 10, HOT)
        lancet(-15, -12, 22, 4, -150, FIRE)


def cup(x, z, r, color):
    with pose(x, z, scale=r/34, tilt=10):
        lathe([(-30, 18), (-26, 19), (-22, 8), (-15, 6), (-12, 12),
               (-7, 22), (2, 30), (13, 33), (17, 35), (17, 30), (10, 26)],
              [GOLD, GLINT, BRASS, GOLD, GOLD, color[2], color[0], GOLD, GLINT, color[3]],
              24, .69)
        for s in SIGNS:
            leaf(0, -13, 33, 6, s*58, METAL, 21, -s*10)


def rain_cup():
    cup(0, -13, 37, SEA)
    drop(0, 19, 14, SURF, 2)
    boss(0, -13, 12, FERN, 32, 12)
    cross(0, -13, 10, IVORY, 43)
    for s in SIGNS:
        cut(25*s, 20, 3.8, 11, SEA, 3, 14)


def barklace():
    with pose(turn=28):
        for s in SIGNS:
            sweep([(s*24, -31, 1), (s*21, -15, 8), (-s*12, 12, 6),
                   (-s*23, 36, .5)], BARK, -4+s*4)
            leaf(s*19, -6, 32, 9, s*14, FERN, 1, -s*5)
        leaf(0, -27, 74, 16, 0, LEAF, 7, 1)
        cut(0, -25, 6, 21, METAL, 10)
        gleam(3, 20, 7)


def hearth_mat():
    plaque([(-30, 5), (0, 29), (30, 5), (30, -24), (0, -38), (-30, -24)], BARK)
    sweep([(-45, -1, 1), (-25, 14, 8), (0, 35, 10),
           (25, 14, 8), (45, -1, 1)], IVORY, 7)
    for s in SIGNS:
        leaf(0, -24, 28, 9, s*48, IVORY, 9, -s*11)
    drop(0, -8, 10, SUN, 13)
    gleam(1, -10, 7, HOT)


def coal_fan():
    with pose(1, -27, -10):
        for j in (-2, 2, -1, 1, 0):
            leaf(0, 0, 74-8*abs(j), 14, 25*j, SUN if j%2 == 0 else FIRE,
                 5-abs(j)*5, j*2)
        cab(0, 0, 14, FIRE, 14)
        gleam(0, 0, 7, HOT)
        for s in SIGNS:
            lancet(s*10, 4, 29, 6, s*89, METAL, 11)


def dewfall():
    arc(-3, -23, 37, 13, 3, ICE, -5)
    arc(-3, -23, 24, 8, 2, SEAFOAM, -4)
    for i in (-1, 0, 1):
        drop(22*i-4, -9+8*abs(i), 16 if not i else 8, SEA if not i else SURF, 2, 19)
        lancet(22*i+5, 16, 28-abs(i)*12, 3.5, 19, SURF)
    gleam(-7, -21, 9)


def vine_latch():
    curl(5, 6, 7, 181, 396, 8, LEAF, end=39)
    sweep([(19, -29, 7), (-14, -30, 9), (-42, -16, 1)], FERN, 1)
    leaf(-15, -31, 33, 10, -38, LEAF, 6, -6)
    for x, z, a in [(29, 9, 57), (-17, 16, -24), (22, -24, 124)]:
        lancet(x, z, 17, 6, a, METAL, 6, -4)
    cab(4, 4, 8, LEAF, 8)


def fresh_start():
    curl(0, 0, 36, -79, -274, 6.5, IVORY, end=33)
    plaque([(4, 18), (-22, 29), (4, 46), (0, 34)], IVORY, 4, center=(-6, 32))
    cross(0, 0, 18, IVORY)
    leaf(-20, -14, 34, 9, -28, LEAF, 3, 6)
    gleam(4, 2, 8, HOT)


def sun_cupping():
    spokes(0, 13, 32, 8, [FIRE, SUN])
    boss(0, 13, 21, SUN, 2)
    for s in SIGNS:
        sweep([(0, -32, 6), (s*20, -26, 10), (s*34, -13, 7),
               (s*42, 6, 1)], SUN, 5)
    cross(0, -16, 13, IVORY, 14)
    gleam(-5, 17, 8, WHITE)


def spring_table():
    arc(0, -18, 42, 15, 2.5, ICE, -8)
    arc(0, -18, 32, 9, 2, SEAFOAM, -5)
    for i in (-2, 2, -1, 1, 0):
        leaf(0, -16, 61-abs(i)*7, 12, 32*i, SEA if i%2 == 0 else SURF,
             8-5*abs(i), -i*3)
    boss(0, -9, 16, FERN, 19, 12)
    cross(0, -9, 13, IVORY, 33)
    gleam(0, -7, 7, HOT, 43)


def old_orchard():
    arc(0, -29, 33, 10, 2, LIME, -9)
    for i in (-2, 2, -1, 1, 0):
        leaf(0, 0, 45, 13, i*43, LEAF if not i%2 else FERN, -8-abs(i)*3, -i*3)
    for s in SIGNS:
        sweep([(26*s, -36, .6), (s*5, -26, 7), (0, -9, 7),
               (s*16, 5, 4), (s*22, 21, .5)], METAL, 3)
        boss(s*29, -7, 7, SUN, 6)
    cut(0, 6, 6, 16, LEAF, 9)


def home_circle():
    arc(0, 0, 40, 40, 2.8, GOLD)
    for s in SIGNS:
        leaf(0, -36, 44, 10, s*56, LEAF, 4, -s*12)
        leaf(s*28, -23, 28, 7, s*25, METAL, -1, -s*6)
    with pose(0, 6, h=6):
        plaque([(0, 12), (10, 21), (23, 21), (31, 12), (30, 0), (0, -26),
                (-30, 0), (-31, 12), (-23, 21), (-10, 21)], IVORY, relief=12)
        cross(0, 0, 11, FERN, 14)
    cab(0, -34, 8, IVORY, 10)
    gleam(-15, 20, 9, HOT)


# Golemsmith. Hammer faces, iron pistons, pitched rivets and angular stone cuts.
def mallet(paint, handle, head):
    lathe([(-49, 5), (-44, 9), (-39, 8), (-35, 6), (-4, 6), (0, 9), (24, 9)],
          [GOLD, GLINT, BRASS, handle, GOLD, BRASS], 12)
    for i in range(4):
        with pose(0, -32+i*8, -14):
            lathe([(-2, 6.5), (1, 6.5)], GOLD, 12)
    with pose(0, 20, 90):
        lathe([(-35, 14), (-31, 19), (-23, 19), (-20, 15), (20, 15),
               (23, 19), (31, 19), (35, 14)],
              [paint[1], paint[0], BRASS, paint[2], BRASS, paint[0], paint[1]], 8, 0,
              phase=.5)
    cab(0, 20, 13, head, 17)
    gleam(-3, 22, 6, HOT)


def forge_tap():
    curl(-1, -3, 44, -169, 148, 4, FIRE)
    with pose(turn=43, tilt=9, twist=-13):
        mallet(SUN, BARK[1], FIRE)
    flash(36, -20, 11, SUN, 5)


def cairn_toss():
    comet(FERN)
    with pose(15, 13, 30, 2, tilt=12):
        plaque([(-22, 12), (-7, 25), (16, 20), (26, 4), (19, -20),
                (-5, -24), (-24, -10)], LEAF, relief=15)
        stroke([(-22, 4), (0, 1), (23, 9)], [1, 4, 1], BARK[2], 14)
        cut(0, 2, 5, 12, GLINT, 17)
    cut(-19, -10, 7, 11, LEAF, 0, 34)
    cut(-31, 5, 6, 8, BARK, 1, 38)


def quench():
    drop(0, 9, 20)
    with pose(0, -21, tilt=6):
        lathe([(-19, 25), (-14, 28), (-6, 14), (3, 22), (12, 35), (16, 35)],
              [SILVER, NIGHT[1], NIGHT[0], SEA[2], PEARL], 8, .91, phase=.5)
        cab(0, 1, 9, SEA, 22)
    for s in SIGNS:
        sweep([(s*7, -4, 2), (s*31, 2, 6), (s*36, 16, .6)], SURF)
        cut(s*29, 22, 3, 7, SEA, 0, 25*s)


def set_golem():
    plaque([(-30, 29), (30, 29), (41, -7), (21, -36), (-21, -36), (-41, -7)],
           IVORY, bevel=.74, relief=13)
    for s in SIGNS:
        with local(scale=(s, 1, 1)):
            plaque([(3, 4), (31, 13), (24, -8), (6, -11)], NIGHT, 13, center=(16, 0))
            cut(16, 0, 3, 10, ICE, 20, 72)
            cut(25, -19, 6, 15, METAL, 11, 33)
    cab(0, 26, 12, MINT, 12, 1.55)
    for x in (-9, 0, 9):
        cut(x, -25, 4, 9, NIGHT, 9)


def furnace_rail():
    with pose(turn=38):
        for s in SIGNS:
            sweep([(s*18, -41, 5), (s*14, 0, 6), (s*10, 38, 3)], SUN)
        for i in range(3):
            cut(0, -19+17*i, 4, 24-2*i, FIRE, -6, 90)
        cut(0, 4, 5, 41, HOT, 7)
        flash(0, 22, 23, SUN, 8, waist=.31)
        gleam(0, 23, 11, HOT)


def runic_plate():
    shield(LEAF, [(-28, 33), (28, 33), (41, -13), (0, -42), (-41, -13)], FERN)
    stroke([(-5, -20), (-12, 10), (13, 15), (-1, 1), (10, -8), (-5, -20)],
           [4, 5, 4.5, 4, 3.8, 3], NIGHT[3], 16)
    stroke([(-5, -20), (-12, 10), (13, 15), (-1, 1), (10, -8), (-5, -20)],
           2.2, HOT, 20)
    for s in SIGNS:
        cab(26*s, -8, 5, IVORY, 12)


def hydraulic_draw():
    for s in SIGNS:
        with pose(turn=90-90*s):
            sweep([(31, -3, .5), (37, 12, 5), (26, 20, 9), (-19, 20, 8)], SEA)
            plaque([(-11, 38), (-42, 18), (-9, 2), (-15, 20)],
                   SURF, 4, center=(-23, 19))
    cut(0, 0, 7, 16, METAL, 6, 64)
    gleam(0, 0, 7)


def hammer_vault():
    arc(-14, -17, 36, 14, 3, GOLD, -3, turn=38)
    arc(-18, -23, 29, 9, 1.8, HOT, -3, turn=38)
    with pose(turn=50, scale=.91, tilt=-13, twist=14):
        mallet(IVORY, NIGHT[1], MINT)
    lancet(-4, 26, 28, 5, -113, IVORY, -3)


def tempered_burst():
    flash(0, 0, 47, FIRE, 0, 0, 8, .53)
    flash(0, 0, 40, SUN, 12, 0, 4, .44)
    boss(0, 0, 15, FIRE, 27, 8)
    gleam(0, 0, 13, HOT, 43)
    for i in range(4):
        with pose(turn=i*90+22):
            cut(0, 36, 3, 8, SUN)


def quarry_drop():
    arc(0, -23, 42, 15, 2.6, LIME, -6)
    for s in SIGNS:
        cut(s*25, 15, 4, 18, FERN, -4)
    plaque([(-35, -11), (-20, 4), (20, 4), (35, -11), (24, -27), (-24, -27)],
           FERN, 2, .78, 13, (0, -11))
    cut(0, 24, 8, 23, LEAF, 5)
    plaque([(-21, 21), (0, 14), (21, 21), (0, -7)], LEAF, 15, center=(0, 9))
    gleam(0, -16, 10, HOT)


def steam_valve():
    arc(0, -8, 29, 29, 6, SEA[0])
    arc(0, -8, 23, 23, 2, SILVER)
    for s in SIGNS:
        cut(37*s, -8, 4, 10, SURF, 2, 90)
        curl(s*19, 29, 10, -s*170, s*167, 3, SURF, -5, 14)
    stroke([(0, 19), (0, 36)], 5, GOLD)
    cut(0, 34, 6, 23, SEA, 4, 90)
    lancet(-6, -15, 37, 6, 39, SURF, 4)
    boss(0, -8, 9, IVORY, 10, 10)


def recast():
    for a in (0, 180):
        with pose(turn=a):
            curl(0, 0, 37, -96, 142, 6, IVORY)
            plaque([(10, 16), (39, 4), (34, 35), (27, 24)],
                   IVORY, 5, center=(29, 17))
    with pose(turn=15):
        plaque([(-16, 9), (0, 19), (16, 9), (16, -9), (0, -19), (-16, -9)], METAL)
        cut(0, 0, 8, 14, MINT, 7)
        gleam(0, 0, 6)


# Briarhex. Hooked tips, split thorns and twin drops.
def thorn_lash():
    sweep([(-36, -34, .6), (-16, -24, 6), (-7, -6, 13), (-5, 12, 13),
           (8, 24, 10), (34, 32, 1)], LEAF)
    for x, z, a in [(-14, -22, -61), (-5, -9, 127), (-7, 9, -76),
                    (9, 21, 124), (6, 25, -27)]:
        lancet(x, z, 27, 9, a, LEAF, -3, -9)
        cut(x, z, 3, 5, GOLD, 7)
    gleam(3, 22, 8)


def hollow_draught():
    with pose(0, -4, 17, tilt=9):
        lathe([(-30, 13), (-24, 24), (-10, 29), (1, 25), (16, 11),
               (27, 11), (28, 16), (37, 16), (38, 11), (44, 11)],
              [SEA[2], SEA[0], SEA[2], NIGHT[0], SEA[2], GLINT, ICE, GLINT, BARK[1]], 18)
        arc(0, 0, 26, 4, 2, ICE, 23)
        drop(0, -13, 9, SURF, 29)
        gleam(-17, -8, 7, WHITE, 32)
    for i in range(2):
        boss(21+10*i, 21-9*i, 6-i*2, SURF)


def bitter_sun():
    spokes(0, 0, 45, 9, [FIRE, SUN, SUN], h=-16, bend=-9)
    plaque([(0, 28), (27, 16), (24, -9), (0, -33), (-24, -9), (-27, 16)],
           SUN, bevel=.81, relief=12)
    for s in SIGNS:
        cut(s*13, 1, 5, 12, NIGHT, 14, s*58)
        lancet(8*s, 12, 33, 7, s*55, FIRE, 10, -10*s)
    cut(0, -12, 4, 8, FIRE, 15)


def hedge_slip():
    arc(-10, -10, 30, 16, 2.8, GOLD, -3, turn=37)
    with pose(turn=42):
        sweep([(-5, -45, .6), (0, -10, 10), (0, 19, 9), (-5, 48, .6)], IVORY)
        for s in SIGNS:
            sweep([(s*25, -19, 1), (s*19, -4, 7), (0, 19, 7), (-5, 47, .5)], IVORY)
            lancet(s*13, 5, 25, 6, s*69, METAL, -7, -13*s)
        cut(0, 4, 6, 20, FERN, 9)
        gleam(0, 9, 8)


def briar_pulse():
    arc(0, 0, 30, 30, 2, FERN[0], -8)
    sweep([(-47, -3, 1), (-27, -2, 6), (-11, 26, 8), (2, -26, 9),
           (19, 11, 7), (26, -3, 5), (46, -3, .7)], LEAF)
    lancet(-12, 19, 24, 7, -4, LEAF)
    lancet(2, -22, 22, 6, 176, FERN)
    leaf(-17, -19, 22, 8, -66, METAL, -1)
    leaf(15, 19, 21, 7, 65, FERN)
    gleam(-4, 2, 8, LIME)


def sap_siphon():
    for s in SIGNS:
        with pose(turn=s*90-90):
            curl(1, 1, 41, -96, 95, 4, SURF, -4, 36)
            drop(15, 10, 18, SEA, 4, 8)
            gleam(18, 5, 8, WHITE, 24)


def foxfire():
    # A running fox in profile, with a white-hot cheek and a flaring brush.
    sweep([(-33, 28, .5), (-33, 0, 13), (-20, -19, 14),
           (0, -26, 9), (24, -23, .6)], FIRE)
    sweep([(-42, 3, 1), (-27, -16, 7), (-14, -19, 4), (0, -16, 1)], SUN, 9)
    plaque([(-19, 36), (9, 14), (26, 6), (28, -3), (43, -11),
            (21, -19), (-6, -16), (-17, 0)], SUN, 7, relief=12, center=(2, 1))
    lancet(8, 8, 28, 8, 8, FIRE, -2, 3)
    cut(-7, 15, 5, 14, FIRE, 13, -31)
    cut(16, 1, 4, 11, NIGHT, 21, -63)
    sweep([(-8, -3, 1), (9, -13, 7), (23, -15, 5), (41, -11, 1)], IVORY, 18)
    cut(40, -11, 4, 5, NIGHT, 17)
    gleam(-26, -15, 8, HOT)


def thorn_veil():
    shield(IVORY, [(0, 35), (17, 18), (43, 26), (31, -14),
                   (0, -43), (-31, -14), (-43, 26)])
    leaf(0, -24, 47, 12, 9, IVORY, 15, -6)
    for s in SIGNS:
        lancet(6*s, -23, 27, 6, 50*s, METAL, 17, -7*s)
        cut(s*24, -2, 4, 9, GOLD, 13, s*26)


def bitter_orchard():
    # A poisoned apple cradled by thorns. Old Orchard has the living tree.
    for s in SIGNS:
        orb((s*10, 0, -4), (19, 18, 25), FERN[0], 14, .6, (0, 16*s, 0))
        with local(scale=(s, 1, 1)):
            sweep([(0, -40, 1), (25, -31, 6), (38, -9, 7), (41, 15, 1)], LEAF)
            lancet(36, -17, 18, 5, -44, LEAF, 4)
    stroke([(0, 16), (-3, 27), (-10, 36)], [4, 4, 2], GOLD, 2)
    leaf(0, 23, 33, 10, 59, LEAF, 4, 9)
    for s in SIGNS:
        cut(s*11, -3, 5, 10, NIGHT, 20, s*51)
    cut(0, -14, 4, 7, LIME, 20)
    gleam(-14, 10, 6)


def spirit_flood():
    curl(3, 2, 10, 195, 404, 11, SEA, -4, 43)
    sweep([(-38, -20, 1), (-23, -15, 6), (4, -26, 9),
           (25, -21, 9), (38, 5, .6)], SURF, 7)
    drop(-1, 6, 15, SURF, 3, 22)
    for s in SIGNS:
        cut(s*6, 5, 2.3, 5, INK, 18, s*13)
    gleam(-24, 16, 8)


def ash_harvest():
    with pose(turn=39):
        lathe([(-48, 4), (-42, 7), (-35, 6), (16, 6), (22, 8), (36, 6)],
              [GOLD, BRASS, AMBER, BRASS, FIRE[0]], 10)
        sweep([(11, 21, 6), (-4, 30, 10), (-26, 23, 14), (-38, 6, 9),
               (-41, -22, 1)], SUN, 5)
        cab(0, 24, 10, FIRE, 10)
        cut(0, -23, 5, 15, FIRE, 4, 88)
    curl(0, 0, 39, 84, 112, 5, FIRE)
    gleam(-8, 34, 9, HOT)


def pale_bargain():
    cut(0, 0, 6, 44, IVORY)
    cut(0, -34, 5, 22, METAL, 3, 90)
    cut(0, 19, 6, 40, IVORY, 4, 80)
    cab(0, 19, 9, MINT, 7)
    for s in SIGNS:
        with pose(s*26, s*5):
            for side in SIGNS:
                stroke([(0, 17), (side*15, -10)], 1.8, GOLD)
            with pose(0, -10, tilt=9):
                lathe([(-11, 4), (-8, 12), (-1, 17), (3, 18)],
                      [GOLD, IVORY[0], GLINT], 12)
            cut(0, -26, 4, 6, MINT, 0)


# Galeblade. Forked feathers, diagonal hilts and sharp, trailing wakes.
def wind_step():
    with pose(turn=54):
        sweep([(-2, -46, .5), (1, -8, 6), (0, 17, 9), (-6, 48, .7)], MINT, 7)
        for i in range(3):
            leaf(0, 20-i*14, 37-i*4, 9-i, -116, WIND, 1, -5)
            lancet(0, 24-i*15, 25-i*4, 6, 128, WIND, 2, 6)
        cut(0, 4, 2, 29, WHITE, 13)
    for i in range(2):
        lancet(5-i*10, -20-i*9, 43-i*8, 4-i, -83, MINT, -5)


def crescent_cut():
    sweep([(-42, -21, .5), (-15, -25, 7), (11, -16, 13), (28, 8, 11),
           (29, 37, .5)], SEA)
    sweep([(-33, -11, 1), (-9, -9, 4), (7, 7, 6), (18, 38, .5)], SURF)
    for j in range(2):
        cut(-26+10*j, 13+5*j, 3, 14, ICE, 1, 34)
    gleam(22, -9, 10)


def gleam_knife():
    with pose(turn=42):
        lathe([(-49, 4), (-44, 8), (-39, 6), (-14, 6), (-10, 9)],
              [GOLD, BRASS, NIGHT[1], GLINT])
        quill([(0, 0, -11, 9, 4), (0, 0, 0, 15, 9), (-2, 0, 26, 11, 6),
               (3, 0, 48, .7, .7)], SUN)
        stroke([(0, -10), (0, 6), (1, 33)], [1, 2, .4], HOT, 9)
        for s in SIGNS:
            sweep([(0, -12, 5), (s*15, -10, 5), (s*26, -1, .6)], IVORY, 6)
        cab(0, -11, 9, FIRE, 11)
        gleam(-9, 21, 12, HOT)
    lancet(-9, 34, 29, 3, -120, FIRE)
    lancet(33, 6, 29, 3, -162, FIRE)


def feint():
    # A divided duelist's visor.
    for s in SIGNS:
        with pose(s*15, s*6, -s*10):
            plaque([(-s*14, 18), (s*24, 27), (s*16, -12), (-s*12, -32)],
                   IVORY if s > 0 else METAL, relief=10)
            cut(s*2, 2, 5, 14, NIGHT, 11, s*61)
            cut(s*2, 2, 2, 8, SEAFOAM, 15, s*61)
    gleam(0, 30, 10)


def gale_push():
    for x, paint in [(-23, MINT), (11, WIND)]:
        plaque([(x-20, 33), (x+2, 33), (x+36, 0), (x+2, -33),
                (x-20, -33), (x+7, 0)], paint, bevel=.81, relief=12, center=(x+14, 0))
    cut(-30, 0, 4, 16, WIND, 1, 90)
    gleam(25, 0, 8)


def rill_slash():
    with pose(turn=45):
        sweep([(-3, -48, .6), (0, -19, 8), (9, 8, 14),
               (8, 25, 9), (0, 48, .6)], SEA)
        sweep([(-19, -36, .6), (-17, -10, 6), (-25, 9, 8), (-35, 18, .4)], SURF)
        sweep([(11, -35, 1), (23, -13, 5), (28, 4, 1)], SURF)
        gleam(5, 13, 10)


def red_wake():
    for j in range(3):
        with pose(turn=44, h=5-j*6):
            offset = (j-1)*21
            length = 46-abs(j-1)*10
            sweep([(offset-9, -length, .5), (offset-4, -10, 6),
                   (offset, 8, 10), (offset-10, length, .6)], SUN if j == 1 else FIRE)
    gleam(9, 8, 9, HOT)


def second_shadow():
    arc(0, -20, 41, 15, 2.4, GOLD, -7)
    for s in SIGNS:
        with pose(s*16, -s*4, 15, h=s*10):
            plaque([(-17, 8), (2, 36), (21, 12), (19, -13), (0, -31), (-22, -17)],
                   IVORY if s == 1 else BARK, relief=12)
            plaque([(-11, 4), (2, 18), (13, 1), (0, -22)], NIGHT, 12)
            cut(1, -2, 3, 9, SEAFOAM, 20, 82)
    gleam(22, 24, 7)


def tempest_finish():
    curl(1, -2, 6, -40, 447, 10, WIND, -4, 39)
    sweep([(-39, -28, .4), (-11, -23, 7), (15, -12, 12),
           (32, 7, 10), (34, 33, .6)], MINT, 8)
    sweep([(-42, 16, .6), (-21, 33, 6), (0, 38, 4), (19, 34, 1)], WIND, 2)
    cut(5, 1, 5, 17, WHITE, 13, 30)
    gleam(4, 2, 11)


def silver_undertow():
    with pose(turn=-20):
        curl(-9, -1, 17, 110, 228, 9, SEA, -2, 36)
        sweep([(-34, 19, 3), (-14, 27, 11), (11, 24, 7), (44, -3, .7)], SURF)
        sweep([(-15, -19, 2), (9, -18, 7), (30, -10, 1)], SEA)
        plaque([(-23, 1), (11, 7), (-7, -21), (-14, -8)], SURF, 8, center=(-6, -4))
        gleam(-24, 22, 9)


def daybreak_wheel():
    for a in range(0, 360, 90):
        with pose(turn=a):
            sweep([(-12, 13, 4), (-5, 29, 11), (10, 38, 6), (28, 38, .6)], SUN)
            lancet(-6, 13, 25, 5, 24, FIRE, 1)
    arc(0, 0, 19, 19, 5, AMBER, 8)
    arc(0, 0, 14, 14, 1.8, HOT, 9)
    gleam(-13, 14, 9, HOT)


def clean_exit():
    arc(-14, 0, 20, 41, 5, GOLD, -4, turn=8)
    arc(-14, 0, 15, 36, 1.8, HOT, 0, turn=8)
    for i in (-1, 1):
        cut(-10, i*13, 3.5, 18, IVORY, 4, 90)
    sweep([(-43, 0, 1), (2, 0, 7), (30, 0, 7)], IVORY, 9)
    plaque([(11, 29), (48, 0), (11, -29), (20, 0)], IVORY, 13, center=(29, 0))
    gleam(29, 0, 8, WHITE)



# Recessed enamel, reflected light, narrow chased gold and a pair of jeweled clasps.
# Colors are in the same display space as the atelier exposure.
DYES = {
    "Solar": ("0c1a21", "a51224", "ff4308", "ffb84d"),
    "Tide": ("050f26", "073595", "009bff", "4fd8ff"),
    "Gale": ("0f0b2b", "5218a3", "993cff", "b892ff"),
    "Root": ("061b26", "026033", "25cf56", "6de27f"),
    "Utility": ("0b202c", "63402b", "df862a", "f4d89e"),
}


def enamel(k, way):
    base, shade, glow, fire = [np.array(list(bytes.fromhex(c)), "f") for c in DYES[way]]
    y, x = np.indices((CELL*k, CELL*k), dtype="f")
    x, y = (x+.5)/k-64, (y+.5)/k-64
    r, a = np.hypot(x, y), np.arctan2(y, x)
    light = np.clip(.57-.007*x-.009*y, 0, 1)
    pool = np.clip(1-((x+10)**2+(y+17)**2)/4900, 0, 1)
    rgb = base + (.63*pool)[:, :, None]*shade
    rays = (.5+.5*np.cos(23*a+2*np.sin(7*a)+r*.062))**6
    wash = (.09*rays+.08*light)*np.exp(-((r-37)/14)**2)
    wash += (.10+.35*(1-light))*np.exp(-((r-49)/3.2)**2)
    rgb += wash[:, :, None]*glow
    cabinet.paint(rgb, abs(r-50.4) < .33, .57*fire)
    cabinet.paint(rgb, r > 52.3, [5, 11, 22])
    gilt = (.46+.22*np.cos(2*a-1.6)+.14*np.sin(6*a)+.17*light)
    gilt += .47*(.5+.5*np.cos(6*a+1.6))**13
    metal = gilt[:, :, None]*[238, 158, 66]+[22, 8, 3]
    cabinet.paint(rgb, abs(r-53.6) < .64, metal*.77)
    cabinet.paint(rgb, abs(r-56.6) < 1.94, [86, 39, 23])
    cabinet.paint(rgb, abs(r-56.9) < 1.21, metal)
    cabinet.paint(rgb, abs(r-57.8) < .43, metal*1.2+[22, 20, 17])
    cabinet.paint(rgb, abs(r-55.6) < .42, [42, 24, 23])
    ticks = abs(np.sin(a*16))*3.6+abs(r-51.2)
    cabinet.paint(rgb, ticks < 1.27, metal*.79)
    for u, v, size in ((x, y, 4.9), (y, x, 3.8)):
        d = abs(abs(u)-55.2)*1.12+abs(v)*.71
        cabinet.paint(rgb, d < size+.8, [39, 19, 20])
        cabinet.paint(rgb, d < size, [255, 195, 91])
        cabinet.paint(rgb, d < size*.69, [71, 27, 16])
        cabinet.paint(rgb, d < size*.49, fire if way != "Utility" else [74, 248, 215])
        cabinet.paint(rgb, (v < 0) & (d < size*.46), [255, 255, 216])
    return rgb, glow, fire, x, y, r


def sparks(rgb, x, y, ink, index):
    # Small groups of floating flecks on opposite arcs, clear of the command bar corners.
    for j in range(9):
        a = (index*2.39+j*.33+(j//5)*1.7)
        dx = x-(39+8*sin(j*8+index))*sin(a)
        dy = y-(39+8*sin(j*8+index))*cos(a)
        width = 1.4 if j%5 == 0 else .45+.45*(1+sin(index+j))
        mask = np.abs(dx)+np.abs(dy)*(.47 if j%5 == 0 else .91)
        cabinet.paint(rgb, mask < width, ink*(1.55 if j%5 == 0 else .89))
        rgb += (.43*np.exp(-(dx**2+dy**2)/(6*width)))[:, :, None]*ink


def develop(shot, frame, k, index):
    well, glow, fire, x, y, r = frame
    alpha = shot[:, :, 3]
    assert alpha[r > 50].max() < .02, index
    rgb = well.copy()
    sparks(rgb, x, y, fire, index)
    ink = shot[:, :, :3]
    ink = np.clip(ink + .25*(ink-ink.max(axis=2, keepdims=True)), 0, 1)
    broad = cabinet.soften(alpha, 6*k, 3)
    shade = np.roll(cabinet.soften(alpha, 2*k, 2), 3*k, axis=0)
    gate = np.clip((52.3-r)/6, 0, 1)
    rgb += (broad*gate*.76)[:, :, None]*glow
    rgb *= (1-.93*shade*gate)[:, :, None]
    # Keep tinted emission close to the bright ridges so gaps survive minification.
    brights = np.clip((ink.mean(axis=2)-.62)*3, 0, 1)
    bloom = cabinet.soften(brights, 3*k, 2)*.49+cabinet.soften(brights, k)*.18
    rgb = rgb*(1-alpha[:, :, None])+ink*255
    rgb += (gate*bloom*(1-.65*alpha))[:, :, None]*fire
    coverage = (r < 60).astype("f")
    packed = np.dstack((np.clip(rgb, 0, 255), np.ones_like(r)*255))*coverage[:, :, None]
    tile = packed.reshape(CELL, k, CELL, k, 4).mean(axis=(1, 3))
    tile[:, :, :3] *= 255/np.maximum(tile[:, :, 3:], 1)
    return np.clip(np.rint(tile), 0, 255).astype("u1")


def studio(draft):
    scene = cabinet.studio(draft)
    for obj in scene.objects:
        if obj.type == "MESH":
            obj.hide_render = True
    scene.cycles.samples = 6 if draft else 96
    scene.view_settings.exposure = -1.23
    finishes = [atelier.material(i) for i in range(len(SURFACES))]
    for i in (2, 3):
        shader = finishes[i].node_tree.nodes["Principled BSDF"]
        shader.inputs["Emission Strength"].default_value = 1.26
    return scene, finishes


def sculpt(draw, index, slot, finishes):
    name = f"{index+32:03d} {draw.__name__}"
    with local(actor=name):
        draw()
    castings = BATCH.pop(name)
    radius = max((x*x+z*z)**.5 for group in castings.values() for (x, _, z), *_ in group)
    factor = 48.5/(radius*64)
    group = bpy.data.collections.new(name)
    bpy.context.scene.collection.children.link(group)
    for surface, corners in castings.items():
        obj = atelier.cast(name, corners, finishes[surface])
        bpy.context.scene.collection.objects.unlink(obj)
        group.objects.link(obj)
        obj.scale = (factor,)*3
        obj.location = (2*(slot%4)-3, 0, 2-2*(slot//4))
    return group


def cell(i, columns=COLS, edge=CELL):
    x, y = i%columns*edge, i//columns*edge
    return np.s_[y:y+edge, x:x+edge]


def sitting(scene, finishes, k, row, models, ways):
    groups = [sculpt(draw, row*COLS+i, i, finishes) for i, draw in enumerate(models)]
    # Only the owned preview is used for Cycles exposures, as in the item cabinet.
    shot = cabinet.exposure(scene, PREVIEW, CELL*4*k, CELL*3*k, 8)
    tiles = []
    frames = {way: enamel(k, way) for way in set(ways)}
    for i, way in enumerate(ways):
        tile = develop(shot[cell(i, 4, CELL*k)], frames[way], k, row*COLS+i)
        tiles.append(tile)
    for group in groups:
        group.hide_render = True
    return np.hstack(tiles)



MODELS = (
    (cinder_bell, stone_vow, crosswind_bash, keep_watch, kiln_arc, gate_weight,
     rebuff, rallying_step, resonant_furnace, keystone, high_reversal, last_rampart),
    (astral_thread, slip_horizon, glass_spark, still_point, moon_current, fold_inward,
     binary_flare, far_door, tidal_lens, orbital_fault, corona, parallax),
    (ember_seed, rain_cup, barklace, hearth_mat, coal_fan, dewfall,
     vine_latch, fresh_start, sun_cupping, spring_table, old_orchard, home_circle),
    (forge_tap, cairn_toss, quench, set_golem, furnace_rail, runic_plate,
     hydraulic_draw, hammer_vault, tempered_burst, quarry_drop, steam_valve, recast),
    (thorn_lash, hollow_draught, bitter_sun, hedge_slip, briar_pulse, sap_siphon,
     foxfire, thorn_veil, bitter_orchard, spirit_flood, ash_harvest, pale_bargain),
    (wind_step, crescent_cut, gleam_knife, feint, gale_push, rill_slash,
     red_wake, second_shadow, tempest_finish, silver_undertow, daybreak_wheel, clean_exit),
)


def role(rule):
    """The main action, with displacement taking priority over incidental damage."""
    ops = rule[13::2]
    for code, action in ((9, "Cairn"), (6, "Blink"), (5, "Pull"), (4, "Push")):
        if code in ops:
            return action
    if 1 in ops:
        if 2 in ops:
            return "Siphon"
        if rule[9] in (1, 2, 3):
            return "Burst"
        return "Strike" if rule[4] <= 3 or rule[7] == 2 else "Projectile"
    if 2 in ops:
        return "Heal"
    return "Ward" if 3 in ops else "Cleanse"


def catalog():
    rows = re.findall(r"\[([0-9, ]+)\], // (\d+)", WAYS.read_text())
    titles = re.findall(r'<title>([^<]+)</title>.*?id="s(\d+)"', NAMES.read_text(), re.S)
    assert len(rows) == len(titles) == ROWS*COLS
    result = {}
    for i, ((values, key), (name, number)) in enumerate(zip(rows, titles)):
        rule = [int(n) for n in values.split(",")]
        row, col = divmod(i, COLS)
        assert len(rule) == 21 and key == number == str(i+32)
        assert MODELS[row][col].__name__ == name.lower().replace(" ", "_"), name
        result[key] = dict(atlas=ATLAS.name, col=col, row=row, cols=COLS, rows=ROWS,
                           name=name, order=ORDERS[row], element=ELEMENTS[rule[5]], role=role(rule))
    return result


def render(entries, draft):
    scene, finishes = studio(draft)
    rows = []
    for row, models in enumerate(MODELS):
        ways = [entries[str(32+row*COLS+i)]["element"] for i in range(COLS)]
        print(f"Cycles | {ORDERS[row]} | {scene.cycles.samples} samples", flush=True)
        tiles = sitting(scene, finishes, 2 if draft else 4, row, models, ways)
        rows.append(tiles)
    return np.vstack(rows)


# Native proofs above, actual combat-bar footprints below.
PAGE_W, TOP, PITCH, STEP = 1744, 99, 212, 140
FOOT = TOP + ROWS*PITCH
PAGE_H = FOOT + 247
PAPER, GILT, HAIRLINE = (255, 234, 196), (223, 172, 92), (118, 86, 51)
SLATE = (6, 18, 30)


def native(i):
    row, col = divmod(i, COLS)
    return 32 + STEP*col + STEP//2, TOP + row*PITCH + 35


def small(i):
    row, col = divmod(i, COLS)
    return 217 + row//3*847 + 52*col, FOOT + 61 + row%3*57


def divider(page, k, y, gap):
    mid = PAGE_W//2
    for s in SIGNS:
        left, right = sorted((mid+gap*s, mid+(mid-54)*s))
        page[k*y:k*y+2, k*left:k*right] = HAIRLINE
        for x in (left, right):
            star(page, k, x, y, 4, 6, GILT)


def header(page, k):
    inscription(page, k, 175, 43, "SOLVANE", 42, PAPER, True, 6)
    inscription(page, k, 175, 74, "THE SIX ORDERS", 15, GILT, False, 4)
    star(page, k, 337, 52, 8, 15, GILT)
    inscription(page, k, 559, 43, "Spellbook", 36, PAPER)
    inscription(page, k, 559, 74, "72 ACTIVE SPELLS   /   128 PX", 14, GILT, False, 2)
    for i, (way, colors) in enumerate(DYES.items()):
        x = 861+184*i
        color = list(bytes.fromhex(colors[3]))
        star(page, k, x-53, 56, 10, 14, color)
        inscription(page, k, x+12, 57, way, 22, color)
    for i, order in enumerate(ORDERS):
        y = TOP+i*PITCH+17
        divider(page, k, y, 135)
        inscription(page, k, PAGE_W//2, y, order, 24, GILT, True, 2)
        inscription(page, k, 125+i//3*847, FOOT+83+i%3*57, order, 20, PAPER)
    divider(page, k, FOOT+30, 190)
    inscription(page, k, PAGE_W//2, FOOT+30, "COMBAT BAR   /   44 PX", 18, GILT, False, 3)


def proof_icon(tile, size):
    """Integrate pixel coverage in premultiplied color at the exact requested size."""
    alpha = tile[:, :, 3:]/255.
    opaque = tile[:, :, :3]*alpha+SLATE*(1-alpha)
    if size != CELL:
        bounds = np.linspace(0, CELL, size+1)
        offsets = np.arange(CELL)
        spans = np.diff(np.clip(bounds[:, None]-offsets, 0, 1), axis=0)*size/CELL
        opaque = np.stack([spans @ c @ spans.T for c in opaque.transpose(2, 0, 1)], axis=2)
    return np.rint(opaque).astype("u1")


def proof_box(i, size):
    x, y = native(i) if size == CELL else small(i)
    return np.s_[y:y+size, x-size//2:x+size//2, :3]


def contact_sheet(atlas, entries):
    k = 2
    page = np.empty((PAGE_H*k, PAGE_W*k, 3), "f")
    page[:] = SLATE
    y, x = np.ogrid[:TOP*k, :PAGE_W*k]
    halo = np.exp(-((x/k-350)/725)**2-(y/k/76)**2)
    page[:TOP*k] += halo[:, :, None]*[9, 40, 42]
    header(page, k)
    for i, entry in enumerate(entries.values()):
        x, y = native(i)
        name, way = entry["name"], entry["element"]
        inscription(page, k, x, y+141, name, 15 if len(name) < 15 else 14, PAPER)
        label = f"{32+i}   /   {entry['role'].upper()}"
        inscription(page, k, x, y+160, label, 11, list(bytes.fromhex(DYES[way][3])), False, 1)
    rgb = page.reshape(PAGE_H, k, PAGE_W, k, 3).mean(axis=(1, 3))
    proof = np.full((PAGE_H, PAGE_W, 4), 255, "u1")
    proof[:, :, :3] = np.rint(rgb).astype("u1")
    for i in range(COLS*ROWS):
        for size in (CELL, BAR):
            proof[proof_box(i, size)] = proof_icon(atlas[cell(i)], size)
    return proof


def verify_tile(tile, proof, i):
    alpha = tile[:, :, 3]
    assert not (alpha[:4].any() or alpha[-4:].any() or
                alpha[:, :4].any() or alpha[:, -4:].any()), i+32
    assert (alpha == 255).sum() > 10_800
    # OpenImageIO returns associated RGB. Only the antialiased outer edge rounds twice.
    pixels = tile.astype("f")
    pixels[:, :, :3] *= 255/np.maximum(pixels[:, :, 3:], 1)
    for size in (CELL, BAR):
        actual = proof[proof_box(i, size)]
        expected = proof_icon(pixels, size)
        assert np.max(abs(actual.astype(int)-expected)) <= 1, (i+32, size)
        center = actual[size//5:-size//5, size//5:-size//5].astype("f")
        value = center @ [.2126, .7152, .0722]
        assert np.percentile(value, 95)-np.percentile(value, 5) > 85, (i+32, size)


def verify():
    entries = json.loads(META.read_text())
    assert entries == catalog()
    assert set(entries) == {str(i) for i in range(32, 104)}
    cells = {(v["col"], v["row"]) for v in entries.values()}
    assert cells == {(i % COLS, i // COLS) for i in range(72)}
    print("72/72 IDs (32..103), 72 distinct cells, 0 missing, 0 overlaps")
    print("72 SVG titles and model names match. Elements and roles checked against ways.rs")
    for path, w, h in ((ATLAS, COLS*CELL, ROWS*CELL), (PREVIEW, PAGE_W, PAGE_H)):
        assert struct.unpack_from(">IIBB", path.read_bytes(), 16) == (w, h, 8, 6)
        print(f"{path.name} {w}x{h} RGBA8 {path.stat().st_size:,} bytes")
    assert ATLAS.stat().st_size <= LIMIT
    atlas, proof = atelier.read_png(ATLAS), atelier.read_png(PREVIEW)
    assert len({atlas[cell(i)][24:-24, 24:-24].tobytes() for i in range(72)}) == 72
    for i in range(72):
        verify_tile(atlas[cell(i)], proof, i)
    print("72 distinct centers, 4 px clear gutters, 72 native and 72 combat bar proofs")
    script = Path(__file__)
    for path in (script, ATLAS, META, PREVIEW):
        data = path.read_bytes()
        assert all(chr(n).encode() not in data for n in (8211, 8212)), path
    funcs = [node for node in ast.walk(ast.parse(script.read_text()))
             if isinstance(node, (ast.FunctionDef, ast.AsyncFunctionDef))]
    longest = max(node.end_lineno-node.lineno+1 for node in funcs)
    assert longest <= 85
    print(f"{len(funcs)} functions, longest {longest} lines, 0 forbidden dashes in 4 files")


def main():
    if "--verify" not in sys.argv:
        entries = catalog()
        atlas = render(entries, "--draft" in sys.argv)
        data = cabinet.png(atlas)
        assert len(data) <= LIMIT, len(data)
        proof = cabinet.png(contact_sheet(atlas, entries))
        ATLAS.write_bytes(data)
        PREVIEW.write_bytes(proof)
        META.write_text(json.dumps(entries, indent=2)+"\n")
    verify()


if __name__ == "__main__":
    main()
