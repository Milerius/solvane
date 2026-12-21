"""Grand Sky Sanctuary | Blender 5.3.1.

blender -b -t 12 --factory-startup --python-exit-code 1 -P tools/blender/build_dawnbreak_v2.py
Append -- --mesh for geometry alone, -- --draft for a small contact sheet.
Coordinates inside this file are east, north, up in metres. Only the JSON
and glTF writers change basis. The v1 foundry, bronze castings, sail loft
and indexed vertex codec are retained here to keep both builds independent.
"""
import heapq
from collections import Counter, deque
from math import floor, ceil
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

GLB = OUT / "world_dawnbreak_v2.glb"
KIT = OUT / "dawnbreak_v2_foliage.glb"
META = OUT / "dawnbreak_v2_meta.json"
SHEET = OUT / "world_dawnbreak_v2_preview.png"
RNG = random.Random(20261219)
rand, pick = RNG.uniform, RNG.choice
W, D = 320, 268
LAMPS = []
BLOCK, GRASS, STONE, BRIDGE, WATER, WOOD = range(6)
KINDS = ["Blocked", "Grass", "Stone", "Bridge", "Water", "Wood"]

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


def rays(x, y, z, r, n=48):
    row = []
    for i in range(n):
        a = i * tau / n
        dx, dy = cos(a), sin(a)
        row.append((x + dx * r, y + dy * r, z))
    return row


def band(inner, outer, col, mat=MAT):
    for i, p in enumerate(inner):
        j = (i + 1) % len(inner)
        color = col(i) if callable(col) else col
        face([p, outer[i], outer[j], inner[j]], color, mat)


def dial(x, y, h, radius):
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
        if k == .57:
            tips = [polar(x, y, h, radius * (.556 if i%6 == 0 else .44 if i%3 == 0 else .226), tau * i / n)
                    for i in range(n)]
            band(inner, tips, lambda i: (BRONZE, GOLD, INK)[(i + 1)%3])
            band(tips, outer, lambda i: pick(CHALK))
        elif k == .745:
            band(inner, outer, lambda i: TEAL
                 if i%6 else "56dbd1")
        else:
            band(inner, outer, col or (lambda i: pick(CHALK if i%6 else SAND)),
                 METAL if col in (GOLD, BRASS) else MAT)
        inner = outer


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


def hull():
    group("Dawn_Skiff")
    x, y = 17.75, -20.75
    # The loft template is transformed to dock scale after rigging.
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
               (18 + s * 2.28, -19.79, .83)], .044, "e6bb80")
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


def wind_weight(name, mat, height):
    # Alpha on opaque kit materials is a normalized bend mask. Color RGB
    # remains linear and the world pack keeps conventional opacity.
    if name not in GALLERY:
        return 255
    if name.startswith("Tree_"):
        t = smooth((height-.8)/6.7)
        return round(255*t*(1 if mat==LEAF else .16))
    if name.startswith("Cluster_"):
        top = {"WheatStalks":1.1,"ForestFerns":.71,"BrookReeds":1.37}.get(name[8:],.56)
        return round(255*smooth(height/top))
    return 0


class Sanctuary:
    def __init__(self):
        self.binary = bytearray()
        self.data = dict(asset=dict(version="2.0", generator="Solvane / Blender " + bpy.app.version_string),
                         accessors=[], bufferViews=[], nodes=[], meshes=[],
                         materials=[material(i) for i in range(len(FINISH))])
        self.flicker = dict(name="Silent Crypt | blue pilot lights", samplers=[], channels=[])
        self.streams = {}
        self.count = 0
        self.sizes = {}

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
        start = len(self.binary)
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
            colors = [(*c, wind_weight(name, mat, p[2])) for p, n, c in vs]
            attrs = dict(POSITION=self.stream(np.array(positions, "<f4"), "VEC3", 5126, True),
                         NORMAL=self.stream(np.array(normals, "<f4"), "VEC3", 5126),
                         COLOR_0=self.stream(np.array(colors, "u1"), "VEC4", 5121))
            assert len(vs) < 65536
            ind = self.stream(np.array(ids, "<u2"), "SCALAR", 5123)
            prims.append(dict(attributes=attrs, indices=ind, material=mat))
            self.count += len(tris)
        self.sizes[name] = len(self.binary) - start
        nodes.append(node)
        self.data["meshes"].append(dict(name=name, primitives=prims))


    def export(self, path, layout=None):
        for name, batches in GEOMETRY.items():
            self.mesh(name, batches)
        while len(self.binary) % 4:
            self.binary.append(0)
        if layout:
            self.instance_scene(layout)
        else:
            self.data["scenes"] = [dict(name="Grand Sky Sanctuary", nodes=list(range(len(GEOMETRY))))]
        self.data.update(scene=0, buffers=[dict(byteLength=len(self.binary))])
        if self.flicker["channels"]:
            self.data["animations"] = [self.flicker]
        doc = json.dumps(self.data, separators=(",", ":")).encode()
        doc += b" " * (-len(doc) % 4)
        length = len(doc) + len(self.binary) + 28
        with path.open("wb") as file:
            file.write(struct.pack("<4sIII4s", b"glTF", 2, length, len(doc), b"JSON"))
            file.write(doc)
            file.write(struct.pack("<I4s", len(self.binary), b"BIN\x00"))
            file.write(self.binary)
        print(path.name, length, "bytes", self.count, "unique tris", len(self.sizes), "meshes", flush=True)

    def instance_scene(self, layout):
        # Scene 0 is the nursery. Scene 1 links the very same local meshes
        # at their island transforms. Runtime clients can batch by mesh ID.
        nodes = self.data["nodes"]
        n = len(nodes)
        for i, node in enumerate(nodes):
            node["translation"] = gltf(GALLERY[node["name"]])
        for name, rows in layout.items():
            for x, h, z, a, k in rows:
                nodes.append(dict(mesh=list(GEOMETRY).index(name), translation=[x, h, z],
                                  rotation=[0, round(sin(a / 2),7), 0, round(cos(a / 2),7)], scale=[k] * 3))
        self.data["scenes"] = [dict(name="Botanical collection", nodes=list(range(n))),
                               dict(name="Island plantings", nodes=list(range(n, len(nodes))))]


def relocate(names, src, dest, scale):
    for name in names:
        for tris in GEOMETRY[name].values():
            for tri, _, _ in tris:
                for i, (p, c) in enumerate(tri):
                    tri[i] = (tuple(d + (u - s) * scale for u, s, d in zip(p, src, dest)), c)


def clamp(t):
    return min(1., max(t, 0.))


def sweep(points, radii, colors, sides=6, bark=False, mat=MAT):
    """Transport a fluted cross section along each bent limb."""
    ps = list(map(Vector, points))
    prev = None
    for j, (p, r, col) in enumerate(zip(ps, radii, colors)):
        axis = (ps[min(j + 1, len(ps) - 1)] - ps[max(j - 1, 0)]).normalized()
        u = axis.orthogonal().normalized() if prev is None else (u - axis * u.dot(axis)).normalized()
        v = axis.cross(u)
        row, ink = [], []
        for i in range(sides):
            a = tau * i / sides + (.11 * j if bark else 0)
            k = 1 + .15 * sin(2.7 * i + .3 * j) if bark else 1
            row.append(p + (cos(a) * u + sin(a) * v) * (r * k))
            ink.append(tone(col, .85 + .31 * sin(i * 2.67 + .24 * j) if bark else 1))
        if prev is not None:
            link(prev, row, lambda i: [old[i], old[(i+1)%sides], ink[(i+1)%sides], ink[i]],
                 mat, True)
        prev, old = row, ink


def leaf(p, a, length, width, rise, hue, sun, fold=.08):
    """Fold a blade along its midrib and offset the tip from the stem."""
    u = Vector((cos(a), sin(a), 0))
    v = Vector((-sin(a), cos(a), 0))
    p = Vector(p)
    q = p + length * .48 * u + Vector((0, 0, rise * .57 + fold))
    l = q + width * v - Vector((0, 0, fold * .72))
    r = q - width * v - Vector((0, 0, fold * .96))
    t = p + u * length + .38 * width * v + Vector((0, 0, rise))
    face([p, r, t, l], [hue, blend(hue, sun, .54), sun, blend(hue, sun, .76)], LEAF, smooth=True)


def spray(p, heading, size, base, tip, bloom=False):
    """Irregular scalloped fans with staggered leaf tips peeking past the skirt."""
    p = Vector(p)
    mid = blend(base, tip, .54)
    row, edge = [], []
    for i in range(13):
        a = heading + tau * i / 13
        k = (.84 + .27 * cos(a - heading)) * rand(.79, 1.12)
        row.append(p + size * Vector((.45*k*cos(a), .45*k*sin(a), rand(.03, .31))))
        edge.append(p + size * Vector((k*cos(a), k*sin(a), rand(-.36, .12))))
    high = p + Vector((0, 0, .39*size))
    link([p - Vector((0, 0, .35 * size))] * 13, edge, [base, base, mid, mid], LEAF, True)
    link(edge, row, [mid, mid, tip, tip], LEAF, True)
    link(row, [high] * 13, tip, LEAF, True)
    for i in range(13):
        a = heading + tau * i / 13
        for j in range(2):
            q = edge[i] if j == 0 else row[i]
            c = mid if j == 0 else tip
            leaf(q, a + rand(-.64, .64), size*rand(.32, .68), size*rand(.098, .23),
                 size*rand(-.21, .22), c, tone(tip, rand(.94, 1.3)), .14*size)
        if i%4!=3:
            q = edge[i]+Vector(polar(0,0,.081*size,.29*size,a))
            leaf(q,a+.78,.351*size,.094*size,size*(.152*cos(5*i)),mid,tone(tip,1.32),.072*size)
        if bloom and i % 3 == 0:
            q = row[i] + Vector((0, 0, size*.09))
            for j in range(4):
                leaf(q, a + 1.57*j, size*.157, size*.079, size*rand(.06, .17),
                     "f98879", "fff2c8", size*.05)


def roots(k):
    for i in range(9):
        a = tau * i / 9
        pts = [polar(0, 0, h*k, r*k, a+b) for h, r, b in
               [(1.26, .21, -.6), (.63, .42, -.28), (.22, .77, 0),
                (.14, 1.16, .21), (-.09, rand(1.48, 2), .34)]]
        sweep(pts, [u*k for u in (.24, .26, .21, .105, .02)],
              ["785344", "715040", "666137", "847342", "463832"], 7, True)
        if i % 2:
            for j in range(6):
                leaf(pts[2], a + j, .42*k, .09*k, rand(.14, .49)*k, "316237", "acc84c")


def broadleaf(bloom):
    k = 1 if bloom else 1.26
    roots(k)
    stem = [(0, 0, -.24), (0, 0, .35), (-.19, .13, 1.26), (-.11, .26, 2.02),
            (.28, .14, 2.89), (.41, -.18, 3.64), (.17, -.28, 4.64), (.12, .23, 5.86)]
    stem = [Vector(q) * k for q in stem]
    sweep(stem, [r*k for r in (.81, .61, .44, .41, .32, .245, .18, .07)],
          ["50502e", "75723d", "815646", "a45d43", "80523a", "945639", "613331", BARK], 15, True)
    for i in range(6):
        a = i * 2.4 + .44
        p = stem[3 + i//2]
        def bend(r, dz, da):
            return p + Vector(polar(0, 0, k*dz, k*r, a+da))
        reach = (3.3, 2.87, 2.79, 2.57, 2.26, 1.4)[i]
        fork = [p, bend(.55, .61, -.49), bend(1.07, .93, -.34),
                bend(reach*.74, 1.28, .08), bend(reach*.92, 1.98, .17), bend(reach, 2.5, .08)]
        sweep(fork, [r*k for r in (.31, .26, .215, .144, .093, .032)],
              ["63423b", "8c5c46", "794133", "935c41", "784032", "4d3630"], 8, True)
        for s in (-1, 1):
            q = bend(reach + .15, 2.18 - .36*s, .4*s)
            arm = [fork[2], bend(reach*.68, 1.54, .38*s), q, q + Vector((0, .14, .55))]
            sweep(arm, [.16*k, .108*k, .061*k, .023*k], [BARK, "764334", "8f5946", BARK], 6, True)
        for j in range(8):
            b = j * 2.4 + a
            dz = 2.08 + j * .147 + .69 * (i == 5)
            q = bend(reach*.89, dz, .09) + Vector(polar(0, 0, 0, (1.33 - j*.14)*k, b))
            light = clamp(.075*i + .084*j + rand(-.18, .18))
            if bloom:
                base, tip = blend("752336", "e94b60", light), blend("ef5364", "ffccb2", light)
            else:
                base, tip = blend("123d32", "20754a", light), blend("13733c", "a6cf35", light)
            spray(q, b, rand(.8, 1.18)*k, base, tip, bloom)


def cypress():
    sweep([(0, 0, -.24), (0, 0, .7), (.14, 0, 2.8), (-.12, .11, 6), (.28, 0, 9.2)],
          [.51, .29, .21, .13, .021], ["6b693c", "79563d", BARK, "2c533c", TEAL], 9, True)
    for j in range(94):
        a, t = j*2.4, j/94
        w = (1 - t**1.8)**.76 * rand(.86, 1.21) + .05
        x, y, z = .17*sin(t*7), .13*cos(t*5), 1.08+8.28*t
        col = blend("145850", "8ca83c", clamp(t*.65 + rand(-.18, .31)))
        for i in range(7):
            b = a + .17*(i - 3)
            r = w*rand(.81, 1.18)
            p = polar(x, y, z, r*.13, b)
            q = polar(x, y, z+rand(.35, .63), r, b)
            end = polar(x, y, z+rand(1.05, 1.65), r*.83, b+.2)
            face([p, polar(*q, .26*w, b-pi/2), end, polar(*q, .26*w, b+pi/2)],
                 ["123b35", tone(col, .76), tone(col, 1.16), col], LEAF, smooth=True)
            leaf(q, b, .24*w, .14*w, rand(.24, .85), col, tone(col, 1.32))


def meadow(kind):
    grain, reeds = kind == "WheatStalks", kind == "BrookReeds"
    for j in range(33 if grain else 23):
        a = j * 2.4
        x, y, _ = polar(0, 0, 0, rand(.023, .51), a)
        h = rand(.82, 1.16)*(1.12 if grain else 1.37 if reeds else .57)
        bend = rand(.04, .31)
        p = Vector((x, y, -.07))
        q = Vector((x+bend, y+.05*sin(a), h))
        green = pick(["527342", "809d34", "5f962b", "537339"])
        straw = "f8c246" if grain else "c3d754"
        if grain or reeds or (kind == "Wildflowers" and j % 3 == 0):
            sweep([p, (p + q)*.5 - Vector((.047, 0, 0)), q], [.017, .014, .009],
                  [green, straw, straw], 3, mat=LEAF)
        for i in range(3):
            leaf(p, a+i*2.21, rand(.11, .42), rand(.018, .046), h*rand(.37, .88),
                 "ab7124" if grain else green, straw, .13)
        if grain:
            for i in range(6):
                b = a + i*2.55
                leaf(q+Vector((0, 0, -.22+.036*i)), b, .051, .027, .105, "df8521", "ffec88", .023)
        elif reeds and j % 3 == 0:
            sweep([q-Vector((0, 0, .27)), q, q+Vector((.008, 0, .11))], [.05, .044, .006],
                  [BARK, "9a5134", "f9cb71"], 5, mat=LEAF)
        elif kind == "Wildflowers" and j % 3 == 0:
            tip = pick(["fff7c0", "ff5745", "ffe531", "c6a9ff"])
            for i in range(6):
                leaf(q, i*tau/6, .108, .047, rand(.01, .08), "ff8c17", tip, .04)
            gem(*q, (.041, .041, .055), GOLD, LEAF, 5)


def fern():
    for j in range(11):
        a = j * 2.4
        def frond(t):
            return polar(0, 0, -.035 + .57*sin(t*2.3) + .19*t, t*.91, a+t*.48)
        sweep([frond(t/6) for t in range(7)], [.018-i*.002 for i in range(7)], ["94ac41"]*7, 3, mat=LEAF)
        for i in range(11):
            t = .19 + .072*i
            for s in (-1, 1):
                leaf(frond(t), a+.5*t+s*1.16, .21*sin(t*3), .043, .081,
                     "1a5d35", blend("42a946", "cee156", t), .045)


def nursery():
    group("Tree_CoralBlossom")
    broadleaf(True)
    group("Tree_DawnOak")
    broadleaf(False)
    group("Tree_MediterraneanCypress")
    cypress()
    for name in ("WheatStalks", "MeadowGrass", "Wildflowers", "BrookReeds"):
        group("Cluster_" + name)
        meadow(name)
    group("Cluster_ForestFerns")
    fern()
    group("Rock_MossyBoulder")
    boulder(0, 0, .36, (1.34, .94, 1.19), "948579", 9)
    for i in range(19):
        x, y, z = polar(0, 0, 1.17, rand(.04, .74), i*2.4)
        boulder(x, y, z-.41*hypot(x, y), (.38, .32, .27), pick(MOSS), 6, LEAF)
        leaf((x, y, z), i, .28, .056, .45, "418141", "cccf41")
    group("Prop_LanternPost")
    lathe(0, 0, [(-.1, .32, INK), (.3, .32, CHALK[0]), (.43, .23, GOLD, METAL),
                 (2.76, .115, OAK), (2.87, .21, TEAL), (3.07, .14, BRASS, METAL)], 8)
    rod((-.36, 0, 2.71), (.97, 0, 2.71), .081, CEDAR, n=6, caps=True)
    rod((0, 0, 2.16), (.56, 0, 2.7), .069, BRONZE, METAL)
    loop(.79, 0, 2.56, .133, .031, GOLD, n=10)
    lamp(.79, 0, 2.02, 1.2)
    LAMPS.pop()


# Half-metre navigation samples share the triangle interpolation used for the art.
DISTRICTS = [
    ("awakening_dais", "Sun-Bell Citadel & Awakening Dais", -64, -42, 8, 3200, (-80, 0, -67, -21)),
    ("sun_dew_meadow", "Windmill Terraces & Sun-Dew Brook", -48, 4, 5, 5600, (-80, -24, -21, 26)),
    ("blossom_grove", "Whispering Blossom Grove", -49, 48, 6, 4680, (-80, -24, 26, 67)),
    ("tally_forge", "Limestone Quarry & Forge Terrace", 47, 45, 4, 3920, (25, 80, 23, 67)),
    ("resonance_ring", "Resonance Amphitheater & Training Yard", 1, 13, 1, 3600, (-24, 25, -21, 67)),
    ("silent_cloister", "Sunken Cloister & Silent Crypt Courtyard", 58, -2, 2, 2880, (25, 80, -21, 23)),
    ("sky_pier", "Sky-Harbor Village, Inn & Dawn-Skiff Docks", 61, -48, 0, 4000, (0, 80, -67, -21)),
]
PATHS = [
    [(-64,-42),(-60,-29),(-52,-20),(-55,-11),(-51,-3),(-51,12),(-48,20)],
    [(-51,-4),(-40,-4),(-40,11),(-31,14),(-17,11),(1,13)],
    [(-48,20),(-54,32),(-47,47),(-56,54),(-64,49),(-62,38),(-54,32)],
    [(-47,47),(-30,42),(-23,31),(-12,28),(1,13),(15,19),(24,34),(36,39),(47,45)],
    [(-64,-42),(-43,-42),(-32,-46),(-20,-42),(20,-42),(33,-36),(44,-44),(60,-48),(60,-59)],
    [(47,45),(55,32),(48,18),(47,3),(58,-2),(46,-10),(39,-24),(44,-44)],
    [(1,13),(21,6),(34,9),(47,3)],
    [(58,-2),(63,-15),(59,-28),(60,-42)],
]
LOBE = [(-60,-42,19.5,21),(-49,-27,13,16),(-51,0,29,25),(-59,18,19,18),
        (-49,44,26,22),(-26,38,16,13),(-14,21,21,16),(2,12,25,24),
        (18,29,19,17),(46,42,29,23),(59,24,17,14),(33,12,21,15),
        (54,-1,24,24),(46,-24,14,16),(57,-36,21,14),(-37,-43,23,10),(33,-39,18,10)]
DECKS = [(-53.5,-48.5,-1.5,9.5),(-42.5,-37.5,-1.5,9.5),(-20,20,-44.5,-40),
         (42,72,-53,-41),(50,70,-60,-53)]
WATERLINE = 4.61


def smooth(t):
    t = clamp(t)
    return t*t*(3-2*t)


def region(x, y):
    if y < -21:
        return 0 if x < 0 else 6
    if x < -24:
        return 1 if y < 26 else 2
    if x >= 25:
        return 3 if y >= 23 else 5
    return 4


def deck(x, y):
    for i, (l, r, b, t) in enumerate(DECKS):
        if l < x < r and b < y < t:
            return BRIDGE if i < 3 else WOOD
    return 0


def deck_height(x, y):
    if y > -20:
        return 5.075
    return 3.8-.1*x if x < 25 else 0.


def coast(x, y):
    d = max((1-hypot((x-a)/w, (y-b)/h))*min(w, h) for a, b, w, h in LOBE)
    d += 1.12*sin(.35*x+.48*y)+.73*sin(.87*x-.56*y)+.33*cos(1.7*y+x)
    if -53 < y < -30 and abs(x) < 27:
        d = max(d, min(abs(x)-18.27, 4.8-abs(y+42.25)))
    if -48 < y < -29 and x > 37:
        d = max(d, min(x-39, 74-x, y+45.39))
    if abs(y-4) < 5 and x < -66:
        d = max(d, min(x+78.32, 5-abs(y-4)))
        d = min(d, x+78.32)
    if abs(x+35) < 5 and -27 < y < -10:
        d = max(d, min(y+20.42, 5-abs(x+35)))
        d = min(d, y+20.42)
    return min(d, 79.4-abs(x), 66.61-abs(y))


def stream(x, y):
    if y < -26:
        return -24.
    pond = 7.24-hypot((x+63)*.86, y-4)
    race = 1.94-hypot(x+56.16, min(0, y+5.23)) if y<3 else -100.
    center = 4 + .85*sin(.41*(x+51)) + .44*sin(.87*(x+51))
    brook = 2.43+1.26*smooth((-x-70)/5)-hypot(max(0, x+35), y-center)
    out = 2.14+1.32*smooth((-y-12)/7)-hypot(x+35+.92*sin(y*.44), max(0, y-3.6))
    return max(pond, brook, out, race)


def road(x, y):
    best = 10000.
    for path in PATHS:
        for (u, v), (p, q) in zip(path, path[1:]):
            a, b = p-u, q-v
            k = clamp(((x-u)*a+(y-v)*b)/(a*a+b*b))
            best = min(best, (x-u-a*k)**2+(y-v-b*k)**2)
    return sqrt(best)


def paving(x, y, dist):
    plazas = [hypot(x+64, y+42)-11, hypot(x-1, y-13)-14, hypot(x-47, y-45)-13,
              hypot(x-58, y+2)-10, hypot(x-54, y+36)-11]
    return min(min(plazas)*.59, dist-1.42+.26*sin(.47*x+.62*y))


def plateau(x, y):
    west = 5+clamp((y-21)/10) + 3*clamp((-y-16)/18)*clamp((-x-30)/18)
    east = 2+2*clamp((y-17)/15)-2*clamp((-y-13)/15)
    center = min(5, 1+max(0, y-21)*.174)
    h = center+(west-center)*clamp((-x-10)/22)+(east-center)*clamp((x-13)/21)
    ridge = min(8, max(0, 3.8-.1*x))
    k = clamp((-y-19)/16)*clamp((46-x)/18)*clamp((x+55)/13)
    h += (ridge-h)*k
    if y < -27 and x >= 24:
        h = max(0, 3.8-.1*x)
    return h


@lru_cache(None)
def terrain(x, y):
    d, path, river = coast(x,y), road(x,y), stream(x,y)
    h = plateau(x,y)
    stone = paving(x,y,path)
    noise = (.56*sin(.364*x+.154*y)+.43*sin(.47*y-.21*x)+.16*cos(x+1.23*y))
    wind = clamp((stone-1)/5)*smooth((-river-1)/4)
    h += noise*wind*.69
    if -74 < x < -56 and 10 < y < 23:
        h += smooth((y-10)/4)*smooth((23-y)/3)*smooth((-56-x)/4)*1.32
    if x < -29 and river > -1.1:
        h = 5 - .82*smooth((river+1.1)/1.69) - .59*clamp(river/4) + noise*.082
    if deck(x,y):
        h = min(h, deck_height(x,y)-.17)
    if 40 <= x <= 74 and -51 <= y <= -40:
        h = 0 if y >= -41 else -.15
    if 18 <= abs(x) <= 23 and abs(y+42) < 4:
        h = min(h, 3.8-.1*x-(.17 if abs(x)<20 else 0))
    if hypot(x+64,y+42) < 10.4:
        h = 7.94
    if max(abs(x-1.25),abs(y-13.25)) < 7.6:
        h = .938
    return h, d, river, stone, noise


def sample(x, y, field=0):
    a, b = floor(x), floor(y)
    u, v = x-a, y-b
    p, q = terrain(a,b)[field], terrain(a+1,b+1)[field]
    if u > v:
        return p*(1-u)+q*v+terrain(a+1,b)[field]*(u-v)
    return p*(1-v)+q*u+terrain(a,b+1)[field]*(v-u)


def pigment(x, y, data):
    h, d, wet, stone, noise = data
    shade = .5+.21*noise+.15*sin(.14*x+.26*y)+.09*cos(.61*x+.29*y)
    meadow = blend("357455", "bad550", clamp(shade))
    if x > 22 and y > 24:
        meadow = blend("877167", "d5b17d", shade)
    if x > 36 and abs(y) < 18:
        meadow = blend("305953", "8ba34c", shade)
    if -70 < x < -53 and 11 < y < 24:
        meadow = blend("a56a26", "f7c641", shade)
    rock = blend("c1845c", "ffe5ac", clamp(shade+.14))
    color = blend(meadow, rock, smooth((1.1-stone)/2))
    color = blend(color, "265d50", .39*smooth((2-d)/2))
    if wet > -1.3:
        color = blend(color, blend("328e88", "145d74", clamp(wet/4)), smooth((wet+1.3)/2))
    return tone(color, rand(.94, 1.05))


def clip(row, value):
    out = []
    for i, b in enumerate(row):
        a = row[i-1]
        l, r = value(a), value(b)
        if l*r < 0:
            t = l/(l-r)
            out.append(tuple(x+(y-x)*t for x,y in zip(a,b)))
        if r >= 0:
            out.append(b)
    return out


@lru_cache(None)
def vertex(x, y):
    data = terrain(x, y)
    return (x, y, data[0], data[1], *pigment(x,y,data))


@lru_cache(None)
def under(x, y):
    # The weight of the larger promontories draws the limestone to separate keels.
    h = -6.5-max(max(0., 1-hypot((x-u)/w,(y-v)/d)) * (w*.81)
                 for u,v,w,d in LOBE)
    return (x, y, h+.57*cos(x*.87+y*.28)+.41*sin(y*.85))


@lru_cache(None)
def strata(x, y, h):
    base = under(x,y)
    u, v = .13*sin(x*3+y), .13*cos(x+y*2)
    patina = 1+.17*sin(x*.72+y*.37)+.112*cos(y*1.52-x*.85)
    course = [(h,0,"9cb94a"),(h-.55,.67,"658443"),(h-1.04,1.3,"e4c5a1"),
              (h*.54-1.61,.12,"c59172"), (h*.54-2.24,2.4,"ffe4ac"),
              (h*.24-3.72,1.34,"ab796b"),(-5.3,.5,"78606a"),(base[2],0,"55455c")]
    return [((x+u*k,y+v*k,z),tone(c,patina)) for z,k,c in course]


def escarpment(a, b):
    # Contour edges follow the CCW top rim. Traverse down, then along it.
    left, right = strata(*a[:3]), strata(*b[:3])
    for i in range(len(left)-1):
        ps, cs = zip(left[i], left[i+1], right[i+1], right[i])
        face(ps, list(cs), smooth=True)


def patch(row):
    if min(p[3] for p in row) < 0:
        row = clip(row, lambda p:p[3])
    if len(row) < 3:
        return
    group("Sanctuary_Ground")
    face([p[:3] for p in row], [tuple(round(c) for c in p[4:]) for p in row], smooth=True)
    group("Limestone_Strata")
    for i, p in enumerate(row):
        if abs(p[3]) < .00001 and abs(row[i-1][3]) < .00001:
            escarpment(row[i-1], p)
    lower = [under(*p[:2]) for p in row[::-1]]
    face(lower, [blend("634c59", "353750", clamp(-p[2]/22)) for p in lower], smooth=True)
    if row[0][0] < -29 and max(stream(*p[:2]) for p in row) > -.42:
        water = clip(row, lambda p: WATERLINE-p[2])
        group("Sun_Dew_Brook")
        face([(p[0],p[1],WATERLINE) for p in water],
             [blend("83f8cf","13a9bd", clamp((WATERLINE-p[2])*1.63)) for p in water], RIVER, smooth=True)


def limestone():
    for x in range(-80,80):
        for y in range(-67,67):
            a,b,c,d = vertex(x,y), vertex(x+1,y), vertex(x+1,y+1), vertex(x,y+1)
            if max(p[3] for p in (a,b,c,d)) > 0:
                patch([a,b,c])
                patch([a,c,d])
    group("Fractured_Keels")
    for x,y,w,d in LOBE:
        for j in range(7):
            a,b = x+rand(-.74,.74)*w, y+rand(-.78,.78)*d
            if coast(a,b) < 2:
                continue
            depth = -under(a,b)[2]
            k = rand(1.34,4.52)
            row = circle(a+rand(-2,2),b,-depth-rand(3,12),.23*k,6)
            face(row[::-1], "423c56")
            for h,r,col in [(-depth*.83,.81,"5d5364"),(-depth*.68,1,"956d6a"),(-4,.91,"b38b73")]:
                nxt = circle(a,b,h,k*r,6,.22)
                link(row,nxt,col,smooth=True)
                row = nxt
    for _ in range(94):
        x,y = rand(-77,77),rand(-60,61)
        if abs(coast(x,y)) < 10:
            boulder(x,y,rand(-27,-9),(rand(.4,2),rand(.5,2),rand(1,4)),pick(CLIFF))


GALLERY = {
    "Tree_CoralBlossom": (-6,0,0), "Tree_DawnOak": (6,1,0), "Tree_MediterraneanCypress": (0,0,0),
    "Cluster_WheatStalks": (-6,-4,0), "Cluster_MeadowGrass": (-4,-4,0),
    "Cluster_Wildflowers": (-2,-4,0), "Cluster_BrookReeds": (0,-4,0),
    "Cluster_ForestFerns": (2,-4,0), "Rock_MossyBoulder": (4,-4,0), "Prop_LanternPost": (6,-4,0),
}


def riverscape():
    group("Submerged_Pebbles")
    for _ in range(314):
        x,y = (rand(-77,-34),rand(-3,11)) if rand(0,1)<.72 else (rand(-38,-31),rand(-20,5))
        h = sample(x,y)
        if h > WATERLINE-.15:
            continue
        r = rand(.074,.41)
        boulder(x,y,h+.041,(r,r*.81,r*.57),pick(["488389","7caf97","b8d6a5","a48965"]),5)
        if RNG.random() < .39:
            face(rect(x,y,WATERLINE+.021,rand(.13,.74),.034,a=.21*y), "c2fff5", LEAF)
    group("Pond_Cascade")
    falls(-78.32,4,WATERLINE,6.62,37,True)
    group("Southern_Cleft")
    falls(-34.54,-20.42,WATERLINE,6.27,44)


def trestles():
    for i,(l,r,b,t) in enumerate(DECKS):
        group(["Honey_Cedar_West","Honey_Cedar_East","Sunroad_Viaduct","Village_Quay","Sky_Pier"][i])
        along = i==2
        span, width = (r-l,t-b) if along else (t-b,r-l)
        def walk(u,v,dh=0):
            x,y = (l+u,b+v) if along else (l+v,t-u)
            return x,y,deck_height(x,y)+dh
        n = round(span/.41)
        lanes = max(1,round(width/5))
        for j in range(n):
            for m in range(lanes):
                a, c = span*j/n, span*(j+1)/n
                v, w = width*m/lanes, width*(m+1)/lanes
                col = pick(["955137","c98249","d48b52","b06844","db995c","ba7146"])
                face([walk(a,v),walk(c,v),walk(c,w),walk(a,w)],
                     [tone(col,.71),col,tone(col,1.08),tone(col,.91)])
        lower = [walk(a,v,-.34) for a,v in [(0,0),(span,0),(span,width),(0,width)]]
        upper = [(x,y,h+.34) for x,y,h in lower]
        for j in range(4):
            if i==4 and j==3:
                continue
            k = (j+1)%4
            face([lower[j],lower[k],upper[k],upper[j]], BARK)
        face(lower[::-1], BARK)
        if i>=3:
            continue
        group("Braided_Rails")
        count = 10 if along else 4
        for sign,v in [(-1,-.28),(1,width+.28)]:
            rod(walk(0,v,-.18),walk(span,v,-.18),.256,CEDAR,n=6,caps=True)
            for j in range(count+1):
                u = .18+(span-.36)*j/count
                rod(walk(u,v,-.64),walk(u,v,1.17),.146,OAK,n=7,caps=True)
                gem(*walk(u,v,1.22),(.16,.16,.19),GOLD,METAL)
                if j:
                    v0 = u-(span-.36)/count
                    mid = (u+v0)/2
                    cable([walk(v0,v,.94),walk(mid,v,.76),walk(u,v,.94)],.067,"e8ae63",n=5)
                    if along:
                        cable([walk(v0,v,-.4),walk(mid,v,-1.62),walk(u,v,-.4)],.16,BRONZE,n=5)
    group("Harbor_Piles")
    for y, row in [(-60.37,[49.8,53,56,64,67,70.2]),(-53.31,[42.2,46,74-2.3]),(-47,[41.64,72.32])]:
        for x in row:
            lathe(x,y,[(-3,.16,BARK),(-2.31,.27,OAK),(-.21,.28,BARK),(.62,.27,CEDAR),
                       (.74,.29,BRASS,METAL),(.83,.25,OAK)],7,bottom=True)
            if y<-59 and x in (53,67):
                rod((x,y,.77),(x,y,2.52),.083,BRONZE,METAL)
                lamp(x,y,2.85,1.15)
    for x in (50,55,60,65,69.8):
        rod((x,-60.26,-.47),(x,-47,-.47),.31,OAK,caps=True)
    for y in (-52.79,-47.7):
        rod((41.67,y,-.55),(72.27,y,-.55),.31,BARK,caps=True)


def window(x, y, h, k, shutters=True):
    block(x,y,h,1.25*k,.19*k,1.65*k,BARK,bevel=0)
    for s in (-1,1):
        for j in range(2):
            w = x+s*.261*k
            face([(w+a*k,y-.108*k,h+(.16+j*.694+b)*k)
                  for a,b in [(-.201,0),(.201,0),(.201,.58),(-.201,.58)]],SUN,FIRE)
        if shutters:
            block(x+s*.88*k,y-.11*k,h+.071*k,.408*k,.21*k,1.47*k,TEAL,bevel=0,a=-s*.32)
    block(x,y-.07*k,h-.091*k,1.57*k,.46*k,.145*k,CEDAR,bevel=0)


def roof(x,y,z,w,d,rise,col=CLAY):
    # Hand-set barrel tiles run parallel to the slope and have a thick lower lip.
    for sign in (-1,1):
        def tile(a,t):
            return (x+w*a,y+sign*d*t/2,z+rise*(1-t)+.18*t*t)
        rows,cols = 6,round(w/.69)
        for i in range(cols):
            u,v = i/cols-.5,(i+1)/cols-.5
            for j in range(rows):
                t,b = j/rows,(j+1)/rows
                ps = [tile(u,t),tile(v,t),tile(v,b),tile(u,b)]
                clay = tone(col,rand(.64,1.29))
                face(ps if sign>0 else ps[::-1], [clay,clay,tone(clay,.81),tone(clay,.81)])
            rod(tile(u,.012),tile(u,1.021),.082,tone(col,1.3),n=5,caps=True)
        for side in (-.5,.5):
            rod(tile(side,0),tile(side,1.05),.171,OAK,n=6,caps=True)
        rod(tile(-.51,1),tile(.51,1),.167,BARK,n=6,caps=True)
    rod((x-w*.54,y,z+rise),(x+w*.54,y,z+rise),.213,RED,n=7,caps=True)


def house(x,y,h,w,d,eaves,inn=False):
    front = y-d/2
    rise = d*.51
    block(x,y,h-.92,w,d,eaves+.92,"f4c98a",bevel=0)
    block(x,y,h-.76,w+.24,d+.22,1.66,"aa7a63",bevel=0)
    for s in (-1,1):
        e = x+s*w/2
        gable = [(e,front,h+eaves),(e,y+d/2,h+eaves),(e,y,h+eaves+rise)]
        face(gable if s>0 else gable[::-1],"d9a570")
        for t in (-1,1):
            block(e,y+t*d/2,h-.37,.35,.34,eaves+.59,BARK,bevel=0)
        for j in range(3):
            u,v = front+d*j/3, front+d*(j+1)/3
            rod((e,u,h+.91),(e,v,h+eaves),.103,OAK,n=5)
    for dz in (.88,eaves-.28,eaves*.53):
        block(x,y,h+dz,w+.32,d+.3,.23,OAK,bevel=0)
    for j in range(5):
        a = x+(j-2)*w*.185
        if j != 2:
            window(a,front-.087,h+1.23,.86,inn)
        if inn:
            window(a,front-.132,h+eaves*.56,.96)
        if j:
            u = a-w*.0925
            block(u,front-.1,h+.81,.154,.26,eaves-.7,BARK,bevel=0)
    block(x,front-.085,h-.34,1.74,.34,3.28,TEAL,bevel=0)
    for s in (-1,1):
        block(x+s*.96,front-.19,h-.38,.19,.39,3.49,OAK,bevel=0)
        gem(x+s*.21,front-.294,h+1.3,.089,GOLD,METAL)
    arch(x,front-.29,h+2.72,.8,.29,.45,0,7)
    roof(x,y,h+eaves-.17,w+1.42,d+1.79,rise)
    block(x-w*.26,y+.71,h+eaves,1.19,1.27,rise+1.29,RED,bevel=0)
    block(x-w*.26,y+.71,h+eaves+rise+1.13,1.37,1.44,.37,CHALK[1],bevel=0)
    if inn:
        porch(x,front,h)


def porch(x,y,h):
    for s in (-1,1):
        u = x+2.42*s
        block(u,y-1.92,h-.35,.31,.32,4.06,OAK,bevel=0)
        rod((u,y-1.92,h+2.59),(u-s*.91,y-1.92,h+3.67),.097,CEDAR)
        lamp(u,y-2.24,h+2.82,1.24)
    roof(x,y-1.05,h+3.48,5.63,3.17,.61,TEAL)
    for i in range(10):
        u = x-5.06+i*1.12
        z = h+5.73-1.07*sin(i*pi/9)
        q = (u,y-.81,z)
        if i:
            rod(p,q,.021,BARK,n=4)
            face([p,q,(u-.57,y-.84,z-.58)],pick([TEAL,GOLD,CLAY]),SILK)
        p=q
    rod((x+5.44,y+.16,h+4.3),(x+5.44,y-2.67,h+4.3),.12,BARK,caps=True)
    loop(x+5.44,y-2.52,h+3.32,.82,.127,GOLD)
    bell(x+5.44,y-2.52,h+3.84,1.17)


def windmill(x,y,h):
    group("Terrace_Windmill")
    courses = [(-1,3.65,CLIFF[2]),(.83,3.54,CHALK[1]),(1.11,3.67,OAK),(5.18,3.07,PALE),
               (5.49,3.46,OAK),(5.74,3.61,CEDAR),(6.09,2.98,RED),(10.1,2.63,CHALK[0]),
               (10.42,2.94,OAK),(10.57,3.14,GOLD),(12.46,2.22,RED),
               (13.73,.74,CLAY),(14.47,.16,TEAL)]
    lathe(x,y,[(h+z,r,c) for z,r,c in courses],16,pi/16)
    for i in range(16):
        a = (i+.5)*tau/16
        p = polar(x,y,h+5.69,3.49,a)
        q = polar(x,y,h+6.78,3.49,a)
        rod(p,q,.068,BARK,n=5)
        rod(q,polar(x,y,h+6.78,3.49,a+tau/16),.069,CEDAR,n=5)
        rod(polar(x,y,h+6,3,a),polar(x,y,h+10.41,2.62,a),.086,OAK,n=5)
    window(x,y-3.23,h+1.83,1.24)
    rod((x,y,h+14),(x,y,h+16.42),.074,BRASS,METAL)
    face([(x,y,h+16.37),(x+2.75,y+.48,h+15.83),(x,y,h+15.38)],TEAL,SILK)
    group("Windmill_Sails")
    z = h+9.34
    rod((x,y-2.05,z),(x,y-4.9,z),.38,OAK,caps=True)
    gem(x,y-5.04,z,(.59,.48,.59),GOLD,METAL,9)
    for j in range(4):
        a = j*pi/2+.63
        def spar(r,v):
            return (x+r*cos(a)-v*sin(a), y-4.52+v*.27, z+r*sin(a)+v*cos(a))
        rod(spar(.18,0),spar(8.66,0),.132,OAK,n=6,caps=True)
        rod(spar(2.07,1.18),spar(8.47,1.83),.071,CEDAR,n=5,caps=True)
        for i in range(10):
            r = 2.08+i*.64
            w = .97+.102*r
            rod(spar(r,-.19),spar(r,w+.07),.054,BRONZE,n=5)
            face([spar(r,.04),spar(r,w),spar(r+.64,w+.065),spar(r+.64,.04)],
                 TEAL if i in (0,8) else GOLD if i==9 else PALE,SILK)


def mills():
    windmill(-64,17,sample(-64,17))
    group("Millhouse")
    house(-61,-6.8,5,8,6,4.53)
    group("Millwheel")
    x,y,z = -56.19,-4.76,6.23
    for v in (-.66,.66):
        loop(x-v,y,z,2.28,.173,OAK,axis=pi/2,mat=MAT,n=20)
        loop(x-v,y,z,2.09,.064,BRASS,axis=pi/2,n=20)
    rod((x-2.3,y,z),(x+1,y,z),.31,BARK,n=9,caps=True)
    for i in range(16):
        a = i*tau/16
        def paddle(r,v):
            return (x-v,y+r*cos(a),z+r*sin(a))
        if i%2==0:
            rod(paddle(.18,0),paddle(2.41,0),.12,CEDAR,n=5)
        face([paddle(2.01,-.78),paddle(2.49,-.78),paddle(2.49,.78),paddle(2.01,.78)],OAK,SILK)
    for j in range(3):
        y = 11.6+4.57*j
        for i in range(9):
            x = -71+i*1.86
            h = sample(x,y)
            block(x,y,h-.51,1.826,.43,.83,pick(SAND),bevel=0,a=rand(-.06,.06))
            if i%2 == 0:
                rod((x,y,h+.24),(x,y,h+1.01),.11,BARK,caps=True)
                if i:
                    rod(last,(x,y-.1,h+.76),.066,CEDAR)
                last = (x,y-.1,h+.76)



def falls(x, y, h, width, length, west=False):
    for i in range(9):
        def pt(t, side):
            k = (i + side) / 9 - .5
            across = width * (k * (1 - t * .58) + .034 * t * sin(t * 9 + (i + side) * .6))
            out = 3.96 * sqrt(t) + .064 * sin(t * 7) + .018 * k * t + t * 2.75
            return (x - out if west else x + across, y + across if west else y - out, h - t * length)
        end = rand(.86, 1.04)
        steps = [0, .007, .023, .072, .16, .34, .64, end]
        for a, b in zip(steps, steps[1:]):
            col = blend("0dcde3", "b3ffff", min(1, a + .12 * abs(i - 4)))
            strip = [pt(a, 0), pt(a, .999), pt(b, .999), pt(b, 0)]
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



def gateway(x,y,h,r,angle,crypt=False):
    for s in (-1,1):
        a,b = x+s*(r+.42)*cos(angle),y+s*(r+.42)*sin(angle)
        pillar(a,b,h-.38,4.91,.56)
        if crypt:
            lamp(a,b-.91,h+2.42,1.66,True)
            ivy(a+.31,b-.64,h+4.52,2.4)
    arch(x,y,h+4.53,r,.96,1.24,angle,13,crypt)
    if not crypt:
        bell(x,y,h+4.35+r,1.8)


def citadel():
    group("Awakening_Dais")
    dial(-64,-42,8,10.36)
    link(circle(-64,-42,7.36,10.36,48),circle(-64,-42,8,10.36,48),SAND[2])
    group("Vista_Arch")
    gateway(-53,-42,8,4.21,-pi/2)
    group("Six_Orders")
    for j in range(6):
        a = (j+.5)*tau/6+.19
        x,y,h = polar(-64,-42,0,11.86,a)
        h = sample(x,y)
        col = ["268f75","c94830","3787bc","784993","d67530","265861"][j]
        lathe(x,y,[(h-.4,.95,CLIFF[2]),(h+.28,.97,SAND[1]),(h+.51,.82,GOLD,METAL),
                   (h+1.86,.52,col),(h+2.08,.67,PALE),(h+2.19,.71,BRASS,METAL)],8)
        loop(x,y,h+3.03,.86,.09,GOLD,a+pi/2,n=12)
        gem(x,y,h+3.04,(.49,.49,.79),col,METAL,3+j)
        gem(x,y,h+4.18,.15,ICE,GLOW)
    broken_bell()
    relocate(["Shattered_Bell"],(-22.47,-4.64,2.25),(-71,-36,8.28),1.85)


def arena():
    x,y = 1.25,13.25
    group("Resonance_Floor")
    for i in range(-7,8):
        for j in range(-7,8):
            k = max(abs(i),abs(j))
            if k<5:
                col = "dfc197" if (i+j)%2 else "f4deb2"
            elif k==5:
                col = TEAL if i*j or i+j else GOLD
            else:
                col = pick(CHALK)
            face(rect(x+i,y+j,1,1,1),col)
    link(rect(x,y,.59,15,15),rect(x,y,1,15,15),OAK)
    group("Resonance_Amphitheater")
    for i in range(4):
        a = (i+.5)*pi/2
        for j in range(2):
            seats(x,y,1+j*.31,10.47+j*1.14,a-.54,1.08,11)
        u,v,_ = polar(x,y,0,14.24,a)
        h = sample(u,v)
        pillar(u,v,h-.27,6.32,.81,True)
        lathe(u,v,[(h+6.01,1.02,TEAL),(h+6.48,.88,TEAL),(h+6.62,.92,GOLD,METAL),
                   (h+8.08,.11,TEAL)],8)
        gem(u,v,h+8.22,(.18,.18,.38),ICE,GLOW)
        u,v,_ = polar(x,y,0,9.78,a-.61)
        lathe(u,v,[(.76,.49,INK),(2,.34,TEAL),(2.44,.68,BRONZE),(2.58,.72,GOLD,METAL)],8)
        for j in range(5):
            gem(*polar(u,v,2.9,.26,j*tau/5),(.24,.24,rand(.46,.93)),SUN,FIRE,5)
    group("Sparring_Yard")
    for x in (11,14,17):
        y = 2+.31*(x-11)
        h = sample(x,y)
        rod((x,y,h-.27),(x,y,h+2.23),.13,OAK)
        rod((x-.98,y,h+1.36),(x+.98,y,h+1.36),.107,CEDAR,caps=True)
        boulder(x,y,h+2.08,(.36,.35,.42),"e9b65b",8)
        lathe(x,y,[(h+.72,.24,BARK),(h+1.27,.46,CEDAR),(h+1.55,.47,CLAY),(h+1.69,.32,RED)],7)


def hollow(x,y,h,a):
    def rim(d,r):
        return [(x+cos(a)*d-sin(a)*cos(t)*r,y+sin(a)*d+cos(a)*cos(t)*r,
                 h+sin(t)*r+.056*d) for t in (tau*i/11 for i in range(11))]
    for lo,hi,c in [((-3,.69),(3,.54),BARK),((3,.54),(3,.39),CEDAR),
                    ((3,.39),(-3,.47),"3a2730"),((-3,.47),(-3,.69),OAK)]:
        link(rim(*lo),rim(*hi),c)
    for i in range(9):
        d = rand(-2.87,2.82)
        boulder(x+cos(a)*d,y+sin(a)*d,h+.54+.05*d,(.49,.32,.26),pick(MOSS),5)
    rod((x,y,h),(x+.65,y+.32,h+1.22),.27,OAK,tip=.16,caps=True)


def grove():
    group("Whispering_Grove")
    hollow(-58,45,sample(-58,45)+.41,.84)
    hollow(-44,35,sample(-44,35)+.43,-.23)
    hollow(-45,-3.9,sample(-45,-3.9)+.43,.04)
    for i in range(13):
        x,y = -51.4+.68*i,47.7+.61*i+.27*sin(i)
        h = sample(x,y)
        lathe(x,y,[(h-.22,.48,CLIFF[3]),(h+.013,.41,pick(CHALK))],7,i)
    group("Wild_Shrine")
    x,y = -42,57
    h = sample(x,y)
    lathe(x,y,[(h-.62,1.86,CLIFF[2]),(h+.41,1.79,CLIFF[1]),(h+.67,1.33,"66824a"),
               (h+2.41,.82,TEAL),(h+2.76,1.14,BRASS,METAL)],7)
    for i in range(5):
        a,b,_ = polar(x,y,0,1.78,tau*i/5)
        gem(a,b,h+1.15,(.46,.42,1.89),pick(MOSS))
    loop(x,y,h+4.27,1.48,.16,GOLD,n=16)
    gem(x,y,h+4.24,(.68,.64,1.1),ICE,GLOW)


def workbench(x,y,h,job):
    group(job)
    block(x,y,h-.14,2.28,1.05,1.01,OAK,bevel=0)
    block(x,y,h+.86,2.51,1.31,.16,CEDAR,bevel=0)
    if job=="Tailors_Frame":
        for s in (-1,1):
            rod((x+s*.91,y,h+.94),(x+s*.91,y,h+2.88),.082,BARK,caps=True)
        for dh in (1.19,2.73):
            rod((x-1.11,y,h+dh),(x+1.11,y,h+dh),.114,OAK,caps=True)
        for i in range(12):
            u = x-.79+i*.132
            face([(u,y,h+1.2),(u+.132,y,h+1.2),(u+.132,y,h+2.76),(u,y,h+2.76)],
                 [TEAL,PALE,TEAL,CLAY][i%4],SILK)
    elif job=="Herbalist_Still":
        for i in range(4):
            u = x-.77+i*.49
            lathe(u,y,[(h+1.02,.16,INK),(h+1.29,.22,[TEAL,RED,GOLD,LAGOON][i]),
                       (h+1.47,.081,ICE),(h+1.65,.093,OAK)],7)
        loop(x,y+.22,h+1.89,.71,.044,BRASS,n=12)
    elif job=="Smiths_Anvil":
        block(x,y,h+1.02,.61,.52,.32,INK)
        block(x,y,h+1.32,1.26,.62,.31,"4d5061",METAL)
        rod((x-.62,y,h+1.47),(x-1.22,y,h+1.59),.22,INK,METAL,8,.014,True)
    else:
        for i in range(5):
            gem(x-.86+i*.4,y,h+1.18,(.19,.31,.23),pick([TEAL,BRASS,CLIFF[2],ICE]))


def forge():
    group("Limestone_Cuts")
    for i in range(10):
        x = 32+i*3.48
        for j in range(3):
            y = 54.76+j*2.08+sin(i*.67)
            if sample(x,y,1)<.64:
                continue
            h = 2.26+2.08*j+rand(-.41,.41)
            block(x,y,2.58,3.43,3.7,h,pick(CHALK+CLIFF),bevel=.13,a=rand(-.037,.037))
            if i%2==0 and j==0:
                for k in range(6):
                    gem(x+rand(-1,1),y-1.86,4+rand(.07,.82),(.24,.37,rand(.48,1.26)),pick([GOLD,ICE,TEAL]),METAL,5)
    group("Initiate_Tally_Forge")
    for x in (41,53):
        for y in (41,49):
            pillar(x,y,3.54,5.63,.66)
            for s in (-1,1):
                rod((x,y,7.36),(x+1.47*s,y,9.4),.15,OAK)
        block(x,45,9.12,.41,10.68,.31,OAK,bevel=0,bottom=True)
    roof(47,45,9.36,15,10.23,2.83,TEAL)
    lathe(47,48,[(3.88,1.34,BARK),(5.09,1.43,CLAY),(5.36,1.54,BRASS,METAL),
                 (6.25,1.35,RED),(7.7,.73,CLAY),(12.51,.64,RED),(12.91,.86,BRONZE)],10)
    gem(47,46.76,5.22,(.86,.29,.93),SUN,FIRE,9)
    group("Tally_Bowl")
    lathe(47,44,[(3.84,.93,RED),(4.36,.94,TEAL),(4.48,.64,GOLD,METAL),
                 (4.99,.53,BRONZE),(5.43,1.06,BRASS,METAL),(5.57,.96,GOLD,METAL),
                 (5.36,.78,INK),(5.21,.56,SUN,FIRE)],12)
    loop(47,44.38,6.31,.98,.097,GOLD,n=14)
    bell(47,44.38,7.14,1.16)
    for x,y,job in [(43,44,"Smiths_Anvil"),(51,44,"Tailors_Frame"),(38,49,"Miners_Sorter"),
                    (-48,14,"Herbalist_Still"),(-53,51,"Lumber_Bench"),(69,-39,"Fishing_Table")]:
        workbench(x,y,sample(x,y),job)


def cloister():
    group("Silent_Crypt")
    gateway(59,5,2,2.78,0,True)
    block(59,6.33,1.36,7.65,2.38,7.61,"303446",bevel=.24)
    for i in range(9):
        x = 59+(i-4)*.53
        rod((x,4.96,2),(x,4.96,7.64-.09*(i-4)**2),.084,TEAL,n=5)
    for x in (54,64):
        h = sample(x,2)
        lathe(x,2,[(h-.47,1.04,CLIFF[0]),(h+.35,1.09,CLIFF[1]),(h+.52,.83,TEAL),
                   (h+5.88,.47,"5c6562"),(h+6,.51,GOLD,METAL),(h+7.13,.061,INK)],4,pi/4)
        gem(x,1.4,h+3,(.19,.21,1.31),SKY,BLUE)
    group("Cloister_Ruins")
    for x,y in [(45,10),(68,-8)]:
        for j in range(4):
            u = x+4.18*(j-1)
            h = sample(u,y)
            if coast(u,y)<1:
                continue
            pillar(u,y,h-.64,4.53 if j!=3 else 2.06,.56)
            if j<2:
                arch(u+2.09,y,h+3.85,1.71,.61,.96+.11*j,0,9)
                for k in range(6):
                    boulder(u+rand(.79,3.11),y,h+6.06,(.68,.53,.42),pick(MOSS),5)
                ivy(u,y-.57,h+3.88,2.41)


def market(x,y,h,col):
    for u in (-2.18,2.18):
        for v in (-1.24,1.24):
            rod((x+u,y+v,h-.4),(x+u,y+v,h+3.74),.104,BARK,caps=True)
    for i in range(10):
        c = col if i%2 else PALE
        def awning(u):
            return [(x+u,y+v,h+k) for v,k in [(-1.73,2.84),(-1.55,3.38),(.37,4.26),(1.58,3.56)]]
        a,b = awning(i*.5-2.5),awning(i*.5-2)
        link(b,a,c,SILK,closed=False)
    block(x,y,h-.42,4,1.68,1.41,CEDAR,bevel=0)
    for j in range(4):
        for k in range(6):
            boulder(x-1.6+j+rand(-.27,.25),y+rand(-.61,.62),h+1.09,(.18,.19,.22),
                    [CLAY,GOLD,MOSS[0],RED][j],5)


def village():
    group("Travelers_Inn")
    house(51,-33,0,13,9,7.36,True)
    group("Merchants_Row")
    market(62,-36,0,CLAY)
    market(68,-33,sample(68,-33),TEAL)
    group("Quest_Board")
    for x in (41.3,44.1):
        block(x,-38,-.88,.27,.25,3.82,BARK,bevel=0)
    block(42.7,-38,.86,3.21,.17,1.77,CEDAR,bevel=0)
    for j in range(4):
        block(41.61+j*.716,-38.147,1.18+rand(-.11,.22),.604,.054,rand(.78,1.11),pick(CHALK),bevel=0)
    roof(42.7,-38,2.78,3.73,1.39,.46,TEAL)
    hull()
    relocate(["Dawn_Skiff","Chorus_Split_Sail"],(17.75,-20.75,.4),(60,-62.12,.08),2.02)
    LAMPS.pop()
    LAMPS.append([50.789,1.454,62.12])


def architecture():
    limestone()
    riverscape()
    trestles()
    mills()
    citadel()
    arena()
    grove()
    forge()
    cloister()
    village()
    buttresses()
    harborside()


# IDs 0, 1, 2 retain the legacy sample order. Points not tied to a
# physical fixture snap to clear dry land inside their original district.
HARVEST = [
    ("ley_herb",-54,-1), ("tide_pearl",-48,1), ("amber_shard",-45,-5.4),
    ("ley_herb",-67,-5), ("ley_herb",-39,9), ("sunwheat",-55.1,13),
    ("sunwheat",-55.1,18), ("sunwheat",-61,22), ("tide_pearl",-44,7), ("skyfin",-53.25,6.25),
    ("windwood",-57,32), ("windwood",-62,43), ("windwood",-52,56), ("windwood",-38,44),
    ("amber_shard",-57,44), ("amber_shard",-45,34),
    ("dawn_ore",32,50), ("dawn_ore",39,52), ("dawn_ore",52,52), ("dawn_ore",58,52),
    ("limestone",32,40), ("limestone",58,40),
    ("ley_herb",47,6), ("ley_herb",62,-8), ("limestone",52,1), ("limestone",67,4),
    ("skyfin",51,-58), ("skyfin",66,-58), ("skyfin",70,-50),
    ("tide_pearl",46,-51), ("tide_pearl",53,-54), ("tide_pearl",68,-54),
]
NPCS = [("elder_bellkeeper",-64,-39),("miller",-69.5,18.3),("herbalist",-46,13),
        ("forester",-50,50),("smith",44,42),("tailor",50,42),("drill_guide",14,10),
        ("crypt_keeper",56,1),("innkeeper",53,-40),("merchant",62,-39)]
WORKSHOPS = [("herbalist_still",-48,14),("farmers_mill",-68.25,15.2),("lumber_bench",-53,51),
             ("miners_sorter",38,49),("smiths_anvil",43,44),("tailors_frame",51,44),
             ("fishing_table",69,-39)]
PATROLS = [("hollow_echo",1.25,13.25,1),("echo_wisp",-11,6,2),("thorn_sprout",-39,36,2),
           ("briarback",-60,52,3),("bell_pup",-46,-13,1),("wild_bell_hound",-61,37,3),
           ("chalk_beetle",56,34,3),("cloister_sentinel",63,1,4),("latchback",59,3,5)]
FIXTURES = [("tally_bowl",47,44),("crypt_gate",59,4.78),("boarding_ring",60,-59.25),
            ("quest_board",42.7,-38)]
SPAWN = (-64,-48)
N = W*D


def index(x,y):
    return floor(2*(x+80))+W*floor(2*(67-y))


def point(i):
    return (-79.75+.5*(i%W),66.75-.5*(i//W))


def cell(i):
    return [i%W,i//W]


def location(i):
    x,y = point(i)
    return dict(x=x,y=HEIGHT[i]/1000,z=-y)


def area(x,y,r):
    for j in range(max(0,floor((67-y-r)*2)),min(D,ceil((67-y+r)*2))):
        for i in range(max(0,floor((80+x-r)*2)),min(W,ceil((80+x+r)*2))):
            yield j*W+i


def neighbors(i):
    return (i+1,i-1,i+W,i-W)


def floor_at(x,y):
    if deck(x,y):
        return deck_height(x,y)
    if hypot(x+64,y+42) < 10.36:
        return 8
    if max(abs(x-1.25),abs(y-13.25)) <= 7.5:
        return 1
    return sample(x,y)


GROUND = {"Sanctuary_Ground","Limestone_Strata","Fractured_Keels","Sun_Dew_Brook",
          "Village_Quay","Sky_Pier","Sunroad_Viaduct","Honey_Cedar_West","Honey_Cedar_East",
          "Awakening_Dais","Resonance_Floor"}
HEIGHT, SURFACE, DISTRICT = [0]*N, [BLOCK]*N, [0]*N
RANK, PAVE = [0.]*N,[0.]*N


def clearance():
    """Conservative per-cell bounds of every non-ground triangle, including rigging."""
    solid = set()
    for name,batches in GEOMETRY.items():
        if name in GROUND:
            continue
        for batch in batches.values():
            for tri,_,_ in batch:
                x,y,h = zip(*(p for p,c in tri))
                l,r = max(0,floor((80+min(x))*2)),min(W,ceil((80+max(x))*2))
                b,t = max(0,floor((67-max(y))*2)),min(D,ceil((67-min(y))*2))
                lo,hi = min(h)-2.84,max(h)-.025
                for j in range(b,t):
                    for i in range(j*W+l,j*W+r):
                        if lo <= HEIGHT[i]*.001 <= hi:
                            assert SURFACE[i] not in (WOOD,BRIDGE),(name,point(i))
                            solid.add(i)
    for x,y,w,d in [(-61,-6.8,8,6),(51,-33,13,9),(-64,17,7.3,7.3),(59,6,7,3)]:
        for i in area(x,y,max(w,d)):
            u,v = point(i)
            if abs(u-x)<w/2+.24 and abs(v-y)<d/2+.24:
                solid.add(i)
    return solid


ORCHARD = [(-55.94,8.31),(-45.55,12.28),(-47.5,-11.3),(-67,-10),(-61,29),
           (-48,32),(-41,40),(-62,56),(-37,52),(-53,42),(-34,36),(-68,40),
           (-44,52),(-52,60),(-32,50),(-53,27),(-63,35),(-40,31)]


def navigation():
    available = set()
    for i in range(N):
        x,y = point(i)
        district = region(x,y)
        DISTRICT[i] = district
        h,d = floor_at(x,y),sample(x,y,1)
        kind = deck(x,y)
        if not kind and d <= .64:
            continue
        if not kind and x < -29 and stream(x,y)>-1.4 and h < WATERLINE+.13:
            if h<WATERLINE:
                SURFACE[i]=WATER
                HEIGHT[i]=4610
            continue
        HEIGHT[i] = round(1000*h)
        available.add(i)
        path = road(x,y)
        _,_,a,b,_,_,_ = DISTRICTS[district]
        radial = hypot(x-a,y-b)
        RANK[i] = min(path*1.67,radial*.66)+.39*sin(x*.67+y*.43)
        PAVE[i] = sample(x,y,3)
        if kind:
            SURFACE[i]=kind
    solid = clearance()

    assert all(SURFACE[i] not in (WOOD,BRIDGE) for i in solid)
    available -= solid
    for x,y in ORCHARD:
        available.difference_update(area(x,y,2.19))
    available -= {i for i in available if -58.93<point(i)[0]<-53.81 and 9.91<point(i)[1]<20.2}
    steep = {i for i in available if any(q in available and abs(HEIGHT[q]-HEIGHT[i])>255
                                        for q in neighbors(i))}
    return available-steep


def shortest_tree(available):
    start = index(*SPAWN)
    assert start in available
    parent,cost = {start:start},{start:0}
    queue = [(0,start)]
    while queue:
        d,i = heapq.heappop(queue)
        if cost[i]<d:
            continue
        for q in neighbors(i):
            if q not in available:
                continue
            score = d + 1 + .21*max(0,RANK[q])
            if score < cost.get(q,1e9):
                cost[q],parent[q] = score,i
                heapq.heappush(queue,(score,q))
    return parent


def reserve(parent):
    chosen = set()
    def trace(i):
        while i not in chosen:
            chosen.add(i)
            i = parent[i]
    for i in parent:
        if SURFACE[i] in (BRIDGE,WOOD) or RANK[i]<2.16:
            trace(i)
    for i in area(1.25,13.25,6.5):
        assert i in parent,point(i)
        trace(i)
    occupied = set()
    pins = {}
    missed = []
    for kind,rows in [("npcs",NPCS),("harvest_sites",HARVEST),("workshops",WORKSHOPS),
                      ("monster_patrol_anchors",PATROLS),("fixtures",FIXTURES)]:
        pins[kind] = []
        for j,(key,x,y,*extra) in enumerate(rows):
            fixed = kind in ("workshops","fixtures") and key!="boarding_ring"
            def score(i):
                a,b = point(i)
                return hypot(a-x,b-y+(1.24 if fixed else 0))
            options = [i for i in area(x,y,5) if i in parent and i not in occupied
                       and DISTRICT[i]==region(x,y) and hypot(point(i)[0]-x,point(i)[1]-y)<=2.48]
            if not options:
                missed.append((key,x,y))
                continue
            stand = min(options,key=score)
            target = index(x,y) if fixed else stand
            for i in area(*point(stand),.94):
                if i in parent:
                    trace(i)
                occupied.add(i)
            name = key if kind!="harvest_sites" or j<3 else f"{key}_{j:02}"
            pins[kind].append((name,key,target,stand))
    assert not missed,missed
    return chosen,pins


def paths():
    available = navigation()
    parent = shortest_tree(available)
    print("Clear",len(available),"reachable",len(parent),"surface totals",Counter(SURFACE))
    assert all(i in parent for i in range(N) if SURFACE[i] in (WOOD,BRIDGE))
    chosen,pins = reserve(parent)
    for district,(_,_,_,_,_,quota,_) in enumerate(DISTRICTS):
        remaining = quota-sum(DISTRICT[i]==district for i in chosen)
        print("District",district,"required core",quota-remaining,"target",quota)
        assert remaining>=0
        frontier = []
        seen = set(chosen)
        def spread(i):
            for q in neighbors(i):
                if q in parent and DISTRICT[q]==district and q not in seen:
                    seen.add(q)
                    heapq.heappush(frontier,(RANK[q],q))
        for i in chosen:
            spread(i)
        while remaining:
            _,i = heapq.heappop(frontier)
            chosen.add(i)
            spread(i)
            remaining-=1
    land = sorted((i for i in chosen if SURFACE[i]==BLOCK),key=lambda i:(PAVE[i],i))
    for j,i in enumerate(land):
        SURFACE[i] = STONE if j<10780 else GRASS
    assert len(land)==24720,(len(land),Counter(SURFACE))
    return chosen,pins


def planting(chosen):
    # The planting radius covers all low branches, roots and bent blade tips.
    layout = {key:[] for key in GALLERY}
    busy = clearance()
    big = []
    def place(key,x,y,k,radius,spacing=0):
        if sample(x,y,1)<.44 or deck(x,y):
            return False
        if key!="Cluster_BrookReeds" and stream(x,y)>-.83:
            return False
        if any(i in chosen for i in area(x,y,radius)):
            return False
        if key not in ("Cluster_BrookReeds","Cluster_WheatStalks") and any(i in busy for i in area(x,y,.27*radius)):
            return False
        if spacing and any(hypot(a-x,b-y)<(max(spacing,r) if spacing>=3 else spacing) for a,b,r in big):
            return False
        if spacing:
            big.append((x,y,spacing))
        h = sample(x,y)
        angle = rand(0,tau)
        layout[key].append([round(v,4) for v in (x,h,-y,angle,k)])

        return True
    for j,(x,y) in enumerate(ORCHARD):
        place("Tree_DawnOak" if j>3 and j%3==0 else "Tree_CoralBlossom",x,y,1.04,2.14,4.2)
    for i in range(30):
        for j in range(23):
            x,y = -73.3+.66*i,11.07+.64*j
            if hypot(x+64,y-17)>4 and abs(y-11.6-round((y-11.6)/4.57)*4.57)>.37:
                place("Cluster_WheatStalks",x,y,rand(.84,1.08),.995)
    for x,y in [(-55,9),(-36,13),(-53,-10),(-69,-9),(-47,22),(-45,9),(38,-37),
                (73,-37),(58,-27),(68,-24),(-48,39),(-56,40)]:
        place("Tree_CoralBlossom",x,y,1.04,2.2,6)
    for _ in range(5400):
        x,y = rand(-77,77),rand(-59,63)
        if -73<x<-52 and 9<y<27 or (x>30 and y>35 and rand(0,1)<.72):
            continue
        tree = pick(["Tree_CoralBlossom","Tree_DawnOak","Tree_MediterraneanCypress"])
        k = rand(.85,1.32)
        spacing = (4.2 if region(x,y)==2 else 5.94)*k
        place(tree,x,y,k,(.79 if "Cypress" in tree else 1.94)*k,spacing)
    for i in range(930):
        x,y = rand(-73,72),rand(-51,55)
        k = rand(.41,1.28)
        place("Rock_MossyBoulder",x,y,k,1.6*k,1.29*k)
    for _ in range(3400):
        x,y = rand(-76,-32),rand(-20,11)
        if -.93<stream(x,y)<.36:
            place("Cluster_BrookReeds",x,y,rand(.62,1.1),1.22)
    fringe = sorted({q for i in chosen for q in neighbors(i)}-chosen)
    RNG.shuffle(fringe)
    for i in fringe:
        if len(layout["Prop_LanternPost"])>=42:
            break
        x,y = point(i)
        for q in neighbors(i):
            if q in chosen:
                a,b = point(q)
                place("Prop_LanternPost",3*x-2*a,3*y-2*b,1,1.13,2.67)
                break
    for _ in range(3900):
        x,y = rand(-78,78),rand(-61,65)
        if sum(map(len,layout.values()))>=1940:
            break
        k = rand(.74,1.41)
        key = pick(["MeadowGrass","MeadowGrass","Wildflowers","ForestFerns"])
        place("Cluster_"+key,x,y,k,1.14*k)

    return layout


def verify(chosen,pins):
    seen = {index(*SPAWN)}
    todo = deque(seen)
    peak = 0
    while todo:
        i = todo.popleft()
        for q in neighbors(i):
            if q in chosen:
                peak = max(peak,abs(HEIGHT[i]-HEIGHT[q]))
                if q not in seen:
                    todo.append(q)
                    seen.add(q)
    assert seen==chosen and len(seen)==27880 and peak<=260
    assert [len(v) for v in pins.values()]==[10,32,7,9,4]
    assert all(stand in seen for rows in pins.values() for _,_,_,stand in rows)
    assert all(HEIGHT[i]==1000 and i in seen for i in area(1.25,13.25,6.5))
    assert not clearance().intersection(seen)
    rim = {index(*SPAWN)}
    todo = deque(rim)
    while todo:
        for i in neighbors(todo.popleft()):
            if i in seen and i not in rim and DISTRICT[i] in (0,6):
                rim.add(i)
                todo.append(i)
    assert index(60,-59.25) in rim, "Southern route broken"
    totals = Counter(DISTRICT[i] for i in seen)
    assert [totals[i] for i in range(7)]==[d[5] for d in DISTRICTS]
    print("Verified",len(seen),"cells, peak cardinal rise",peak,"mm",totals,flush=True)


def metadata(chosen,pins,layout):
    places,points,contacts = {},{},{}
    for j,(key,name,x,y,h,count,(l,r,b,t)) in enumerate(DISTRICTS):
        places[key] = dict(id="ABCDEFG"[j],name=name,columns=[2*(80+l),2*(80+r)-1],
                           rows=[2*(67-t),2*(67-b)-1],height_mm=h*1000,
                           center=dict(x=x,y=h,z=-y),walkable_cell_count=count)
        points[key] = places[key]["center"]
    tables = {}
    for kind,rows in pins.items():
        tables[kind]=[]
        for j,(key,label,target,stand) in enumerate(rows):
            radius = .5*hypot(target%W-stand%W,target//W-stand//W)
            contact = dict(target_cell=cell(target),stand_cell=cell(stand),
                           radius_m=max(1.5,ceil(10*radius)/10),stand=location(stand))
            contacts[key] = contact
            points[key] = location(target)
            item = dict(id=j,key=key,district="ABCDEFG"[DISTRICT[stand]],**contact)
            if kind=="harvest_sites":
                item.update(resource=label,protected_sample=j<3)
                if j<3:
                    item["legacy_bit"]=12+j
            if kind=="monster_patrol_anchors":
                item.update(level=PATROLS[j][3],encounter="private" if j==0 else "crypt" if j==8 else "optional")
            tables[kind].append(item)
    points.update(lantern_positions=LAMPS,dawn_skiff=dict(x=60,y=.08,z=62.12),
                  footbridges=[dict(x=x,y=5.075,z=-4) for x in (-51,-40)],
                  waterfalls=[dict(x=-78.32,y=4.61,z=-4),dict(x=-34.54,y=4.61,z=20.42)])
    nw = index(-2.75,17.25)
    return dict(version=2,grid_width=W,grid_depth=D,cell_size=.5,origin_x=-80,origin_z=-67,
                surfaces=SURFACE,heights_mm=HEIGHT,surface_counts={v:SURFACE.count(i) for i,v in enumerate(KINDS)},
                walkable_cell_count=len(chosen),spawn=location(index(*SPAWN)),spawn_cell=cell(index(*SPAWN)),
                landmarks=places,districts=list(places.values()),points_of_interest=points,interactions=contacts,
                tactical_board=dict(columns=9,rows=9,stride_cells=2,northwest_cell=cell(nw),northwest=location(nw)),
                silent_crypt=dict(entrance=contacts["crypt_gate"],rooms=["Silt Steps","Counterweight Hall","Slack Bell"]),
                dawn_skiff_pier=contacts["boarding_ring"],foliage=dict(file=KIT.name,scene=1,template_scene=0,wind_weight="COLOR_0.a",
                instance_counts={k:len(v) for k,v in layout.items()}),**tables)


def main():
    architecture()
    chosen,pins = paths()
    layout = planting(chosen)
    verify(chosen,pins)
    world = Sanctuary()
    world.export(GLB)
    GEOMETRY.clear()
    RNG.seed(20261219)
    nursery()
    trim_to_clearance(layout,chosen)
    data = metadata(chosen,pins,layout)
    kit = Sanctuary()
    kit.export(KIT,layout)
    assert GLB.stat().st_size<=4.5*1024**2 and KIT.stat().st_size<=1.2*1024**2
    META.write_text(json.dumps(data,separators=(",",":"))+"\n")
    print("Grid",data["surface_counts"],flush=True)
    if "--mesh" not in sys.argv:
        render_sheet(world.streams,kit.streams,layout,"--draft" in sys.argv)



class Shader:
    def __init__(self, name):
        self.mat = bpy.data.materials.new(name)
        self.tree = self.mat.node_tree
        self.surface = self.tree.nodes.get("Principled BSDF")

    def connect(self, socket, value):
        if isinstance(value, bpy.types.NodeSocket):
            self.tree.links.new(value, socket)
        else:
            socket.default_value = value

    def node(self, kind, *args, **props):
        node = self.tree.nodes.new("ShaderNode" + kind)
        for key, value in props.items():
            setattr(node, key, value)
        for pin, value in zip(node.inputs, args):
            self.connect(pin, value)
        return node.outputs[0]

def ground_material(index, images):
    s = Shader(("Sun-dew", "Travertine", "Strata", "Cedar")[index])
    uv = s.node("UVMap", uv_map="World")
    fract = s.node("VectorMath", uv, operation="FRACTION")
    scaled = s.node("VectorMath", fract, (.48, .48, 0), operation="MULTIPLY")
    offset = (.01 + .5 * (index % 2), .51 - .5 * (index // 2), 0)
    coords = s.node("VectorMath", scaled, offset, operation="ADD")
    color, packed = [s.node("TexImage", coords, image=img) for img in images]
    channels = s.node("SeparateXYZ", packed).node.outputs
    ink = s.node("VertexColor", layer_name="SunInk")
    shade = s.node("MixRGB", 1., color, channels[2], blend_type="MULTIPLY")
    lit = s.node("MixRGB", .57, ink, shade, blend_type="OVERLAY")
    xy = s.node("CombineXYZ", channels[0], channels[1], .5)
    signed = s.node("VectorMath", xy, (.5, .5, .5), operation="SUBTRACT")
    squared = s.node("VectorMath", signed, signed, operation="DOT_PRODUCT").node.outputs["Value"]
    z = s.node("Math", s.node("Math", .25, squared, operation="SUBTRACT"), operation="SQRT")
    normal = s.node("CombineXYZ", channels[0], channels[1], s.node("Math", z, .5, operation="ADD"))
    tangent = s.node("NormalMap", .72, normal, space="TANGENT", uv_map="World")
    s.connect(s.surface.inputs["Base Color"], lit)
    s.connect(s.surface.inputs["Normal"], tangent)
    s.connect(s.surface.inputs["Roughness"], (.78, .48, .72, .59)[index])
    return s.mat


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


def studio(streams, kit, layout):
    bpy.ops.wm.read_factory_settings(use_empty=True)
    scene = bpy.context.scene
    mats = [shader(i) for i in range(len(FINISH))]
    atlas = [bpy.data.images.load(str(OUT/"textures"/(s+".png"))) for s in ("terrain_albedo","terrain_normal_ao")]
    atlas[1].colorspace_settings.name = "Non-Color"
    ground = [ground_material(i,atlas) for i in range(4)]
    streams = streams | turntable()
    for (name, mat), (vs, inds) in (streams | kit).items():
        mesh = bpy.data.meshes.new(name)
        mesh.from_pydata([p for p, _, _ in vs], [], np.array(inds).reshape(-1, 3).tolist())
        mesh.update()
        mesh.polygons.foreach_set("use_smooth", np.ones(len(mesh.polygons), dtype=bool))
        mesh.normals_split_custom_set_from_vertices([n for _, n, _ in vs])
        attr = mesh.color_attributes.new(name="SunInk", type="FLOAT_COLOR", domain="POINT")
        attr.data.foreach_set("color", (np.array([(*c, 255) for _, _, c in vs], np.float32) / 255).ravel())
        finish(mesh,name,vs,inds,mats[mat],ground)
        if name in layout:
            for x,h,z,a,k in layout[name]:
                plant = obj(name,mesh,(x,-z,h))
                plant.scale = (k,k,k)
                plant.rotation_euler.z = a
            for x,y,h,a,k in specimens(name):
                specimen = obj("Specimen",mesh,(x+250,y,h))
                specimen.scale = (k,k,k)
                specimen.rotation_euler.z = a
        else:
            obj(name, mesh)
    scene.world = bpy.data.worlds.new("High atmosphere")
    scene.world.color = (.53, .78, 1.16)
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
    for position, power, hue in [((-8, -5, 13), 5.2, (1., .875, .715)), ((3, 7, 6), 2.3, (1., .847, .61))]:
        light = bpy.data.lights.new("Morning", "SUN")
        light.energy, light.color, light.angle = power, hue, .158
        obj("Sun", light, position).rotation_euler = Vector(position).to_track_quat("Z", "Y").to_euler()
    fill = bpy.data.lights.new("Softbox", "SUN")
    fill.energy, fill.color, fill.angle = 1.88, (.94, .94, 1), .46
    obj("Bounce",fill).rotation_euler = Vector((.45,-1,.16)).to_track_quat("Z","Y").to_euler()
    for x, z, y in LAMPS:
        light = bpy.data.lights.new("Wick", "POINT")
        light.energy = 9
        light.shadow_soft_size = .32
        light.color = (.13, .57, 1) if 54 < x < 64 and y < 0 else (1, .39, .066)
        obj("Wick", light, (x, -y, z))
    scene.camera = obj("Plate", bpy.data.cameras.new("Isometric"))
    scene.camera.data.type = "ORTHO"
    scene.camera.data.clip_end = 380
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
    src = oiio.ImageInput.open(str(OUT/"textures/cloud_mist.png"))
    cloud = src.read_image(format=oiio.FLOAT)
    src.close()
    for u,v,offset,opacity in [(1.74,.81,64,.61),(1.13,.53,171,.72)]:
        ix = ((x*cloud.shape[1]*u+offset)%cloud.shape[1]).astype(int)
        iy = ((y*cloud.shape[0]*v+offset)%cloud.shape[0]).astype(int)
        bank = cloud[iy,ix]
        alpha = opacity*bank[:,:,3:] * .55
        field = field*(1-alpha)+np.array([237,249,250])*alpha
    return field


def photograph(scene, w, h, look, direction, scale):
    cam = scene.camera
    cam.data.ortho_scale = scale
    cam.location = Vector(look) + Vector(direction).normalized() * 182
    cam.rotation_euler = Vector(direction).to_track_quat("Z", "Y").to_euler()
    scene.render.resolution_x, scene.render.resolution_y = w, h
    bpy.ops.render.render(write_still=True)
    src = oiio.ImageInput.open(str(SHEET))
    rgba = src.read_image(format=oiio.FLOAT)
    src.close()
    bg = atmosphere(w, h)
    rgb = rgba[:,:,:3] * 255 + bg*(1-rgba[:,:,3:4])
    if scale>100:
        haze = np.clip((np.arange(h)/h-.64)*1.38,0,.42)[:,None,None]
        rgb = rgb*(1-haze)+np.array([135,205,225])*haze
    return np.clip(rgb,0,255).astype(np.uint8)


def folio(image, x, y, w, k, i):
    titles = ["Dawnbreak Isle   /   The Grand Sky Sanctuary", "Windmill Terraces   /   Sun-Dew Brook",
              "Sky-Harbor Village   /   The Dawn-Skiff", "Blossom Grove   /   Botanical Collection"]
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



def specimens(name):
    key = list(GALLERY).index(name)
    x,y,k = [(-4.52,.13,1.04),(3.76,1.29,.89),(-.39,2.1,1.04),(-6.48,-1.19,1.35),
             (3.3,-1.41,1.29),(-5.41,-2.55,1.54),(6.28,-1.23,1.26),
             (-.54,-2.64,1.28),(2.56,-2,1.17),(-2.39,-1.05,1.22)][key]
    yield (x,y,0,.57,k)
    if 3<=key<=7:
        for i in range(6):
            yield (x+1.07*cos(i),y+.63*sin(i),0,i,k*.72)


def render_sheet(streams,kit,layout,draft):
    scene = studio(streams,kit,layout)
    scene.cycles.samples = 3 if draft else 28
    scene.render.use_persistent_data = True
    k = 1 if draft else 3
    a,b,h,pad = 784*k,666*k,479*k,6*k
    footer = 34*k
    image = np.full((2*(h+footer)+3*pad,a+b+3*pad,3),[9,33,45],dtype=np.uint8)
    views = [
        ((0,1,-5),(-.38,-1,.677),207),
        ((-55,7,11.68),(.73,-1,.615),47),
        ((55,-47,3.8),(-.52,-1,.64),56),
        ((250,0,4.76),(.06,-1,.301),21.25),
    ]
    for i,(look,direction,scale) in enumerate(views):
        x,y = (a+2*pad if i%2 else pad),pad+(h+footer+pad)*(i//2)
        w = b if i%2 else a
        image[y:y+h,x:x+w] = photograph(scene,w,h,look,direction,scale)
        folio(image,x,y+h,w,k,i)
    dst = oiio.ImageOutput.create(str(SHEET))
    dst.open(str(SHEET),oiio.ImageSpec(image.shape[1],image.shape[0],3,oiio.UINT8))
    dst.write_image(image)
    dst.close()
    print("Showcase",image.shape)





def buttresses():
    group("Limestone_Spurs")
    # Vertical faults break the bedding at irregular intervals along the rim.
    candidates = [(x,y) for x in range(-78,79) for y in range(-63,65)
                  if .24<coast(x,y)<1.17 and stream(x,y)<-3 and not any(l-4<x<r+4 and b-4<y<t+4 for l,r,b,t in DECKS)]
    RNG.shuffle(candidates)
    used = []
    for x,y in candidates:
        if len(used)>=103:
            break
        if any(hypot(x-u,y-v)<3.42 for u,v in used):
            continue
        used.append((x,y))
        w,h = rand(1.45,3.53),sample(x,y)
        low = -rand(11,24)
        angle = rand(0,tau)
        points = [(cos(angle+i*tau/7)*rand(.7,1.3),sin(angle+i*tau/7)*rand(.7,1.3))
                  for i in range(7)]
        steps = [(low,.17,"403a54"),(-8,.63,"695565"),(-4.4,.91,"926e6a"),
                 (h-3.74,1,"ad8269"),(h-2.95,1.1,"ebbd8b"),(h-1.11,.94,"deb68d"),
                 (h-.58,.81,"90a749")]
        for j,(z,k,c) in enumerate(steps):
            row = [(x+u*w*k,y+v*w*k,z+.28*u+.17*v) for u,v in points]
            if j:
                link(prev,row,[old,old,c,c],smooth=True)
            else:
                link([(x,y,low-.11)]*7,row,c)
            prev,old = row,c
        link(row,[(x,y,h-.52)]*7,c)


def finish(mesh,name,vs,ids,default,mats):
    # Reuse the two project atlases for the Cycles look development pass.
    stones = {"Limestone_Strata","Limestone_Cuts","Limestone_Spurs","Fractured_Keels"}
    planks = {"Sky_Pier","Village_Quay","Honey_Cedar_East","Honey_Cedar_West","Sunroad_Viaduct"}
    if name not in stones|planks|{"Sanctuary_Ground","Nursery_Bank","Resonance_Floor"}:
        mesh.materials.append(default)
        return
    xyz = np.array([p for p,_,_ in vs])
    u,v,z = xyz.T
    uv = np.stack((u,v),axis=-1)/5.28
    if name in stones:
        uv = np.stack((u*.71+v*.78,z),axis=-1)/7.86
        mesh.materials.append(mats[2])
    elif name in planks:
        if name=="Sunroad_Viaduct":
            uv = uv[:,::-1]
        mesh.materials.append(mats[3])
    elif name=="Resonance_Floor":
        mesh.materials.append(mats[1])
    else:
        mesh.materials.append(mats[0])
        mesh.materials.append(mats[1])
        if name=="Sanctuary_Ground":
            centers = xyz[np.array(ids).reshape(-1,3)].mean(1)
            kinds = np.array([int(sample(x,y,3)<0) for x,y,h in centers],np.int32)
            mesh.polygons.foreach_set("material_index",kinds)
    attr = mesh.uv_layers.new(name="World")
    attr.data.foreach_set("uv",np.ascontiguousarray(uv[ids],np.float32).ravel())


def turntable():
    # A planting bed for the studio specimens, omitted from runtime files.
    group("Nursery_Bank")
    prev = None
    for z,rx,ry,c in [(-1.07,6,2.4,"484459"),(-.32,8.7,4.14,"72644a"),
                      (-.092,8.5,4.12,"657c31"),(0,8.3,4,"97ba47")]:
        row = [(250+rx*cos(a*tau/64),ry*sin(a*tau/64),z) for a in range(64)]
        if prev:
            link(prev,row,c)
        prev = row
    face(row,"729b41")
    return {(layer,MAT):indexed(GEOMETRY[layer][MAT])}





def harborside():
    group("Quayside_Festival")
    for x in (41.45,72.58):
        for y in (-44,-51.26):
            rod((x,y,-1.62),(x,y,5.23),.124,OAK,n=6,caps=True)
            gem(x,y,5.34,(.23,.23,.42),GOLD,METAL)
            lamp(x,y,2.77,1.19)
        rod((x,-44,4.52),(x,-51.26,4.52),.062,BRASS,METAL)
        for j in range(7):
            v = -44.67-j
            face([(x,v+.44,4.52),(x,v-.44,4.52),(x-.19,v-.07,3.54)],(TEAL,CLAY,GOLD)[j%3],SILK)
    for i in range(31):
        u = 41.45+31.13*i/30
        h = 4.93+1.39*(abs((i%15)-7.5)/7.5)**2
        q = (u,-44,h)
        if i:
            rod(p,q,.038,BRONZE,n=4)
            if i%3:
                face([p,q,(u-.43,-44.18,h-.71)],(TEAL,PALE,CLAY,GOLD)[i%4],SILK)
            else:
                lamp(u,-44,h-.39,.86)
        p = q
    for x in (41.45,72.58):
        rod((x,-44,5.14),(x,-44,6.53),.086,BRASS,METAL,caps=True)
    for x in (44.5,57.5):
        for y in (-35.46,-30.56):
            for h in (1.2,4.27):
                sign = 1 if x>51 else -1
                u = x+sign*.19
                block(u,y,h,.31,1.36,1.83,BARK,bevel=0)
                for j in range(2):
                    for k in range(2):
                        v = y-.53+.58*j
                        z = h+.13+.86*k
                        face([(u+sign*.16,v+a,z+b) for a,b in [(0,0),(.46,0),(.46,.69),(0,.69)]],
                             SUN,SILK if sign<0 else FIRE)





def fits(tris,row,chosen):
    """Test transformed plant triangles against headroom over the full cell."""
    x,h,z,a,k = row
    c,s = cos(a)*k,sin(a)*k
    matrix = np.array([[c,s,0],[-s,c,0],[0,0,k]])
    points = tris@matrix+[x,-z,h]
    low,high = points.min(1),points.max(1)
    # Prune only triangles above the highest sampled walk surface in their footprint.
    radius = np.max(np.abs(points[:,:,:2]-[x,-z]))
    peak = max((HEIGHT[i] for i in area(x,-z,radius) if i in chosen),default=-10000)
    candidates = low[:,2]<peak*.001+2.84
    for (l,b,v),(r,t,w) in zip(low[candidates],high[candidates]):
        for j in range(max(0,floor((67-t)*2)),min(D,ceil((67-b)*2))):
            for i in range(j*W+max(0,floor((80+l)*2)),j*W+min(W,ceil((80+r)*2))):
                if i in chosen and HEIGHT[i]*.001+2.84>v:
                    return False
    return True


def clear_leaves(tris,row,checker):
    # Check coplanarity at the final world transform and float32 precision.
    x,h,z,a,k = row
    r = [0,round(sin(a/2),7),0,round(cos(a/2),7)]
    m = checker["node_matrix"](dict(rotation=r,scale=[k]*3,translation=[x,h,z]))
    matrix = np.array(m).reshape(4,4)
    packed = tris[:,:,[0,2,1]].astype("<f4")
    packed[:,:,2] *= -1
    placed = packed@matrix[:3,:3]+matrix[3,:3]
    return not checker["scan_triangles"](("leaf",p,q,s) for p,q,s in placed.tolist())


def trim_to_clearance(layout,chosen):
    import runpy
    checker = runpy.run_path(str(OUT.parents[1]/"tooling/check_coplanar.py"))
    for name,batches in GEOMETRY.items():
        tris = np.array([[p for p,c in tri] for batch in batches.values() for tri,_,_ in batch])
        keep = []
        for row in layout[name]:
            for _ in range(8):
                if fits(tris,row,chosen) and clear_leaves(tris,row,checker):
                    keep.append(row)
                    break
                row[3] = round(row[3]+tau*.381966,4)
        layout[name] = keep
    for x,h,z,a,k in layout["Prop_LanternPost"]:
        LAMPS.append([round(x+.79*cos(a),3),round(h+2.02,3),round(z-.79*sin(a),3)])
    print("Instances after clearance", {key:len(rows) for key,rows in layout.items()})


if __name__=="__main__":
    main()

