"""Solvane | Dawnbreak Isle. Run in Blender 5.3.1 with --background --python.

Author in metres, with positive Blender Y pointing north. The GLB packer
uses the same triangles as Cycles, with a single basis change at output.
Use -- --draft for lighting studies or -- --mesh for geometry checks.
"""
import json
import random
import struct
import sys
from collections import defaultdict
from functools import lru_cache
from math import atan2, cos, hypot, pi, sin, sqrt, tau
from pathlib import Path

import bpy
import blf
import imbuf
import numpy as np
import OpenImageIO as oiio
from mathutils import Vector

OUT = Path(__file__).resolve().parents[2] / "assets/runtime"
GLB = OUT / "world_dawnbreak.glb"
META = OUT / "dawnbreak_meta.json"
SHEET = OUT / "world_dawnbreak_preview.png"
RNG = random.Random(1937)
rand, pick = RNG.uniform, RNG.choice
W, D = 112, 96
BLOCK, GRASS, STONE, BRIDGE, WATER, WOOD = range(6)
KINDS = ["Blocked", "Grass", "Stone", "Bridge", "Water", "Wood"]
# Range, surface, height at the first cell, increment per column and row.
PAINT = [
    (10, 29, 60, 79, STONE, 2400, 0, 0),
    (16, 23, 50, 59, STONE, 1450, 0, 100),
    (6, 33, 22, 49, GRASS, 1400, 0, 0),
    (34, 43, 24, 31, STONE, 1350, -100, 0),
    (44, 71, 14, 41, STONE, 400, 0, 0),
    (72, 81, 24, 31, STONE, 450, 100, 0),
    (82, 103, 18, 39, STONE, 1400, 0, 0),
    (88, 95, 40, 49, STONE, 1350, 0, -100),
    (78, 105, 50, 75, STONE, 400, 0, 0),
    (88, 95, 76, 87, WOOD, 400, 0, 0),
    (6, 33, 34, 37, WATER, 1200, 0, 0),
    (16, 23, 34, 37, BRIDGE, 1400, 0, 0),
    (19, 19, 66, 66, BLOCK, 2400, 0, 0),
    (92, 94, 26, 28, BLOCK, 1400, 0, 0),
    (100, 102, 55, 61, BLOCK, 400, 0, 0),
]
PLACES = [
    ("awakening_dais", "The Awakening Dais"),
    ("sun_dew_meadow", "Sun-Dew Meadow & Brook"),
    ("resonance_ring", "The Resonance Ring"),
    ("tally_forge", "The Initiate Tally Forge"),
    ("sky_pier", "The Dawn-Skiff Sky-Pier & Crypt Gate"),
]
STANDS = {
    "elder_bellkeeper": ((19, 66), (19, 68)),
    "ley_herb": ((16, 43), (18, 43)),
    "tide_pearl": ((24, 38), (22, 38)),
    "amber_shard": ((25, 29), (25, 27)),
    "training_bell_pup": ((57, 27), (53, 27)),
    "tally_bowl": ((93, 27), (90, 27)),
    "crypt_gate": ((101, 58), (98, 58)),
    "boarding_ring": ((91, 85), (91, 85)),
}
LAMPS = []


def location(c, r, h):
    return dict(x=-27.75 + .5 * c, y=h / 1000, z=-23.75 + .5 * r)


def world(c, r, h):
    return (-27.75 + .5 * c, 23.75 - .5 * r, h)


def metadata():
    surfaces, heights = [BLOCK] * (W * D), [0] * (W * D)
    for left, right, top, bottom, kind, base, dx, dy in PAINT:
        for r in range(top, bottom + 1):
            for c in range(left, right + 1):
                surfaces[r * W + c] = kind
                heights[r * W + c] = base + dx * (c - left) + dy * (r - top)
    counts = {name: surfaces.count(i) for i, name in enumerate(KINDS)}
    count = W * D - counts["Water"] - counts["Blocked"]
    assert count == 3485
    places, poi, interactions = {}, {}, {}
    for (key, name), rect in zip(PLACES, PAINT[::2]):
        l, r, t, b, _, h, _, _ = rect
        places[key] = dict(name=name, columns=[l, r], rows=[t, b], height_mm=h)
        poi[key] = location((l + r) / 2, (t + b) / 2, h)
    for key, (target, stand) in STANDS.items():
        limit = 2.5 if key == "training_bell_pup" else 1.5
        poi[key] = location(*target, heights[target[1] * W + target[0]])
        c, r = stand
        assert surfaces[r * W + c] in (GRASS, BRIDGE, STONE, WOOD)
        assert hypot(c - target[0], r - target[1]) * .5 <= limit
        interactions[key] = dict(target_cell=target, stand_cell=stand, radius_m=limit,
                                 stand=location(c, r, heights[r * W + c]))
    poi.update(dew_wisp=location(59, 27, 400), dawn_skiff=location(91, 89, 400),
               moss_vole=location(13, 42, 1400), butterflies=location(22, 36, 1200),
               footbridge=location(19.5, 35.5, 1400), lantern_positions=LAMPS,
               waterfall=dict(x=-26.9, y=1.2, z=-6), keel=dict(x=0, y=-12, z=-10))
    return dict(grid_width=W, grid_depth=D, cell_size=.5, origin_x=-28., origin_z=-24.,
                surfaces=surfaces, heights_mm=heights, surface_counts=counts,
                walkable_cell_count=count, spawn=location(19, 74, 2400), spawn_cell=[19, 74],
                landmarks=places, points_of_interest=poi, interactions=interactions,
                tactical_board=dict(columns=9, rows=9, stride_cells=2, northwest_cell=[49, 19],
                                    northwest=location(49, 19, 400)))


# Linear vertex dye. Material changes describe the finish, independent of hue.
CHALK = ["f6dfb4", "eacda1", "ffebc5", "efd7ae", "ecd1ac"]
SAND = ["d39a6f", "dba67b", "c38662", "e2b384"]
CLIFF = ["998379", "ba9681", "dfb18a", "bf9883", "997974", "cfab90"]
MOSS = ["83b841", "679d3b", "559944", "86b446", "acce4e"]
TEAL, LAGOON, INK = "16777b", "33b6ac", "1e3848"
CLAY, RED, PALE = "c65b39", "923b2b", "fff0cb"
OAK, CEDAR, BARK = "98512f", "c77c40", "583135"
GOLD, BRASS, BRONZE = "ffca57", "d58a32", "835038"
ICE, SUN, SKY = "7cfff6", "ffbc40", "49caff"
MAT, METAL, LEAF, SILK, RIVER, GLOW, FIRE, BLUE = range(8)
# name, metalness, roughness, opacity, emissive radiance
FINISH = [
    ("Honed travertine and dry pigments", 0, .79, 1, None),
    ("Gilded bronze", .68, .32, 1, None),
    ("Windblown leaves", 0, .73, 1, None),
    ("Sailcloth", 0, .84, 1, None),
    ("Springwater", .06, .16, .74, None),
    ("Ley glass", .16, .24, 1, (.19, 1., .94)),
    ("Lamp honey", .12, .23, 1, (1., .44, .07)),
    ("Crypt light", .12, .2, 1, (.06, .55, 1.)),
]
GEOMETRY = defaultdict(lambda: defaultdict(list))
ORIGINS = {}
layer = ""


def group(name):
    global layer
    layer = name


@lru_cache(None)
def dye(hexcode):
    return tuple(max(1, round(255 * (v / 255)**2.2)) for v in bytes.fromhex(hexcode))


def tone(col, k=1):
    return tuple(min(255, max(1, round(v * k))) for v in (dye(col) if isinstance(col, str) else col))


def blend(a, b, k):
    return tuple(round(x + (y - x) * k) for x, y in zip(tone(a), tone(b)))


def face(points, color, mat=MAT, *, smooth=False):
    colors = list(map(tone, color)) if isinstance(color, list) else [tone(color)] * len(points)
    pts = [tuple(p) for p in points]
    for i in range(1, len(pts) - 1):
        ids = (0, i, i + 1)
        p, q, r = [Vector(pts[j]) for j in ids]
        n = (q - p).cross(r - p)
        if n.length < 2e-7:
            continue
        normal = tuple(round(v, 5) for v in n.normalized())
        GEOMETRY[layer][mat].append(([(pts[j], colors[j]) for j in ids], normal, smooth))


def link(low, high, col, mat=MAT, smooth=False, closed=True, reverse=False):
    for i in range(len(low) if closed else len(low) - 1):
        j = (i + 1) % len(low)
        pts = [low[i], low[j], high[j], high[i]]
        color = col(i) if callable(col) else col
        if reverse:
            pts.reverse()
        face(pts, color, mat, smooth=smooth)


def polar(x, y, h, r, a):
    return (x + r * cos(a), y + r * sin(a), h)


def circle(x, y, h, r, n=12, a=0):
    return [polar(x, y, h, r, a + tau * i / n) for i in range(n)]


def lathe(x, y, profile, n=10, a=0, smooth=False, bottom=False, top=True):
    """Successive courses share their rim and never duplicate an internal cap."""
    prev = None
    for z, r, col, *kind in profile:
        ring = circle(x, y, z, r, n, a)
        mat = kind[0] if kind else MAT
        if prev is None:
            if bottom:
                face(ring[::-1], col, mat)
        else:
            link(prev, ring, col, mat, smooth or n >= 7)
        prev = ring
    if top:
        face(prev, col, mat)


def rect(x, y, h, w, d, chamfer=0, a=0):
    u, v, t = w / 2, d / 2, chamfer
    corners = [(-u, -v), (u, -v), (u, v), (-u, v)]
    if t:
        corners = [(-u + t, -v), (u - t, -v), (u, -v + t), (u, v - t),
                   (u - t, v), (-u + t, v), (-u, v - t), (-u, -v + t)]
    return [(x + dx * cos(a) - dy * sin(a), y + dx * sin(a) + dy * cos(a), h) for dx, dy in corners]


def block(x, y, z, w, d, h, col, mat=MAT, bevel=.04, a=0, bottom=False):
    t = min(bevel, w * .2, d * .2, h * .35)
    r = rect(x, y, z, w, d, t, a)
    s = rect(x, y, z + h - t, w, d, t, a)
    link(r, s, tone(col, .85), mat)
    if bottom:
        face(r[::-1], tone(col, .65), mat)
    if t:
        u = rect(x, y, z + h, w - 1.6 * t, d - 1.6 * t, .55 * t, a)
        link(s, u, tone(col, 1.09), mat)
        s = u
    face(s, col, mat)


def rod(p, q, r, col, mat=MAT, n=6, tip=None, caps=False):
    u = (Vector(q) - Vector(p)).normalized()
    v = u.orthogonal().normalized()
    w = u.cross(v)
    rays = [v * cos(tau * i / n) + w * sin(tau * i / n) for i in range(n)]
    base = [Vector(p) + r * d for d in rays]
    end = [Vector(q) + (r if tip is None else tip) * d for d in rays]
    link(base, end, col, mat, smooth=True)
    if caps:
        face(base[::-1], col, mat)
        face(end, col, mat)


def cable(points, r, col, mat=MAT, n=5):
    for p, q in zip(points, points[1:]):
        rod(p, q, r, col, mat, n)


def loop(x, y, z, radius, thick, col, axis=0, mat=METAL, n=16, span=tau, a=0):
    # Vertical hoop. Axis is the heading of the horizontal diameter.
    def ring(t):
        result = []
        for j in range(5):
            s = tau * j / 5
            u, v = cos(t) * (radius + thick * cos(s)), thick * sin(s)
            result.append((x + u * cos(axis) - v * sin(axis), y + v * cos(axis) + u * sin(axis),
                           z + sin(t) * (radius + thick * cos(s))))
        return result
    prev = ring(a)
    for i in range(n):
        nxt = ring(a + span * (i + 1) / n)
        link(prev, nxt, col, mat, True)
        prev = nxt


def gem(x, y, h, r, col, mat=MAT, n=6):
    rx, ry, rz = (r, r, r) if isinstance(r, (int, float)) else r
    mid = [(x + rx * cos(i * tau / n), y + ry * sin(i * tau / n), h) for i in range(n)]
    for i, p in enumerate(mid):
        q = mid[(i + 1) % n]
        face([p, q, (x, y, h + rz)], col, mat)
        face([q, p, (x, y, h - rz)], tone(col, .75), mat)


def boulder(x, y, z, radii, col, n=6, mat=MAT, rugged=.12):
    rx, ry, rz = radii
    start = rand(0, tau)
    prev = [(x, y, z - rz)] * n
    for dz, scale in [(-.32, .94), (.46, .82), (1, 0)]:
        row = []
        for i in range(n):
            t = start + i * tau / n + dz * .36
            k = scale * rand(1 - rugged, 1 + rugged)
            row.append((x + rx * k * cos(t), y + ry * k * sin(t), z + rz * (dz + k * rand(-.14, .14))))
        c0, c1 = tone(col, {-.32: .39, .46: .81, 1: 1.04}
                      [dz]), tone(col, {-.32: .81, .46: 1.04, 1: 1.26}[dz])
        link(prev, row, [c0, c0, c1, c1], mat, True)
        prev = row


# All floor marquetry replaces pieces of the parent surface. Even the
# illuminated lines are true inlays, with no lifted decals over the grid.
def divide(poly, p, q):
    inside, outside = [], []
    def side(v):
        return (q[0] - p[0]) * (v[1] - p[1]) - (q[1] - p[1]) * (v[0] - p[0])
    for i, b in enumerate(poly):
        a = poly[i - 1]
        sa, sb = side(a), side(b)
        if abs(sa) < 1e-10:
            sa = 0
        if abs(sb) < 1e-10:
            sb = 0
        if sa * sb < 0:
            t = sa / (sa - sb)
            m = tuple(x + (y - x) * t for x, y in zip(a, b))
            inside.append(m)
            outside.append(m)
        if sb >= 0:
            inside.append(b)
        if sb <= 0:
            outside.append(b)
    return inside, outside


def inlay(shape, color, mat=MAT):
    """Clip one convex symbol into the current flat ground group."""
    bounds = [(min(p[i] for p in shape), max(p[i] for p in shape)) for i in range(2)]
    for kind, tris in list(GEOMETRY[layer].items()):
        keep, cut = [], []
        for tri in tris:
            poly = [v[0] for v in tri[0]]
            if any(max(p[j] for p in poly) <= lo or min(p[j] for p in poly) >= hi
                   for j, (lo, hi) in enumerate(bounds)):
                keep.append(tri)
                continue
            scraps = []
            for i, p in enumerate(shape):
                poly, tail = divide(poly, shape[i - 1], p)
                if len(tail) >= 3:
                    scraps.append(tail)
                if len(poly) < 3:
                    break
            if len(poly) < 3:
                keep.append(tri)
            else:
                cut.append((scraps, tri[0][0][1]))
        GEOMETRY[layer][kind] = keep
        for parts, c in cut:
            for part in parts:
                face(part, c, kind)
    face(shape, color, mat)


def stroke(p, q, width, col, mat=MAT):
    x, y, h = p
    u, v, _ = q
    a = atan2(v - y, u - x)
    inlay(rect((x + u) / 2, (y + v) / 2, h, hypot(u - x, v - y), width, a=a), col, mat)


def rays(x, y, z, r, n=48, box=None):
    row = []
    for i in range(n):
        a = i * tau / n
        dx, dy = cos(a), sin(a)
        if box:
            west, east, south, north = box
            r = 1 / max(dx / (east - x), -dx / (x - west), dy / (north - y), -dy / (y - south))
        row.append((x + dx * r, y + dy * r, z))
    return row


def band(inner, outer, col, mat=MAT):
    for i, p in enumerate(inner):
        j = (i + 1) % len(inner)
        color = col(i) if callable(col) else col
        face([p, outer[i], outer[j], inner[j]], color, mat)


def dial(x, y, h, radius, box, style):
    # A broken sun, with long and short points and an order mark every sixth turn.
    n = 48
    def ring(k):
        return rays(x, y, h, radius * k, n)
    inner = ring(.08)
    face(inner, GOLD, METAL)
    courses = [
        (.105, BRONZE), (.16, TEAL), (.18, GOLD), (.22, PALE),
        (.57, None), (.585, BRASS), (.64, None), (.66, BRONZE),
        (.745, TEAL), (.76, GOLD), (.92, None), (.94, CLAY), (.966, PALE),
        (1., BRONZE),
    ]
    for k, col in courses:
        outer = ring(k)
        if style == "forge" and k == .57:
            band(inner, outer, lambda i: [CLAY, SAND[2], SAND[1], PALE, PALE, RED][i%6])
        elif k == .57:
            tips = [polar(x, y, h, radius * (.556 if i%6 == 0 else .44 if i%3 == 0 else .226), tau * i / n)
                    for i in range(n)]
            band(inner, tips, lambda i: (BRONZE, GOLD, INK)[(i + 1)%3])
            band(tips, outer, lambda i: pick(CHALK))
        elif style == "forge" and k == .92:
            band(inner, outer, lambda i: [CLAY, RED, SAND[2], SAND[2], RED, CLAY][i%6])
        elif k == .745:
            band(inner, outer, lambda i: (TEAL if style != "forge" else RED)
                 if i%6 else ("56dbd1" if style == "dais" else GOLD))
        else:
            band(inner, outer, col or (lambda i: pick(CHALK if i%6 else SAND)),
                 METAL if col in (GOLD, BRASS) else MAT)
        inner = outer
    # Intersect radial sectors with all four corners, including offset courts.
    apron(inner, box, x, y, h)
    for i in range(12):
        t = i * tau / 12 + pi / 24
        u, v, _ = polar(x, y, h, .837 * radius, t)
        inlay(rect(u, v, h, .09 * radius, .09 * radius, a=t + pi / 4),
              TEAL if i%3 else CLAY)
        inlay(rect(u, v, h, .048 * radius, .048 * radius, a=t + pi / 4), GOLD, METAL)
        if style == "dais":
            m = t + pi / 12
            a = polar(x, y, h, .793 * radius, m)
            b = polar(x, y, h, .883 * radius, m)
            stroke(a, b, .096, INK)
            for s in (-1, 1):
                c = polar(x, y, h, .83 * radius, m + s * .049)
                stroke(a if i%2 else b, c, .085, TEAL)
            inlay(circle(*a, .071, 6), ICE, GLOW)


def apron(inner, box, x, y, h):
    # Split the outer edge wherever a ray crosses a corner of the rectangular mask.
    n = len(inner)
    outer = rays(x, y, h, 0, n, box)
    l, r, b, t = box
    corners = defaultdict(list)
    for p in [(r, t, h), (l, t, h), (l, b, h), (r, b, h)]:
        u = (atan2(p[1] - y, p[0] - x) % tau) * n / tau
        if abs(u - round(u)) > 1e-6:
            corners[int(u)].append(p)
    for i, p in enumerate(inner):
        j = (i + 1) % n
        face([p, outer[i], *corners[i], outer[j], inner[j]], pick(CHALK + SAND[:2]))


def dais_paving():
    group("Awakening_Dais")
    dial(-18, -11, 2.4, 4.93, (-23, -13, -16, -6), "dais")
    for s in (-1, 1):
        p = (-18.25 + s * .095, -9.25, 2.4)
        q = (-18.25 + s * 1.12, -13.27, 2.4)
        for width, col, mat in [(.155, INK, MAT), (.065, ICE, GLOW)]:
            stroke(p, q, width, col, mat)
        inlay(circle(*q, .14, 8), GOLD, METAL)
    for r, col in [(.87, BRONZE), (.81, GOLD), (.76, TEAL), (.64, PALE)]:
        inlay(circle(*world(19, 74, 2.4), r, 20), col)
    inlay(rect(*world(19, 74, 2.4), .61, .61, a=pi / 4), BRASS, METAL)


def arena():
    group("Resonance_Ring")
    x, y, z = world(57, 27, .4)
    for j in range(9):
        for i in range(9):
            u, v = x + i - 4, y + j - 4
            a = rect(u, v, z, .92, .92, .08)
            b = rect(u, v, z, .976, .976, .052)
            c = rect(u, v, z, 1, 1, 0)
            face(a, pick(CHALK) if (i + j)%2 else pick(["7fa69e", "9fb9a3", "8fb1a5"]))
            band(a, b, lambda k: GOLD if k%2 else "dab482")
            for k in range(4):
                face([b[2 * k], c[k], c[(k + 1)%4], b[2 * k + 1]], "856353")
                face([b[2 * k - 1], c[k], b[2 * k]], TEAL)
    n = 64
    inner = rays(x, y, z, 0, n, (x - 4.5, x + 4.5, y - 4.5, y + 4.5))
    for scale, col in [(4.56, BRONZE), (4.62, GOLD), (4.7, TEAL)]:
        outer = rays(x, y, z, 0, n, (x - scale, x + scale, y - scale, y + scale))
        band(inner, outer, col)
        inner = outer
    for radius, col in [(6.66, None), (6.72, BRASS), (6.75, TEAL)]:
        outer = rays(x, y, z, radius, n)
        if col:
            band(inner, outer, col, METAL if col == BRASS else MAT)
        else:
            band(inner, outer, lambda i: pick(CHALK) if i%4 else pick(SAND))
        inner = outer
    apron(inner, (-6, 8, 3, 17), x, y, z)
    for k in range(4):
        t = k * pi / 2
        for s in (-1, 1):
            stroke(polar(x, y, z, 4.76, t + s * .07), polar(x, y, z, 6.6, t + s * .07), .06, BRASS, METAL)
        p = [polar(x, y, z, r, t + a) for r, a in [(6.57, 0), (5.4, .06), (4.79, 0), (5.4, -.06)]]
        inlay(p, TEAL)
        inlay([p[0], p[1], p[2]], GOLD, METAL)


def ramps():
    group("Four_Limestone_Ramps")
    for x, y, z, slope, north in [(-18, -6, 2.4, -1, True), (-11, 10, 1.4, -1, False),
                              (8, 10, .4, 1, False), (18, -1, .4, 1, True)]:
        def point(u, v):
            return (x + (-v if north else u), y + (u if north else v), z + u * slope / 5)
        cuts = [-2, -1.7, -1.62, -1.54, -.55, .55, 1.54, 1.62, 1.7, 2]
        for j, (a, b) in enumerate(zip(cuts, cuts[1:])):
            for i in range(8):
                v = i * 5 / 8
                col = [pick(SAND), TEAL, GOLD, pick(CHALK), pick(CHALK),
                       pick(CHALK), GOLD, TEAL, pick(SAND)][j]
                face([point(v, a), point(v + .625, a), point(v + .625, b), point(v, b)], col)
        for side in (-1, 1):
            for i in range(6):
                a, b = .02 + i * 5 / 6, (i + 1) * 5 / 6 - .02
                v = side * 2.24
                path = [point(a, v - .155), point(b, v - .155), point(b, v + .155), point(a, v + .155)]
                base = [(u, w, h - .19) for u, w, h in path]
                top = [(u, w, h + .16) for u, w, h in path]
                link(base, top, pick(SAND))
                face(top, pick(CHALK))
            for u in (.19, 4.81):
                px, py, h = point(u, side * 2.36)
                post(px, py, h - .18, .79)


def planks(x, ya, yb, z, count, bridge=False):
    for i in range(count):
        a = ya + (yb - ya) * i / count
        b = ya + (yb - ya) * (i + 1) / count
        cuts = [-2, -1.64, -1.54, 1.54, 1.64, 2] if bridge else [-2, -1.84, 1.84, 2]
        for j, (u, v) in enumerate(zip(cuts, cuts[1:])):
            col = pick(["cc844f", "df9e5e", "b97343", "d28b54"])
            if j != len(cuts) // 2 - 1:
                col = pick(CHALK) if bridge and j in (0, 4) else BRASS
            face(rect(x + (u + v) / 2, (a + b - .025) / 2, z, v - u, b - a - .025), col)
            face(rect(x + (u + v) / 2, b - .0125, z, v - u, .025), BARK)
    base = rect(x, (ya + yb) / 2, z - .16, 4, yb - ya)
    top = rect(x, (ya + yb) / 2, z, 4, yb - ya)
    for i in range(4):
        if not bridge or i%2:
            j = (i + 1)%4
            face([base[i], base[j], top[j], top[i]], OAK)
    face(rect(x, (ya + yb) / 2, z - .16, 4, yb - ya)[::-1], BARK)


# Interior edges paired to art-directed moss outcrops in counterclockwise order.
# Repeated corners let the silhouette turn without widening any walkable cell.
COAST = [
    (-23, -16, 2.4, -24, -17), (-18, -16, 2.4, -18, -18.3), (-13, -16, 2.4, -12, -17),
    (-13, -11, 2.4, -10.9, -11), (-13, -6, 2.4, -11.7, -4.8), (-16, -6, 2.4, -14.5, -4.7),
    (-16, -1, 1.4, -14.4, -2.5), (-11, -1, 1.4, -9.6, -2.3), (-11, 5, 1.4, -9.3, 5),
    (-11, 7, 1.4, -9.3, 7), (-11, 8, 1.4, -9.1, 7.15), (-6, 8, .4, -7.3, 6.6),
    (-6, 3, .4, -7.1, 1.9), (1, 3, .4, 1, .05), (8, 3, .4, 9.3, 1.8), (8, 8, .4, 9.5, 6.4),
    (13, 8, 1.4, 11.6, 6.4), (13, 4, 1.4, 11.9, 2.7), (16, 4, 1.4, 14.4, 2.6),
    (16, -1, .4, 14.5, .4), (11, -1, .4, 10.05, .14), (11, -8, .4, 8.6, -8),
    (11, -14, .4, 9.9, -15), (16, -14, .4, 15.85, -15.19), (20, -14, .4, 20.15, -15.19),
    (25, -14, .4, 26, -15), (25, -6, .4, 27.7, -6), (25, -1, .4, 26, .1),
    (20, -1, .4, 21.5, .4), (20, 4, 1.4, 21.55, 2.6), (24, 4, 1.4, 25.25, 2.8),
    (24, 10, 1.4, 26.8, 10), (24, 15, 1.4, 25.1, 16.3), (18, 15, 1.4, 18, 17.1),
    (13, 15, 1.4, 11.7, 16), (13, 12, 1.4, 11.55, 13.2), (8, 12, .4, 9.4, 13.4),
    (8, 17, .4, 9.15, 18.05), (1, 17, .4, 1, 20.3), (-6, 17, .4, -7, 18.25),
    (-6, 12, .4, -7.45, 13.3), (-11, 12, 1.4, -9.5, 13.68), (-11, 13, 1.4, -9.9, 14.3),
    (-18, 13, 1.4, -18, 15.9), (-25, 13, 1.4, -26.1, 14.1), (-25, 7, 1.4, -26.9, 7),
    (-25, 5, 1.4, -26.9, 5), (-25, -1, 1.4, -26.15, -2.2), (-20, -1, 1.4, -21.5, -2.4),
    (-20, -6, 2.4, -21.45, -4.6), (-23, -6, 2.4, -24.25, -4.85),
    (-23, -12, 2.4, -25.34, -12),
]


def coastline():
    rim, floor = [], []
    for i, a in enumerate(COAST):
        b = COAST[(i + 1)%len(COAST)]
        length = hypot(b[3] - a[3], b[4] - a[4])
        steps = max(1, round(length / 1.26))
        water = i in (8, 45)
        for j in range(steps):
            x, y, h, u, v = [s + (e - s) * j / steps for s, e in zip(a, b)]
            k = 1 if j == 0 or water else rand(.9, 1.25)
            edge = (x + (u - x) * k, y + (v - y) * k)
            brook = i in (8, 45) or (i in (9, 46) and j == 0)
            lip_z = .91 if brook else h + rand(-.14, .28)
            if 15.26 < edge[0] < 20.74 and edge[1] < -14:
                lip_z = -.37
            rim.append((*edge, lip_z))
            floor.append((x, y, .91 if brook else h))
    for j, p in enumerate(rim):
        i = j - 1
        a, b = floor[i], floor[j]
        if a[2] == b[2] == .91:
            face([a, rim[i], p, b], TEAL)
            continue
        if a[2] == .91 or b[2] == .91:
            end = i if a[2] == .91 else j
            q, r = floor[end], rim[end]
            face([q, r, (*r[:2], 1.4), (*q[:2], 1.4)] if end == j else
                 [r, q, (*q[:2], 1.4), (*r[:2], 1.4)], "a2805d")
            a, b = [(*v[:2], 1.4) for v in (a, b)]
        side = [rim[i], p]
        side = [(*v[:2], 1.4) if v[2] == .91 else v for v in side]
        lip = pick(MOSS)
        face([a, *side, b], [tone(lip, 1.1), lip, tone(lip, .82), lip])
    return rim


def bedrock():
    group("Floating_Limestone")
    edge = coastline()
    prev = edge
    for level, scale, h in [(0, 1.006, .32), (1, .99, .61), (2, .995, 1.32),
                             (3, .968, 2.07), (4, .93, 3.8), (5, .73, 5.6),
                             (6, .47, 7.05), (7, .22, 8.3), (8, .085, 9.55)]:
        row = []
        for i, (x, y, z) in enumerate(edge):
            k = scale + rand(-.004, .004)
            depth = z - h * rand(.86, 1.11) if level < 4 else -h + rand(-.31, .31)
            row.append((x * k, 10 + (y - 10) * k, depth))
        def stratum(i):
            if level == 0:
                return pick(MOSS)
            if level == 1:
                return pick(["576235", "6c613a", "706043"])
            return blend(pick(CLIFF), "475068", min(.98, (level - 2) * .237))
        link(row, prev, stratum, smooth=level >= 5)
        prev = row
    link([(0, 10, -12)] * len(edge), prev, "485168", smooth=True)
    for i, (x, y, h) in enumerate(edge):
        if abs(x) > 25 and 4.8 < y < 7.2 or 15.1 < x < 20.9 and y < -14:
            continue
        if i%2 == 0 or rand(0, 1) < .12:
            crag(x, y, h)
        if i%3 == 0:
            boulder(x, y, h - .05, (rand(.38, .93), rand(.38, .82), rand(.24, .48)), pick(MOSS))
            ivy(x * 1.014, y + (y - 10) * .018, h + .05, rand(.82, 2.7))
    return edge


def crag(x, y, z):
    length, radius = rand(2.2, 6.7), rand(.53, 1.16)
    c = pick(CLIFF)
    a = rand(0, 1)
    prev = None
    for k, r, t in [(1, .65, .045), (1, .94, .18), (1, 1, .46), (.988, .84, .68), (.975, .58, .85), (.957, 0, 1)]:
        center = (x * k, 10 + (y - 10) * k, z - length * t)
        row = circle(*center, r * radius, 6, a + t * .15)
        if prev is None:
            face(row, pick(MOSS) if rand(0, 1) < .54 else c)
        else:
            link(row, prev, c, smooth=True)
        prev = row


def ivy(x, y, z, length):
    for off in (-.09, .12):
        m = int(length * rand(3.2, 5.4))
        for i in range(m):
            s = (-1)**i
            a = x + off + sin(i) * .07
            h = z - .20 * i
            k = .25 * (1 - i / (2 * m))
            face([(a, y, h), (a + s * k, y - .06, h - .13), (a + s * .07, y - .12, h - .37)],
                 [pick(MOSS), pick(MOSS), "416532"], LEAF)


def shards():
    group("Driftstone_and_Keel")
    for x, y, z, k in [(-8, -7, -2, 1.1), (-7, -8, -4, .56), (5, -7, -2.7, .76), (6, -8, -3.9, .35),
                    (28, 2, -2, .75), (-27, -11, -1, .55), (-2, -3, -5, .45), (9, -17, -3, .53),
                    (3, 7, -8.4, 1.13), (-4, 7, -8.8, .72), (0, 9, -9.8, 1.38)]:
        lathe(x, y, [(z - 2.6 * k, 0, INK), (z - .65 * k, .8 * k, "62637a"), (z, .97 * k, pick(CLIFF)),
                   (z + .2 * k, .78 * k, pick(MOSS))], 6, a=x)
        if z > -6:
            boulder(x, y, z + .25 * k, (k * .46, k * .5, k * .36), pick(MOSS))
        else:
            gem(x, y - k * .84, z - .91 * k, (.13, .14, .83), ICE, GLOW)
        for _ in range(3):
            boulder(x + rand(-2, 2), y + rand(-1, 1), z - rand(1.7, 4.7), (.16, .18, .27), pick(CLIFF), 5)


def falls(x, y, h, width, length, west=False):
    for i in range(9):
        def pt(t, side):
            k = (i + side) / 9 - .5
            across = width * (k * (1 - t * .58) + .034 * t * sin(t * 9 + (i + side) * .6))
            out = .94 * sqrt(t) + .064 * sin(t * 7) + .018 * k * t + t * .65
            return (x - out if west else x + across, y + across if west else y - out, h - t * length)
        end = rand(.78, 1.04)
        steps = [0, .007, .023, .072, .16, .34, .64, end]
        for a, b in zip(steps, steps[1:]):
            col = blend("28d4d7", "c7ffff", min(1, a + .12 * abs(i - 4)))
            strip = [pt(a, 0), pt(a, .977), pt(b, .977), pt(b, 0)]
            face(strip if west else strip[::-1], col, LEAF if i%2 else RIVER)
        a = rand(.003, .051)
        b = rand(.15, .83)
        for t in (a, (a + b) * .5):
            f = pt(t, .4)
            g = pt(t + (b - a) * .5, .4)
            rod((f[0] - .06, f[1] - .06, f[2]), (g[0] - .06, g[1] - .06, g[2]), .028, "b6ffff", GLOW, 3)
        for _ in range(4):
            u, v, z = pt(rand(.1, 1.13), rand(0, 1))
            u, v, d = u + rand(-.24, .24), v + rand(-.24, .24), rand(.07, .27)
            face([(u - .04, v, z), (u + .04, v, z), (u, v, z + d)], ICE, LEAF)
        if i%2 == 0:
            boulder(*pt(.003, .3), (.185, .2, .15), "ccfffa", 5, LEAF)


def streams():
    group("Sun_Dew_Brook")
    for i in range(32):
        for j in range(4):
            u = -26.9 + i * .55
            v = 5 + j * .5
            col = pick(["31cfc6", "6ae3d5", "34d3d9", "3cddd0"]) if j in (1, 2) else "1fb3b9"
            face(rect(u + .275, v + .25, 1.2, .55, .5), col, RIVER)
    face(rect(-18, 6, .91, 14, 2), "1d9799")
    for s in (-1, 1):
        a, b = (-25, 5, .91), (-11, 5, .91)
        if s == 1:
            a, b = (-11, 7, .91), (-25, 7, .91)
        face([b, a, (*a[:2], 1.4), (*b[:2], 1.4)], "827354")
    glints = []
    for _ in range(60):
        x, y = rand(-26.6, -9.8), rand(5.08, 6.92)
        if -20.4 < x < -15.6:
            continue
        spark = rect(x, y, rand(1.211, 1.235), rand(.15, .79), rand(.012, .036), a=rand(-.12, .12))
        col = pick(["d6fff5", "9afbf5", "9afbf5"])
        if all(abs(x - u) > .84 or abs(y - v) > .112 for u, v in glints):
            glints.append((x, y))
            face(spark, col, LEAF)
    for x in (-20.28, -15.72):
        for y in (5.21, 6.79):
            post(x, y, .9, 1.16)
        rod((x, 5.21, 1.91), (x, 6.79, 1.91), .067, OAK, n=7)
        rod((x, 5.21, 1.67), (x, 6.79, 1.67), .038, BRASS, METAL)
    group("Timber_Footbridge")
    planks(-18, 5, 7, 1.4, 8, True)
    group("Falls_of_the_Chorus")
    falls(-26.9, 6, 1.2, 2, 13, True)
    for x, y, z, w, l in [(.4, -.01, .46, 1.65, 14), (-1.3, .22, .35, .55, 10), (8.44, -7, .42, .76, 9)]:
        boulder(x, y + .42, z - .16, (w * .8, .79, .27), "4ec9ca", 7, RIVER)
        falls(x, y, z, w, l, x > 5)


def post(x, y, z, h):
    lathe(x, y, [(z, .255, BRONZE), (z + .21, .25, pick(SAND)), (z + .26, .19, BRASS, METAL),
               (z + h - .14, .158, pick(CHALK)), (z + h - .085, .21, BRONZE),
               (z + h, .21, GOLD, METAL)], 8)
    gem(x, y, z + h + .11, (.093, .093, .145), ICE, GLOW, 5)


def bell(x, y, z, s=1):
    # z is the crown. The lip rolls inward into a dark, hollow sound bow.
    profile = [(-.72, .35, INK), (-.86, .42, BRONZE), (-.86, .5, GOLD), (-.79, .5, BRASS),
               (-.73, .43, GOLD), (-.64, .38, BRONZE), (-.6, .37, GOLD), (-.24, .3, BRASS),
               (-.19, .31, GOLD), (-.08, .22, BRASS), (-.05, .11, GOLD), (0, .105, BRONZE)]
    lathe(x, y, [(z + a * s, b * s, c, METAL) for a, b, c in profile], 10, smooth=True)
    rod((x, y, z - .62 * s), (x, y, z - .9 * s), s * .03, BRONZE, METAL)
    gem(x, y, z - .94 * s, (s * .117, s * .117, s * .144), GOLD, METAL)
    loop(x, y, z + .055 * s, .088 * s, .03 * s, BRASS, n=8)


def lamp(x, y, z, s=1, blue=False):
    LAMPS.append([round(x, 3), round(z, 3), round(-y, 3)])
    c = TEAL if blue else BRONZE
    for side in (-1, 1):
        p = [(.18, .235), (.25, .26), (.28, .225), (.39, .07)]
        if side < 0:
            p.reverse()
        lathe(x, y, [(z + side * d * s, r * s, BRASS if j == 1 else c, METAL)
                   for j, (d, r) in enumerate(p)], 6, bottom=True)
    for i in range(3):
        a, b, _ = polar(x, y, z, .222 * s, i * tau / 3)
        rod((a, b, z - .23 * s), (a, b, z + .23 * s), .024 * s, BRONZE, METAL, 4)
    name = layer
    if blue:
        group("Crypt_Wick_" + str(1 + sum(k.startswith("Crypt_Wick") for k in GEOMETRY)))
        ORIGINS[layer] = (x, y, z)
    color, mat = (SKY, BLUE) if blue else (SUN, FIRE)
    lathe(x, y, [(z - .23 * s, .155 * s, color, mat), (z, .22 * s, color, mat),
               (z + .23 * s, .155 * s, color, mat)], 6, top=False)
    group(name)


def pillar(x, y, z, h, r, flutes=False):
    profile = [(0, 1.36, SAND[2]), (.08, 1.37, CHALK[1]), (.11, 1.09, BRASS),
               (.16, 1.1, CLAY), (.185, .9, GOLD), (.73, .78, CHALK[0]),
               (.77, .92, CHALK[2]), (.82, .96, TEAL), (.85, 1.12, BRASS),
               (.93, 1.23, SAND[0]), (1, 1.18, PALE)]
    lathe(x, y, [(z + h * k, r * w, c, METAL if c in (GOLD, BRASS) else MAT)
               for k, w, c in profile], 8, pi / 8)
    if flutes:
        for i in range(8):
            a = i * tau / 8
            p = polar(x, y, z + h * .201, r * .83, a)
            q = polar(x, y, z + h * .726, r * .72, a)
            rod(p, q, r * .114, "c79971", n=5, tip=r * .098)
            if i%2 == 0:
                u, v, b = polar(x, y, z + h * .49, r * .944, a)
                gem(u, v, b, (r * .145, r * .145, h * .124), ICE, GLOW, 4)


def arch(x, y, z, r, thick, depth, angle, count, crypt=False):
    # Local horizontal direction and exterior (front) normal.
    def local(rad, t, d):
        return (x + cos(angle) * rad * cos(t) + sin(angle) * d,
                y + sin(angle) * rad * cos(t) - cos(angle) * d, z + rad * sin(t))
    for j in range(count):
        a, b = (j + .012) * pi / count, (j + .988) * pi / count
        key = j == count // 2
        outer = r + thick * (1.27 if key else rand(.96, 1.035))
        inner = r - (.14 if key or (crypt and j%2) else 0)
        col = (TEAL if crypt else CLAY) if key else pick(CLIFF[1:4] if crypt else CHALK)
        d = depth * (.62 if key else .5)
        def slab(k):
            return [local(inner, a, k), local(outer, a, k), local(outer, b, k), local(inner, b, k)]
        back, front = slab(-d), slab(d)
        face(front, col)
        face(back[::-1], col)
        link(back, front, tone(col, .76))
        for sign in (-1, 1):
            m = (a + b) / 2
            q = local(r + thick * .6, m, sign * (d + .008))
            s = thick * (.24 if key else .115)
            gem(*q, (s, s, s * 1.6), ICE if key else GOLD, GLOW if key else METAL, 4)
    for i in range(count):
        a, b = pi * i / count, pi * (i + 1) / count
        rod(local(r + .04, a, depth * .51), local(r + .04, b, depth * .51), .052, BRASS, METAL, 5)


def broken_bell():
    group("Shattered_Bell")
    x, y = -22.47, -4.64
    # The casting is torn into two flaring sheets with irregular fracture edges.
    for start, end in [(-1.3, 1.8), (1.85, 4.81)]:
        def rim(h, r, shift):
            result = []
            for i in range(13):
                t = start + (end - start) * i / 12 + shift * (1 if i in (0, 12) else .16)
                u, v, _ = polar(x, y, h, r, t)
                result.append((u + h * .124, v, h + 2.25 + .21 * (u - x)))
            return result
        prev = None
        for h, r, s, c in [(-.27, 1.2, 0, BRONZE), (.28, 1.24, .095, BRASS), (.42, 1.15, .04, GOLD),
                        (.58, 1.02, -.08, BRONZE), (.67, .99, -.11, GOLD), (1.62, .805, .11, BRASS),
                        (1.71, .827, .14, GOLD), (1.91, .73, .02, BRONZE), (2.12, .52, -.09, BRASS)]:
            row = rim(h, r, s)
            if prev:
                link(prev, row, c, METAL, True, False)
            prev = row
        inner = rim(2.07, .407, -.09)
        link(prev, inner, GOLD, METAL, True, False)
        link(inner, rim(.13, .74, .075), BRONZE, METAL, True, False)
        for t in (start + .42, (start + end) / 2, end - .42):
            u, v, _ = polar(x + .14, y, 0, .91, t)
            gem(u, v, 3.37 + .21 * (u - x), (.122, .122, .31), TEAL, METAL, 4)
    loop(x + .34, y, 4.47, .37, .09, GOLD, n=12)
    for _ in range(9):
        boulder(x + rand(-1, 1), y + rand(-.21, .43), 2.44, (.46, .4, .29), pick(MOSS))


def overlook():
    group("Chorus_Overlook")
    for y in (-14.4, -9.6):
        pillar(-12.29, y, 2.18, 3.13, .495, True)
        lamp(-12.82, y, 4.43, .93)
    arch(-12.29, -12, 5.31, 2, .81, 1.07, -pi / 2, 13)
    for i in range(6):
        y = -14.34 + .13 * i
        boulder(-12.35, y, 6.35 + i * .263, (.5, .4, .36), pick(MOSS))
    ivy(-12.88, -14.24, 6.4, 1.6)
    bell(-12.26, -12, 7.23, 1.02)
    group("Elder_Standing_Stone")
    x, y, h = world(19, 66, 2.4)
    lathe(x, y, [(h, .237, BRONZE), (2.56, .23, SAND[0]), (2.62, .19, GOLD, METAL),
               (3.44, .15, TEAL), (3.51, .205, BRASS, METAL), (3.61, .169, PALE)], 8)
    loop(x, y, 3.85, .21, .03, GOLD, n=14, span=1.77 * pi, a=.6 * pi)
    gem(x, y, 3.86, (.071, .071, .156), ICE, GLOW)
    gem(x, y - .182, 3.04, (.082, .04, .3), ICE, GLOW, 4)
    broken_bell()


def seats(x, y, z, r, start, span, n):
    for j in range(n):
        a, b = start + span * (j + .018) / n, start + span * (j + .982) / n
        for k in range(2):
            lo = r + k * .57
            def slab(h):
                return [polar(x, y, h, v, t) for v, t in
                        [(lo, a), (lo + .54, a), (lo + .54, b), (lo, b)]]
            p, q = slab(z - .24), slab(z + .25 + k * .31)
            link(p, q, pick(SAND))
            face(q, pick(CHALK))


def colonnade():
    group("Listening_Stones")
    for a in (pi * .38, 1.38 * pi):
        seats(1, 10, .4, 7.68, a, .24 * pi, 7)
    for a in (0, pi):
        seats(-18, -11, 2.4, 5.64, a - .36, .72, 4)
    for x, y, h in [(-5.65, 17.92, 3.7), (-2.51, 18.27, 4.92), (1, 18.77, 5.44),
                  (4.51, 18.36, 4.73), (7.81, 17.85, 2.88), (-6.86, 4.33, 2.09), (8.87, 4.1, 1.63)]:
        pillar(x, y, .18, h, .54, True)
        lathe(x, y, [(h + .175, .529, BRASS, METAL), (h + .41, .41, TEAL),
                   (h + .89, .075, INK)], 8)
        gem(x, y, h + 1, (.105, .105, .214), ICE, GLOW)
    for x in (-6.69, 8.73):
        for y in (6.62, 13.85):
            pillar(x, y, .2, 1.04, .375)
            lathe(x, y, [(1.235, .22, BRONZE), (1.61, .551, BRONZE, METAL), (1.69, .564, GOLD, METAL),
                       (1.72, .474, INK)], 10)
            for i in range(5):
                p, q, _ = polar(x, y, 1.74, .248, i * tau / 5)
                gem(p, q, 1.84, (.15, .15, rand(.26, .55)), SUN, FIRE, 5)
            gem(x, y, 1.92, (.216, .216, .59), SUN, FIRE)


def forge():
    group("Initiate_Tally_Forge")
    dial(18.75, 10.25, 1.4, 3.98, (13, 24, 4, 15), "forge")
    group("Tally_Altar")
    x, y = 18.75, 10.25
    lathe(x, y, [(1.4, .74, SAND[2]), (1.54, .72, CHALK[1]), (1.62, .65, BRASS, METAL),
               (1.69, .61, TEAL), (1.74, .56, PALE), (1.81, .44, BRONZE),
               (2.12, .33, OAK), (2.21, .46, GOLD, METAL), (2.27, .46, INK)], 12)
    # Gilded horn, waist, face and four sample cups.
    block(x, y, 2.255, .737, .524, .14, BRASS, METAL)
    block(x, y, 2.36, .51, .417, .26, BRONZE, METAL)
    block(x, y, 2.55, .91, .52, .225, GOLD, METAL)
    rod((x - .43, y, 2.669), (x - .73, y, 2.731), .149, BRASS, METAL, 8, .014, True)
    for i, c in enumerate(["9de66a", ICE, SUN, TEAL]):
        lathe(x - .31 + i * .204, y, [(2.768, .084, BRONZE), (2.807, .099, BRASS, METAL),
                                (2.79, .075, c, METAL)], 8)
    for s in (-1, 1):
        lathe(x + s * .561, y + .244, [(1.65, .093, OAK), (3.79, .069, OAK), (3.89, .111, GOLD, METAL)], 7)
    block(x, y + .244, 3.664, 1.409, .163, .157, BRASS, METAL, bottom=True)
    loop(x, y + .244, 3.78, .349, .057, GOLD)
    for i in (-1, 0, 1):
        bell(x + .354 * i, y + .244, 3.63, .465 if i == 0 else .319)
    gem(x, y + .244, 3.853, (.131, .097, .215), SUN, FIRE)


def awning():
    group("Saffron_Pergola")
    for x in (12.36, 24.64):
        for y in (12.86, 15.7):
            pillar(x, y, 1.18, 3.86, .431)
            block(x, y, 4.99, .74, .72, .24, CLAY)
            for s in (-1, 1):
                rod((x, y, 4.11), (x + s * 1.04, y, 5.21), .104, OAK, n=5)
        block(x, 14.23, 5.2, .27, 4.23, .29, OAK, bottom=True)
        for y in (12.16, 16.3):
            gem(x, y, 5.59, (.161, .161, .46), GOLD, METAL)
        lamp(x, 12.21, 4.71, 1.04)
    for y in (12.75, 15.68):
        block(18.5, y, 5.166, 13.69, .26, .19, BARK, bottom=True)
    for j in range(16):
        a, b = 11.86 + j * .83, 11.86 + (j + 1) * .83
        col = [CLAY, "f69140", PALE, "ffe5ad"][j%4]
        def ribbon(x):
            return [(x, y, z + .09 * cos((x - 11.86) * pi / .83)) for y, z in
                    [(11.98, 5.55), (12.71, 5.7), (13.81, 6.35), (14.6, 6.57), (15.3, 6.25), (16.24, 5.31)]]
        ra, rb = ribbon(a), ribbon(b)
        link(rb, ra, col, SILK, closed=False)
        z = 5.29
        face([ra[0], (a, 11.934, z), ((a + b) / 2, 11.933, z - .32), (b, 11.934, z), rb[0]], col, SILK)
        rod((a, 11.902, z), ((a + b) / 2, 11.902, z - .32), .036, GOLD, METAL, 4)
        rod(((a + b) / 2, 11.902, z - .32), (b, 11.902, z), .036, GOLD, METAL, 4)
    for i in range(7):
        x = 13.04 + 1.82 * i
        h = 4.994 - .339 * sin(i * 1.61)**2
        rod((x, 12.54, 5.59), (x, 12.54, h), .026, BRASS, METAL)
        bell(x, 12.54, h, .52 if i%2 else .57)
    for x in (15.22, 21.69):
        block(x, 15.58, 1.21, 2.8, .85, 1.13, CLAY)
        block(x, 15.58, 2.29, 2.92, .93, .165, OAK)
        for i in (-1, 0, 1):
            lathe(x + i * .79, 15.6, [(2.445, .27, BRONZE), (2.66, .35, TEAL),
                               (2.82, .21, TEAL), (2.89, .25, GOLD, METAL)], 8)
    lathe(18.5, 16, [(1.24, .863, RED), (1.9, .834, CLAY), (2.18, .92, BRASS, METAL),
                   (2.28, .88, RED), (3.22, .73, CLAY), (3.91, .413, SAND[0]),
                   (5.14, .383, RED), (5.29, .49, BRASS, METAL)], 9)
    gem(18.5, 15.17, 2.48, (.471, .121, .68), SUN, FIRE, 8)


def gate():
    group("Silent_Crypt")
    x, y = 22.76, -5.25
    block(x, y, .4, 1.431, 3.46, .18, "736b60", bevel=.071)
    for s in (-1, 1):
        pillar(x, y + s * 1.353, .56, 2.23, .285)
        block(x + .163, y + s * .514, .57, .45, 1.014, 2.24, "445564")
        for j in range(3):
            u = y + s * (.185 + j * .317)
            block(x - .097, u, .65, .14, .302, 2.19, pick(["4f6b6d", "3d535e", "516467"]))
        block(x - .227, y + s * .077, .648, .095, .089, 2.37, BRASS, METAL)
        for h in (.84, 2.49):
            block(x - .237, y + s * .57, h, .123, .87, .079, BRONZE, METAL)
        lamp(x - .497, y + s * 1.353, 2.13, .955, True)
        rod((x - .48, y + s * 1.353, 2.67), (x, y + s * 1.353, 2.83), .071, BRONZE, METAL)
        ivy(x - .51, y + s * 1.253, 3.41, 1.64)
    arch(x, y, 2.79, 1.032, .643, 1.034, -pi / 2, 11, True)
    for j in range(12):
        def p(a):
            return (x - .148, y - 1.11 * cos(a), 2.79 + 1.11 * sin(a))
        face([(x - .148, y, 2.79), p(j * pi / 12), p((j + 1) * pi / 12)], INK, LEAF)
    loop(x - .354, y, 1.75, .671, .061, GOLD, pi / 2, n=12)
    loop(x - .335, y, 1.75, .806, .036, TEAL, pi / 2, n=16)
    for j in range(6):
        a = j * tau / 6
        rod((x - .342, y + .285 * cos(a), 1.75 + .285 * sin(a)),
            (x - .342, y + .664 * cos(a), 1.75 + .664 * sin(a)), .044, BRASS, METAL, 5)
    gem(x - .362, y, 1.75, (.205, .34, .411), BRASS, METAL, 8)
    gem(x - .551, y, 1.75, (.078, .113, .2), SKY, BLUE, 5)
    for s in (-1, 1):
        for i in range(4):
            h = 1.199 + i * .334
            gem(x - .225, y + s * .83, h, (.067, .064, .148), SKY, BLUE, 4)
    for i in range(16):
        a = rand(.14, 3.04)
        boulder(x + rand(-.26, .32), y + cos(a) * 1.57, 2.85 + 1.58 * sin(a),
                (.42, .321, .29), pick(MOSS))
    for j in (-.69, .28, .8):
        ivy(x - .55, y + j, 4.33, rand(.73, 1.33))


def portolan():
    """A wind chart in blue glazed tesserae with a divided sail at its heart."""
    x, y, z = 18, -7.5, .4
    n = 48
    def rim(r):
        return rays(x, y, z, r, n)
    row = rim(2.07)
    core = (x, y, z)
    for i, p in enumerate(row):
        face([core, p, row[(i + 1)%n]], TEAL if i%4 else "218284")
    for r, col in [(2.15, GOLD), (2.28, INK), (2.61, None), (2.72, TEAL), (4.92, None),
                  (5.03, BRASS), (5.46, None), (5.62, TEAL), (6.22, None), (6.31, BRONZE)]:
        other = rim(r)
        if r == 4.92:
            tips = [polar(x, y, z, 4.84 if i%12 == 0 else 4.12 if i%6 == 0 else 2.92, tau * i / n)
                    for i in range(n)]
            band(row, tips, lambda i: "3c8990" if i%6 else TEAL)
            band(tips, other, lambda i: pick(["a8c8bc", "a3c4b8", "b6cfbf", "d2dcc5"]))
        elif r == 5.46:
            band(row, other, lambda i: TEAL if i%3 == 0 else pick(CHALK))
        else:
            band(row, other, col or (lambda i: pick(CHALK)))
        row = other
    apron(row, (11, 25, -14, -1), x, y, z)
    for s in (-1, 1):
        p = [(x + s * .094, y - 1.6, z), (x + s * 1.48, y + .95, z), (x + s * .14, y + .33, z)]
        inlay(p if s > 0 else p[::-1], PALE)
        q = [(x + s * .12, y - 1.53, z), (x + s * .71, y + .537, z), (x + s * .14, y + .329, z)]
        inlay(q if s > 0 else q[::-1], GOLD, METAL)
    inlay(circle(x, y + 1.191, z, .363), SUN, METAL)


def pier():
    group("Sky_Pier_Court")
    portolan()
    for side in (-1, 1):
        for i in range(5):
            x, y = 18 + 7.61 * side, -12.1 + 2.18 * i
            if (i == 0 and side < 0) or (i == 3 and side > 0):
                continue
            block(x, y, .21, .631, 2.12, .63, pick(SAND))
            block(x, y, .811, .784, 2.122, .151, pick(CHALK))
        for y in (-10.95, -4.41):
            x = 18 + 7.61 * side
            pillar(x, y, .339, 1.38, .36)
            lamp(x, y, 2.053, 1.24)
    group("Cedar_Jetty")
    planks(18, -20, -14, .4, 18)
    x, y, z = world(91, 85, .4)
    for r, col in [(.988, BRONZE), (.898, GOLD), (.833, TEAL), (.731, INK)]:
        inlay(circle(x, y, z, r, 24), col)
    for s in (-1, 1):
        pts = [(x + s * .07, y - .55, z), (x + s * .56, y + .28, z), (x + s * .079, y + .085, z)]
        inlay(pts if s > 0 else pts[::-1], PALE)
    for x in (15.72, 20.28):
        for j in range(3):
            y = -14.46 - 2.53 * j
            lathe(x, y, [(-1.83, .135, BARK), (-1.62, .187, OAK), (.24, .194, OAK),
                       (.31, .212, GOLD, METAL), (.93, .186, CEDAR), (.99, .23, BRONZE),
                       (1.076, .206, GOLD, METAL)], 8, bottom=True)
            block(x + (.28 if x < 18 else -.28), y, -.056, .94, .303, .31, BARK, bottom=True)
            if j < 2:
                cable([(x, y, .83), (x, y - 1.23, .588), (x, y - 2.53, .83)], .043, "e3b571", n=5)
            if j == 0:
                lamp(x, y, 1.438, .985)
    rod((15.72, -17, .94), (14.62, -17, .91), .082, OAK, caps=True)
    rod((14.66, -17, .945), (14.66, -17, -.809), .033, BRONZE, METAL)
    lamp(14.66, -17, -1.23, 1.27)


def hull():
    group("Dawn_Skiff")
    x, y = 17.75, -20.75
    # Plank courses sweep upward at both ends. The central deck stays at 400 mm.
    stations = [(-4.3, .032, 1.26), (-3.41, .462, .442), (-2.39, .68, .055), (-1.32, .725, 0),
                (1.51, .725, 0), (2.81, .61, .09), (3.61, .326, .53), (4.34, .04, 1.53)]
    prev = None
    for z, k, c in [(-.98, .036, BARK), (-.84, .34, BRONZE), (-.636, .664, OAK), (-.57, .733, GOLD),
                  (-.299, .901, CEDAR), (-.18, .951, OAK), (-.113, .989, GOLD), (.24, 1, TEAL),
                  (.318, 1.03, BRASS), (.40, 1.02, GOLD)]:
        row = [[(x + a, y + s * w * k, z + h) for a, w, h in stations] for s in (-1, 1)]
        perimeter = row[0] + row[1][::-1]
        if prev is None:
            link(row[0], row[1], BARK, closed=False, reverse=True)
        else:
            link(prev, perimeter, c, METAL if c in (GOLD, BRASS) else MAT)
        prev = perimeter
    link(row[0], row[1], CEDAR, closed=False)
    for i, (a, w, h) in enumerate(stations[1:-1]):
        for s in (-1, 1):
            gem(x + a, y + s * w * .953, h + .055, (.103, .052, .125), GOLD, METAL, 5)
            if i in (2, 3) and s == 1:
                continue
            rod((x + a, y + s * w * .916, h + .34), (x + a, y + s * w * .916, h + .648), .051, OAK)
            gem(x + a, y + s * w * .916, h + .655, .077, GOLD, METAL, 5)
    for s in (-1, 1):
        cable([(x + a, y + s * w * .939, .62 + h) for a, w, h in stations], .055, BRASS, METAL)
        cable([(x + s * 2.84, y + .564, .49), (x + s * 2.63, -20.016, .303),
               (18 + s * 2.28, -19.52, .83)], .044, "e6bb80")
    for s in (-1, 1):
        for j in range(5):
            p = (x + s * (1.72 + j * .346), y - .333, -.42)
            q = (p[0] + s * (.55 + j * .082), y - 1.383 + j * .065, p[2] + .16 * j)
            tip = (q[0] + s * .284, q[1] + .018, q[2] + .12)
            face([p, q, tip, (p[0] + s * .273, p[1], p[2])], TEAL if j%2 else LAGOON, SILK)
            rod(q, tip, .037, GOLD, METAL, 4)
    cable([(21.12, y, -.086), (22.03, y, 1.07), (22.25, y, 2.073),
           (22.68, y, 2.46), (23.16, y, 2.34)], .117, BRASS, METAL, 7)
    bell(23.06, y, 2.34, .855)
    loop(13.58, y, 1.789, .473, .105, GOLD, n=12)
    lamp(13.19, y, 1.08, .956)
    rod((x, y, .38), (x, y, 6.4), .137, OAK, n=9, tip=.073, caps=True)
    for h in (.64, 1.33, 5.67, 6.19):
        lathe(x, y, [(h, .151, BRASS, METAL), (h + .11, .151, GOLD, METAL)], 8)
    for u in (-3.82, 3.8):
        cable([(x, y, 5.976), (x + u * .53, y + .108, 3.126), (x + u, y, 1.12)], .026, "ffe3af", n=4)
    sails(x, y)


def sails(x, y):
    group("Chorus_Split_Sail")
    for s in (-1, 1):
        def cloth(u, v, d=0):
            return (x + s * (.135 + u * (2.27 + .79 * v) + .19 * v * v),
                    y - .15 - .684 * sin(pi * u) * sin(.28 + v * 2.45) - .32 * v + d,
                    5.79 - 4.33 * v - u * (.626 - v * .918) + .434 * sin(u * pi) * v)
        rod(cloth(-.047, 0), cloth(1.09, 0), .064, CEDAR, n=7, caps=True)
        rod(cloth(-.08, 1), cloth(1.04, 1), .046, BRASS, METAL, caps=True)
        us = [0, .061, .22, .415, .6, .78, .924, 1]
        vs = [0, .067, .259, .469, .688, .824, .861, .95, 1]
        for j, (a, b) in enumerate(zip(us, us[1:])):
            for i, (v, w) in enumerate(zip(vs, vs[1:])):
                col = "f8e3b0" if j%2 else PALE
                if j in (0, 6) or i in (0, 6):
                    col = TEAL
                if i in (5, 7):
                    col = GOLD
                quad = [cloth(a, v), cloth(b, v), cloth(b, w), cloth(a, w)]
                face(quad if s < 0 else quad[::-1], col, SILK, smooth=True)
        for k in range(15):
            u = k / 15
            rod(cloth(u, .916, -.036), cloth(u + .031, .916, -.036), .013, PALE, SILK, 3)
        # Half suns on either wing. Offset follows the billow of the canvas.
        for j in range(12):
            def mark(k, a):
                return cloth(.445 + .253 * k * cos(a), .426 + .171 * k * sin(a), -.139)
            a, b = j * tau / 12, (j + 1) * tau / 12
            face([mark(.62, a), mark(1, a), mark(1, b), mark(.62, b)], TEAL, SILK)
            face([mark(1.07, a), mark(1.37, (a + b) / 2), mark(1.07, b)], BRASS, SILK)
        face([cloth(.445, .311, -.135), cloth(.559, .426, -.135),
              cloth(.445, .542, -.135), cloth(.331, .426, -.135)], CLAY, SILK)
    for j in range(2):
        pts = [(x, y, 6.36 - j * .426), (x - .97, y - .24, 6.57 - j * .417),
               (x - 1.73, y + .28, 6.41 - j * .44), (x - 2.85, y, 6.7 - j * .83)]
        link(pts, [(a, b, c - .35 if i != 3 else c) for i, (a, b, c) in enumerate(pts)],
             CLAY if j else TEAL, SILK, closed=False)


def meadow():
    group("Sun_Dew_Meadow")
    for v in (-1, 7):
        for j in range(6):
            for i in range(14):
                x, y = i - 24.5, v + j + .5
                d = hypot(x + 18, y - 6)
                green = blend("78bb55", "acc94d", .42 + .32 * cos(.77 * x + .33 * y) + rand(-.09, .15))
                if d > 6:
                    green = blend(green, "438c4c", min(.8, (d - 6) * .18))
                face(rect(x, y, 1.4, 1, 1), green)
    for x, y in [(-18.45, -.22), (-17.54, .48), (-18.12, 1.16), (-18.31, 2.66),
                (-17.56, 3.37), (-18.53, 4.27), (-17.66, 7.77), (-17.3, 8.64),
                (-16.45, 8.82), (-15.53, 9.23), (-14.65, 9.93), (-13.38, 9.61),
                (-12.41, 10.26), (-11.49, 10.1)]:
        inlay(rect(x, y, 1.4, rand(.71, .95), rand(.52, .72), .16, rand(-.45, .45)), pick(CHALK))
    for j, key in enumerate(["ley_herb", "tide_pearl", "amber_shard"]):
        x, y, h = world(*STANDS[key][0], 1.4)
        scale = .42 if j != 1 else .247
        for k, col, mat in [(1, GOLD, METAL), (.9, INK, MAT), (.74, TEAL, MAT)]:
            inlay(circle(x, y, h, k * scale), col, mat)
        if j == 0:
            for a in (.37, 1.57, 2.77):
                u, v, _ = polar(x, y - .07, h, .134, a)
                inlay(rect(u, v, h, .283, .129, .054, a), ICE, GLOW)
        elif j == 1:
            inlay(circle(x, y, h, .138), ICE, GLOW)
        else:
            inlay(rect(x, y, h, .338, .338, a=pi / 4), SUN, FIRE)


def tree(x, y, z, k, bloom=False, spire=False):
    base = (x, y, z - .32)
    lift = 0 if spire else max(0, 2.85 - k * .99)
    fork = (x + .185 * k, y + .07, z + 1.53 * k + lift * .78)
    rod(base, fork, .315 * k, BARK, n=7, tip=.203 * k)
    for j in range(4):
        rod(polar(x, y, z - .12, k * .458, j * 1.571), (x, y, z + .591 * k), k * .149, OAK, n=4, tip=.108 * k)
    if spire:
        profile = [(1.2, .09, "255048"), (1.68, .64, "286454"), (2.42, .728, "23795b"),
                   (3.53, .572, "418748"), (4.44, .329, "6ba23b"), (5.43, 0, "aac644")]
        lathe(x + .185 * k, y, [(z + h * k, r * k, c, LEAF) for h, r, c in profile], 8, x, top=False)
        return
    colors = ["e96770", "ff9781", "ffb69a", "ffcfad"] if bloom else ["248057", "569f37", "8dbd37", "bad450"]
    for i in range(8):
        a = i * 2.4
        r = (1.16 if i < 5 else .694) * k
        u, v, h = polar(x, y, z + lift + (2.19 + i * .211) * k, r, a)
        if i < 5:
            rod(fork, (u, v, h), k * .157, BARK, n=5, tip=k * .083)
        size = k * rand(.96, 1.36)
        boulder(u, v, h, (size, size * .911, size * .853), colors[i // 3], 7, LEAF, .22)
        for j in range(3):
            q = polar(u, v, h + size * rand(.23, .66), size * .764, rand(0, tau))
            boulder(*q, (.422 * k, .454 * k, .438 * k), pick(colors[1:]), 5, LEAF)
    boulder(x, y, z + lift + 3.99 * k, (1.25 * k, 1.17 * k, .911 * k), colors[-1], 7, LEAF)


def tuft(x, y, h, k, flowers=False):
    for i in range(6):
        a = i * 2.4 + sin(x * 21 + y * 23 + k)
        p = polar(x, y, h - .05, k * .104, a)
        q = polar(*p, k * .108, a + 1.57)
        v = polar(x, y, h + k * rand(.129, .421), k * rand(.148, .324), a)
        face([p, q, v], ["457337", "51873d", pick(["bbce49", "d4e364", "87bc35"])], LEAF)
    if flowers:
        color = pick(["ffd23d", "ff7664", "fff2c2", "c2a3ff"])
        for j in range(3):
            u, v, _ = polar(x, y, h, .133 * k, j * tau / 3)
            z = h + k * rand(.184, .375)
            for i in range(4):
                a = i * pi / 2 + sin(x * 37 + y * 18 + k)
                face([(u, v, z), polar(u, v, z + .062 * k, .107 * k, a - .63),
                      polar(u, v, z + .062 * k, .107 * k, a + .63)], color, LEAF)
            face([(u - .039 * k, v - .039 * k, z + (.041 + .014 * sin(x * 5)) * k), (u + .039 * k, v - .039 * k, z + .06 * k),
                  (u, v + .046 * k, z + .04 * k)], SUN, LEAF)


def gardens(edge):
    group("Cypress_and_Blossom")
    for x, y, h, k, b, s in [
        (-25.97, 10.26, 1.4, 1.25, 1, 0), (-23.81, 13.93, 1.4, 1.12, 0, 1),
        (-21.74, 14.4, 1.4, .85, 0, 1), (-14.63, 14.22, 1.4, 1.13, 0, 0),
        (-25.96, 2.67, 1.4, 1.18, 0, 0), (-24.13, -1.79, 1.4, .78, 0, 1),
        (-10.19, 2.06, 1.4, .91, 1, 0), (-10.29, 3.71, 1.4, .7, 0, 1),
        (-24.29, -8.32, 2.4, 1.06, 0, 1), (-24.46, -10.07, 2.4, .74, 0, 1),
        (-23.72, -15.86, 2.4, .79, 1, 0), (-7, 15.87, .4, .81, 0, 1),
        (6.6, 18.19, .4, .93, 0, 0), (10.17, -2.36, .4, .97, 0, 0),
        (9.94, -4.11, .4, .77, 0, 1), (26.42, -6.14, .4, 1.08, 0, 1),
        (26.03, -4.4, .4, .79, 0, 1), (25.93, -10.87, .4, 1.02, 1, 0),
        (25.22, 7.68, 1.4, 1.16, 0, 1), (25.71, 9.82, 1.4, .84, 0, 1),
        (24.55, 15.88, 1.4, 1.18, 1, 0), (-5.64, 2.24, .4, .58, 0, 1)]:
        tree(x, y, h, k, b, s)
    group("Rim_Gardens")
    for i, (x, y, z) in enumerate(edge):
        if 15.1 < x < 20.9 and y < -14 or x < -9 and 4.93 < y < 7.08:
            continue
        if i%2 == 0:
            boulder(x, y, z + .076, (.45, .5, rand(.27, .58)), pick(MOSS + CLIFF), 5)
        tuft(x, y, z + .064, rand(.91, 1.68), i%4 == 0)
    for _ in range(108):
        x, y = rand(-24.95, -11.05), rand(-.88, 12.88)
        if 4.85 < y < 7.15 or -20.55 < x < -15.45 or 8.67 < y < 10.8 and x > -16:
            continue
        tuft(round(x * 2) / 2, round(y * 2) / 2, 1.4, rand(.6, 1.02), rand(0, 1) < .38)
    reeds = []
    for i in range(24):
        x = pick([rand(-26.1, -20.6), rand(-15.35, -9.84)])
        y = pick([5.26, 6.74])
        if any(abs(u - x) < .4 and v == y for u, v in reeds):
            start = -26.1 if x < -20 else -15.37
            x = max((start + j * .485 for j in range(12)),
                    key=lambda t: min(abs(t - u) for u, v in reeds if v == y))
        reeds.append((x, y))
        tuft(x, y, 1.21, 1.37, True)
        boulder(x, y, 1.192, (.233, .19, .175), pick(CLIFF), 5)
    critters()


def critters():
    group("Moss_Vole_and_Sunwings")
    x, y, z = world(13, 42, 1.51)
    boulder(x, y, z, (.24, .159, .168), "996341", 7)
    boulder(x + .134, y, z + .094, (.13, .124, .113), "c58d62", 6)
    for s in (-1, 1):
        gem(x + .156, y + s * .085, 1.703, (.056, .042, .063), BARK)
        gem(x + .21, y + s * .086, 1.617, .024, INK)
    gem(x + .312, y, 1.442, (.076, .042, .041), GOLD)
    for i in range(2):
        u, v, h = world(22, 36, 4.30 + i * .36)
        for s in (-1, 1):
            x = u + i * .271
            face([(x, v, h), (x + s * .165, v - .061, h + .071), (x + s * .183, v + .096, h + .194)], SUN, SILK)


def accents(edge):
    group("Cypress_and_Blossom")
    # Broken leaf silhouettes, in small groups along the lit edge of each crown.
    crowns = [(-26, 10, 1.25, 1), (-14.63, 14.22, 1.13, 0), (-25.96, 2.67, 1.18, 0),
              (-10.19, 2.06, .91, 1), (-23.72, -15.86, .79, 1), (6.6, 18.19, .93, 0),
              (10.17, -2.36, .97, 0), (25.93, -10.87, 1.02, 1), (24.55, 15.88, 1.18, 1)]
    for x, y, k, pink in crowns:
        h = 2.4 if y < -14 else .4 if 0 < x < 27 and (y < 0 or y > 17) else 1.4
        z = h + max(0, 2.85 - k * .99) + k * 3.47
        for i in range(28):
            a = i * 2.39
            r = rand(.76, 1.82)
            p = polar(x, y, z + k * (1.72 - r) + rand(-.34, .34), r * k, a)
            for s in (-1, 1):
                q = polar(*p, .5 * k, a + s * .71)
                tip = polar(*p, .63 * k, a + s * .52)
                face([p, (q[0], q[1], q[2] - .155), (tip[0], tip[1], tip[2] + rand(-.29, .17))],
                     pick(["ffa696", "ffdfb6", "eb786e"] if pink else MOSS + ["b8d447"]), LEAF)
    group("Rim_Gardens")
    for j, (x, y, z) in enumerate(edge):
        if j%2 or 14.6 < x < 21.4 and y < -14 or x < -9 and 4.8 < y < 7.2:
            continue
        boulder(x, y, z - .076, (.87, .774, .408), pick(MOSS), 5)
        for i in range(3):
            u, v = x + rand(-.35, .35), y + rand(-.35, .35)
            a = rand(0, tau)
            face([(u, v, z + .11), polar(u, v, z + .41, .26, a + .91), polar(u, v, z + .621, .48, a)],
                 pick(["ec5838", "e4bb2c", "c87ed9", "b8d94a"]), LEAF)
    for x, y, z in [(-23, -4.95, 2.23), (-22.15, -4.94, 2.28), (-10, 6, 1.21),
                  (-7.16, 4.52, .47), (8.64, 4.16, .41), (10.11, -11.1, .4),
                  (26, -5.51, .59), (11.95, 14.71, 1.34), (24.74, 13.43, 1.31)]:
        for i in range(6):
            a, b, _ = polar(x, y, z, .523, i * tau / 6)
            boulder(a, b, z, (.456, .41, .42), pick(MOSS))
    group("Saffron_Pergola")
    for x in (12.36, 24.64):
        arch(x, 14.28, 4.05, 1.16, .296, .345, pi / 2, 7)
    for x in (13.12, 23.88):
        for j in range(5):
            z = 5.19 - j * .356
            gem(x, 12.12, z, (.216 - j * .021, .055, .276), GOLD if j%2 else TEAL, METAL, 5)
    group("Listening_Stones")
    for x in (-5.645, 7.81):
        # Braided pennants frame the far bank of the Ring.
        for j in range(2):
            u = x + (1 if x < 0 else -1) * (.849 + j * .444)
            if j:
                rod((x, 17.92, 2.91), (u, 17.92, 2.91), .046, BRASS, METAL, 5)
            face([(u - .2, 17.94, 2.913), (u - .18, 17.79, 1.92), (u, 17.86, 1.51 - j * .16),
                  (u + .181, 17.79, 1.92), (u + .2, 17.94, 2.913)], TEAL if j else CLAY, SILK)


def design():
    edge = bedrock()
    shards()
    dais_paving()
    meadow()
    streams()
    ramps()
    arena()
    colonnade()
    overlook()
    forge()
    awning()
    pier()
    gate()
    hull()
    gardens(edge)
    accents(edge)


# A packed, indexed stream per finish. Never quantize positions. Sharing the
# colour and normal at a joint is deliberate only on sculpted smooth surfaces.
def indexed(triangles):
    averaged = defaultdict(lambda: Vector((0, 0, 0)))
    for tri, n, smooth in triangles:
        if smooth:
            for p, c in tri:
                averaged[p] += Vector(n)
    normals = {p: tuple(n.normalized()) for p, n in averaged.items()}
    keys = {}
    indices = []
    for tri, n, smooth in triangles:
        for p, c in tri:
            m = normals[p] if smooth else n
            if sum(v * v for v in m) < .99 or sum(a * b for a, b in zip(m, n)) < .16:
                m = n
            indices.append(keys.setdefault((p, m, c), len(keys)))
    return list(keys), indices


def gltf(p):
    return p[0], p[2], -p[1]


def material(i):
    name, metal, rough, alpha, emit = FINISH[i]
    pbr = dict(baseColorFactor=[1, 1, 1, alpha], metallicFactor=metal, roughnessFactor=rough)
    m = dict(name=name, pbrMetallicRoughness=pbr, doubleSided=i in (LEAF, SILK, RIVER))
    if emit:
        m.update(emissiveFactor=emit)
    if alpha < 1:
        m.update(alphaMode="BLEND")
    return m


class Sanctuary:
    def __init__(self):
        self.binary = bytearray()
        self.data = dict(asset=dict(version="2.0", generator="Solvane / Blender " + bpy.app.version_string),
                         accessors=[], bufferViews=[], nodes=[], meshes=[],
                         materials=[material(i) for i in range(len(FINISH))])
        self.flicker = dict(name="Silent Crypt | blue pilot lights", samplers=[], channels=[])
        self.streams = {}
        self.count = 0

    def stream(self, data, kind, component, bounds=False):
        while len(self.binary)%4:
            self.binary.append(0)
        views = self.data["bufferViews"]
        acc = dict(bufferView=len(views), componentType=component, type=kind, count=len(data))
        if bounds:
            acc.update(min=np.atleast_1d(data.min(0)).tolist(), max=np.atleast_1d(data.max(0)).tolist())
        if component == 5121:
            acc["normalized"] = True
        views.append(dict(buffer=0, byteLength=data.nbytes, byteOffset=len(self.binary)))
        self.binary.extend(data.tobytes())
        self.data["accessors"].append(acc)
        return len(self.data["accessors"]) - 1

    def pulse(self, node):
        times = np.array([0, .12, .17, .25, .36, .44, .53, .64, .76, .9, 1.08], "<f4")
        values = [(s, s, .98 + .02 * s) for s in (1, .94, 1.09, .92, 1.02, 1.11, .98, 1.03, .96, 1.07, 1)]
        sampler = dict(input=self.stream(times, "SCALAR", 5126, True),
                       output=self.stream(np.array(values, "<f4"), "VEC3", 5126))
        self.flicker["channels"].append(dict(sampler=len(self.flicker["samplers"]),
                                            target=dict(node=node, path="scale")))
        self.flicker["samplers"].append(sampler)

    def mesh(self, name, batches):
        prims = []
        origin = ORIGINS.get(name, (0, 0, 0))
        nodes = self.data["nodes"]
        node = dict(name=name, mesh=len(nodes))
        if name in ORIGINS:
            node.update(translation=gltf(origin))
            self.pulse(len(nodes))
        for mat, tris in sorted(batches.items()):
            vs, ids = indexed(tris)
            self.streams[name, mat] = vs, ids
            positions = [gltf(tuple(a - b for a, b in zip(p, origin))) for p, n, c in vs]
            normals = [gltf(n) for p, n, c in vs]
            colors = [(*c, 255) for p, n, c in vs]
            attrs = dict(POSITION=self.stream(np.array(positions, "<f4"), "VEC3", 5126, True),
                         NORMAL=self.stream(np.array(normals, "<f4"), "VEC3", 5126),
                         COLOR_0=self.stream(np.array(colors, "u1"), "VEC4", 5121))
            assert len(vs) < 65536
            ind = self.stream(np.array(ids, "<u2"), "SCALAR", 5123)
            prims.append(dict(attributes=attrs, indices=ind, material=mat))
            self.count += len(tris)
        nodes.append(node)
        self.data["meshes"].append(dict(name=name, primitives=prims))

    def export(self):
        for name, batches in GEOMETRY.items():
            self.mesh(name, batches)
        while len(self.binary)%4:
            self.binary.append(0)
        self.data.update(scene=0, scenes=[dict(name="Dawnbreak Isle", nodes=list(range(len(GEOMETRY))))],
                         buffers=[dict(byteLength=len(self.binary))], animations=[self.flicker])
        doc = json.dumps(self.data, separators=(",", ":")).encode()
        doc += b" " * (-len(doc)%4)
        length = len(doc) + len(self.binary) + 28
        with GLB.open("wb") as file:
            file.write(struct.pack("<4sIII4s", b"glTF", 2, length, len(doc), b"JSON"))
            file.write(doc)
            file.write(struct.pack("<I4s", len(self.binary), b"BIN\x00"))
            file.write(self.binary)
        print(f"GLB | {length:,} bytes | {self.count:,} triangles | {len(GEOMETRY)} nodes", flush=True)


def main():
    design()
    data = metadata()
    META.write_text(json.dumps(data, ensure_ascii=True, separators=(",", ":")) + "\n")
    print("Grid |", data["surface_counts"], "| walkable", data["walkable_cell_count"])
    asset = Sanctuary()
    asset.export()
    assert GLB.stat().st_size <= 3.5 * 1024**2
    if "--mesh" not in sys.argv:
        render_sheet(asset.streams, "--draft" in sys.argv)


def shader(i):
    name, metal, rough, alpha, emit = FINISH[i]
    m = bpy.data.materials.new(name)
    assert m.node_tree is not None
    nodes = m.node_tree.nodes
    bs = nodes.get("Principled BSDF")
    vertex = nodes.new("ShaderNodeVertexColor")
    vertex.layer_name = "SunInk"
    m.node_tree.links.new(vertex.outputs["Color"], bs.inputs["Base Color"])
    bs.inputs["Metallic"].default_value = metal
    bs.inputs["Roughness"].default_value = rough
    bs.inputs["Alpha"].default_value = alpha
    if emit:
        bs.inputs["Emission Color"].default_value = (*emit, 1)
        bs.inputs["Emission Strength"].default_value = 4.7
    return m


def obj(name, data, position=(0, 0, 0)):
    actor = bpy.data.objects.new(name, data)
    bpy.context.scene.collection.objects.link(actor)
    actor.location = position
    return actor


def studio(streams):
    bpy.ops.wm.read_factory_settings(use_empty=True)
    scene = bpy.context.scene
    mats = [shader(i) for i in range(len(FINISH))]
    for (name, mat), (vs, inds) in streams.items():
        mesh = bpy.data.meshes.new(name)
        mesh.from_pydata([p for p, _, _ in vs], [], np.array(inds).reshape(-1, 3).tolist())
        mesh.update()
        mesh.polygons.foreach_set("use_smooth", np.ones(len(mesh.polygons), dtype=bool))
        mesh.normals_split_custom_set_from_vertices([n for _, n, _ in vs])
        attr = mesh.color_attributes.new(name="SunInk", type="FLOAT_COLOR", domain="POINT")
        attr.data.foreach_set("color", (np.array([(*c, 255) for _, _, c in vs], np.float32) / 255).ravel())
        mesh.materials.append(mats[mat])
        obj(name, mesh)
    scene.world = bpy.data.worlds.new("High atmosphere")
    scene.world.color = (.53, .73, 1.)
    scene.render.engine = "CYCLES"
    scene.cycles.max_bounces = 5
    scene.cycles.diffuse_bounces = 2
    scene.cycles.use_denoising = True
    if sys.platform == "darwin":
        prefs = bpy.context.preferences.addons["cycles"].preferences
        if any(d.type == "METAL" for d in prefs.get_devices_for_type("METAL")):
            prefs.compute_device_type = "METAL"
            scene.cycles.device = "GPU"
    scene.render.film_transparent = True
    scene.render.resolution_percentage = 100
    scene.render.image_settings.file_format = "PNG"
    scene.render.image_settings.color_mode = "RGBA"
    scene.view_settings.view_transform = "AgX"
    scene.view_settings.look = "AgX - Medium High Contrast"
    scene.render.filepath = str(SHEET)
    for position, power, hue in [((-8, -5, 13), 5.1, (1., .817, .57)), ((3, 7, 6), 2.1, (1., .873, .59))]:
        light = bpy.data.lights.new("Morning", "SUN")
        light.energy, light.color, light.angle = power, hue, .158
        obj("Sun", light, position).rotation_euler = Vector(position).to_track_quat("Z", "Y").to_euler()
    for x, z, y in LAMPS:
        light = bpy.data.lights.new("Wick", "POINT")
        light.energy = 9
        light.shadow_soft_size = .32
        light.color = (.13, .57, 1) if 22 < x < 23 and y > 0 else (1, .39, .066)
        obj("Wick", light, (x, -y, z))
    scene.camera = obj("Plate", bpy.data.cameras.new("Isometric"))
    scene.camera.data.type = "ORTHO"
    scene.camera.data.clip_end = 210
    return scene


def atmosphere(w, h):
    # A quiet backdrop keeps the floating silhouette legible without a ground plane.
    y, x = np.ogrid[0:h, 0:w]
    x, y = x.astype("f") / w, y.astype("f") / h
    radius = ((x - .43)**2 * .86 + (y + .13)**2)
    glow = np.exp(-2.31 * radius)
    field = np.zeros((h, w, 3), "f")
    for j, (dark, mid, bright) in enumerate([(8, 50, 239), (59, 164, 235), (86, 185, 208)]):
        field[:, :, j] = dark + (mid - dark) * (1 - y) + glow * (bright - mid)
    return field


def photograph(scene, w, h, look, direction, scale):
    cam = scene.camera
    cam.data.ortho_scale = scale
    cam.location = Vector(look) + Vector(direction).normalized() * 96
    cam.rotation_euler = Vector(direction).to_track_quat("Z", "Y").to_euler()
    scene.render.resolution_x, scene.render.resolution_y = w, h
    bpy.ops.render.render(write_still=True)
    src = oiio.ImageInput.open(str(SHEET))
    rgba = src.read_image(format=oiio.FLOAT)
    src.close()
    bg = atmosphere(w, h)
    return np.clip(rgba[:, :, :3] * 255 + bg * (1 - rgba[:, :, 3:4]), 0, 255).astype(np.uint8)


def folio(image, x, y, w, k, i):
    titles = ["Dawnbreak Isle", "Awakening Dais & Sun-Dew Brook",
              "Resonance Ring & Tally Forge", "Dawn-Skiff Jetty & Crypt Gate"]
    title = titles[i]
    font_path = Path("/System/Library/Fonts/Supplemental/Georgia.ttf")
    font = blf.load(str(font_path)) if font_path.exists() else 0
    size = 17 * k
    blf.size(font, size)
    tw = int(blf.dimensions(font, title)[0])
    height = k * 34
    buffer = imbuf.new((w, height))
    pen = (w - tw) // 2
    with blf.bind_imbuf(font, buffer):
        blf.color(font, 1, 1, 1, 1)
        blf.position(font, pen, 11 * k, 0)
        blf.draw_buffer(font, title)
    with buffer.with_buffer() as data:
        mask = np.array(data)[::-1, :, 3:4].astype("f") / 255
    bar = image[y:y + height, x:x + w]
    bar[:] = bar * (1 - mask) + np.array([255, 233, 187]) * mask
    for j in (-1, 1):
        m = w // 2 + j * (tw // 2 + 17 * k)
        n = w // 2 + j * (w // 2 - 14 * k)
        bar[17 * k:17 * k + max(1, k // 2), min(m, n):max(m, n)] = [118, 102, 70]
        for a in range(-4 * k, 4 * k):
            b = 4 * k - abs(a)
            bar[17 * k + a, m - b:m + b] = [228, 174, 88]


def render_sheet(streams, draft):
    scene = studio(streams)
    scene.cycles.samples = 4 if draft else 24
    scene.render.use_persistent_data = True
    k = 1 if draft else 3
    a, b, h, pad = 766 * k, 570 * k, 448 * k, 6 * k
    footer = 34 * k
    image = np.full((2 * (h + footer) + 3 * pad, a + b + 3 * pad, 3), [9, 33, 45], dtype=np.uint8)
    views = [
        ((0, -.8, 2.77), (-.256, -1, .693), 69.4),
        ((-18, -2.61, 3.54), (1, -.23, 1.08), 34.8),
        ((9.31, 10, 3.17), (-.158, -1, .789), 40.3),
        ((18, -12.6, 1.35), (-1, -1, .686), 25.7),
    ]
    for i, (look, direction, scale) in enumerate(views):
        x, y = (a + 2 * pad if i%2 else pad), pad + (h + footer + pad) * (i // 2)
        w = b if i%2 else a
        image[y:y + h, x:x + w] = photograph(scene, w, h, look, direction, scale)
        folio(image, x, y + h, w, k, i)
    dst = oiio.ImageOutput.create(str(SHEET))
    dst.open(str(SHEET), oiio.ImageSpec(image.shape[1], image.shape[0], 3, oiio.UINT8))
    dst.write_image(image)
    dst.close()
    print("Showcase |", image.shape)


if __name__ == "__main__":
    main()
