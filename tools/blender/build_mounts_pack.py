"""Solvane riding stock. Run in Blender 5.3.1 from the project root.

blender -b --factory-startup --python-exit-code 1 -P tools/blender/build_mounts_pack.py
Options after -- are --mesh (skip rendering), --draft, --render (reuse export),
or --verify (read back the release and exercise every clip).
Sculpt in mm, +X left, -Y towards the muzzle. Export in glTF metres, +Z forward.
"""
import ast
import json
import struct
import sys
import zlib
from collections import defaultdict
from contextlib import contextmanager
from math import cos, pi, sin, sqrt, tau
from pathlib import Path

import bpy
import numpy as np
from mathutils import Quaternion, Vector as V
from mathutils.bvhtree import BVHTree

sys.dont_write_bytecode = True
HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
sys.path[:0] = [str(HERE), str(ROOT / "tooling"), str(ROOT / "assets/blender")]

import check_coplanar
import solvane_rig_kit as kit
import build_dawnbreak_cast as loom
import build_wearable_sets_pack as cabinet
from build_equipment_act1_ext import studio
from export_heroes_bastion_astral import Hero

OUT = ROOT / "assets/runtime"
PACK = OUT / "mounts_pack.glb"
META = OUT / "mounts_meta.json"
PLATE = OUT / "textures/mounts_preview.png"
NAMES = ("SunStrider", "ReefSkimmer", "SkyDrake")
KEYS = ("sun_strider", "reef_skimmer", "sky_drake")
HEIGHTS = (1120, 800, 1080)  # base of saddle tree
FAST = ("Gallop", "Glide", "Wingbeat")
SIDES = (1, -1)
O, X, Y, Z = (0, 0, 0), (1, 0, 0), (0, 1, 0), (0, 0, 1)
# The four RGBA channels are one-hot. Facets, eyes and light sources keep
# their native tint. Each swatch is a coloured, padded island in the atlas.
FIXED = ("161326", "fff8e4", "acaffff", "ffffda0", "fff6320", "j23caba", "jff951a",
         "e96055", "622134", "fff0bc", "j194263", "jc5ffff")
INK, WHITE, GLOW, LIGHT, FIRE, IRIS, AMBER, PINK, WINE, BONE, GLASS, PEARL = FIXED
COAT = ("7a2731", "cb491a", "ef8123", "ffbc34", "ffdd74", "fff0ca", "302037",
        "141b38", "103350", "095576", "008d9c", "29d5bf", "b3f5dc", "6e91b2")
UMBER, RUST, SAFFRON, YOLK, BUTTER, LINEN, PLUM, NIGHT, BLUE, SEA, TEAL, MINT, FOAM, SKY = COAT
CREST = ("8e1931", "eb3a19", "ff8214", "ffcf30", "fff797", "313975", "0871ae",
         "j00cfd6", "j69ffdd", "c32b59", "ff7068", "ffd6a8", "095462", "0e9185")
RED, HOT, SUN, GOLDEN, LEMON, IRISBLUE, AZURE, CYAN, SURF, ROSE, CORAL, BLUSH, FIN, JADE = CREST
LEATHER = ("37192a", "81312c", "bf592a", "bf1635", "224360", "217178", "622450")
OAK, SADDLE, TAN, SCARLET, INDIGO, CLOTH, FIG = LEATHER
METALS = ("m5e2926", "mb26527", "mffb83c", "mffeb9b", "mfaf5d9")
PATINA, BRONZE, GOLD, EDGE, SILVER = METALS
PALETTE = FIXED + COAT + CREST + LEATHER + METALS
DYES = ("primary_hide", "secondary_crest", "saddle_leather", "metal_tack")
assert len(set(PALETTE)) == len(PALETTE) <= 64


def mix(a, b, t):
    return (a, b, round(t, 4)) if 0 < t < 1 else b if t >= 1 else a


def across(path):
    """Rotation-minimising section frames, starting across the animal."""
    points = list(map(V, path))
    last = None
    for i, p in enumerate(points):
        aim = (points[min(i+1, len(points)-1)]-points[max(0, i-1)]).normalized()
        if last is None:
            seed = V(X if abs(aim.x) < .91 else Y)
            u = (seed-seed.project(aim)).normalized()
        else:
            u = last.rotation_difference(aim) @ u
        yield p, u, aim.cross(u)
        last = aim


class Mount:
    def __init__(self, number):
        self.i = number
        self.name = NAMES[number]
        self.base = HEIGHTS[number]
        self.node = "Mount_"+self.name
        self.socket = "Socket_Rider_"+self.name
        self.seat = (0, 0, self.base+248)
        self.bones = {"Body": (None, V(O))}
        self.legs = {}
        self.parts = defaultdict(list)
        self.side = 1
        self.scale = (1, 1, 1)
        self.weight = "Body"
        self.tack = (SCARLET, CLOTH, FIG)[number]
        self.jewel = (IRIS, PEARL, FIRE)[number]

    def bone(self, key, parent, p):
        assert key not in self.bones and parent in self.bones
        self.bones[key] = parent, self.point(p)
        return key

    def point(self, p):
        a, b, c = self.scale
        return V((a*self.side*p[0], b*p[1], c*p[2]))

    @contextmanager
    def at(self, joint=None, side=None):
        old = self.weight, self.side
        self.weight, self.side = joint or self.weight, side or self.side
        try:
            yield
        finally:
            self.weight, self.side = old

    def shell(self, rows, color, weights=None, polish=.75, loop=False, ribbon=False):
        """Loft closed volumes. Use area-independent normals and separate
        the creased perimeter from the end caps on every cross section."""
        n, m = len(rows[0]), len(rows)
        pts = [self.point(p) for row in rows for p in row]
        skin = [w for w in (weights or [self.weight]*m) for _ in range(n)]
        tris = []
        for j in range(m if loop else m-1):
            a, b = j*n, ((j+1) % m)*n
            for i in range(n):
                c = color(j, i) if callable(color) else color[j] if isinstance(color, list) else color
                k = (i+1) % n
                tris.extend([((a+i, a+k, b+k), c), ((a+i, b+k, b+i), c)])
        if not loop:
            for j, s in ((0, -1), (m-1, 1)):
                cap = list(range(j*n, j*n+n))[::s]
                c = tris[0 if j == 0 else -1][1]
                if ribbon:
                    for i in range(n//2-1):
                        tris.extend([((cap[i], cap[i+1], cap[-i-1]), c),
                                     ((cap[i+1], cap[-i-2], cap[-i-1]), c)])
                    continue
                for i in range(1, n-1):
                    tris.append(((cap[0], cap[i], cap[i+1]), c))
        self.emit(pts, skin, tris, polish)

    def emit(self, pts, skin, tris, polish):
        normals, adj = [], defaultdict(list)
        for ids, _ in tris:
            a, b, c = [pts[i] for i in ids]
            normals.append((b-a).cross(c-a))
            assert normals[-1].length > .1, (a, b, c)
        flip = sum(n.dot(pts[ids[0]]-pts[0]) for n, (ids, _) in zip(normals, tris)) < 0
        for n, (ids, _) in zip(normals, tris):
            n.normalize()
            if flip:
                n.negate()
            for i in ids:
                adj[i].append(n)
        for n, (ids, paint) in zip(normals, tris):
            bucket = self.parts[loom.pigment(paint)[0]]
            for i in ids[::-1] if flip else ids:
                v = n
                if polish:
                    v = sum((d for d in adj[i] if d.dot(n) > .27), V()).normalized()
                    v = n.lerp(v, polish).normalized()
                bucket.append((tuple(pts[i]), tuple(round(a, 5) for a in v), paint, skin[i]))

    def sweep(self, path, radii, color, n=7, weights=None, polish=1, twist=0):
        rows = []
        for k, (p, u, v) in enumerate(across(path)):
            size = radii[k] if isinstance(radii, list) else radii
            w, h = size if isinstance(size, tuple) else (size, size)
            angles = [(j+twist)*tau/n for j in range(n)]
            rows.append([p+w*cos(t)*u+h*sin(t)*v for t in angles])
        self.shell(rows, color, weights, polish)

    def oval(self, p, size, color, n=8, angles=O, polish=1):
        q = kit.rotation(*angles)
        rows = []
        for f, r in [(-.98, .21), (-.61, .8), (.07, 1), (.72, .69), (.99, .14)]:
            rows.append([V(p)+q @ V((size[0]*r*cos(i*tau/n), size[1]*r*sin(i*tau/n), size[2]*f))
                         for i in range(n)])
        self.shell(rows, color, polish=polish)

    def stud(self, p, size, color, angles=O):
        q = kit.rotation(*angles)
        w, d, h = size if isinstance(size, tuple) else (size, size, size)
        pts = [V(p)+q @ V(a) for a in [(0, -d, 0), (w, 0, 0), (0, d, 0),
                                         (-w, 0, 0), (0, 0, h), (0, 0, -h)]]
        tris = [((i, (i+1) % 4, j)[::s], color) for i in range(4) for j, s in [(4, 1), (5, -1)]]
        self.emit([self.point(p) for p in pts], [self.weight]*6, tris, 0)

    def hoop(self, p, r, tube, color, angles=O, n=12, depth=1):
        q = kit.rotation(*angles)
        rows = []
        for i in range(n):
            t = i*tau/n
            u = V((cos(t), sin(t), 0))
            c = V((cos(t), depth*sin(t), 0))*r
            rows.append([V(p)+q @ (c+tube*(cos(a)*u+sin(a)*V(Z))) for a in (0, 1.57, pi, 4.71)])
        self.shell(rows, color, polish=.8, loop=True)

    def plume(self, path, widths, colors, axis=X, weights=None, ridge=.37):
        """A narrow spine, folded barbs and a contrasting edge at the tip."""
        rows = []
        for (p, u, v), w in zip(across(path), widths):
            normal = u.cross(v)
            side = (V(axis)-V(axis).project(normal)).normalized()
            keel = normal.cross(side)
            rows.append([p+w*(a*side+b*ridge*keel) for a, b in
                         [(1, 0), (0, 1), (-1, 0), (0, -.74)]])
        def facets(k, j):
            if k == len(rows)-2:
                return colors[-1]
            return colors[j % 2] if j < 2 else colors[2]
        self.shell(rows, facets, weights, polish=.32)

    def count(self):
        return sum(len(batch)//3 for batch in self.parts.values())


def mirror(s):
    return "L" if s > 0 else "R"


def eyes(m, p, size, hue, tilt=0):
    """Ink socket, luminous limbus, dark pupil and a porcelain catch light."""
    x, y, z = p
    def pos(a, b, c):
        return x+size*a, y+size*b, z+size*c

    angles = (tilt, 0, -26)
    m.oval(p, (.54*size, size*1.14, size), INK, 10, angles)
    m.oval(pos(.18, -.23, 0), (.51*size, .84*size, .84*size), hue, 9, angles)
    m.oval(pos(.42, -.42, .05), (.31*size, .54*size, .685*size), INK, 8, angles)
    m.oval(pos(.65, -.51, .42), (.14*size, .2*size, .19*size), WHITE, 5)
    m.stud(pos(.65, -.18, -.3), .09*size, WHITE)


def rein(m, bit, guide):
    x, y, z = bit
    path = [bit, (x+24, y+84, z-101), guide, (219, -340, m.base+80),
            (138, -204, m.base+112)]
    weights = ["Head", mix("Head", "Neck", .3), "Neck", mix("Neck", "Body", .68), "Body"]
    m.sweep(path, [(10, 14), (9, 14), (8, 13), (10, 13), (10, 14)],
            [BRONZE, OAK, SADDLE, GOLD], 5, weights)
    m.hoop(bit, 33, 8, GOLD, (0, 90, 0), 9)
    m.stud((x+5, y, z), (22, 24, 28), m.jewel)


def saddle(m):
    """Cantled seat over a piped saddle cloth. Leave the sides of the
    pommel open for the spread of the thighs and the suspension leathers."""
    z = m.base
    m.scale = [(1, 1, 1), (.96, .91, 1), (1.07, 1.14, 1)][m.i]
    rows = []
    for y, w, h in [(-245, 100, 25), (-172, 136, 75), (-45, 154, 89), (96, 165, 94),
                    (184, 176, 130), (221, 130, 123)]:
        rows.append([(w*cos(t*tau/10), y, z-10+(h+10)*sin(t*tau/10)) for t in range(10)])
    m.shell(rows, lambda j, i: (GOLD if j in (0, 4) else TAN if i in (0, 4) else SADDLE)
            if i < 5 else OAK)
    for s in SIDES:
        with m.at(side=s):
            def cloth(k, i):
                return [OAK, m.tack, m.tack, GOLD, m.tack][k] if i in (0, 1) else OAK

            rows = []
            for x, h, depth, y in [(80, 10, 252, 5), (188, -16, 236, 16), (247, -84, 210, 26),
                                   (281, -203, 169, 68), (286, -224, 149, 71), (293, -268, 80, 97)]:
                rows.append([(x+a, y+depth*b, z+h-28*(1-abs(b))) for a, b in
                             [(0, -1), (20, 0), (0, 1), (-22, 0)]])
            m.shell(rows, cloth, polish=.42)
            m.stud((304, 102, z-180), (20, 81, 106), GOLD)
            m.stud((315, 102, z-179), (17, 61, 80), OAK)
            m.stud((327, 102, z-176), (20, 39, 54), m.jewel)
            stirrup(m)
            m.sweep([(0, -201, z+78), (74, -202, z+130), (142, -202, z+107),
                     (179, -184, z+23)], [19, 13, 14, 21], [BRONZE, EDGE, GOLD], 6)
            m.stud((137, -203, z+113), (21, 21, 35), m.jewel)
            if m.i == 1:
                for j in range(4):
                    m.oval((178+j*27, 186, z-33-j*47), (21, 21, 24), PEARL, 5)
            if m.i == 2:
                m.sweep([(145, 177, z+33), (204, 221, z+134), (211, 249, z+240),
                         (189, 258, z+275)], [34, 28, 16, 2], [BRONZE, GOLD, EDGE], 7)
                m.stud((211, 242, z+185), (33, 37, 61), FIRE)
    if m.i == 2:
        for i in range(-2, 3):
            m.plume([(i*60, 189, z+63), (i*70, 235, z+152), (i*75, 265, z+279-abs(i)*39)],
                    [29, 50, 2], (BRONZE, GOLD, PATINA, EDGE))
    m.stud((0, -214, z+92), (51, 22, 68), GOLD)
    m.stud((0, -231, z+92), (28, 17, 41), m.jewel)


ANKLES = (417, 404, 451)


def stirrup(m):
    # Keep the hanger behind the calf and the branches clear of the greave.
    z = m.base
    x = (ANKLES[m.i]+12)/m.scale[0]
    m.sweep([(105, 33, z+25), (213, 23, z-21), (301, 12, z-132), (x, 18, z-204)],
            [(14, 31), (11, 27), (10, 24), (10, 20)], [PATINA, SADDLE, OAK], 6)
    m.stud((x, 18, z-207), (26, 22, 29), BRONZE)
    for sign in SIDES:
        m.sweep([(x, 18, z-207), (x+sign*104, -7, z-248), (x+sign*119, -117, z-352),
                 (x+sign*112, -134, z-427)], [15, 11, 10, 14], [GOLD, BRONZE, GOLD], 6)
    m.sweep([(x-123, -134, z-427), (x+123, -134, z-427)], (30, 12), GOLD, 6)


def pad(m):
    """Digit fan with a continuous web on the skimmer."""
    hue = (PLUM, TEAL, BLUE)[m.i]
    m.oval((0, -28, 69), (90, 120, 70), hue, 8)
    if m.i == 1:
        rows = []
        for y, z, w, h in [(13, 53, 62, 23), (-107, 42, 116, 22), (-173, 21, 138, 12)]:
            rows.append([(w*t, y+43*abs(t), z+sign*h*(1-.65*abs(t)))
                         for sign in SIDES for t in (sign, sign*.4, 0, -sign*.4, -sign)])
        m.shell(rows, [MINT, CYAN], ribbon=True)
    for j in range(-1, 2):
        x, y = j*(113 if m.i == 1 else 82), -196+abs(j)*37
        w = (43, 26, 48)[m.i]
        m.sweep([(15*j, -47, 66), (.63*x, y*.7, 45), (x, y, 34),
                 (x*1.17, y-50, 7)], [w, (w, 42), (w*.73, 31), 3],
                [hue, (BRONZE, MINT, PATINA)[m.i], (BONE, SURF, GOLD)[m.i]], 6)


def leg(m, label, coords, widths):
    """Articulated thigh, shin, hock and level foot. Two-bone blends at folds."""
    suffix = label+mirror(m.side)
    bones = [b+suffix for b in ("Upper", "Shin", "Hock", "Foot")]
    for b, p, a in zip(bones, coords, ["Body"]+bones):
        m.bone(b, a, p)
    m.legs[suffix] = bones
    a, b, c, d = map(V, coords)
    u, v, w, f = bones
    r, h, t = widths
    path = [a+V((0, 0, r*.65)), a, a.lerp(b, .44), b, b.lerp(c, .4), c,
            c.lerp(d, .26), c.lerp(d, .8), d, d-V((0, 0, (35, 29, 42)[m.i]))]
    radii = [r*.36, (r*.77, r), (r*.74, r*.82), h, .92*h, t, t*.85, .72*t, t*.94, .46*t]
    hues = ([RUST, SAFFRON, RUST, UMBER, PLUM, BRONZE, PLUM, GOLD, PLUM],
            [SEA, TEAL, SEA, TEAL, MINT, GOLD, SEA, MINT, TEAL],
            [NIGHT, BLUE, SEA, BLUE, NIGHT, BRONZE, NIGHT, GOLD, BLUE])[m.i]
    m.sweep(path, radii, hues, 9 if not m.i else 7,
            [mix("Body", u, .4), u, u, mix(u, v, .45), v, mix(v, w, .56), w, w, w, f])
    with m.at(f):
        local = m.point(d)-V((0, 0, 70+(1, .76, 1)[m.i]*.4))
        start = {k: len(v) for k, v in m.parts.items()}
        m.scale = [(1, 1, 1), (.95, .92, .76), (1.16, 1.11, 1)][m.i]
        pad(m)
        m.scale = (1, 1, 1)
        for k, corners in m.parts.items():
            for i in range(start.get(k, 0), len(corners)):
                p, n, col, bone = corners[i]
                corners[i] = tuple(V(p)+local), n, col, bone
    with m.at(u):
        m.stud(b+V((h*.88, 0, 8)), (h*.28, h*.76, h), GOLD)
        m.stud(b+V((h*1.08, 0, 10)), (h*.22, h*.46, h*.66), m.jewel)
        if m.i == 2:
            for j in range(2):
                start = a.lerp(b, .2+j*.39)+V((r*.59, 0, 0))
                m.plume([start+V((0, -81, 40)), start+V((26, 16, 16)),
                         start+V((6, 166, 49))], [44, 93, 2], (GOLD, BRONZE, PATINA, GOLD), Z)
    if m.i == 0:
        with m.at(v):
            m.plume([c+V((0, -49, 17)), c+V((0, 71, 20)), c+V((0, 118, 91))],
                    [22, 43, 2], (BRONZE, GOLD, PATINA, EDGE), Z)


def torso(m, rings, colors, n=14):
    """Rows run from sternum to rump. Keep a lighter keel along the belly."""
    rows = []
    for y, z, w, h in rings:
        rows.append([(w*cos(t*tau/n), y, z+h*sin(t*tau/n)) for t in range(n)])
    def marking(k, i):
        b = sin((i+.5)*tau/n)
        return colors[0] if b < -.68 else colors[1] if b < -.32 else colors[3] if b > .55 else colors[2]
    m.shell(rows, marking, polish=1)


def neck(m, path, radii, colors, pivot):
    m.bone("Neck", "Body", path[1])
    m.bone("Head", "Neck", pivot)
    m.bone("Jaw", "Head", (0, pivot[1]-65, pivot[2]-56))
    def bib(k, i):
        b = sin((i+.5)*tau/14)
        return colors[0] if b < -.63 else colors[1] if b < -.22 else colors[2] if b < .59 else colors[3]
    m.sweep(path, radii, bib, 14, ["Body", mix("Body", "Neck", .48), "Neck",
                                   "Neck", "Neck", mix("Neck", "Head", .42), "Head"])


def tail(m, path, dims, colors):
    m.bone("Tail", "Body", path[1])
    m.bone("Fan", "Tail", path[4])
    weights = ["Body", mix("Body", "Tail", .43), "Tail", "Tail",
               mix("Tail", "Fan", .5)]+["Fan"]*(len(path)-5)
    m.sweep(path, dims, colors, 10, weights)


def sun_head(m):
    with m.at("Head"):
        m.oval((0, -747, 1656), (196, 226, 218), [LINEN, BUTTER, YOLK, SAFFRON], 16)
        m.sweep([(0, -846, 1624), (0, -967, 1633), (0, -1088, 1599),
                 (0, -1152, 1547), (0, -1159, 1496)],
                [(152, 100), (138, 91), (89, 58), (42, 33), 3],
                [BRONZE, YOLK, PLUM, INK], 12, polish=.74)
        for s in SIDES:
            with m.at(side=s):
                eyes(m, (147, -846, 1689), 78, IRIS, 16)
                m.plume([(89, -952, 1714), (168, -846, 1774), (196, -701, 1786),
                         (186, -593, 1826)], [10, 32, 27, 1], (PLUM, PLUM, UMBER, HOT), Z)
                m.oval((103, -1031, 1661), (12, 31, 14), PLUM, 6, (-14, 14, -20))
                for j in range(3):
                    m.plume([(138, -822, 1593-j*27), (201-j*17, -666, 1646-j*74),
                             (219-j*23, -501+j*13, 1756-j*124)],
                            [10, 52, 2], (LINEN, BUTTER, SAFFRON, LINEN), Z)
                rein(m, (162, -839, 1581), (211, -537, 1297))
                m.sweep([(152, -848, 1575), (204, -713, 1696), (151, -615, 1784)],
                        [17, 18, 19], [SADDLE, GOLD], 6)
        for j in range(-2, 3):
            a = abs(j)
            path = [(j*38, -812, 1793), (j*59, -766, 1912-36*a), (j*78, -620, 2048-79*a),
                    (j*90, -405, 2103-102*a), (j*88, -281-a*23, 2070-136*a)]
            colors = (HOT, SUN, RED, GOLDEN) if a != 1 else (GOLDEN, LEMON, SUN, LEMON)
            m.plume(path, [41, 96, 93, 43, 2], colors, (1, 0, -.54*j), ridge=.73)
        m.stud((0, -946, 1767), (70, 26, 95), BRONZE, (-32, 0, 0))
        m.stud((0, -967, 1767), (43, 20, 65), GLOW, (-32, 0, 0))
    with m.at("Jaw"):
        m.sweep([(0, -807, 1543), (0, -958, 1532), (0, -1102, 1533)],
                [(128, 84), (115, 49), (34, 24)], [UMBER, SAFFRON], 10)


def sun_fan(m):
    tail(m, [(0, 295, 898), (0, 430, 920), (0, 607, 1019), (0, 741, 1142),
             (0, 873, 1226), (0, 1007, 1264)], [167, 193, 144, 106, 73, 16],
         [RUST, SAFFRON, RUST, UMBER, RED])
    for j in range(-3, 4):
        t = abs(j)
        path = [(j*27, 570, 996), (j*61, 822, 1186-29*t), (j*91, 1031, 1455-93*t),
                (j*112, 1320-59*t, 1530-126*t), (j*121, 1525-71*t, 1422-132*t),
                (j*121, 1614-88*t, 1214-120*t), (j*128, 1590-94*t, 1104-119*t)]
        colors = [(SUN, GOLDEN, HOT, LEMON), (HOT, RED, RED, SUN),
                  (GOLDEN, LEMON, SUN, HOT), (RED, HOT, PLUM, GOLDEN)][t]
        m.plume(path, [37, 81, 110, 93, 69, 33, 2], colors, (1, 0, -.32*j),
                ["Tail", mix("Tail", "Fan", .32)]+["Fan"]*5, .61)
    for s in SIDES:
        with m.at("Tail", s):
            for j in range(3):
                m.plume([(96, 404, 970), (170+j*32, 621, 990-j*23),
                         (217+j*54, 828, 1050-j*71), (267+j*58, 994, 1170-j*139)],
                        [41, 76, 80, 2], (YOLK, BUTTER, RUST, LINEN), Z)


def sun(m):
    torso(m, [(-569, 940, 87, 136), (-458, 864, 227, 247), (-286, 833, 265, 300),
              (-67, 813, 249, 311), (148, 831, 283, 282), (346, 864, 301, 253),
              (503, 919, 203, 174), (559, 941, 70, 68)], [LINEN, BUTTER, SAFFRON, RUST])
    neck(m, [(0, -303, 799), (0, -432, 975), (0, -496, 1115), (0, -512, 1272),
             (0, -544, 1418), (0, -608, 1540), (0, -732, 1637)],
         [(219, 217), (236, 220), (205, 198), (155, 159), (132, 124), (135, 127), (139, 143)],
         [LINEN, BUTTER, YOLK, RUST], (0, -639, 1598))
    sun_head(m)
    sun_fan(m)
    for s in SIDES:
        with m.at(side=s):
            leg(m, "", [(188, 212, 910), (209, -61, 622), (204, 176, 376), (223, 9, 70)],
                (202, 101, 68))
            with m.at("Neck"):
                for j in range(5):
                    a = 1395-103*j
                    m.plume([(91, -545, a+66), (159+j*17, -451, a+7), (180+j*19, -351, a-87),
                             (174+j*25, -320+j*17, a-97)], [24, 72, 49, 2],
                            (SUN, GOLDEN, RED, LEMON) if j % 2 else (HOT, SUN, RED, GOLDEN), Z)
            with m.at("Upper"+mirror(s)):
                for j in range(5):
                    m.plume([(260, 100, 926-j*22), (330, 211, 981-j*59),
                             (356-j*5, 379, 1062-j*97), (333-j*5, 574-j*27, 1131-j*136)],
                            [15, 69, 53, 2], (GOLDEN, SUN, RUST, LEMON) if j % 2 else
                            (PLUM, UMBER, RED, GOLDEN), Z)
                m.stud((364, 236, 875), (27, 78, 101), GOLD)
                m.stud((382, 236, 875), (18, 54, 73), IRIS)
    m.stud((0, -676, 1010), (104, 35, 136), GOLD, (-24, 0, 0))
    m.stud((0, -701, 1010), (66, 27, 92), IRIS, (-24, 0, 0))


def reef_head(m):
    with m.at("Head"):
        m.sweep([(0, -521, 1031), (0, -652, 1073), (0, -789, 1075), (0, -895, 1036),
                 (0, -1031, 1012), (0, -1099, 1006)],
                [(137, 122), (225, 203), (253, 215), (225, 160), (169, 97), (103, 53)],
                lambda j, i: FOAM if i in (0, 1, 2, 5, 6, 7) else TEAL if i < 10 or i > 13 else SEA, 16)
        for s in SIDES:
            with m.at(side=s):
                eyes(m, (190, -886, 1111), 88, AMBER, 8)
                m.oval((100, -1065, 1060), (26, 23, 14), NIGHT, 6, (37, 0, 0))
                for j in range(3):
                    z = 1136-j*79
                    m.plume([(191, -757, z), (274, -655, z+31), (323+j*13, -523, z+95-j*51),
                             (332+j*20, -418, z+178-j*87)], [32, 79, 74, 3],
                            (AZURE, CYAN, FIN, SURF), Z)
                    m.sweep([(222, -792, z-30), (262, -724, z+3), (288, -624, z+18)],
                            [6, 18, 4], GLOW, 5)
                for j in range(3):
                    m.stud((199-j*19, -946-j*28, 1026+j*5), 10-j*2, GLOW)
                rein(m, (221, -841, 999), (271, -528, 777))
                coral(m)
        m.stud((0, -923, 1169), (62, 58, 82), GOLD, (-41, 0, 0))
        m.oval((0, -956, 1207), (39, 36, 39), PEARL)
    with m.at("Jaw"):
        m.sweep([(0, -733, 945), (0, -903, 918), (0, -1039, 946), (0, -1094, 966)],
                [(179, 113), (189, 71), (139, 46), (73, 23)], [FOAM, FOAM, MINT], 10)


def coral(m):
    path = [(105, -733, 1196), (151, -684, 1326), (193, -565, 1400), (215, -475, 1528),
            (236, -497, 1636), (241, -588, 1682), (233, -670, 1641), (220, -683, 1575),
            (211, -634, 1532), (212, -596, 1544)]
    m.sweep(path, [76, 64, 51, 42, 35, 30, 25, 21, 17, 9],
            [ROSE, CORAL, ROSE, CORAL, CORAL, CORAL, BLUSH, CORAL, BLUSH], 8)
    m.sweep([(167, -652, 1337), (244, -723, 1439), (269, -775, 1530)],
            [39, 24, 8], [CORAL, BLUSH], 7)
    m.sweep([(224, -497, 1490), (247, -382, 1557), (239, -347, 1661)],
            [36, 26, 6], [ROSE, CORAL], 7)
    m.oval((212, -594, 1546), (29, 29, 29), PEARL, 6)
    m.hoop((142, -691, 1308), 66, 11, GOLD, (-29, 13, 0), 10)


def reef(m):
    torso(m, [(-655, 556, 103, 119), (-495, 553, 290, 266), (-322, 541, 284, 256),
              (-94, 550, 227, 249), (118, 550, 244, 250), (367, 536, 291, 251),
              (548, 541, 241, 195), (674, 519, 129, 128)], [FOAM, MINT, TEAL, SEA])
    neck(m, [(0, -366, 529), (0, -503, 624), (0, -547, 716), (0, -571, 792),
             (0, -592, 898), (0, -621, 966), (0, -707, 1040)],
         [208, 229, 207, 183, 162, 162, 171], [FOAM, MINT, TEAL, SEA], (0, -626, 1009))
    reef_head(m)
    tail(m, [(0, 364, 531), (0, 550, 548), (18, 754, 541), (91, 931, 488),
             (199, 1108, 453), (281, 1265, 503), (281, 1403, 621), (219, 1508, 749)],
         [188, 195, (145, 147), (100, 121), (67, 106), (61, 82), (50, 64), 38],
         lambda k, i: [MINT, FOAM, FOAM, FOAM, MINT, TEAL, SEA, SEA, SEA, TEAL][i])
    for j in range(6):
        x, y, z = [(0, 306, 742), (6, 461, 708), (13, 614, 653),
                   (59, 766, 607), (125, 912, 558), (208, 1053, 519)][j]
        with m.at("Tail" if j > 1 else "Body"):
            m.plume([(x, y, z), (x+17, y+94, z+168), (x+50, y+222, z+257),
                     (x+91, y+284, z+278)], [70, 117, 62, 3],
                    (CYAN, AZURE, CYAN, SURF), Y, ridge=.57)
    for s in SIDES:
        with m.at("Fan"):
            m.plume([(280, 1370, 593), (232+84*s, 1510, 728), (151+212*s, 1639, 851),
                     (60+345*s, 1688, 1001), (2+429*s, 1665, 1166)],
                    [27, 122, 161, 98, 3], (CYAN, AZURE, IRISBLUE, SURF), Y)
        with m.at(side=s):
            leg(m, "Rear", [(200, 436, 550), (268, 292, 343), (283, 538, 205),
                            (294, 402, 70)], (161, 96, 68))
            leg(m, "Fore", [(226, -462, 582), (267, -303, 389), (270, -491, 216),
                            (270, -527, 70)], (148, 84, 60))
            for prefix, y in (("Rear", 421), ("Fore", -460)):
                with m.at("Upper"+prefix+mirror(s)):
                    for j in range(2):
                        m.plume([(276, y, 581-61*j), (364, y+99, 585-91*j),
                                 (458, y+225, 601-137*j)], [31, 70, 2], (CYAN, FIN, SEA, SURF), Z)
                    for j in range(4):
                        m.stud((331 if y > 0 else 353, y+29*j-58, 517+29*j), 16-j*2, GLOW)


def wing(m, s):
    """Fold a cambered web around a rigid leading edge. The elbow, carpus
    and primaries turn separately, with a delayed wrist on the downstroke."""
    root = (227, -436, 895)
    elbow, wrist = (663, -294, 1267), (956, -396, 1813)
    arm = m.bone("Wing"+mirror(s), "Body", root)
    fore = m.bone("Elbow"+mirror(s), arm, elbow)
    fan = m.bone("Wrist"+mirror(s), fore, wrist)
    path = [root, (397, -434, 1040), (544, -342, 1159), elbow,
            (804, -329, 1557), (905, -394, 1742), wrist]
    weights = [mix("Body", arm, .54), arm, arm, mix(arm, fore, .48), fore, fore, fan]
    m.sweep(path, [146, 133, 87, 76, 62, 59, 53], [SEA, BLUE, BRONZE, NIGHT, GOLD, BRONZE],
            9, weights)
    with m.at(arm):
        for j in range(3):
            m.plume([(282+93*j, -483+41*j, 902+52*j), (391+91*j, -496+41*j, 1082+78*j),
                     (415+106*j, -469+49*j, 1294+82*j)], [43, 82, 2],
                    (BRONZE, GOLD, PATINA, EDGE), X, ridge=.82)
        m.stud((450, -528, 1092), (54, 41, 73), FIRE)
    with m.at(fan):
        m.sweep([(914, -374, 1763), (941, -402, 1886), (884, -395, 1996)],
                [59, 47, 4], [GOLD, EDGE], 7)
        m.stud((980, -432, 1821), (76, 45, 93), PATINA)
        m.stud((980, -464, 1821), (54, 26, 68), FIRE)
    rays = [
        [(1386, -285, 1862), (1716, -29, 1624), (1901, 347, 1341)],
        [(1328, -31, 1702), (1580, 393, 1463), (1669, 789, 1111)],
        [(1161, 99, 1555), (1330, 650, 1296), (1347, 1079, 932)],
        [(940, 194, 1474), (995, 693, 1176), (954, 1216, 841)],
        [(817, 125, 1411), (695, 557, 1128), (537, 990, 838)],
        [elbow, (372, 23, 986), (228, 422, 807)]]
    web(m, rays, arm, fan, wrist)
    for j, ray in enumerate(rays[:-1]):
        bone = fan if j < 4 else mix(arm, fan, .55)
        m.sweep([wrist, *ray], [41, 37, 24, 4] if not j else [25, 22, 16, 3],
                [GOLD, BRONZE, EDGE] if not j else [BRONZE, PATINA, GOLD],
                6, [fan, bone, bone, bone])
        if j > 0:
            with m.at(bone):
                m.stud(ray[1], (28, 54, 42), GOLD)
    with m.at(fan):
        for j in range(5):
            m.plume([(962+j*85, -392+j*39, 1801-2*j), (1129+j*92, -356+j*50, 1911-27*j),
                     (1358+j*99, -285+j*80, 1964-62*j)],
                    [24, 69, 3], (GOLD, BRONZE, PATINA, EDGE) if j % 2 else
                    (JADE, FIN, BLUE, GOLD), Z)


def web(m, rays, arm, fan, wrist):
    rows, weights = [], []
    for j, (left, right) in enumerate(zip(rays, rays[1:])):
        for k in range(5):
            if j and k == 0:
                continue
            t = k/4
            arc = sin(t*pi)
            pts = [V(wrist).lerp(V(left[0]).lerp(V(right[0]), t), .068)]
            for a, b in zip(left, right):
                pts.append(V(a).lerp(V(b), t))
            pts[-1] = pts[-1].lerp(pts[-2], .47*arc+.051)
            pts.insert(-1, pts[-2].lerp(pts[-1], .75))
            pts.insert(-1, pts[-2].lerp(pts[-1], .31))
            # The two skins share a rounded lip. Camber rises between spars.
            pts = [p+V((0, arc*16, arc*h)) for p, h in zip(pts, [0, 51, 74, 44, 37, 0])]
            normal = V((7, 0, 9)).lerp(V((-10, 4, 6)), (j+t)/5)
            rows.append([p+normal for p in pts]+[p-normal for p in reversed(pts)])
            if j < 3:
                weights.append(fan)
            elif j == 3:
                weights.append(mix(fan, arm, .45*t))
            else:
                weights.append(mix(fan, arm, .45+.55*t))
    colors = [FIN, SEA, TEAL, GOLD, NIGHT, GOLD, FIN, GOLD, JADE, TEAL, FIN, BLUE]
    def sail(k, i):
        return JADE if i in (1, 9) and k % 4 == 1 else colors[i]
    m.shell(rows, sail, weights, polish=.89, ribbon=True)


def dragon_head(m):
    with m.at("Head"):
        m.sweep([(0, -736, 1370), (0, -858, 1458), (0, -993, 1476), (0, -1112, 1420),
                 (0, -1261, 1382), (0, -1341, 1405), (0, -1390, 1392)],
                [(152, 108), (246, 204), (224, 188), (189, 122), (145, 95), (149, 95), (106, 52)],
                [SEA, BLUE, SEA, BLUE, BRONZE, PATINA], 14)
        for s in SIDES:
            with m.at(side=s):
                eyes(m, (177, -1069, 1480), 74, FIRE, 18)
                m.plume([(79, -1170, 1513), (186, -1035, 1554), (240, -910, 1612),
                         (292, -815, 1702)], [13, 51, 65, 3], (BRONZE, GOLD, PATINA, EDGE), Z, ridge=.9)
                m.oval((101, -1349, 1454), (28, 30, 17), INK, 7, (34, 15, 0))
                m.sweep([(119, -919, 1575), (176, -818, 1681), (225, -663, 1759),
                         (269, -522, 1866), (262, -459, 1996), (229, -453, 2056)],
                        [101, 100, 79, 56, 23, 2], [BRONZE, GOLD, PATINA, GOLD, EDGE], 9)
                for j in range(3):
                    m.plume([(145, -1030, 1412-28*j), (231, -904, 1457-64*j),
                             (305, -728, 1520-93*j), (325, -603+j*21, 1665-147*j)],
                            [30, 79, 65, 3], (GOLD, BRONZE, PATINA, EDGE) if j == 1 else
                            (JADE, FIN, BLUE, SURF), Z, ridge=.67)
                for j in range(3):
                    m.sweep([(118+j*12, -1306+67*j, 1351), (120+j*14, -1292+72*j, 1241+j*19)],
                            [26-j*3, 2], BONE, 6)
                rein(m, (215, -1029, 1374), (318, -655, 1030))
        m.plume([(0, -1199, 1444), (0, -1088, 1552), (0, -965, 1664),
                 (0, -797, 1811)], [28, 94, 114, 3], (GOLD, BRONZE, PATINA, EDGE), ridge=.68)
        m.stud((0, -1128, 1599), (50, 29, 90), FIRE, (-33, 0, 0))
    with m.at("Jaw"):
        m.sweep([(0, -920, 1342), (0, -1063, 1289), (0, -1217, 1262), (0, -1339, 1289)],
                [(183, 97), (170, 81), (131, 56), (104, 35)], [BLUE, TEAL, BRONZE], 10)
        m.oval((0, -1214, 1301), (128, 161, 41), WINE)
        m.plume([(0, -1281, 1250), (0, -1172, 1179), (0, -1052, 1122)],
                [47, 66, 3], (BRONZE, GOLD, PATINA, EDGE))
    # A compact pilot flame inside the muzzle unfurls with the jaw open.
    p = V((0, -1226, 1337))
    with m.at(m.bone("Breath", "Head", p)):
        for j in range(-2, 3):
            m.plume([p, p+V((2*j, -13, -j*j-4)), p+V((5*j, -28, -10+2*j)),
                     p+V((8*j, -59+10*abs(j), -14+8*j))], [1, 4, 5, .4],
                    (LIGHT, LIGHT, LIGHT, LIGHT) if not j else (FIRE, LIGHT, FIRE, LIGHT), Z, ridge=.57)


def drake(m):
    torso(m, [(-804, 819, 97, 157), (-681, 765, 271, 311), (-492, 752, 341, 394),
              (-266, 758, 303, 330), (-39, 769, 249, 311), (188, 754, 248, 314),
              (423, 752, 324, 302), (598, 759, 295, 261), (774, 774, 146, 162)],
          [BRONZE, SEA, BLUE, NIGHT])
    neck(m, [(0, -494, 731), (0, -593, 908), (0, -651, 1033), (0, -697, 1133),
             (0, -751, 1256), (0, -815, 1350), (0, -916, 1448)],
         [292, 292, 253, 215, 187, 157, 167], [BRONZE, TEAL, SEA, NIGHT], (0, -869, 1411))
    dragon_head(m)
    tail(m, [(0, 508, 748), (0, 693, 761), (14, 919, 738), (76, 1104, 665),
             (113, 1302, 583), (93, 1508, 557), (9, 1694, 611), (-107, 1844, 724),
             (-239, 1914, 884)], [212, 203, 162, 119, 90, 68, 51, 36, 16],
         [BLUE, SEA, BLUE, SEA, BLUE, SEA, BLUE, GOLD])
    for j in range(7):
        x, y, z = [(0, 372, 1000), (0, 579, 952), (6, 790, 877), (34, 950, 816),
                   (82, 1112, 720), (119, 1293, 618), (93, 1481, 576)][j]
        with m.at("Body" if j < 2 else "Tail" if j < 5 else "Fan"):
            m.plume([(x, y, z), (x, y+92, z+101), (x, y+194, z+200-j*14)],
                    [83-j*7, 72-j*6, 2], (BRONZE, GOLD, PATINA, EDGE), ridge=1)
    for s in SIDES:
        with m.at("Fan"):
            m.plume([(-4, 1688, 623), (-92+89*s, 1833, 757), (-173+177*s, 1970, 947),
                     (-266+233*s, 2119, 1167)], [30, 81, 101, 4], (JADE, FIN, BLUE, GOLD), Y)
        with m.at(side=s):
            leg(m, "Rear", [(204, 505, 764), (240, 284, 522), (277, 598, 287),
                            (267, 475, 70)], (215, 137, 83))
            leg(m, "Fore", [(237, -554, 773), (258, -357, 489), (259, -552, 252),
                            (267, -606, 70)], (182, 121, 82))
            wing(m, s)
            for j in range(3):
                m.plume([(63, -794, 717-j*53), (178+j*11, -764+j*23, 776-j*69),
                         (308, -624, 931-91*j)], [53, 87, 3], (GOLD, BRONZE, PATINA, EDGE), Z)
    m.oval((0, -788, 780), (168, 76, 199), PATINA, 10)
    m.hoop((0, -841, 780), 119, 23, GOLD, (90, 0, 0), 12, 1.17)
    m.oval((0, -855, 780), (98, 56, 125), FIRE, 10, polish=.25)
    m.stud((0, -903, 780), (46, 26, 101), LIGHT)


def footfall(m, label, phase, clip):
    """Fixed velocity on the bearing arc, lifted return, diagonal trot."""
    if clip in ("Wingbeat", "Glide"):
        fore = label.startswith("Fore")
        h = (163 if m.i == 1 else 199)+28*sin(phase*tau+(pi if fore else 0))
        return V((0, -89 if fore else 141, h)), 15 if fore else (14 if m.i == 1 else 29)
    if clip not in ("Trot", "Gallop"):
        return V(), 0
    run = clip == "Gallop"
    stance = .34 if run else .5
    reach = 259 if run else (164, 112, 145)[m.i]
    t = (phase+.5*(label[-1] == "R")+.5*label.startswith("Rear")) % 1
    if t <= stance:
        return V((0, reach*(2*t/stance-1), 0)), 0
    t = (t-stance)/(1-stance)
    lift = sin(pi*t)**2
    distance = reach*cos(t*pi)
    return V((0, distance, (219 if run else 105)*lift)), 19*lift*cos(t*pi)


def solve_leg(m, label, shift, phase, clip):
    keys = m.legs[label]
    hip, knee, heel, paw = [m.bones[k][1] for k in keys]
    upper, shin, lower = knee-hip, heel-knee, paw-heel
    offset, roll = footfall(m, label, phase, clip)
    ankle = kit.rotation(offset.y*.066+offset.z*.021)
    line = paw+offset-(ankle @ lower)-hip-shift
    axis, distance = line.normalized(), line.length
    assert abs(upper.length-shin.length) < distance < upper.length+shin.length, (label, clip, phase)
    along = (upper.length_squared+distance**2-shin.length_squared)/(2*distance)
    pole = V((0, 1 if label.startswith("Fore") else -1, 0))
    pole = (pole-pole.project(axis)).normalized()
    target = axis*along+pole*sqrt(upper.length_squared-along**2)
    a, b = upper.rotation_difference(target), shin.rotation_difference(line-target)
    return dict(zip(keys, [a, a.inverted() @ b, b.inverted() @ ankle, ankle.inverted() @ kit.rotation(roll)]))


def pulse(t, a, b, c, d):
    return kit._smooth((t-a)/(b-a))*kit._smooth((d-t)/(d-c))


def motion(m, clip, phase):
    t = phase*tau
    running = clip == "Gallop"
    moving = clip == "Trot" or running
    fly = clip in ("Glide", "Wingbeat")
    emote = clip == "Emote"
    rise = pulse(phase, .14, .36, .55, .91) if emote else 0
    draw = pulse(phase, .01, .11, .16, .29) if emote else 0
    blast = pulse(phase, .32, .44, .62, .77) if emote else 0
    breath = sin(t)*(1.6 if not moving else 3.6)
    bounce = (49 if running else 23)*-sin(2*t) if moving else 9*sin(t)
    if fly:
        bounce = (204 if m.i == 2 else 98)-(86 if m.i == 2 else 32)*cos(t)
    shift = V((0, 0, bounce+28*rise-41*draw))
    rotations = dict(Neck=kit.rotation(breath+9*draw-3.5*rise+4*blast, 0, 2*sin(t)),
                     Head=kit.rotation(-breath*.72-6*rise+10*blast, 0, sin(t)*(3+6*rise)),
                     Jaw=kit.rotation((28 if m.i == 2 else 18)*max(rise, blast)+1-cos(t)),
                     Tail=kit.rotation(2*sin(t-.4)+10*rise, 0, (12 if fly else 6)*sin(t)),
                     Fan=kit.rotation(4*sin(t-.88)+9*rise, 0, (18 if fly else 9)*sin(t-1.11)))
    if emote and m.i == 0:
        rotations["Jaw"] = kit.rotation(28*rise*(.74+.26*cos(4*t)))
        rotations["Fan"] = kit.rotation(10*rise, 12*rise*sin(3*t), 8*sin(t-1.11))
    if emote and m.i == 1:
        rotations["Head"] = kit.rotation(12*rise, -14*rise, 7*rise*sin(2*t))
        rotations["Tail"] = kit.rotation(21*rise, 0, 15*rise*sin(2*t))
        rotations["Fan"] = kit.rotation(11*rise, 16*rise, 21*rise*sin(2*t-1))
    for label in m.legs:
        rotations.update(solve_leg(m, label, shift, phase, clip))
    if m.i == 2:
        for sign in SIDES:
            suffix = mirror(sign)
            flap = 26*sin(t)-10 if fly else 2.8*sin(t)+15*rise-7*draw
            elbow = 11*sin(t-.8)-4 if fly else 1.8*sin(t-.8)-10*rise
            fan = 17*sin(t-1.4) if fly else 3*sin(t-1.4)+14*blast
            rotations["Wing"+suffix] = kit.rotation(0, -sign*flap, -sign*9*rise)
            rotations["Elbow"+suffix] = kit.rotation(0, -sign*elbow)
            rotations["Wrist"+suffix] = kit.rotation(-fan*.36, -sign*fan, -sign*8*rise)
    return shift, rotations, 1+blast*(23+3*sin(8*t))


def xyz(p):
    return [p[0]/1000, p[2]/1000, -p[1]/1000]


def clips(pack, m, ids):
    records = {}
    for clip, frames in [("Idle", 72), ("Trot", 24), (FAST[m.i], (18, 42, 30)[m.i]), ("Emote", 66)]:
        name = records[clip] = m.name+"_"+clip
        tracks, samplers = [], []
        stride = {"Trot": (.656, .448, .58)[m.i], "Gallop": .518/.34}.get(clip, 0)
        extras = dict(clip_id=clip, loop=clip != "Emote", stride_m=stride)
        pack.doc["animations"].append(dict(name=name, channels=tracks, samplers=samplers, extras=extras))
        time = pack.accessor(np.arange(frames+1)/kit.FPS, "SCALAR", bounds=True)
        samples = [motion(m, clip, j/frames) for j in range(frames)]
        samples.append(samples[0])

        def channel(key, path, values, kind="VEC3"):
            tracks.append(dict(sampler=len(samplers), target=dict(node=ids[key], path=path)))
            samplers.append(dict(input=time, output=pack.accessor(values, kind), interpolation="LINEAR"))

        channel("Body", "translation", [xyz(s) for s, _, _ in samples])
        for key in samples[0][1]:
            values = []
            for _, rotations, _ in samples:
                q = rotations[key].normalized()
                v = np.array([q.x, q.z, -q.y, q.w])
                values.append(-v if values and values[-1] @ v < 0 else v)
            channel(key, "rotation", values, "VEC4")
        if m.i == 2:
            channel("Breath", "scale", [[v]*3 for _, _, v in samples])
    return records


def atlas(pack):
    base = np.full((256, 256, 4), 255, "u1")
    mask = np.zeros_like(base)
    normal = np.empty_like(base)
    normal[:] = [128, 128, 255, 255]
    y, x = np.indices((32, 32))
    for j, paint in enumerate(PALETTE):
        a, b = 32*(j//8), 32*(j % 8)
        tile = np.s_[a:a+32, b:b+32]
        tone = list(bytes.fromhex(paint[-6:]))
        shade = 1.04-.12*y/31+.013*np.cos(x*.8+y*.48)
        base[tile][:, :, :3] = np.clip(np.round(shade[:, :, None]*tone), 0, 255)
        for channel, group in enumerate([COAT, CREST, LEATHER, METALS]):
            if paint in group:
                mask[tile][:, :, channel] = 255
    pack.doc.update(images=[], textures=[])
    for j, (name, image) in enumerate(zip(("BaseColor", "Normal", "DyeMask"), (base, normal, mask))):
        data = cabinet.png(image)
        views = pack.doc["bufferViews"]
        pack.doc["images"].append(dict(name=name, mimeType="image/png", bufferView=len(views)))
        pack.doc["textures"].append(dict(source=j))
        views.append(dict(buffer=0, byteOffset=len(pack.binary), byteLength=len(data)))
        pack.binary.extend(data)
        pack.binary.extend(bytes(-len(data) % 4))
    pack.doc["materials"] = pack.doc["materials"][:5]
    for mat in pack.doc["materials"]:
        mat.update(normalTexture=dict(index=1), extras=dict(dyeMaskTexture=2, dyeChannels=DYES))
        mat["pbrMetallicRoughness"].update(baseColorTexture=dict(index=0), baseColorFactor=[1]*4)
        if "emissiveFactor" in mat:
            mat.update(emissiveTexture=dict(index=0), emissiveFactor=[1, 1, 1])


def primitive(pack, m, mat, corners):
    keys = list(m.bones)
    vertices = {}
    indices = [vertices.setdefault(k, len(vertices)) for k in corners]
    assert len(vertices) < 65536
    p, n, c, joints = zip(*vertices)
    points, normals = cabinet.basis(p)*.001, cabinet.unit(cabinet.basis(n))
    ref = np.zeros_like(normals)
    ref[np.arange(len(n)), np.abs(normals).argmin(axis=1)] = 1
    tangent = np.column_stack((cabinet.unit(np.cross(ref, normals)), np.ones(len(n))))
    tile = np.array([PALETTE.index(hue) for hue in c])
    uv = (np.column_stack((tile % 8, tile//8))+.5+.31*np.sin(points @ [[7, 1], [1, -8], [2, 1]]))/8
    groups, weights = [], []
    for joint in joints:
        a, b, t = joint if isinstance(joint, tuple) else (joint, "Body", 0)
        w = round(255*t)
        groups.append((keys.index(a), keys.index(b), 0, 0))
        weights.append((255-w, w, 0, 0))
    attrs = dict(POSITION=pack.accessor(points, "VEC3", bounds=True),
                 NORMAL=pack.accessor(normals, "VEC3"), TANGENT=pack.accessor(tangent, "VEC4"),
                 TEXCOORD_0=pack.accessor(uv, "VEC2"), JOINTS_0=pack.accessor(groups, "VEC4", 5121),
                 WEIGHTS_0=pack.accessor(weights, "VEC4", 5121, True))
    return dict(attributes=attrs, indices=pack.accessor(indices, "SCALAR", 5123), material=mat)


def serialize(pack, m):
    root = pack.node(m.node)
    ids, inverse = {}, []
    for key, (parent, p) in m.bones.items():
        local = p-m.bones[parent][1] if parent else p
        ids[key] = pack.node(m.name+"_"+key, ids.get(parent, root), translation=xyz(local))
        mat = np.eye(4)
        mat[3, :3] = xyz(-p)
        inverse.append(mat.ravel())
    fit = {k: [q.x, q.z, -q.y, q.w] for k, q in ride_pose(m.i).items()}
    pack.node(m.socket, ids["Body"], translation=xyz(m.seat),
              extras=dict(socket_id=m.socket, rider_joint="Hips", rider_local_xyzw=fit))
    pack.doc["skins"].append(dict(name=m.name, joints=list(ids.values()), skeleton=ids["Body"],
                                  inverseBindMatrices=pack.accessor(inverse, "MAT4")))
    prims = [primitive(pack, m, k, v) for k, v in sorted(m.parts.items())]
    pack.doc["meshes"].append(dict(name=m.node, primitives=prims))
    pack.node(m.name+"_Skin", root, mesh=m.i, skin=m.i)
    points = np.array([xyz(p) for batch in m.parts.values() for p, *_ in batch], "f")
    vitality, speed, mastery = [(60, 20, 10), (80, 15, 15), (90, 25, 20)][m.i]
    item = dict(id=m.i, key=KEYS[m.i], node_name=m.node, saddle_socket=m.socket,
                rider_offset_m=xyz(m.seat), speed_bonus_permille=(400, 450, 550)[m.i],
                stat_bonus=dict(vitality=vitality, speed=speed, mastery=mastery),
                animations=clips(pack, m, ids), triangle_count=m.count(),
                bounds_m=dict(min=points.min(0).tolist(), max=points.max(0).tolist()))
    pack.nodes[root]["extras"] = dict(mount_id=m.i, saddle_socket=m.socket)
    print(m.name, m.count(), "triangles", len(ids), "joints", item["rider_offset_m"])
    return root, item


def export():
    pack = loom.Pack()
    atlas(pack)
    roots, entries = [], []
    pack.doc.update(scene=0, scenes=[dict(name="Solvane", nodes=roots)], skins=[], animations=[])
    for number, sculpt in enumerate((sun, reef, drake)):
        m = Mount(number)
        sculpt(m)
        (sickles, streamers, armor)[number](m)
        saddle(m)
        piping(m)
        root, entry = serialize(pack, m)
        roots.append(root)
        entries.append(entry)
    pack.doc.update(buffers=[dict(byteLength=len(pack.binary))])
    data = json.dumps(pack.doc, separators=(",", ":")).encode()
    data += b" "*(-len(data) % 4)
    size = 28+len(data)+len(pack.binary)
    print("Pack", size, "bytes", flush=True)
    assert size <= 3.5*1024**2 and sum(e["triangle_count"] for e in entries) <= 22000
    PACK.write_bytes(struct.pack("<4sIII4s", b"glTF", 2, size, len(data), b"JSON")+data+
                     struct.pack("<I4s", len(pack.binary), b"BIN\0")+pack.binary)
    meta = dict(pack=PACK.name, rig_revision=kit.REVISION, space="mount-local glTF metres, +Y up, +Z forward",
                rider_joint="Hips", dye_channels=dict(zip("RGBA", DYES)), mounts=entries)
    META.write_text(json.dumps(meta, indent=2)+"\n")


def load():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.context.scene.render.fps = kit.FPS
    bpy.ops.import_scene.gltf(filepath=str(PACK))
    cast = []
    for name in NAMES:
        rig, obj, seat = [bpy.data.objects[key] for key in
                          ("Mount_"+name, name+"_Skin", "Socket_Rider_"+name)]
        assert rig.type == "ARMATURE" and seat.parent == obj.parent == rig
        assert seat.parent_type == "BONE" and seat.parent_bone == name+"_Body"
        cast.append((rig, obj, seat))
    for obj in bpy.context.scene.objects:
        obj.hide_render = True
    return cast


def pose(rig, name, frame):
    data = rig.animation_data
    strip = data.nla_tracks[name].strips[0]
    data.action, data.action_slot = strip.action, strip.action_slot
    bpy.context.scene.frame_set(frame)


def geometry(obj):
    mesh = obj.evaluated_get(bpy.context.evaluated_depsgraph_get()).data
    verts = np.empty((len(mesh.vertices), 3), "f")
    mesh.vertices.foreach_get("co", verts.ravel())
    matrix = np.array(obj.matrix_world)
    return verts @ matrix[:3, :3].T+matrix[:3, 3]


def shot(scene, objects, seat, yaw, pitch, w, h, k, border):
    rotation = kit.rotation(90-pitch, 0, yaw)
    basis = np.array(rotation.to_matrix())
    model = geometry(objects[0])
    points = np.vstack([model]+[geometry(obj) for obj in objects[1:]]) @ basis
    center = (points.min(0)+points.max(0))/2
    ppm = min((w-2*border)/np.ptp(points[:, 0]), (h-2*border)/np.ptp(points[:, 1]))
    scene.camera.rotation_euler = rotation.to_euler()
    scene.camera.location = rotation @ (V(center)+V((0, 0, 12)))
    for obj in objects:
        obj.hide_render = False
    rgba = cabinet.exposure(scene, PLATE, w*k, h*k, w/ppm)
    for obj in objects:
        obj.hide_render = True
    def screen(p):
        a = (np.array(p) @ basis-center)*ppm
        return np.array([w/2+a[0], h/2-a[1]])
    contacts = []
    for side in SIDES:
        for end in SIDES:
            low = model[(model[:, 0]*side > .06) & (model[:, 1]*end > 0) & (model[:, 2] < .05)]
            if len(low):
                contacts.append(screen(low.mean(0)*[1, 1, 0]))
    return rgba, screen(seat.matrix_world.translation), screen(O), ppm, contacts


WIDTH, HEIGHT = 1600, 900
FRAMES = [(0, 490), (490, 487), (977, 623)]
HONEY, PAPER = (239, 185, 107), (255, 239, 207)
ACCENTS = [(255, 178, 76), (94, 237, 224), (255, 134, 83)]


def ground(panel, i, w, k):
    y, x = np.ogrid[:900*k, :w*k]
    x, y = x/k-w/2, y/k-313
    r = np.hypot(x, y)
    angle = np.arctan2(y, x)
    colors = [(93, 49, 37), (9, 69, 84), (46, 60, 85)]
    panel[:] = [7, 17, 29]
    panel += (np.exp(-(r/238)**2)*.92)[:, :, None]*colors[i]
    radius = min(w*.41, 204)
    for offset in (0, 7):
        panel[abs(r-radius+offset) < .57] += [48, 36, 20]
    panel[(np.abs(r-radius+3) < 6) & (np.abs(np.sin(48*angle))*r < 31)] += [47, 33, 17]
    panel[(np.abs(r-radius+3) < 12) & (np.abs(np.sin(6*angle))*r < 6)] += [120, 88, 39]
    panel[607*k:] = (13, 28, 40)
    for pos in (606, 866):
        loom.rule(panel, k, 0, w, pos, (116, 87, 58))


def header(page, k):
    loom.inscription(page, k, 800, 36, "SOLVANE", 32, PAPER, True, 9)
    for a, b in [(32, 647), (953, 1568)]:
        loom.rule(page, k, a, b, 36, (140, 101, 57))
        for x in (a, b):
            loom.star(page, k, x, 36, 5, 10, HONEY)
    loom.inscription(page, k, 800, 72, "SUN-INK COUTURE    /    RIDING COMPANIONS", 14, HONEY, False, 3)


def overlay(panel, y, x, shot, k, mark=False):
    rgba, anchor, origin, ppm, contacts = shot
    h, w = rgba.shape[:2]
    region = panel[y*k:y*k+h, x*k:x*k+w]
    mask = rgba[:, :, 3:]
    a, b = np.ogrid[:h, :w]
    power = np.exp(-((b/k-origin[0])/(.58*ppm))**2-((a/k-origin[1])/(.09*ppm))**2)
    region *= (1-.61*power[:, :, None])
    for u, v in contacts:
        shadow = np.exp(-((b/k-u)/(.20*ppm))**2-((a/k-v)/(.047*ppm))**2)
        region *= (1-.75*shadow[:, :, None])
    region[:] = region*(1-mask)+rgba[:, :, :3]*255
    if mark:
        radius = np.hypot(b/k-anchor[0], a/k-anchor[1])
        region[(radius < 10.5) & (radius > 7.5)] = [5, 34, 45]
        region[(radius < 10) & (radius > 8.5)] = PAPER
        loom.star(region, k, *anchor, 6, 8, (103, 255, 240))


def showcase(cast, draft, rider):
    scene = studio(draft)
    scene.cycles.samples = 4 if draft else 16
    scene.view_settings.exposure = -1.22
    fill = loom.link(bpy.data.lights.new("Sea bounce", "AREA"))
    fill.location = (1, -3, .15)
    fill.rotation_euler = (fill.location-V((0, 0, 1.6))).to_track_quat("Z", "Y").to_euler()
    fill.data.energy, fill.data.color, fill.data.size = 176, (.60, .85, 1), 4.5
    k = 1 if draft else 2
    page = np.zeros((HEIGHT*k, WIDTH*k, 3), "f")
    for i, (rig, obj, seat) in enumerate(cast):
        left, width = FRAMES[i]
        panel = page[:, left*k:(left+width)*k]
        ground(panel, i, width, k)
        name = NAMES[i]
        pose(rig, name+"_Idle", 0)
        main = shot(scene, [obj], seat, (49, 42, 33)[i], (15, 17, 12)[i], width, 438, k, 18)
        overlay(panel, 91, 0, main, k, True)
        loom.inscription(panel, k, width/2, 547, name, 34, PAPER)
        title = ("LAND RUNNER   /   +40%", "REEF GLIDER   /   +45%", "SKY DRAKE   /   +55%")[i]
        loom.inscription(panel, k, width/2, 585, title, 16, ACCENTS[i], False, 2)
        for j in range(2):
            angle = (127, 132, 150)[i] if j else 87
            pose(rig, name+("_Emote" if not j else "_Idle"), 31 if not j else 0)
            actors = [obj]
            if j:
                actors.append(sit(rider, seat, i))
            w = width//2
            view = shot(scene, actors, seat, angle, 32 if j else 7, w, 208, k, 10)
            overlay(panel, 614, j*w, view, k)
            loom.inscription(panel, k, (j+.5)*w, 837, ("EMOTE", "RIDER FIT")[j], 13, HONEY, False, 2)
        if i:
            panel[116*k:485*k, :k] = (84, 69, 51)
            panel[631*k:842*k, :k] = (84, 69, 51)
    header(page, k)
    loom.star(page, k, 649, 883, 5, 8, (103, 255, 240))
    loom.inscription(page, k, 816, 883, "RIDER SOCKET    /    HIP PIVOT", 13, PAPER, False, 2)
    proof = np.full((HEIGHT, WIDTH, 4), 255, "u1")
    pixels = page.reshape(HEIGHT, k, WIDTH, k, 3).mean(axis=(1, 3))
    proof[:, :, :3] = np.rint(pixels.clip(0, 255)).astype("u1")
    PLATE.write_bytes(cabinet.png(proof))


def hero():
    """Load the released hero and pose its 24 unscaled joints directly."""
    before = set(bpy.data.objects)
    bpy.ops.import_scene.gltf(filepath=str(OUT / "hero_aegiswarden.glb"))
    objects = set(bpy.data.objects)-before
    obj, = [o for o in objects if o.name.startswith("SunCourier")]
    for o in objects:
        o.hide_render = True
    rig = obj.parent
    rig.animation_data_clear()
    assert set(rig.pose.bones.keys()) == set(kit.JOINTS)
    return rig, obj


def hands(i, rotations, sign, rest):
    # Solve the arms in torso space. Keep the outside of each elbow
    # inside the wing roots, with the palms curled over the pommel.
    side = mirror(sign)
    keys = [b+side for b in ("UpperArm", "Forearm", "Hand")]
    a, b, c = [rest[k] for k in keys]
    chest = rotations["Spine"] @ rotations["Chest"]
    pivot = rest["Spine"]+rotations["Spine"] @ (rest["Chest"]-rest["Spine"])
    shoulder = pivot+chest @ (rest["Shoulder"+side]-rest["Chest"])
    parent = chest @ rotations["Shoulder"+side]
    origin = shoulder+parent @ (a-rest["Shoulder"+side])
    wrist = rest["Hips"]+V((sign*.168, -(.14, .164, .191)[i], .025))
    line = wrist-origin
    axis = line.normalized()
    pole = V((sign, .64, -.4))
    pole = (pole-pole.project(axis)).normalized()
    u, v = b-a, c-b
    d = (u.length_squared+line.length_squared-v.length_squared)/(2*line.length)
    bent = axis*d+pole*sqrt(u.length_squared-d*d)
    first, second = u.rotation_difference(bent), v.rotation_difference(line-bent)
    rotations[keys[0]] = parent.inverted() @ first
    rotations[keys[1]] = first.inverted() @ second
    rotations[keys[2]] = second.inverted() @ kit.rotation(-12, sign*6, 0)


def ride_pose(i):
    """Use the MountSit torso and a laterally splayed two-link solution
    for the suspension leathers. Keep both feet level at the tread."""
    rest = kit.rest_points("Tall")
    angles = {k: kit.rotation(*r) for k, r in kit.SADDLE.items() if k != "offset"}
    for sign in SIDES:
        side = mirror(sign)
        hands(i, angles, sign, rest)
        keys = [b+side for b in ("Thigh", "Shin", "Foot")]
        hip, knee, foot = [rest[k] for k in keys]
        target = V((sign*ANKLES[i]/1000, -.057, -.566))+rest["Hips"]
        upper, lower = knee-hip, foot-knee
        line = target-hip
        axis = line.normalized()
        pole = V((sign*.98, -1, 0))
        pole = (pole-pole.project(axis)).normalized()
        along = (upper.length_squared+line.length_squared-lower.length_squared)/(2*line.length)
        bent = axis*along+pole*sqrt(upper.length_squared-along**2)
        a, b = upper.rotation_difference(bent), lower.rotation_difference(line-bent)
        angles.update(dict(zip(keys, [a, a.inverted() @ b, b.inverted()])))
    return angles


def sit(rider, seat, i):
    rig, obj = rider
    rotations = ride_pose(i)
    for bone in rig.pose.bones:
        basis = bone.bone.matrix_local.to_quaternion()
        bone.rotation_quaternion = basis.inverted() @ rotations.get(bone.name, Quaternion()) @ basis
    rig.location = seat.matrix_world.translation-kit.rest_points("Tall")["Hips"]
    bpy.context.view_layer.update()
    assert (rig.matrix_world @ rig.pose.bones["Hips"].head-seat.matrix_world.translation).length < .001
    return obj


def triangles(obj):
    return [p.vertices[:] for p in obj.data.polygons]


def playback(cast, rider):
    raw = Hero(PACK)
    for i, (rig, obj, seat) in enumerate(cast):
        model = sit(rider, seat, i)
        relative = geometry(model)-np.array(seat.matrix_world.translation)
        body = BVHTree.FromPolygons(relative, triangles(model), all_triangles=True)
        faces = triangles(obj)
        bind = np.array([0, 0, HEIGHTS[i]+248], float)*.001
        for clip in raw.doc["animations"][4*i:4*i+4]:
            times = raw.read(clip["samplers"][0]["input"]).ravel()
            shifts = raw.read(clip["samplers"][0]["output"])[:, [0, 2, 1]]*[1, -1, 1]
            failures = []
            floors = []
            pose(rig, clip["name"], 0)
            for j, t in enumerate(times):
                bpy.context.scene.frame_set(round(float(t)*kit.FPS))
                actual = np.array(seat.matrix_world.translation)
                assert np.linalg.norm(actual-bind-shifts[j]) < .00001, (actual, bind, j, shifts[j])
                vertices = geometry(obj)
                assert np.isfinite(vertices).all()
                floors.append(vertices[:, 2].min())
                tree = BVHTree.FromPolygons(vertices-actual, faces, all_triangles=True)
                hits = tree.overlap(body)
                if hits:
                    centers = relative[np.array(triangles(model))[[y for _, y in hits]]].mean(1)
                    failures.append([j, len(hits), np.round(1000*centers.mean(0))])
                if j == 0:
                    first = vertices
            assert np.allclose(first, vertices, atol=.00001)
            assert not failures, (clip["name"], failures[:3])
            assert min(floors) >= -.0001, (clip["name"], min(floors))
            print(clip["name"], len(times), "samples, 0 rider collisions, minimum ground clearance",
                  round(1000*min(floors), 2)+0.0, "mm", flush=True)


def piping(m):
    """Raised gilt stitching on the seat, a keeper and paired drop pendants."""
    z = m.base
    for s in SIDES:
        with m.at(side=s):
            m.sweep([(101, -196, z+13), (143, -111, z+17), (156, 31, z+20),
                     (164, 125, z+31), (168, 189, z+56), (131, 215, z+78)],
                    8, GOLD, 5)
            m.sweep([(203, 209, z-27), (264, 222, z-91), (296, 220, z-186),
                     (304, 148, z-251), (305, 83, z-290)], 8, BRONZE, 5)
            m.stud((304, 83, z-291), (24, 25, 28), GOLD)
            m.stud((305, 83, z-341), (24, 29, 48), m.jewel)
            for j in range(3):
                m.stud((271+12*j, 184+j*5, z-95-j*37), (11, 12, 17), EDGE)


def sickles(m):
    for s in SIDES:
        with m.at("Fan", s):
            for j in range(2):
                m.plume([(113+109*j, 948, 1255-110*j), (196+113*j, 1169, 1379-126*j),
                         (221+118*j, 1361, 1358-124*j), (230+113*j, 1463, 1214-114*j),
                         (228+92*j, 1472, 1126-127*j)], [10, 52, 73, 47, 2],
                        (LEMON, GOLDEN, SUN, GOLDEN) if j == 0 else (HOT, SUN, RED, LEMON),
                        (1, 0, -.87), ridge=.64)
        with m.at("Neck", s):
            for j in range(3):
                m.plume([(95, -605, 1382-j*89), (160+j*19, -541, 1329-j*88),
                         (166+j*27, -437, 1259-j*97)], [34, 49, 3],
                        (LINEN, BUTTER, SAFFRON, LINEN), Z, ridge=.59)
            m.sweep([(0, -690, 1061), (147, -637, 1075), (227, -500, 1085),
                     (212, -408, 1131)], [15, 17, 15, 10], [GOLD, BRONZE, SADDLE], 6)
        with m.at("Head", s):
            m.plume([(138, -710, 1756), (199, -571, 1844), (239, -436, 1862),
                     (258, -340, 1817)], [21, 64, 42, 3], (GOLDEN, SUN, RED, LEMON), Z)
            for j in range(3):
                m.stud((186, -782+j*31, 1606+j*13), 11-j, PLUM)


def streamers(m):
    for s in SIDES:
        with m.at("Head", s):
            m.sweep([(126, -1048, 999), (246, -1042, 965), (338, -1001, 907),
                     (371, -907, 861), (364, -818, 888)], [12, 10, 7, 5, 3],
                    [TEAL, MINT, CYAN, SURF], 5)
            m.oval((363, -815, 890), (18, 19, 24), GLOW, 5)
        with m.at("Fan"):
            m.plume([(261, 1400, 644), (211+69*s, 1510, 764), (164+175*s, 1594, 883),
                     (103+266*s, 1605, 1055), (76+318*s, 1575, 1143)],
                    [20, 92, 107, 54, 2], (SURF, CYAN, AZURE, SURF), X, ridge=.68)
    for j in range(5):
        x, y, z = [(0, 306, 742), (6, 461, 708), (13, 614, 653),
                   (59, 766, 607), (125, 912, 558)][j]
        with m.at("Tail" if j > 1 else "Body"):
            m.sweep([(x, y-44, z+13), (x+18, y-2, z+188), (x+48, y+150, z+271),
                     (x+91, y+284, z+278)], [16, 14, 11, 4], [TEAL, CYAN, SURF], 6)


def armor(m):
    for s in SIDES:
        with m.at("Neck", s):
            for j in range(3):
                m.plume([(56, -933+12*j, 1207-j*97), (154, -841+17*j, 1164-j*94),
                         (229, -709+19*j, 1186-j*98), (268, -518+9*j, 1293-j*130)],
                        [27, 66, 74, 3], (BRONZE, GOLD, PATINA, EDGE), Z, ridge=.57)
        with m.at("Head", s):
            m.sweep([(63, -1188, 1459), (111, -1118, 1507), (171, -1036, 1532)],
                    [15, 12, 8], GOLD, 6)
            m.sweep([(109, -1275, 1363), (150, -1208, 1350), (174, -1100, 1365)],
                    [9, 14, 5], PATINA, 5)
        with m.at("HockFore"+mirror(s), s):
            m.plume([(256, -617, 126), (261, -632, 210), (266, -594, 313)],
                    [38, 77, 12], (BRONZE, GOLD, PATINA, EDGE), X, ridge=.57)
        with m.at("Fan"):
            m.plume([(-61, 1801, 698), (-154+79*s, 1871, 813), (-234+130*s, 1910, 1037),
                     (-322+171*s, 1914, 1223)], [22, 65, 77, 2], (GOLD, BRONZE, PATINA, EDGE), X)


def read_mask(raw):
    image = raw.doc["images"][2]
    buf = raw.view(image["bufferView"])
    assert image["name"] == "DyeMask" and raw.doc["textures"][2]["source"] == 2
    assert struct.unpack_from(">IIBB", buf, 16) == (256, 256, 8, 6)
    packed = np.frombuffer(zlib.decompress(buf[41:-16]), "u1").reshape(256, -1)
    assert (packed[:, 0] == 1).all()
    mask = np.cumsum(packed[:, 1:].reshape(256, 256, 4), axis=1, dtype="u1")
    assert (mask.sum(axis=2) <= 255).all()
    return mask


def inspect_mesh(raw, i, mask, count):
    zones = np.zeros(4, int)
    size = 0
    for part in raw.doc["meshes"][i]["primitives"]:
        material = raw.doc["materials"][part["material"]]
        assert material["extras"]["dyeMaskTexture"] == 2
        attrs = {k: raw.read(idx) for k, idx in part["attributes"].items()}
        assert len(set(map(len, attrs.values()))) == 1
        ids = raw.read(part["indices"]).reshape(-1, 3)
        assert ids.max() < len(attrs["POSITION"])
        size += len(ids)
        weights, skin = attrs["WEIGHTS_0"], attrs["JOINTS_0"]
        assert skin.max() < count and (weights.sum(1) == 255).all()
        assert raw.doc["accessors"][part["attributes"]["WEIGHTS_0"]]["normalized"]
        normals, tangents = attrs["NORMAL"], attrs["TANGENT"][:, :3]
        assert np.allclose(np.linalg.norm(normals, axis=1), 1, atol=1e-5)
        assert np.allclose(np.linalg.norm(tangents, axis=1), 1, atol=1e-5)
        assert np.abs(np.sum(normals*tangents, axis=1)).max() < 1e-5
        u, v = (attrs["TEXCOORD_0"]*256).astype(int).T
        dye = mask[v, u][ids]
        assert np.all(dye == dye[:, :1])
        zones += np.count_nonzero(dye[:, 0], axis=0)
    assert (zones > 0).all()
    return size


def inspect_animation(raw, i, entry, joints):
    clips = raw.doc["animations"][i*4:i*4+4]
    assert list(entry["animations"]) == ["Idle", "Trot", FAST[i], "Emote"]
    assert [a["name"] for a in clips] == list(entry["animations"].values())
    for clip in clips:
        tracks = set()
        for channel in clip["channels"]:
            key = channel["target"]
            assert key["node"] in joints
            tracks.add((key["node"], key["path"]))
            sampler = clip["samplers"][channel["sampler"]]
            times, data = [raw.read(sampler[k]) for k in ("input", "output")]
            assert len(times) == len(data) and np.allclose(times[:, 0]*kit.FPS, np.arange(len(times)))
            assert np.allclose(data[0], data[-1])
            if key["path"] == "rotation":
                assert np.allclose(np.linalg.norm(data, axis=1), 1, atol=1e-5)
                assert np.min(np.sum(data[1:]*data[:-1], axis=1)) > 0
            if key["path"] == "scale":
                assert data.min() > 0
                if clip["extras"]["clip_id"] == "Emote":
                    assert data.max() > 20
        assert len(tracks) == len(clip["channels"]) == len(joints)


def check_seat(node, i, entry, world):
    assert np.allclose(world[:3, 3], entry["rider_offset_m"])
    assert np.allclose(world[:3, :3], np.eye(3))
    assert node["extras"]["rider_joint"] == "Hips"
    fitted = node["extras"]["rider_local_xyzw"]
    pose = ride_pose(i)
    assert fitted.keys() == pose.keys()
    for key, q in pose.items():
        assert np.allclose(fitted[key], [q.x, q.z, -q.y, q.w], atol=1e-6)


def inspect_pack():
    raw = Hero(PACK)
    d = raw.doc
    meta = json.loads(META.read_text())
    assert meta["pack"] == PACK.name and meta["rig_revision"] == kit.REVISION
    roots = d["scenes"][d["scene"]]["nodes"]
    assert len(roots) == len(d["skins"]) == len(d["meshes"]) == len(meta["mounts"]) == 3
    assert len({c["name"] for c in d["animations"]}) == len(d["animations"]) == 12
    mask = read_mask(raw)
    world = {}
    for i, node in enumerate(raw.nodes):
        matrix = np.array(check_coplanar.node_matrix(node)).reshape(4, 4).T
        world[i] = world.get(raw.parents.get(i), np.eye(4)) @ matrix
    tris = check_coplanar.parse_glb_triangles(PACK)
    assert len({(n, tuple(sorted(face))) for n, *face in tris}) == len(tris)
    total = 0
    for i, entry in enumerate(meta["mounts"]):
        assert entry["id"] == i and entry["key"] == KEYS[i]
        assert entry["speed_bonus_permille"] == (400, 450, 550)[i]
        assert set(entry["stat_bonus"]) == {"vitality", "speed", "mastery"}
        assert entry["node_name"] == raw.nodes[roots[i]]["name"] == "Mount_"+NAMES[i]
        skin = d["skins"][i]
        ids = skin["joints"]
        assert raw.parents[ids[0]] == roots[i] and skin["skeleton"] == ids[0]
        inverse = raw.read(skin["inverseBindMatrices"]).reshape(-1, 4, 4).transpose(0, 2, 1)
        assert np.allclose(np.array([world[j] for j in ids]) @ inverse, np.eye(4), atol=1e-6)
        socket, = [j for j, node in enumerate(raw.nodes) if node["name"] == entry["saddle_socket"]]
        assert entry["saddle_socket"] == "Socket_Rider_"+NAMES[i] and raw.parents[socket] == ids[0]
        check_seat(raw.nodes[socket], i, entry, world[socket])
        mount, = [raw.nodes[j] for j in raw.nodes[roots[i]]["children"] if "mesh" in raw.nodes[j]]
        assert mount["mesh"] == mount["skin"] == i
        faces = np.array([face for name, *face in tris if name == mount["name"]])
        a, b, c = faces.transpose(1, 0, 2)
        assert np.linalg.norm(np.cross(b-a, c-a), axis=1).min() > 1e-9
        pts = faces.reshape(-1, 3)
        assert np.allclose(pts.min(0), entry["bounds_m"]["min"])
        assert np.allclose(pts.max(0), entry["bounds_m"]["max"])
        if i == 2:
            assert abs(np.ptp(pts[:, 0])-3.8) < .02
        count = inspect_mesh(raw, i, mask, len(ids))
        assert len(faces) == entry["triangle_count"] == count
        total += count
        inspect_animation(raw, i, entry, ids)
        print(NAMES[i], count, "triangles, 4 clips, 4 dyes,", entry["saddle_socket"], entry["rider_offset_m"])
    assert total == len(tris) <= 22000 and PACK.stat().st_size <= 3.5*1024**2
    findings = check_coplanar.scan_triangles(tris)
    assert not findings, {k: v[:3] for k, v in findings.items()}
    print(PACK.name, PACK.stat().st_size, "bytes,", total, "triangles, 0 coplanar overlaps", flush=True)


def hygiene(mesh_only):
    paths = [Path(__file__), PACK, META]
    if not mesh_only:
        assert struct.unpack_from(">IIBB", PLATE.read_bytes(), 16) == (WIDTH, HEIGHT, 8, 6)
        paths.append(PLATE)
    for path in paths:
        data = path.read_bytes()
        assert all(chr(c).encode() not in data for c in (8211, 8212)), path
    tree = ast.parse(paths[0].read_text())
    lengths = [x.end_lineno-x.lineno+1 for x in ast.walk(tree) if isinstance(x, ast.FunctionDef)]
    assert max(lengths) <= 85
    print(len(paths), "files, 0 forbidden dashes. Longest function", max(lengths), "lines.")


def main():
    args = sys.argv[sys.argv.index("--")+1:] if "--" in sys.argv else []
    if "--verify" not in args and "--render" not in args:
        export()
    inspect_pack()
    cast, rider = load(), hero()
    playback(cast, rider)
    if "--mesh" not in args and "--verify" not in args:
        showcase(cast, "--draft" in args, rider)
    hygiene("--mesh" in args)


if __name__ == "__main__":
    main()

