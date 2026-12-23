"""Dawnbreak Isle | Botanical nursery, in metres, Z up.

Run with Blender 5.3.1 in background mode. The shipped kit holds the fixed
instance table shared with build_dawnbreak_v2.py. Metadata gives the counts
only. Rebuilding this file preserves both original scenes verbatim.
Use -- --mesh --reuse-atlas for the island or -- --nature for the rigid garden kit.
Both accept --out path.glb for a staged build. --draft renders the studio.
"""
from collections import Counter, defaultdict
from hashlib import sha256
from itertools import pairwise
import json
from math import cos, sin, tau, pi, sqrt, hypot
from pathlib import Path
import random
import struct
import sys
from tempfile import TemporaryDirectory
import zlib

import blf
import bpy
import imbuf
from mathutils import Vector
import numpy as np
import OpenImageIO as oiio

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))
from mainland import limestone

OUT = Path(__file__).resolve().parents[2] / "assets/runtime"
KIT = OUT / "dawnbreak_v2_foliage.glb"
META = OUT / "dawnbreak_v2_meta.json"
LEAVES = OUT / "textures/foliage_atlas.png"
BARK = OUT / "textures/bark_atlas.png"
SHEET = OUT / "textures/botanical_realism_showcase.png"
LAYOUT = "8e4202fa6a4af8f4a00273805d86cb99d234e2c307f16ff4300baf34d1e5e4fe"
NAMES = ("Tree_CoralBlossom", "Tree_DawnOak", "Tree_MediterraneanCypress",
         "Cluster_WheatStalks", "Cluster_MeadowGrass", "Cluster_Wildflowers",
         "Cluster_BrookReeds", "Cluster_ForestFerns", "Rock_MossyBoulder", "Prop_LanternPost")
rng = random.Random(5901)
rand = rng.uniform
pick = rng.choice


def chunk(tag, data):
    return struct.pack(">I", len(data)) + tag + data + struct.pack(">I", zlib.crc32(tag + data))


def png(path, pixels):
    h, w, channels = pixels.shape
    header = struct.pack(">2I5B", w, h, 8, 6 if channels == 4 else 2, 0, 0, 0)
    # Choose filters per scanline. Unfiltered rows also work well for flat pigments.
    raw = bytearray()
    last = np.zeros_like(pixels[0])
    for row in pixels:
        diffs = np.stack([row, row - np.roll(row, 1, axis=0), row - last])
        diffs[1, 0] = row[0]
        scores = np.abs(diffs.view("i1").astype("i2")).sum(axis=(1, 2))
        method = int(scores.argmin())
        raw.append(method)
        raw.extend(diffs[method].tobytes())
        last = row
    path.write_bytes(b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", header) + chunk(b"sRGB", b"\0")
                     + chunk(b"IDAT", zlib.compress(raw, 9)) + chunk(b"IEND", b""))
    print(path.name, w, h, channels, path.stat().st_size, "bytes", flush=True)


def mix(a, b, t):
    return np.asarray(a) + np.asarray(t)[..., None] * (np.asarray(b) - np.asarray(a))


def point(a, b, t):
    return tuple(i + (j-i)*t for i, j in zip(a, b))


def bleed(rgb, mask):
    # Propagate straight pigment outwards in each cell before the atlas is joined.
    # Diagonals are included, and the original antialias coverage stays untouched.
    for step in [1]*10 + [2, 4, 8, 16, 32, 64, 128, 256]:
        if mask.all():
            break
        for axis in (0, 1):
            for d in (-step, step):
                if step >= mask.shape[axis]:
                    continue
                dst = slice(max(0, d), min(mask.shape[axis], mask.shape[axis]+d))
                src = slice(max(0, -d), min(mask.shape[axis], mask.shape[axis]-d))
                to = (dst, slice(None)) if axis == 0 else (slice(None), dst)
                at = (src, slice(None)) if axis == 0 else (slice(None), src)
                fill = mask[at] & ~mask[to]
                rgb[to][fill] = rgb[at][fill]
                mask[to] |= fill
    assert mask.all()


class Sprig:
    """A two-sample-per-axis botanical illustration. Local y grows from the stem base."""
    def __init__(self):
        self.sheet = np.zeros((1024, 512, 4), "f")

    def frame(self, a, b, radius):
        x, y = a
        u, v = b
        left = max(16, int(2*(min(x, u)-radius)))
        right = min(496, int(2*(max(x, u)+radius)+1))
        low = max(16, int(2*(min(y, v)-radius)))
        high = min(1008, int(2*(max(y, v)+radius)+1))
        dy, dx = np.ogrid[low:high, left:right]
        dx, dy = dx*.5+.25-x, dy*.5+.25-y
        length = hypot(u-x, v-y)
        along = ((u-x)*dx + (v-y)*dy) / length**2
        across = ((u-x)*dy - (v-y)*dx) / length
        return self.sheet[low:high, left:right], along, across

    @staticmethod
    def dab(target, mask, rgb):
        target[mask, :3] = np.broadcast_to(rgb, target.shape[:2]+(3,))[mask]
        target[mask, 3] = 1

    def stalk(self, a, b, w, col, tip=None, bend=0., end=.32):
        dst, t, s = self.frame(a, b, w+abs(bend)+1)
        f = t.clip(0, 1)
        side = (s - bend*4*f*(1-f)) / (w*(1-f*(1-end)))
        light = .81 + .19*np.cos(side*2.7+.6) + .13*np.exp(-((side+.53)*8)**2)
        rgb = mix(col, tip if tip is not None else col, f) * light[..., None]
        self.dab(dst, (t >= -.009) & (t <= 1.01) & (abs(side) < 1), rgb)

    def blade(self, a, b, w, base, tip, kind="", bend=0.):
        dst, t, s = self.frame(a, b, w*1.35+abs(bend)+1)
        f = t.clip(0, 1)
        s = (s - bend*np.sin(pi*f)) / w
        edge = np.sin(pi*f)**.72
        if kind == "oak":
            phase = f*5.25 - .4*abs(s) + .09*np.sign(s)
            edge = np.sin(pi*f**1.25)**.41 * (.84+.175*np.sin(tau*phase))
            edge += .033*np.sin(172*f + 3*s)
        elif kind == "ivy":
            edge = np.sin(pi*f**.61)**.69*(.77+.23*np.cos(4*pi*f-2.7*abs(s)))
        elif kind == "fern":
            edge = np.sin(pi*f**.71)**.55*(.91+.09*np.cos(65*f-4*abs(s)))
        elif kind == "bud":
            edge = np.sin(pi*f**1.3)**.48
        elif kind == "grass":
            edge = (1-f)**.62*(.76+.23*np.sin(5*f))
        else:
            edge *= 1 + .044*np.cos(76*f)
        light = .94+.12*np.tanh(s*12)-.13*abs(s)+.05*np.cos(s*5+f*10)
        if kind in ("oak", "ivy", "fern", ""):
            rib = (f-abs(s)*(.34 if kind == "ivy" else .092)-.016*np.sign(s))
            light += .24*np.exp(-(np.sin(rib*pi*(6 if kind == "oak" else 9))*7)**2)
        light += .35*np.exp(-(s*w/1.05)**2) + .21*np.exp(-((edge-abs(s))*w/1.1)**2)
        dye = mix(base, tip, .16 + .84*f) * light[..., None]
        self.dab(dst, (t > 0) & (t < 1) & (abs(s) < edge), dye)

    def flower(self, p, r, style=0):
        # Petal folds, notched tips, filaments, anthers and a stippled pollen disc.
        n, inner, outer = [
            (5, (194, 31, 69), (255, 190, 179)), (13, (215, 164, 83), (255, 255, 247)),
            (5, (219, 89, 15), (255, 232, 65)), (7, (64, 40, 153), (181, 178, 255)),
            (12, (231, 153, 89), (255, 255, 227))
        ][style]
        dst, x, y = self.frame(p, (p[0]+r, p[1]), r*1.3)
        y = y/(r*rand(.79, 1.02))
        angle = np.arctan2(y, x)+rand(-pi, pi)
        d = np.hypot(x, y)
        lobe = (angle*n/pi+1) % 2 - 1
        limit = (1-.43*abs(lobe)**3+.05*np.sin(angle*3))
        if style == 0:
            limit -= .11*np.exp(-(lobe*8)**2)
        elif style == 4:
            limit = 1.05-.44*abs(lobe)**1.4
        pigment = mix(inner, outer, (d*1.15+.09*np.cos(angle*5)).clip(0, 1))
        fold = 1+.08*np.sin(lobe*4)+.04*np.sin(lobe*12)+.09*y+.12*(limit-d < .06)
        color = pigment*fold[..., None]*rand(.88, 1.14)
        pollen = .19 if not style else .29
        disc = d < pollen*(1+.14*np.sin(angle*12))
        color[disc] = mix((177, 69, 13), (255, 213, 73), (.6+2*y+.2*np.cos(53*x))[disc])
        threads = np.sin(angle*6+.45*d)**2
        color[(d < .42) & (threads < .055) & ~disc] = (255, 204, 124)
        color[((d-.38)**2+threads*.025 < .0029)] = (255, 245, 160)
        self.dab(dst, d < limit, color)

    def finish(self):
        image = self.sheet.reshape(512, 2, 256, 2, 4).mean((1, 3))[::-1]
        alpha = image[:, :, 3:]
        rgb = image[:, :, :3]/np.maximum(.25, alpha)
        bleed(rgb, alpha[:, :, 0] > 0)
        rgb = (np.round(rgb/5)*5).clip(5, 255)
        return np.concatenate([rgb, np.round(alpha*255)], axis=2).astype("u1")


WOOD, LIME, MOSS, PINE = (85, 48, 34), (183, 205, 58), (93, 141, 42), (16, 77, 52)


def blossom(s):
    flowers = []
    knots = [(128, 9), (111, 121), (131, 215), (112, 293), (145, 389), (128, 475)]
    for i, (a, b) in enumerate(zip(knots, knots[1:])):
        s.stalk(a, b, 5-i*.84, WOOD, (146, 81, 57), end=.79)
        for side in (-1, 1):
            p = point(a, b, rand(.15, .55))
            x = 56 if side == -1 else 203
            q = (x+rand(-14, 14), p[1]+rand(56, 90))
            if i == 4:
                q = (x+rand(-7, 7), 461)
            s.stalk(p, q, 2.45, WOOD, (167, 95, 55))
            for j in range(5):
                c = point(p, q, .12+.21*j)
                d = (c[0]+side*(-1)**j*rand(14, 33), min(491, c[1]+rand(26, 56)))
                s.blade(c, d, rand(7, 13), (11, 72, 48), pick([LIME, (77, 191, 83)]), bend=5)
                e = (c[0]+rand(-21, 21), min(c[1]+rand(11, 37), 479))
                s.stalk(c, e, 1.37, WOOD, (171, 37, 56))
                if j == 1 or rand(0, 1) < .16:
                    s.blade(e, (e[0]+side*8, e[1]+16), 6, (166, 25, 45), (255, 129, 128), "bud")
                else:
                    flowers.append(((max(34, min(222, e[0])), e[1]), rand(15, 24)))
    for p, r in flowers + [((129, 474), 25)]:
        s.flower(p, r)


def oak(s):
    knots = [(129, 8), (108, 108), (136, 206), (116, 289), (146, 372), (123, 435)]
    for i, (a, b) in enumerate(zip(knots, knots[1:])):
        s.stalk(a, b, 5-.82*i, WOOD, (155, 135, 49), end=.82)
        for sign in (-1, 1):
            p = point(a, b, rand(.17, .51))
            q = (p[0]+sign*rand(32, 46), p[1]+rand(36, 54))
            s.stalk(p, q, 2.4, WOOD, MOSS)
            for k, shift in enumerate([(-9, 14), (3, 92), (13, 57)]):
                start = point(p, q, [.49, .85, 1.][k])
                x = (41 if sign < 0 else 215) - sign*shift[0]
                end = (x if k != 1 else q[0]+sign*9, min(q[1]+shift[1], 495))
                tip = pick([(118, 172, 44), (70, 151, 55), (173, 192, 52), (188, 180, 51)])
                s.blade(start, end, rand(17, 26), PINE, tip, "oak", rand(-7, 7))
    s.blade(knots[-2], (115, 502), 32, (27, 105, 41), (214, 203, 70), "oak", -6)


def needles(s):
    s.stalk((127, 9), (115, 453), 4, WOOD, MOSS)
    for i in range(21):
        a = point((127, 9), (115, 453), .048+.042*i)
        sign = (-1)**i
        length = (1-(i/21)**2.1)*rand(.68, 1.08)
        b = (a[0]+sign*99*length, min(453, a[1]+rand(79, 135)*length**.77))
        s.stalk(a, b, 2.5, PINE, MOSS)
        for j in range(9):
            c = point(a, b, .112*j)
            tip = (c[0]+sign*(-1)**j*rand(5, 24)*length**.36, c[1]+rand(21, 59)*(1-.66*(i/20)**3))
            s.stalk(c, tip, 1.75, PINE, MOSS)
            for k in range(10):
                p = point(c, tip, k*.093)
                q = (p[0]+(-1)**k*rand(5, 14), min(503, p[1]+rand(11, 25)))
                color = mix((39, 114, 75), (199, 205, 70), rand(0, .61)+k*.032)
                s.blade(p, q, rand(1.7, 3.3), (10, 61, 43), color, bend=1.5)


def field(s):
    for i in range(21):
        a = (rand(56, 98), 9)
        b = (rand(16, 138), rand(102, 303))
        s.blade(a, b, rand(3, 8), PINE, pick([MOSS, LIME, (246, 213, 89)]), "grass",
                (1 if b[0] < 74 else -1)*rand(4, 28))
    blooms = [(30, 356, 22, 2), (89, 427, 29, 1), (156, 472, 24, 3), (198, 380, 26, 2),
              (215, 258, 22, 1), (167, 316, 17, 3), (56, 387, 14, 3), (138, 367, 20, 1)]
    for x, y, r, kind in blooms:
        a, b = (rand(168, 201), 9), (x, y)
        m = (rand(166, 204), min(305, y-36))
        s.stalk(a, m, 2.45, (49, 93, 41), MOSS, end=.73)
        s.stalk(m, b, 1.88, MOSS, LIME, end=.68)
        for j in range(4):
            p = point(a, m, .17+j*.21)
            s.blade(p, (max(150, p[0]+(-1)**j*rand(13, 40)), p[1]+rand(21, 52)),
                    rand(4, 9), PINE, (156, 193, 42), bend=5)
    for x, y, r, kind in blooms:
        s.flower((x, y), r, kind)


def fern(s):
    def axis(t):
        return 125+9*sin(6*t), 9+480*t

    for j in range(20):
        s.stalk(axis(j/20), axis((j+1)/20), 4.3-j*.17, MOSS, LIME, end=.87)
    for j in range(18):
        for sign in (-1, 1):
            t = .089+j*.049+sign*.004
            p = axis(t)
            length = (.44+.6*sin(pi*t**.65))*(1-t**4)
            q = (p[0]+sign*104*length, p[1]+rand(21, 56)*length)
            base = mix((11, 71, 41), (55, 133, 34), t)
            tip = mix((46, 147, 63), (193, 216, 67), t*.69+rand(0, .41))
            s.blade(p, q, 14*length, base, tip, "fern", sign*7)
    s.blade(axis(.9), (128, 502), 12, MOSS, LIME, "fern", -3)


def grain(s):
    gold, sun, straw = (196, 114, 28), (255, 234, 133), (127, 66, 23)
    for i in range(13):
        s.blade((rand(80, 175), 9), (rand(16, 233), rand(95, 303)), rand(4, 10),
                (148, 88, 31), (248, 198, 59), "grass", rand(-24, 24))
    for x, y, dx in [(68, 274, -24), (150, 305, 8), (192, 248, 26), (104, 344, -2)]:
        a, b = (x, y), (x+dx, y+98)
        s.stalk((116+rand(-43, 52), 9), a, 3.8, gold, sun, end=.6)
        s.stalk(a, b, 3.4, straw, gold)
        for j in range(18):
            p = point(a, b, j/18)
            sign = (-1)**j
            q = (p[0]+sign*(14-.32*j)+dx*.12, p[1]+rand(14, 22))
            s.stalk(q, (q[0]+sign*rand(6, 14)+dx*.3, q[1]+rand(21, 47)), .88, gold, sun)
            s.blade(p, q, 5.2, straw, sun, "bud", -sign*2.7)


def pad(s, center, bloom):
    dst, x, y = s.frame(center, (center[0]+52, center[1]), 54)
    a = np.arctan2(y/52, x)
    d = np.hypot(x, y/52)
    shade = (.24 + d*.56 + .08*np.cos(a*4) + .17*np.exp(-25*np.sin(9*a+d*.72)**2))
    color = mix((15, 85, 65), (131, 190, 65), shade)
    s.dab(dst, (d < .978+.016*np.sin(a*17)) & (abs(a+1.1) > d*.27), color)
    if bloom:
        s.flower(center, 33, 4)
        s.flower(center, 22, 4)


def marsh(s):
    for i in range(22):
        a = (rand(69, 185), 9)
        b = (rand(13, 238), rand(136, 337))
        s.blade(a, b, rand(4, 10), (16, 74, 56), pick([LIME, MOSS, (132, 180, 51)]),
                "grass", (1 if b[0] < 128 else -1)*rand(8, 39))
    for x, y, drift in [(56, 254, -9), (143, 290, 5), (196, 210, 14)]:
        p = (x, y)
        s.stalk((128, 9), p, 3, (49, 94, 29), (167, 162, 46), end=.73)
        s.stalk(p, (x+drift*1.41, y+89), 1.8, WOOD, (218, 154, 68))
        dst, t, d = s.frame(p, (x+drift, y+66), 9)
        light = .12+.7*np.exp(-((d+3)/4)**2)+.1*np.sin(d*3+t*318)*np.sin(d*5)
        s.dab(dst, ((t-.5)*2)**8+(d/8.4)**4 < 1, mix((59, 27, 21), (158, 85, 42), light))
    pad(s, (67, 449), True)
    pad(s, (189, 449), False)


def tendril(s):
    for i in range(5):
        phase = i*1.93
        height = [283, 361, 459, 319, 213][i]

        def knot(t):
            return 128+(i-2)*39*min(1, t*4)+13*sin(t*9+phase), 502-height*t

        for j in range(18):
            p, q = knot(j/18), knot((j+1)/18)
            s.stalk(p, q, 2-j*.067, (111, 92, 40), MOSS, end=.85)
            sign = (-1)**j
            end = (p[0]+sign*rand(9, 29), p[1]-rand(18, 45))
            if j % 3 == 1:
                s.blade(p, end, rand(10, 21), (18, 69, 48), pick([LIME, MOSS, (65, 155, 77)]), "ivy")
            else:
                s.stalk(p, end, 1.3, PINE, MOSS)
                for k in range(5):
                    a = point(p, end, k*.2)
                    s.blade(a, (a[0]+(-1)**k*8, a[1]-14), 3.6, PINE, MOSS)


def foliage():
    rng.seed(5901)
    sheet = np.empty((1024, 1024, 4), "u1")
    for i, brush in enumerate((blossom, oak, needles, field, fern, grain, marsh, tendril)):
        stamp = Sprig()
        brush(stamp)
        x, y = 256*(i%4), 512*(i//4)
        sheet[y:y+512, x:x+256] = stamp.finish()
    png(LEAVES, sheet)
    return sheet


def noise(seed, x, y, cols, rows):
    """Periodic value noise with independent horizontal and vertical wavelengths."""
    table = np.random.default_rng(seed).uniform(-1, 1, (rows, cols))
    u, v = x*cols, y*rows
    i, j = np.floor(u).astype(int), np.floor(v).astype(int)
    a, b = u-i, v-j
    a, b = a*a*(3-2*a), b*b*(3-2*b)

    def stripe(row):
        return table[row % rows, i % cols]*(1-a) + table[row % rows, (i+1) % cols]*a

    return stripe(j)*(1-b)+stripe(j+1)*b


def fissures(u, v, cols, rows, seed):
    """Distance from the seam between two elongated cells, with irregular ends."""
    x, y = u*cols, v*rows
    jitter = np.random.default_rng(seed).uniform(.05, .95, (rows, cols, 2))
    first, second = np.full_like(x, 100.), np.full_like(y, 100.)
    for dx in (-1, 0, 1):
        for dy in (-1, 0, 1):
            a = np.floor(x).astype(int)+dx
            b = np.floor(y).astype(int)+dy
            offset = jitter[b % rows, a % cols]
            d = (a+offset[:, :, 0]-x)**2+(b+offset[:, :, 1]-y)**2
            second = np.minimum(second, np.maximum(first, d))
            first = np.minimum(first, d)
    return np.sqrt(second)-np.sqrt(first)


def bark():
    y, x = np.indices((512, 512), dtype="f")/512
    u = x+.034*noise(8, x, y, 4, 3)+.012*noise(2, x, y, 14, 7)
    u += .005*noise(71, u, y, 37, 22)+.002*noise(85, x, y, 108, 72)
    v = y+.047*noise(23, x, y, 8, 5)+.013*noise(7, u, y, 25, 16)
    fissure = fissures(u, v, 21, 4, 3)
    split = fissures(u, v, 48, 8, 1)
    chips = fissures(u, v, 92, 18, 56)
    dust = noise(21, x, y, 459, 491)
    grain = noise(15, u, v, 182, 38)
    aged = noise(74, u, v, 31, 8)
    relief = .51*(1-np.exp(-6*fissure))+.22*(1-np.exp(-9*split))
    relief += .09*grain+.13*aged-.11*np.exp(-11*chips)+.033*dust
    slope = np.roll(relief, 1, axis=1)-np.roll(relief, -1, axis=1)
    tone = (.055+relief*.71+.55*slope+.07*dust).clip(0, 1)
    lichen = noise(12, x, y, 6, 4)+.48*noise(9, x, y, 21, 13)+.32*noise(2, x, y, 85, 63)
    moss = ((lichen+.33*dust-.41-.37*relief)*2.8).clip(0, 1)
    # A limited set of bark and lichen values keeps the RGB tile economical.
    t = np.round(tone*46)/46
    walnut = mix((43, 23, 18), (204, 165, 121), t)
    silver = mix((46, 34, 26), (198, 188, 167), t)
    wood = mix(walnut, silver, np.round((aged+.98)*2)/4)
    pixels = mix(wood, mix((28, 38, 17), (159, 173, 64), t), np.round(moss*4)/4)
    result = pixels.clip(0, 255).astype("u1")
    png(BARK, result)
    return result





UP = Vector((0, 0, 1))
X = Vector((1, 0, 0))
Y = Vector((0, 1, 0))
TIMBER, CARD, STONE, METAL, GLASS = range(5)
MATERIALS = ("Mat_Bark", "Mat_FoliageCards", "Mat_RiverStone", "Mat_HammeredBrass", "Mat_HoneyGlass")
FULL = (8, 8, 248, 504)
GRASS = (8, 8, 146, 304)
RUSH = (8, 8, 248, 382)
PADS = [(11, 394, 123, 504), (133, 394, 245, 504)]
WHITE = (1., 1., 1.)


def unit(angle, length=1., z=0.):
    return Vector((length*cos(angle), length*sin(angle), z))


def clamp(value):
    return max(0., min(1., value))


def smooth(t):
    t = clamp(t)
    return t*t*(3-2*t)


def tint(rgb, strength):
    return tuple(clamp(c*strength) for c in rgb)


class Batch:
    def __init__(self):
        self.vertices = []
        self.faces = []
        self.cells = Counter()

    def vertex(self, p, n, uv, rgb=WHITE, wind=0.):
        assert n.length > 1e-6
        rgba = tuple(round(255*clamp(c)) for c in (*rgb, wind))
        self.vertices.append((tuple(p), tuple(n.normalized()), tuple(uv), rgba))
        return len(self.vertices)-1

    def quad(self, a, b, c, d):
        self.faces.extend([(a, b, c), (c, d, a)])


def tangent(points, i):
    return (points[min(i+1, len(points)-1)]-points[max(i-1, 0)]).normalized()


def tube(batch, points, radii, sides, dye=WHITE, flutes=.055, static=False):
    """Parallel transport the frame so bark follows curved stems without rolling."""
    axis = tangent(points, 0)
    right = (X if abs(axis.x) < .8 else Y).cross(axis).normalized()
    v = rand(0, 1)
    for i, (p, r) in enumerate(zip(points, radii)):
        axis = tangent(points, i)
        right = (right-axis*right.dot(axis)).normalized()
        front = axis.cross(right)
        low, high = max(i-1, 0), min(i+1, len(points)-1)
        slope = (radii[low]-radii[high])/(points[high]-points[low]).length
        if i:
            v -= (p-points[i-1]).length/(max(.055, r+radii[i-1])*pi)
        weight = 0 if static else .15*smooth((p.z-.68)/6.7)
        for j in range(sides+1):
            angle = tau*j/sides
            d = cos(angle)*right+sin(angle)*front
            ridge = flutes*(sin(angle*5+i*.32)+.44*sin(angle*3-i*.55))
            root = 0 if static else 1-smooth(p.z/1.26)
            color = tint(dye, (.93+ridge)*(.79+.21*smooth(p.z/3)))
            color = point(color, (.18, .23, .13), root*(.38+.17*sin(3*angle)))
            color = tint(color, 1 - .41*root)
            k = batch.vertex(p+d*r*(1+ridge), d+axis*slope, (j/sides, v), color, weight)
            if i and j:
                batch.quad(k-sides-2, k-sides-1, k, k-1)


def card(batch, cell, path, width, span, dye=WHITE, rect=FULL, flip=False, fixed=False, sway=1.0, twist=0.14):
    """Build a curved ribbon for ground cover and hanging vines."""
    x0, y0, x1, y1 = rect
    x0, x1 = (x1, x0) if flip else (x0, x1)
    if cell == 7:
        y0, y1 = y1, y0
    batch.cells[cell] += 1
    for i, p in enumerate(path):
        t = i / (len(path) - 1)
        axis = tangent(path, i)
        side = (span + axis.cross(span) * t * twist).normalized()
        for sign in (-1, 1):
            q = p + side * (sign * 0.5 * width)
            normal = side.cross(axis).normalized()
            if normal.z < 0:
                normal = -normal
            normal += UP * 0.63 + side * (sign * 0.27)
            ao = 0.51 + 0.49 * smooth(t)
            wind = 0 if fixed else smooth(t) * sway
            uv = (
                (256 * (cell % 4) + (x1 if sign == 1 else x0)) / 1024,
                (512 * (cell // 4 + 1) - y0 - (y1 - y0) * t) / 1024,
            )
            k = batch.vertex(q, normal, uv, tint(dye, ao), wind)
        if i:
            batch.quad(k - 3, k - 2, k, k - 1)


def garland(batch, p, angle, height, fixed=False):
    out = unit(angle)
    path = [p+out*(height*.19*sin(t*2.39))-UP*t*height for t in (0, .28, .63, 1)]
    card(batch, 7, path, height*.58, unit(angle-pi/2), fixed=fixed, sway=.4)


def trunk(tree, k, slender):
    if slender:
        points = [(0, 0, -.24), (0, 0, .32), (.05, .01, 1.1), (.14, .03, 2.4),
                  (.09, .11, 4), (-.09, .13, 5.7), (-.03, .04, 7), (.11, .01, 8.3), (.15, 0, 9.5)]
        radii = [.58, .36, .29, .24, .2, .15, .12, .078, .019]
    else:
        points = [(0, 0, -.24), (0, 0, .14), (-.07, .04, .52), (-.22, .09, 1.08),
                  (-.24, .15, 1.61), (-.13, .22, 2.09), (.13, .18, 2.62), (.33, .07, 3.17),
                  (.36, -.11, 3.72), (.25, -.19, 4.27), (.03, -.12, 4.86), (.1, .07, 5.39),
                  (.22, .14, 5.97)]
        radii = [.81, .71, .58, .48, .43, .415, .37, .321, .266, .212, .149, .097, .035]
    points = [Vector(q)*k for q in points]
    dye = (.89, .81, .77) if k == 1 else (.95, .96, .91)
    tube(tree[TIMBER], points, [r*k for r in radii], 16, dye, .104)
    for i in range(8):
        angle = i*tau/8+rand(-.18, .18)
        size = k*(.69 if slender else 1)
        length = rand(1.33, 1.83)
        origin = points[2 if slender else 3]
        root = [origin+unit(angle-.31, .19*size)]
        for r, h, spin in [(.42, .65, -.26), (.61, .38, -.18), (.86, .23, .01),
                           (length*.8, .116, .14), (length, -.09, .21)]:
            root.append(unit(angle+spin, r*size, h*size))
        tube(tree[TIMBER], root, [r*size for r in (.19, .26, .253, .17, .092, .019)], 9)
    return points


def crown_normal(q, center, cell):
    """Wrap the lit edge across neighbouring shoots, even on the back of a leaf."""
    k = (1, 1.245, 1)[cell]
    centerline = UP * (5.28 * k if cell < 2 else q.z - 0.39)
    local = q - center
    mass = q - centerline
    mass.z *= 1.23 if cell < 2 else 1.84
    local.z *= 1.44
    return (mass.normalized() * 0.58 + local.normalized() * 0.42 + UP * 0.087).normalized()


def tuft(batch, cell, center, k, aspect, yaw, pigment):
    """Layer scalloped cores beneath the terminal sprays, sharing normals at every seam."""

    def vertex(d, u, v):
        q = center + Vector((d.x, d.y, d.z * aspect)) * k
        n = crown_normal(q, center, cell)
        openness = smooth((q.z - 1.8) / 5.2) if cell < 2 else smooth(q.z / 9)
        value = 0.29 + 0.36 * openness + 0.23 * d.z + 0.09 * n.z
        shade = point((0.31, 0.72, 0.88), pigment, smooth(value)) if cell else pigment
        uv = ((256 * cell + u) / 1024, v / 1024)
        return batch.vertex(q, n, uv, tint(shade, value), 0.17 * openness)

    # Each cap is mapped radially and each side gets one upright branch.
    # An XZ projection across the whole tuft would stretch its rim to streaks.
    tiers = []
    sides = 8
    for level in range(2):
        rim, ids = [], []
        for j in range(sides):
            a = yaw + (j + 0.37 * level) * tau / sides
            length = (0.95 - level * 0.18) * rand(0.82, 1.13)
            d = unit(a, length, -0.22 + 0.72 * level + rand(-0.15, 0.13))
            rim.append(d)
            ids.append(vertex(d, 128 + 111 * d.x, 206 + 184 * d.y))
        pole = vertex(UP if level else -UP * 0.83, 128, 206)
        for j, p in enumerate(ids):
            batch.faces.append((ids[j - 1], p, pole) if level else (p, ids[j - 1], pole))
        tiers.append(rim)
    low, high = tiers
    for i in range(sides):
        u, v = (24, 232) if i % 2 else (232, 24)
        floor = 351 + 39 * sin(yaw + 1.45 * i)
        top = 72 + 39 * cos(yaw + 2.77 * i)
        batch.quad(
            vertex(low[i - 1], u, floor),
            vertex(low[i], v, floor),
            vertex(high[i], v, top),
            vertex(high[i - 1], u, top),
        )


def fan(tree, cell, origin, aim, angle, length, width, pivot, count, tint_rgb):
    """Cup sprays along their midribs and curl them over the underlying canopy."""
    batch = tree[CARD]
    for j in range(count):
        a = angle + (j - 0.5 * (count - 1)) * rand(0.68, 0.95)
        axis = (aim.normalized() + unit(a, 0.53, rand(-0.15, 0.39))).normalized()
        span = unit(a + pi / 2)
        span = (span - axis * axis.dot(span)).normalized()
        roll = rand(-0.79, 0.79)
        span = span * cos(roll) + axis.cross(span) * sin(roll)
        reach = length * rand(0.81, 1.07)
        wide = width * rand(0.79, 1.05)
        shade = tint(tint_rgb, rand(0.81, 1.13))
        offset = origin + span * (j - 0.5 * (count - 1)) * wide * 0.29
        curl = rand(0.12, 0.29) * reach
        twist = rand(-0.42, 0.42)
        flip = pick((-1, 1))
        batch.cells[cell] += 1
        for t in (0, 0.51, 1):
            rib = offset + axis * (t * reach) + UP * (sin(pi * t) * curl)
            side = (span + axis.cross(span) * t * twist).normalized()
            for sign in (-1, 0, 1):
                q = rib + wide * (side * (sign * 0.5) - UP * (0.15 * abs(sign)))
                normal = crown_normal(q, pivot, cell)
                ao = 0.49 + 0.42 * smooth(t) + 0.085 * normal.z
                uv = ((256 * cell + 128 + flip * sign * 119) / 1024, (504 - 496 * t) / 1024)
                wind = 0.14 * smooth((q.z - 0.68) / 6.7)
                i = batch.vertex(q, normal, uv, tint(shade, ao), wind + (1 - wind) * smooth(t))
                if t and sign != -1:
                    batch.quad(i - 4, i - 3, i, i - 1)


def crown(tree, cell, p, a, k, rise, count):
    pigment = (
        pick([(1, 0.84, 0.82), (1, 0.97, 0.97), (1, 0.69, 0.76)])
        if cell == 0
        else pick([(0.8, 1, 0.87), (0.97, 0.88, 0.72), (0.71, 0.92, 0.84)])
    )
    pivot = p + unit(a, 0.31 * k, (0.18 + rise * 0.27) * k)
    tuft(tree[CARD], cell, pivot, k * rand(1.02, 1.39), rand(0.61, 0.83), a, pigment)
    for j in range(4):
        b = a + (-1.38, -0.36, 0.66, 1.58)[j] + rand(-0.26, 0.26)
        elevation = rise + (-0.37, 0.41, -0.55, 0.73)[j] + rand(-0.23, 0.23)
        aim = unit(b, 1, elevation)
        origin = p + aim.normalized() * rand(0.13, 0.32) * k
        length = rand(1.57, 2.09) * k
        fan(
            tree,
            cell,
            origin,
            aim,
            b,
            length,
            length * rand(0.64, 0.83),
            pivot,
            1 if j == 3 and count == 7 else 2,
            pigment,
        )


def broadleaf(tree, cell):
    k = (1., 1.245)[cell]
    trunk_points = trunk(tree, k, False)
    for i in range(10):
        p = trunk_points[5+i//2+(i >= 7)]
        a = i*2.39996+(.41 if cell == 0 else 1.18)+rand(-.18, .18)
        length = (3.17, 2.96, 3.22, 2.78, 2.56, 2.49, 2.31, 1.84, 1.42, .88)[i]
        h = (1.63, 1.94, 1.64, 2.31, 2.09, 2.44, 1.92, 1.56, 1.19, 1.51)[i]
        bias = pick([-1, 1])
        scaffold = [(0, 0, 0), (.14, .26, -.44), (.31, .43, -.29), (.53, .52, -.11),
                    (.67, .69, .04), (.76, .86, .09), (.93, 1, .04)]
        limb = [p+unit(a+turn*bias, length*t*k, h*z*k) for t, z, turn in scaffold]
        girth = k*(1-.055*i)
        tube(tree[TIMBER], limb, [r*girth for r in (.28, .24, .18, .143, .106, .069, .037)], 12)
        for side in (-1, 0, 1):
            b = a+side*rand(.32, .51)
            q = limb[3 if side == 1 else 2]
            end = p+unit(b, length*rand(.82, 1.05)*k, (h+rand(-.17, .27))*k)
            if side:
                fork = [q, q.lerp(end, .28)+unit(b+side, k*.21, -.09*k),
                        q.lerp(end, .62)+unit(b+side, k*.15, -.23*k), end]
                tube(tree[TIMBER], fork, [r*girth for r in (.14, .1, .065, .032)], 8)
            else:
                end = limb[-1]
            crown(tree, cell, end, b, k, .06+.122*i, 7 if cell == 1 and side else 8)
        if i in (0, 2, 4):
            garland(tree[CARD], limb[3], a-pi/2, rand(.64, 1.12)*k)
    # Short secondary shoots cover the inner forks where the long sun branches diverge.
    for i in range(4):
        a = i*2.39996+(.41 if cell == 0 else 1.18)
        origin = trunk_points[5+i//2]+unit(a, 1.15*k, .76*k)
        base = trunk_points[5+i//2]
        tube(tree[TIMBER], [base, base.lerp(origin, .61)+UP*.14, origin],
             [.114*k, .068*k, .024*k], 8)
        for side in (-1, 1):
            b = a+side*.82
            fan(tree, cell, origin, unit(b, 1, .47), b, 1.32*k, .83*k,
                origin-unit(a, .23, .19), 2, (.8, .83, .8))
    garland(tree[CARD], trunk_points[5]+unit(-1.48, .37*k), -1.48, 1.6*k)


def cypress(tree):
    stem = trunk(tree, 1.0, True)
    for i in range(21):
        t = i / 20
        a = 2.4 * i + rand(-0.16, 0.16)
        z = 0.94 + 7.86 * t
        p, q = next((p, q) for p, q in pairwise(stem) if q.z >= z)
        base = p.lerp(q, (z - p.z) / (q.z - p.z))
        w = (1 - 0.96 * t**1.95) ** 0.82
        if i % 2 == 0:
            tuft(tree[CARD], 2, base + unit(a, 0.16 * w, 0.91), 0.94 * w + 0.16, 1.31, a, (0.71, 0.91, 0.86))
        elbow = base + unit(a - 0.23, 0.44 * w, 0.29)
        tip = base + unit(a, 0.76 * w, 0.65)
        tube(tree[TIMBER], [base, elbow, tip], [0.108 * w, 0.068 * w, 0.019 * w], 9)
        for offset in (-1, 0, 1):
            b = a + offset * 0.84
            origin = base + unit(b, 0.64 * w, rand(0.37, 0.71)) if offset else tip
            if offset:
                tube(tree[TIMBER], [elbow, origin], [0.054 * w, 0.018 * w], 6)
            for j in (-1, 1):
                u = b + j * rand(0.36, 0.86)
                aim = unit(u, w * rand(0.24, 0.45), 1 + 0.11 * j)
                length = rand(1.67, 2.34) * (1 - 0.39 * t**4)
                fan(
                    tree,
                    2,
                    origin,
                    aim,
                    u + 0.13 * j,
                    length,
                    (0.18 + 0.74 * w),
                    base + UP * 0.93,
                    1 if w < 0.59 and j < 0 else 2,
                    (0.85 + 0.15 * t, 0.94, 0.94 - 0.22 * t),
                )


def tufts(plant, i):
    cell, rect, total, height, spread = {
        3: (5, FULL, 12, 1.24, .38), 4: (3, GRASS, 13, .52, .47),
        5: (3, FULL, 8, .68, .39), 6: (6, RUSH, 7, 1.47, .31)
    }[i]
    for j in range(total):
        a = 2.4*j
        p = unit(a, spread*sqrt((j+.25)/total), -.066)
        h = height*rand(.74, 1.14)
        length = rand(.045, .28)*(.52 if i == 3 else 1)
        w = h*rand(.42, .62)
        if i == 6:
            w *= .86
        for side in (-1, 1):
            angle = a+side*.78+rand(-.32, .32)
            path = [p+unit(angle, length*t*t, h*t) for t in (0, .32, .68, 1)]
            shade = pick([(1, .95, .76), (.81, .94, .94), WHITE])
            card(plant[CARD], cell, path, w, unit(angle+pi/2), shade, rect,
                 flip=side == 1, twist=rand(-.33, .33))
    if i == 6:
        lilies(plant)


def lilies(plant):
    for j, (x, y, r) in enumerate([(-.42, -.52, .39), (-.18, -.82, .29), (.48, -.49, .43),
                                    (.26, -.78, .32), (.59, .25, .34), (-.64, .04, .32)]):
        p = Vector((x, y, .009+.001*j))
        a = rand(0, tau)
        path = [p+unit(a, r*t, .016*abs(t)) for t in (-.5, 0, .5)]
        card(plant[CARD], 6, path, r, unit(a-pi/2), rect=PADS[j % 2], fixed=True, twist=.035)


def ferns(plant):
    for i in range(19):
        a = 2.39996*i+.154*sin(.47*i)
        r = (i/18)**.72*rand(.76, 1.01)
        h = (.61+.28*(1-r))*rand(.79, 1.15)
        path = [unit(a+.33*t, .033+t*r, h*sin(t*(1.34+1.24*r))-.048)
                for t in (0, .19, .39, .59, .8, 1)]
        card(plant[CARD], 4, path, rand(.28, .45), unit(a-pi/2), twist=rand(-.42, .42))


def crag(rock, center, size, seed, small=False):
    """Hard fracture normals on the cut faces. Store the bedding in the local chart."""
    batch = rock[STONE]
    for surface in limestone.faces(seed, 6 if small else 9, small):
        points = [center + Vector((x * size[0], y * size[1], h * size[2])) for (x, y, h), color in surface]
        for j in range(1, len(points) - 1):
            a, b, c = points[0], points[j], points[j + 1]
            n = (b - a).cross(c - a).normalized()
            ids = []
            for i in (0, j, j + 1):
                p, rgb = points[i], surface[i][1]
                # Sun-bleached faces stay warm. Moss cannot colonise the underside.
                if rgb[1] > rgb[0]:
                    rgb = point((0.244, 0.223, 0.183), rgb, smooth((n.z + 0.08) / 0.69))
                uv = (p.x + 0.43 * p.y, -p.z + 0.12 * p.x - 0.24 * p.y)
                ids.append(batch.vertex(p, n, uv, rgb))
            batch.faces.append(tuple(ids))


def undergrowth(prop, radius, count, bloom=True):
    """Low rosettes with folded fern fronds and fine flower stems among the roots."""
    for j in range(count):
        a = j * 2.39996 + 0.53
        p = unit(a, radius * rand(0.72, 0.99), -0.102)
        flower = bloom and j % 4 == 2
        for i in range(3 if not flower else 2):
            b = a - 0.71 + i * 0.76
            height = rand(0.28, 0.52) * (1.34 if flower else 1)
            reach = rand(0.13, 0.29) if not flower else 0.11
            path = [
                p + unit(b, reach * t, height * sin(t * (1.49 if flower else 2.14))) for t in (0, 0.31, 0.69, 1)
            ]
            card(
                prop[CARD],
                3 if flower else 4,
                path,
                height * 0.59,
                unit(b + pi / 2),
                (0.87, 0.96, 0.94) if flower else (0.56, 0.78, 0.82),
                sway=0.16,
                twist=0.43,
                flip=bool(i % 2),
            )


def clover(prop, centre, angle, reach):
    """Cup three leaflets from the round green patch in the aquatic chart."""
    stem = prop[CARD]
    root = centre - UP * 0.32 - unit(angle, reach * 0.47)
    for sign in (-1, 1):
        side = unit(angle + pi / 2, sign * 0.009)
        k = stem.vertex(root + side, UP, (0.684, 0.59), (0.21, 0.46, 0.32))
        stem.vertex(centre + side * 0.58, UP, (0.688, 0.58), (0.61, 0.8, 0.68))
    stem.quad(k - 2, k, k + 1, k - 1)
    for i in range(3):
        a = angle + i * tau / 3
        out = unit(a)
        side = unit(a + pi / 2)
        along = reach * (1 + 0.21 * cos(a * 3.71))
        normal = UP + out * 0.68
        for u, v in [(0, 0), (1, 0.61), (0.29, 1), (-0.29, 1), (-1, 0.61)]:
            p = centre + along * (v * out + 0.53 * u * side + UP * (1.46 * v - 0.62 * v * v + 0.14 * abs(u)))
            uv = (0.685 + 0.042 * u, 0.596 - 0.071 * v)
            shade = tint((0.64, 0.79, 0.69), 0.47 + 0.53 * v)
            k = prop[CARD].vertex(p, normal + 0.34 * u * side, uv, shade, 0.047 * v)
        prop[CARD].faces.extend((k - 4, k - j, k - j + 1) for j in (3, 2, 1))


def boulder(rock):
    crag(rock, Vector((-0.15, 0.04, 0)), (0.97, 0.76, 1.31), 258)
    crag(rock, Vector((0.59, 0.17, 0)), (0.54, 0.67, 0.92), 519)
    crag(rock, Vector((0.23, -0.52, 0)), (0.61, 0.42, 0.52), 212, True)
    for i, a in enumerate((0.12, 1.37, 2.54, 3.75, 4.86, 5.79)):
        r = rand(0.12, 0.29)
        p = unit(a, rand(0.82, 1.04))
        crag(rock, p, (r, r * 0.72, r * 1.18), 901 + i, True)
    undergrowth(rock, 1.06, 9)
    for i in range(21):
        a = 2.4 * i + 0.17 * sin(i)
        centre = unit(a, 1.061 + 0.16 * sin(1.71 * i), 0.051 + 0.03 * cos(i))
        clover(rock, centre, a, 0.104 + 0.083 * cos(i * 1.65) ** 2)
    # Grow the ivy on exposed clefts. Follow the actual upper ledge and
    # turn over the lip before hanging clear of the lower bedding.
    shoulder, cap = list(limestone.courses(258, 9))[-3:-1]

    def ledge(row, corner):
        (x, y, z), _ = row[corner]
        return Vector((-0.15 + 0.97 * x, 0.04 + 0.76 * y, 1.31 * z))

    for i, a in enumerate((1.42, 2.66, 3.68, 5.37)):
        j = max(range(9), key=lambda k: Vector(cap[k][0]).dot(unit(a)))
        start = ledge(cap, j) + UP * 0.027
        lip = ledge(shoulder, j) + unit(a, 0.048, 0.022)
        tip = lip + unit(a, 0.118, -0.39 - 0.078 * i)
        path = [start, lip, lip.lerp(tip, 0.41) + unit(a, 0.067), tip]
        card(rock[CARD], 7, path, 0.264 + 0.063 * i, unit(a - pi / 2), fixed=True, twist=0.34)


def turned(batch, center, levels, n, dye, *, grain=False):
    """True face normals and equal texel density around and along the post."""
    circumference = n * 2 * sin(pi / n) * levels[0][1]
    for (z, r), (h, s) in pairwise(levels):
        for j in range(n):
            angle = tau * j / n
            normal = unit(angle, h - z, (r - s) * cos(pi / n))
            shade = 0.94 + 0.06 * sin(13.52 * j + center.x * 17)
            for phi, radius, height in [(-pi / n, r, z), (pi / n, r, z), (pi / n, s, h), (-pi / n, s, h)]:
                p = center + unit(angle + phi, radius, height)
                # Exactly one wrap at the seam. Straight oak is quarter-sawn at the base.
                uv = ((angle + phi) / tau, -height / circumference)
                ao = 0.48 + 0.52 * smooth((height - 0.58) / 0.27) if grain else 1
                k = batch.vertex(p, normal, uv, tint(dye, shade * ao))
            batch.quad(k - 3, k - 2, k - 1, k)


def plinth(prop, base):
    """Flared ashlar shoe, recessed bed joints, chisel bevels and a rain-shedding drip."""
    courses = [
        (-0.23, 0.428, (0.057, 0.054, 0.043)),
        (0.036, 0.428, (0.091, 0.099, 0.066)),
        (0.099, 0.405, (0.27, 0.237, 0.173)),
        (0.138, 0.364, (0.48, 0.41, 0.303)),
        (0.146, 0.307, (0.15, 0.133, 0.096)),
        (0.173, 0.314, (0.28, 0.252, 0.193)),
        (0.352, 0.307, (0.415, 0.356, 0.27)),
        (0.378, 0.286, (0.193, 0.169, 0.138)),
        (0.39, 0.321, (0.127, 0.115, 0.095)),
        (0.437, 0.358, (0.41, 0.369, 0.298)),
        (0.497, 0.353, (0.43, 0.377, 0.283)),
        (0.543, 0.302, (0.55, 0.473, 0.382)),
        (0.553, 0.163, (0.211, 0.174, 0.135)),
    ]
    batch = prop[STONE]
    for (z, r, c0), (h, s, c1) in pairwise(courses):
        for j in range(8):
            a = tau * j / 8
            n = unit(a, h - z, (r - s) * cos(pi / 8))
            for phi, radius, height, ink in [(-1, r, z, c0), (1, r, z, c0), (1, s, h, c1), (-1, s, h, c1)]:
                p = base + unit(a + phi * pi / 8, radius, height)
                stain = 0.86 + 0.08 * sin(a * 3.21 + 9 * height) + 0.06 * cos(13 * p.x - p.y)
                k = batch.vertex(p, n, (p.x + 0.47 * p.y, -height), tint(ink, stain))
            batch.quad(k - 3, k - 2, k - 1, k)


def lantern(prop):
    base = Vector((0, 0, 0))
    hub = Vector((0.79, 0, 2.02))
    bronze = (0.258, 0.118, 0.046)
    gold = (0.729, 0.399, 0.109)
    iron = (0.059, 0.072, 0.073)
    turquoise = (0.043, 0.193, 0.17)
    metal = prop[METAL]
    plinth(prop, base)
    turned(
        prop[TIMBER],
        base,
        [(0.539, 0.163), (0.748, 0.154), (2.79, 0.127), (2.87, 0.093)],
        8,
        (0.841, 0.56, 0.337),
        grain=True,
    )
    turned(metal, base, [(0.54, 0.253), (0.592, 0.253), (0.64, 0.194), (0.722, 0.183)], 8, bronze)
    for z, r in [(0.564, 0.259), (0.708, 0.19), (2.155, 0.154), (2.802, 0.163)]:
        turned(
            metal, base, [(z - 0.038, r * 0.84), (z - 0.016, r), (z + 0.023, r), (z + 0.041, r * 0.76)], 8, gold
        )
    for i in range(8):
        p = unit(i * pi / 4, 0.176, 0.649)
        d = unit(i * pi / 4)
        tube(metal, [p - d * 0.014, p + d * 0.021, p + d * 0.029], [0.026, 0.021, 0.003], 5, gold, 0, True)
    turned(metal, base, [(2.83, 0.194), (2.91, 0.15), (2.96, 0.07), (3.12, 0.004)], 8, turquoise)
    arm = [Vector((x, 0, 2.71)) for x in (-0.34, -0.25, 0.93, 1.06)]
    tube(prop[TIMBER], arm, [0.026, 0.104, 0.093, 0.015], 8, (0.706, 0.515, 0.329), 0, True)
    shoe = [UP * 2.09, Vector((0.218, 0, 2.34)), Vector((0.346, 0, 2.54)), Vector((0.73, 0, 2.69))]
    tube(metal, shoe, [0.073, 0.049, 0.043, 0.058], 7, iron, 0, True)
    scroll = [Vector((0.213 + 0.129 * cos(a), 0, 2.512 + 0.126 * sin(a))) for a in (i * 0.49 for i in range(11))]
    tube(metal, scroll, [0.029] * 11, 6, bronze, 0, True)
    ring = [hub + Vector((0.124 * cos(i * pi / 8), 0, 0.523 + 0.124 * sin(i * pi / 8))) for i in range(17)]
    tube(metal, ring, [0.023] * 17, 7, iron, 0, True)
    turned(prop[GLASS], hub, [(-0.265, 0.142), (0.209, 0.225)], 6, (1, 0.49, 0.09))
    turned(metal, hub, [(-0.49, 0.004), (-0.36, 0.06), (-0.32, 0.15), (-0.26, 0.197), (-0.235, 0.137)], 6, bronze)
    turned(
        metal,
        hub,
        [(0.173, 0.19), (0.212, 0.33), (0.251, 0.343), (0.304, 0.193), (0.43, 0.06), (0.455, 0.008)],
        6,
        turquoise,
    )
    for offset, r in [(-0.28, 0.193), (0.18, 0.259), (0.262, 0.317), (0.408, 0.089)]:
        turned(metal, hub, [(offset - 0.012, r * 0.89), (offset, r), (offset + 0.017, r * 0.82)], 6, gold)
    for i in range(6):
        a = tau * (i + 0.5) / 6
        tube(
            metal, [hub + unit(a, 0.156, -0.269), hub + unit(a, 0.238, 0.215)], [0.019, 0.019], 7, bronze, 0, True
        )


def prune(tree, species):
    """Raise the lowest boughs over the path and taper the narrow cypress skirts."""
    for batch in tree.values():
        for i, ((x, y, z), n, uv, rgba) in enumerate(batch.vertices):
            if species == 2:
                width = 0.63 + 0.34 * smooth((z - 2.85) / 2.6)
                height = z + 0.36 * smooth((z - 0.46) / 1.6)
            else:
                width = 1 - 0.064 * smooth((z - 1.9) / 1.8)
                lift = (1.29, 0.95)[species] * smooth((z - 0.83) / 1.86)
                height = z + lift * (1 - 0.74 * smooth((z - 4.2) / 4.3))
            batch.vertices[i] = ((x * width, y * width, height), n, uv, rgba)


def nursery():
    rng.seed(82647)
    meshes = [defaultdict(Batch) for _ in NAMES]
    for i, mesh in enumerate(meshes):
        rng.seed(82647+i*757)
        if i < 2:
            broadleaf(mesh, i)
        elif i == 2:
            cypress(mesh)
        elif i < 7:
            tufts(mesh, i)
        else:
            (ferns, boulder, lantern)[i-7](mesh)
        if i < 3:
            undergrowth(mesh, (1.14, 1.38, .69)[i], 11)
            prune(mesh, i)
            print(NAMES[i], "terminal sprays", mesh[CARD].cells[i], flush=True)
    return meshes


def read_layout(source=KIT):
    with source.open("rb") as stream:
        magic, version, _, length, kind = struct.unpack("<4sIII4s", stream.read(20))
        assert (magic, version, kind) == (b"glTF", 2, b"JSON")
        old = json.loads(stream.read(length))
    scenes, nodes = old["scenes"], old["nodes"]
    assert sha256(json.dumps([scenes, nodes], sort_keys=True).encode()).hexdigest() == LAYOUT
    meta = json.loads(META.read_text())["foliage"]
    assert meta["wind_weight"] == "COLOR_0.a" and old["scene"] == meta["template_scene"] == 0
    assert tuple(nodes[i]["name"] for i in scenes[0]["nodes"]) == NAMES
    assert tuple(mesh["name"] for mesh in old["meshes"]) == NAMES
    instances = scenes[meta["scene"]]["nodes"]
    assert len(instances) == 1209
    assert Counter(NAMES[nodes[i]["mesh"]] for i in instances) == meta["instance_counts"]
    return scenes, nodes


def material(i):
    pbr = dict(roughnessFactor=(.88, .73, .94, .32, .24)[i], metallicFactor=.75 if i == METAL else 0)
    if i in (TIMBER, STONE, CARD):
        pbr["baseColorTexture"] = dict(index=0 if i == CARD else 1)
    mat = dict(name=MATERIALS[i], pbrMetallicRoughness=pbr)
    if i == CARD:
        mat.update(alphaMode="MASK", alphaCutoff=.45, doubleSided=True)
    if i == GLASS:
        mat.update(emissiveFactor=[1, .38, .048])
    return mat


def gltf(vectors):
    x, y, z = np.asarray(vectors, "<f4").T
    return np.stack((x, z, -y), axis=1)


class Bundle:
    def __init__(self, layout):
        self.binary = bytearray()
        self.doc = dict(asset=dict(version="2.0", generator="Dawnbreak nursery / Blender "+bpy.app.version_string),
                        scene=0, scenes=layout[0], nodes=layout[1], meshes=[], bufferViews=[], accessors=[],
                        materials=[material(i) for i in range(len(MATERIALS))], images=[], textures=[],
                        samplers=[dict(magFilter=9729, minFilter=9987, wrapS=10497, wrapT=10497)],
                        extras=dict(wind="COLOR_0.a", opacity="baseColorTexture.a"))
        for i, path in enumerate((LEAVES, BARK)):
            self.doc["images"].append(dict(name=path.stem, mimeType="image/png", bufferView=self.view(path.read_bytes())))
            self.doc["textures"].append(dict(source=i, sampler=0))

    def view(self, data):
        views = self.doc["bufferViews"]
        views.append(dict(buffer=0, byteLength=len(data), byteOffset=len(self.binary)))
        self.binary.extend(data)
        self.binary.extend(bytes(-len(data) % 4))
        return len(views)-1

    def stream(self, data, kind, component=5126, bounds=False):
        accessors = self.doc["accessors"]
        acc = dict(bufferView=self.view(data.tobytes()), type=kind, componentType=component, count=len(data))
        if bounds:
            acc.update(min=data.min(axis=0).tolist(), max=data.max(axis=0).tolist())
        if component == 5121:
            acc.update(normalized=True)
        assert data.itemsize == {5121: 1, 5123: 2, 5126: 4}[component]
        accessors.append(acc)
        return len(accessors)-1

    def mesh(self, name, batches):
        prims = []
        for mat, batch in sorted(batches.items()):
            ps, ns, uvs, colors = zip(*batch.vertices)
            assert len(ps) < 65536
            attrs = dict(POSITION=self.stream(gltf(ps), "VEC3", bounds=True),
                         NORMAL=self.stream(gltf(ns), "VEC3"),
                         COLOR_0=self.stream(np.array(colors, "u1"), "VEC4", 5121),
                         TEXCOORD_0=self.stream(np.array(uvs, "<f4"), "VEC2"))
            idx = self.stream(np.array(batch.faces, "<u2").ravel(), "SCALAR", 5123)
            prim = dict(attributes=attrs, material=mat, indices=idx)
            if batch.cells:
                prim["extras"] = dict(cardsByCell={str(k+1): v for k, v in batch.cells.items()})
            prims.append(prim)
        self.doc["meshes"].append(dict(name=name, primitives=prims))

    def save(self, output=KIT):
        self.doc["buffers"] = [dict(byteLength=len(self.binary))]
        data = json.dumps(self.doc, separators=(",", ":")).encode()
        data += b" " * (-len(data) % 4)
        size = len(data) + len(self.binary) + 28
        print(KIT.name, size, "bytes", flush=True)
        assert size <= 2.2 * 1024**2
        header = struct.pack("<4sIII4s", b"glTF", 2, size, len(data), b"JSON")
        with TemporaryDirectory(dir=output.parent) as stage:
            candidate = Path(stage) / output.name
            candidate.write_bytes(header + data + struct.pack("<I4s", len(self.binary), b"BIN\0") + self.binary)
            read_layout(candidate)
            candidate.replace(output)


def main():
    if not __debug__:
        raise RuntimeError("The nursery geometry verifier requires assertions")
    if "--nature" in sys.argv:
        from mainland import nursery as garden

        source = OUT / "nature_foliage_pack.glb"
        target = Path(sys.argv[sys.argv.index("--out") + 1]) if "--out" in sys.argv else source
        with TemporaryDirectory(dir=target.parent) as stage:
            candidate = Path(stage) / target.name
            garden.export(source, candidate)
            candidate.replace(target)
        return
    layout = read_layout()
    if "--reuse-atlas" not in sys.argv:
        foliage()
        bark()
    assert LEAVES.stat().st_size + BARK.stat().st_size <= 1.2 * 1024**2
    if "--atlas" in sys.argv:
        return
    meshes = nursery()
    bundle = Bundle(layout)
    for name, batches in zip(NAMES, meshes):
        bundle.mesh(name, batches)
    bundle.save(Path(sys.argv[sys.argv.index("--out") + 1]) if "--out" in sys.argv else KIT)
    if "--mesh" not in sys.argv:
        showcase(meshes, "--draft" in sys.argv)


# Cycles study. The studio consumes the same vertex streams as the two GLB scenes.
# The separate wind channel is never multiplied into cutout coverage.
class Surface:
    def __init__(self, name):
        self.mat = bpy.data.materials.new(name)
        self.tree = self.mat.node_tree
        self.bs = self.tree.nodes.get("Principled BSDF")

    def connect(self, socket, value):
        if isinstance(value, bpy.types.NodeSocket):
            self.tree.links.new(value, socket)
        else:
            socket.default_value = value

    def node(self, kind, *args, **props):
        node = self.tree.nodes.new("ShaderNode"+kind)
        for key, value in props.items():
            setattr(node, key, value)
        for pin, value in zip(node.inputs, args):
            self.connect(pin, value)
        return node.outputs[0]

    def set(self, **params):
        for name, value in params.items():
            self.connect(self.bs.inputs[name.replace("_", " ")], value)


def leaf_shader(s, dye, tex):
    mask = s.node("Math", tex.node.outputs["Alpha"], .45, operation="GREATER_THAN")
    field = s.node("Attribute", attribute_name="Crown").node.outputs["Vector"]
    n = s.node("VectorTransform", field, vector_type="NORMAL", convert_from="OBJECT", convert_to="WORLD")
    normal = s.node("VectorMath", n, operation="NORMALIZE")
    # Thin blades transmit backlight. Translucence and diffuse share the exported field.
    front = s.node("BsdfDiffuse", dye, .68)
    back = s.node("BsdfTranslucent", dye)
    for output in (front, back):
        s.connect(output.node.inputs["Normal"], normal)
    scattered = s.node("MixShader", .28, front, back)
    fill = s.node("Emission", dye, .104)
    lit = s.node("AddShader", scattered, fill)
    surface = s.node("MixShader", mask, s.node("BsdfTransparent"), lit)
    s.connect(s.tree.nodes.get("Material Output").inputs["Surface"], surface)


def surface(i):
    s = Surface(MATERIALS[i])
    dye = s.node("VertexColor", layer_name="Pigment")
    if i in (TIMBER, STONE, CARD):
        image = bpy.data.images.load(str(LEAVES if i == CARD else BARK), check_existing=True)
        tex = s.node("TexImage", s.node("UVMap", uv_map="Atlas"), image=image)
        dye = s.node("MixRGB", 1., dye, tex, blend_type="MULTIPLY")
        if i == CARD:
            leaf_shader(s, dye, tex)
        else:
            bump = s.node("Bump", .47, .038, .1, tex)
            s.set(Normal=bump)
    pbr = material(i)["pbrMetallicRoughness"]
    s.set(Base_Color=dye, Roughness=pbr["roughnessFactor"], Metallic=pbr["metallicFactor"])
    if i == GLASS:
        s.set(Emission_Color=(1, .38, .048, 1), Emission_Strength=4.8)
    return s.mat


def studio_mesh(name, batch, mat):
    mesh = bpy.data.meshes.new(name)
    ps, ns, uvs, colors = zip(*batch.vertices)
    mesh.from_pydata(ps, [], batch.faces)
    mesh.update()
    mesh.materials.append(mat)
    mesh.polygons.foreach_set("use_smooth", np.ones(len(mesh.polygons), dtype=bool))
    mesh.normals_split_custom_set_from_vertices(ns)
    attr = mesh.color_attributes.new(name="Pigment", type="FLOAT_COLOR", domain="POINT")
    attr.data.foreach_set("color", (np.asarray(colors, "f")/255).ravel())
    normals = mesh.attributes.new(name="Crown", type="FLOAT_VECTOR", domain="POINT")
    normals.data.foreach_set("vector", np.asarray(ns, "f").ravel())
    layer = mesh.uv_layers.new(name="Atlas")
    coords = np.array(uvs, "f")[np.asarray(batch.faces).ravel()]
    coords[:, 1] = 1-coords[:, 1]
    layer.data.foreach_set("uv", coords.ravel())
    return mesh


def object_at(name, data, p=(0, 0, 0)):
    actor = bpy.data.objects.new(name, data)
    bpy.context.scene.collection.objects.link(actor)
    actor.location = p
    return actor


def studio(draft):
    bpy.ops.wm.read_factory_settings(use_empty=True)
    scene = bpy.context.scene
    scene.world = bpy.data.worlds.new("Open sky")
    scene.world.color = (.48, .73, 1.05)
    scene.render.engine = "CYCLES"
    scene.cycles.max_bounces = 3
    scene.cycles.diffuse_bounces = 1
    scene.cycles.transparent_max_bounces = 68
    scene.cycles.use_denoising = True
    scene.cycles.samples = 3 if draft else 16
    if sys.platform == "darwin":
        prefs = bpy.context.preferences.addons["cycles"].preferences
        if any(d.type == "METAL" for d in prefs.get_devices_for_type("METAL")):
            prefs.compute_device_type = "METAL"
            scene.cycles.device = "GPU"
    scene.render.film_transparent = True
    scene.render.resolution_percentage = 100
    scene.render.image_settings.file_format = "PNG"
    scene.render.image_settings.color_mode = "RGBA"
    scene.render.filepath = str(SHEET)
    scene.view_settings.view_transform = "AgX"
    scene.view_settings.look = "AgX - Medium High Contrast"
    scene.view_settings.exposure = .14
    scene.camera = object_at("Portrait", bpy.data.cameras.new("Portrait"))
    for vec, power, hue, angle in [((-6, -4, 8), 6.4, (1., .86, .64), .094),
                                    ((4, 6, 4), 4.1, (1., .91, .61), .19),
                                    ((.37, -1, .27), 1.12, (.79, .89, 1.), .46)]:
        light = bpy.data.lights.new("Morning", "SUN")
        light.energy, light.color, light.angle = power, hue, angle
        object_at("Sun", light, vec).rotation_euler = Vector(vec).to_track_quat("Z", "Y").to_euler()
    return scene


def bank(x, y):
    edge = y+.46-.41*sin(x*1.41)-.19*x
    return -.23+.45*smooth((edge+.26)*1.3)+.043*sin(12*x)*sin(9*y)+.027*sin(16*y+4*x)


def sward(x, y):
    return .087*sin(1.7*x)*sin(1.5*y)+.021*cos(5*y)-5*smooth((y-5)/13)


def terrain(water=False, shore=False):
    mesh = bpy.data.meshes.new("Brook" if water else "Sward")
    n = 140 if shore else 80
    coords, faces = [], []
    for i in range(n+1):
        for j in range(n+1):
            x = (j/n-.5)*(12 if shore else 54)
            y = (i/n-.36)*(13 if shore else 47)
            h = bank(x, y) if shore else sward(x, y)
            k = len(coords)
            coords.append((x, y, 0 if water else h))
            if i and j:
                faces.append((k-n-2, k-n-1, k, k-1))
    mesh.from_pydata(coords, [], faces)
    mesh.update()
    mesh.polygons.foreach_set("use_smooth", np.ones(len(faces), dtype=bool))
    s = Surface(mesh.name)
    coord = s.node("TexCoord").node.outputs["Object"]
    scale = s.node("VectorMath", coord, (1, 4 if water else 1, 1), operation="MULTIPLY")
    grain = s.node("TexNoise", scale)
    grain.node.inputs["Scale"].default_value = 3.5 if water else 4.6
    grain.node.inputs["Detail"].default_value = 6.
    if water:
        colors = ((.006, .09, .125, 1), (.063, .38, .365, 1))
    else:
        colors = ((.008, .029, .008, 1), (.112, .206, .021, 1))
    contrast = s.node("Math", grain, 2.7, operation="MULTIPLY")
    dye = s.node("MixRGB", s.node("Math", contrast, .85, operation="SUBTRACT"), *colors)
    bump = s.node("Bump", .32 if water else .56, .023 if water else .065, .1, grain)
    s.set(Base_Color=dye, Normal=bump, Roughness=.158 if water else .85)
    mesh.materials.append(s.mat)
    object_at(mesh.name, mesh)


class Garden:
    def __init__(self, meshes):
        mats = [surface(i) for i in range(len(MATERIALS))]
        self.parts = [[studio_mesh(name, batch, mats[i]) for i, batch in groups.items()]
                      for name, groups in zip(NAMES, meshes)]

    def plant(self, i, x, y, z, k=1., angle=0.):
        for mesh in self.parts[i]:
            plant = object_at(NAMES[i], mesh, (x, y, z))
            plant.scale = (k, k, k)
            plant.rotation_euler.z = angle

    def portrait(self, index):
        terrain()
        self.plant(index, 0, 0, 0, 1, (.13, -.15, 1.1)[index])
        if index == 1:
            self.plant(9, 3.06, -.46, 0, .87, .21)
        for i in range(110):
            x = rand(-8, 8)
            y = rand(-4.7, 9.2)
            plant = pick((4, 4, 4, 4, 5, 5, 7))
            self.plant(plant, x, y, sward(x, y)-.064, rand(.42, 1.04), rand(0, tau))
        for i in range(455):
            x, y = rand(-8, 8), rand(-5.3, 7.2)
            z = sward(x, y)
            self.plant(4 if i % 8 else 5, x, y, z-.044, rand(.28, .81), rand(0, tau))
        for x, y, k in [(-2.44, .7, .52), (-1.88, .53, .36), (2.31, .68, .43)]:
            self.plant(8, x, y, -.13, k, x)
        for i in range(12):
            self.plant(7 if i % 4 == 0 else 5, rand(-3, 3), rand(-2.3, -.55), -.05, rand(.36, .76), i)

    def waterside(self):
        terrain(shore=True)
        terrain(water=True, shore=True)
        self.plant(8, .83, .8, .05, .96, .29)
        self.plant(8, 1.69, .49, -.09, .59, -1.21)
        self.plant(8, -.39, -.13, -.18, .4, .94)
        self.plant(6, 2.03, .04, 0, .97, .15)
        self.plant(6, .25, -.53, 0, .78, -.33)
        self.plant(6, -2.29, -.74, 0, .72, .4)
        self.plant(7, 1.09, -.12, .04, .91, .13)
        self.plant(7, -.31, .32, .08, .93, -.32)
        for i in range(15):
            x, y = rand(-2.64, -.65), rand(-.53, .37)
            self.plant(5, x, y, max(0, bank(x, y))-.04, rand(.68, 1.18), rand(0, tau))
        for i in range(14):
            x, y = rand(-3, -.63), rand(.53, 2.21)
            self.plant(3, x, y, bank(x, y)-.08, rand(.76, 1.1), rand(-.91, .91))
        for i in range(94):
            x, y = rand(-3.3, 3.3), rand(-1.17, 3.3)
            z = bank(x, y)
            if z > .06:
                self.plant(4, x, y, z-.112, rand(.53, 1.04), rand(0, tau))
        for i in range(110):
            x, y = rand(-3, 3), rand(-.91, 2.85)
            z = bank(x, y)
            if z > .03:
                self.plant(4, x, y, z-.074, rand(.37, .7), rand(0, tau))
        for i in range(12):
            self.plant(pick((0, 1, 2)), rand(-9, 9), rand(7, 13), -1.58, rand(.38, .82), i)


def read_image(path):
    src = oiio.ImageInput.open(str(path))
    pixels = src.read_image(format=oiio.FLOAT)
    src.close()
    return pixels


def hills(sky, x, y, index):
    # A distant atmospheric matte below the alpha of the Cycles specimen.
    for j, tint_rgb in enumerate(((159, 192, 184), (125, 172, 168), (105, 154, 140), (109, 142, 90))):
        phase = x*7.7+index*1.28+2*j
        ridge = .505+j*.056+.047*np.sin(phase)+.013*np.sin(phase*3.71)
        for octave in range(1, 7):
            ridge += .02*np.sin(phase*2.15**octave+j)/(1.94**octave)
        veil = np.clip((y-ridge)*62, 0, 1)
        tone = mix(tint_rgb, (239, 230, 171), np.clip(2.84*(y-ridge), 0, .39))
        sky = mix(sky, tone, veil)
    return sky


def portrait(scene, index, w, h):
    # A long lens for each specimen, then a short focus pull down to the bank.
    cam = scene.camera
    target, width, distance, height = [
        ((-.44, 0, 4.12), 11.35, 29., 1.65), ((.12, 0, 5.26), 14.15, 36., 2.02),
        ((.04, 0, 5.33), 7.81, 31., 2.6), ((0, 0, .656), 5.79, 7.8, 3.2)
    ][index]
    offset = Vector((0, -distance, height))
    cam.location = Vector(target)+offset
    cam.rotation_euler = offset.to_track_quat("Z", "Y").to_euler()
    cam.data.sensor_fit = "HORIZONTAL"
    cam.data.lens = offset.length*36/width
    cam.data.dof.use_dof = True
    cam.data.dof.focus_distance = offset.length
    cam.data.dof.aperture_fstop = 1.65 if index == 3 else 3.2
    scene.render.resolution_x, scene.render.resolution_y = w, h
    bpy.ops.render.render(write_still=True)
    pixels = read_image(SHEET)
    y, x = np.ogrid[0:h, 0:w]
    field = np.clip(y/h*1.14+.15*(1-x/w), 0, 1)
    sky = mix((68, 153, 191), (255, 242, 191), field)
    haze = np.exp(-((x/w-.82)**2+(y/h-.23)**2)*6)
    sky = mix(sky, (255, 249, 218), .54*haze)
    if index < 3:
        sky = hills(sky, x/w, y/h, index)
    alpha = pixels[:, :, 3:4]
    rgb = 255*pixels[:, :, :3]*alpha+sky*(1-alpha)
    return rgb.clip(0, 255).astype("u1")


def label(plate, x, y, text, size, dye, font="Georgia"):
    file = Path("/System/Library/Fonts/Supplemental")/(font+".ttf")
    face = blf.load(str(file)) if file.exists() else 0
    blf.size(face, size)
    height = 2*size
    width = min(plate.shape[1]-x, int(blf.dimensions(face, text)[0])+size)
    buffer = imbuf.new((width, height))
    with blf.bind_imbuf(face, buffer):
        blf.color(face, 1, 1, 1, 1)
        blf.position(face, 0, int(size*.5), 0)
        blf.draw_buffer(face, text)
    with buffer.with_buffer() as data:
        mask = np.array(data)[::-1, :, 3:4].astype("f")/255
    top = y-int(1.5*size)
    if top < 0:
        mask = mask[-top:]
        top = 0
    area = plate[top:top+len(mask), x:x+width]
    area[:] = area*(1-mask)+dye*mask


def samples(plate, x, y, w, h):
    sprigs = read_image(LEAVES)
    atlas = sprigs[:, :, :3]*255*sprigs[:, :, 3:]+np.array([28, 55, 55])*(1-sprigs[:, :, 3:])
    grid = (np.arange(w)*1024/w).astype(int)
    plate[y:y+w, x:x+w] = atlas[grid[:, None], grid]
    bark_tile = read_image(BARK)*255
    rows = (np.arange(h-w-12)*512/w).astype(int)
    plate[y+w+12:y+h, x:x+w] = bark_tile[rows[:, None], grid//2]


def showcase(meshes, draft):
    scene = studio(draft)
    stage = Garden(meshes)
    scale = 2 if draft else 4
    ink, ivory, gold = (11, 33, 35), (249, 238, 210), (236, 187, 98)
    image = np.full((713*scale, 917*scale, 3), ink, dtype="u1")

    def caption(x, y, text, size, color, face="Georgia"):
        label(image, x*scale, y*scale, text, round(size*scale), color, face)

    caption(9, 28, "Dawnbreak Isle", 22, ivory)
    caption(174, 27, "Botanical studies", 14, gold, "Georgia Italic")
    caption(749, 26, "F L O R A     /     F I E L D   P L A T E     0 1", 7, gold, "Arial Bold")
    image[21*scale:21*scale+1*scale, 305*scale:735*scale] = (95, 92, 63)
    views = [(8, 40, 350, 314), (361, 40, 350, 314), (714, 40, 195, 314), (8, 380, 703, 300)]
    names = ("Coral blossom", "Dawn oak", "Mediterranean cypress", "Sun-Dew Brook")
    for i, (x, y, w, h) in enumerate(views):
        rng.seed(149+i)
        if i < 3:
            stage.portrait(i)
        else:
            stage.waterside()
        frame = portrait(scene, i, w*scale, h*scale)
        image[y*scale:(y+h)*scale, x*scale:(x+w)*scale] = frame
        caption(x+1, y+h+16, f"0{i+1}", 8, gold, "Arial Bold")
        caption(x+18, y+h+17, names[i], 11, ivory)
        for obj in list(bpy.data.objects):
            if obj.type == "MESH":
                bpy.data.objects.remove(obj, do_unlink=True)
    caption(133, 697, "Wheat, meadow grass, wildflowers, ferns, mossy stone, cattails and water lilies",
            9, gold, "Georgia Italic")
    samples(image, 714*scale, 380*scale, 195*scale, 300*scale)
    caption(715, 696, "05", 8, gold, "Arial Bold")
    caption(732, 697, "Sprig and bark atlases", 11, ivory)
    dst = oiio.ImageOutput.create(str(SHEET))
    dst.open(str(SHEET), oiio.ImageSpec(image.shape[1], image.shape[0], 3, oiio.UINT8))
    dst.write_image(image)
    dst.close()
    print("Showcase", image.shape, SHEET.stat().st_size, "bytes", flush=True)


if __name__ == "__main__":
    main()
