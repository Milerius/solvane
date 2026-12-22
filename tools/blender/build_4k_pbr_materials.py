"""Sun-Ink Cinema. Run in Blender 5.3.1 with cwebp and dwebp on PATH.

blender -b --factory-startup --python-exit-code 1 -P tools/blender/build_4k_pbr_materials.py
Add -- --verify to audit existing files or -- --preview to re-light the studio.
--verify-delivery reproduces the compressed top levels in a temporary directory.
--stage-cdn retains those levels under pbr_4k/delivery for a release job only.

Row zero is north. Coordinates are periodic, evaluated at texel centres. The
cobble master is sampled directly at 4096. All relief calculations precede
channel quantization. No lighting, shadows or rain are baked into base color.
"""
import argparse
import ast
import ctypes
import hashlib
import json
import random
import struct
import subprocess
import sys
import tempfile
import zlib
from dataclasses import dataclass
from math import cos, pi, sin, sqrt, tau
from pathlib import Path

import blf
import bpy
import imbuf
import numpy as np
import OpenImageIO as oiio
from io_scene_gltf2.io.com.library import dll_path
from io_scene_gltf2.io.exp.ktx import KtxEncoder
from mathutils import Vector

SOURCE = Path(__file__).resolve()
ROOT = SOURCE.parents[2]
PACK = ROOT / "assets/runtime/textures/pbr_4k"
PREVIEW = PACK.with_name("pbr_4k_preview.png")
MANIFEST = PACK / "manifest.json"
LIMIT = 28 * 1024**2


@dataclass(frozen=True)
class Recipe:
    key: str
    label: str
    metres: float
    relief_mm: float
    fill: float
    seed: int
    size: int = 2048


TILES = (
    Recipe("limestone_cobbles", "Limestone cobbles", 2.4, 33, .64, 3101, 4096),
    Recipe("mossy_cliff_strata", "Mossy cliff strata", 3.2, 114, .33, 3102),
    Recipe("honey_cedar_planks", "Honey cedar planks", 1.8, 19, .55, 3103),
    Recipe("sun_meadow_loam", "Sun meadow loam", 1.6, 28, .224, 3104),
)


def check(valid, message):
    if not valid:
        raise ValueError(message)


def sat(x):
    return np.clip(x, 0, 1)


def ease(lo, hi, x):
    u = sat((x - lo) / (hi - lo))
    return u * u * (3 - 2 * u)


def mix(a, b, t):
    return a + (b - a) * t


def rgb(code):
    return np.array(tuple(bytes.fromhex(code)), "f") / 255


def ramp(colors, t):
    """Continuous artist's gradient. Use small lookup tables to cap peak RAM."""
    knots = np.array([rgb(c) for c in colors.split()])
    scale = np.linspace(0, len(knots) - 1, 4096)
    lut = np.stack([np.interp(scale, np.arange(len(ch)), ch) for ch in knots.T], 1)
    return lut.astype("f")[np.rint(sat(t) * 4095).astype("i")]


def tint(base, code, amount):
    return mix(base, rgb(code), amount[..., None])


def unorm(value):
    return np.rint(sat(value) * 255).astype("u1")


def linear(s):
    return np.where(s <= .04045, s / 12.92, ((s + .055) / 1.055)**2.4)


def srgb(light):
    light = sat(light)
    return np.where(light <= .0031308, 12.92 * light, 1.055 * light**(1 / 2.4) - .055)


def halve(image):
    a = image[::2, ::2].astype("f") + image[1::2, ::2]
    return (a + image[::2, 1::2] + image[1::2, 1::2]) * .25


def fields(n):
    axis = (np.arange(n, dtype="f") + .5) / n
    return np.broadcast_arrays(axis[None, :], axis[:, None])


def noise(seed, n, cols, rows=None):
    """Isotropic or fibrous Gaussian noise with periodic spectral falloff."""
    rows = rows or cols
    rng = np.random.default_rng(seed)
    y = np.fft.fftfreq(n).astype("f")[:, None] * (n / rows)
    x = np.fft.rfftfreq(n).astype("f") * (n / cols)
    field = np.fft.rfft2(rng.standard_normal((n, n), dtype="f"))
    field *= np.exp(-5 * (x * x + y * y))
    result = np.fft.irfft2(field, s=(n, n)).astype("f")
    return (result - result.mean()) / result.std()


class Field:
    def __init__(self, recipe):
        self.n = recipe.size
        self.x, self.y = fields(self.n)
        self.seed = recipe.seed * 100
        self.rng = np.random.default_rng(recipe.seed)

    def wave(self, idx, cols, rows=None):
        return noise(self.seed + idx, self.n, cols, rows)

    def rocks(self, idx, count, layers=4):
        value = self.wave(idx, count)
        for k in range(1, layers):
            value += .51**k * self.wave(idx + k, count * 2**k)
        return value


@dataclass
class Surface:
    base: np.ndarray
    accent: np.ndarray
    coverage: np.ndarray
    height: np.ndarray
    rough: np.ndarray
    metal: np.ndarray | float = 0.


# Periodic surfaces. All painter layers share the same height and UV origin.


def flagstones(f, u, v):
    """Offset courses with hand-set widths, asymmetric chamfers and worn arrises."""
    rng = f.rng
    rows = [4, 3, 4, 4, 3]
    edges = np.array([0, .195, .41, .595, .79, 1], "f")
    v = v % 1
    row = np.searchsorted(edges[1:], v).clip(0, len(rows) - 1)
    dy = np.minimum(v - edges[row], edges[row + 1] - v)
    dx, tone, chamfer, angle = (np.zeros_like(u) for _ in range(4))
    for j, count in enumerate(rows):
        take = row == j
        cuts = (np.arange(count) + rng.uniform(-.14, .14, count)) / count
        x = (u[take] + .105 * j - cuts[0]) % 1
        offsets = np.append(cuts - cuts[0], 1)
        col = np.searchsorted(offsets[1:], x).clip(0, count - 1)
        dx[take] = np.minimum(x - offsets[col], offsets[col + 1] - x)
        tone[take] = rng.uniform(-.88, 1., count)[col]
        chamfer[take] = rng.uniform(.011, .026, count)[col]
        angle[take] = rng.uniform(-.9, .9, count)[col]
    return dx, dy, tone, chamfer, angle


def stone_carving(f, weather, grit):
    u = f.x + .0021 * f.rocks(5, 6, 5) + .00033 * grit
    v = f.y + .0018 * f.rocks(11, 8, 5) + .00032 * f.wave(16, 512)
    dx, dy, block, cut, angle = flagstones(f, u, v)
    loss = np.maximum(0, grit * .46 + f.rocks(17, 91) + weather * .28 - .55)
    dist = np.minimum(np.minimum(dx, dy), .7071 * (dx + dy - cut))
    dist -= .0017 * loss + .0006 * f.wave(21, 166)
    chamfer = ease(.0019, .0071, dist)
    plane = ease(.0044, .015, dist)
    inside = ease(.007, .045, dist)
    along = np.where(dx < dy, v, u)
    flute = np.sin(tau * (along * 166 + (dx + dy) * 42 * angle + .049 * grit))
    marks = ease(.22, 1.15, flute) * chamfer * (1 - inside) * ease(-.9, .27, weather)
    face = .38 * chamfer + .62 * plane
    return dist, block, face, marks, inside


def limestone(f):
    weather = f.rocks(0, 5, 5)
    grit = f.rocks(23, 221)
    d, block, face, marks, inside = stone_carving(f, weather, grit)
    fleck = f.wave(27, 1195)
    bed = f.wave(28, 33, 187) + .6 * f.wave(29, 98, 623)
    lace = np.abs(f.rocks(30, 8, 6) + .053 * grit + .27 * bed)
    veins = ease(.108, .018, lace) * ease(-.15, 1.4, weather)
    pores = ease(1.47, 2.75, f.wave(36, 602, 988) + .4 * grit + .31 * bed + .25 * fleck)
    chips = ease(1.84, 3.33, grit - .39 * weather + .51 * bed)
    scoop = ease(.22, 1.94, f.rocks(37, 8) - .17 * weather)
    height = .155 + (.585 + .072 * block) * face + .057 * inside
    height += .024 * weather + .0036 * grit + .003 * bed + .0018 * fleck
    height += .01 * veins - .027 * pores - .053 * chips - .048 * marks - .19 * scoop * face
    value = .53 + .191 * block + .068 * weather + .03 * grit + .022 * bed
    value += .122 * veins - .32 * pores - .18 * chips - .13 * marks - .045 * scoop
    value += .082 * inside + .016 * fleck
    base = ramp("896448 bc9067 d4b487 e7cfaa f8e8ce", value)
    sand = ramp("423835 796049 b79e72", .44 + .149 * grit + .074 * bed)
    base = mix(sand, base, ease(.0016, .009, d)[..., None])
    damp = f.rocks(42, 17) + .26 * grit + .17 * fleck
    growth = ease(.15, 1.52, damp) * ease(.021, .002, d + .002 * grit)
    growth = sat(growth + .78 * ease(1.98, 2.65, damp) * ease(.063, .011, d))
    moss = ramp("2b3c23 56612e 8b993d bfbd58", .41 + .16 * grit + .1 * fleck)
    rough = .77 - .22 * inside + .05 * weather + .036 * bed + .12 * pores
    return Surface(base, moss, growth, height + .136 * growth, rough + .09 * growth)


def joint_field(f, u, v, cols, rows):
    """Warped cell bisectors for joints that terminate at bedding planes."""
    centers = f.rng.uniform(.09, .91, (rows, cols, 2)).astype("f")
    col, row = np.floor(u * cols).astype("i"), np.floor(v * rows).astype("i")
    x, y = u * cols % 1, v * rows % 1
    near = far = 9.
    for i in (-1, 0, 1):
        for j in (-1, 0, 1):
            p = centers[(row + j) % rows, (col + i) % cols]
            d = (x - i - p[:, :, 0])**2 + (y - j - p[:, :, 1])**2
            near, far = np.minimum(near, d), np.minimum(far, np.maximum(near, d))
    return np.sqrt(far) - np.sqrt(near)


def bedding(f, fold, shale, grit):
    """Depositional layers of unequal age with eroded lips and iron seams."""
    v = f.y + .032 * np.sin(tau * (f.x + .26)) + .014 * fold + .002 * shale
    v += .00082 * grit + .0045 * f.wave(12, 8, 24)
    u = f.x + .043 * np.sin(tau * (v + .14)) + .012 * f.rocks(13, 11) + .002 * grit
    cracks = joint_field(f, u, v, 7, 5)
    fault = ease(.053, .003, cracks) * ease(-.45, .54, fold + .38 * grit)
    seams = [0, .14, .21, .29, .45, .485, .61, .71, .805, .92, 1]
    row = np.searchsorted(seams[1:], v % 1).clip(0, len(seams) - 2)
    beds = np.array(seams, "f")
    edge = v % 1 - beds[row]
    d = np.minimum(edge, beds[row + 1] - v % 1) - .001 * grit
    lip = ease(.0004, .024, d)
    warm = np.array([.78, .59, .25, .92, .4, .66, .35, .76, .56, .28], "f")[row]
    mineral = np.sin(tau * (v * 34 + .09 * fold + .12 * shale))
    mineral += .42 * np.sin(tau * (v * 81 + .19 * shale))
    fracture = ease(.005, .0003, d) * ease(-1.3, .04, shale) + .63 * fault
    height = .25 + lip * (.23 + .20 * warm) + .079 * fold + .033 * mineral
    height += .034 * shale + .011 * grit - .106 * fracture
    tone = .18 + .19 * lip + .31 * warm + .051 * fold + .072 * mineral
    tone += .052 * shale + .032 * grit - .23 * fracture
    return height, tone, edge, fracture


def strata(f):
    fold = f.rocks(0, 4)
    shale = f.wave(4, 17, 112) + .48 * f.wave(5, 58, 379)
    grit = f.rocks(6, 185)
    height, tone, lip, fracture = bedding(f, fold, shale, grit)
    sand = f.wave(10, 982)
    calcite = ease(1.48, 2.45, f.wave(11, 55, 413) + .46 * shale)
    base = ramp("302e30 645349 9d7152 c8976a e1bc8c f0d9b2", tone + .13 * calcite + .024 * sand)
    run = f.wave(20, 72, 7) + .41 * f.wave(21, 174, 13)
    ledge = .77 * f.rocks(22, 8) + .5 * run + .17 * grit
    reach = np.maximum(0, .032 + .036 * run + .013 * grit)
    tassels = ease(reach + .008, reach - .019, lip) * ease(-.38, .44, ledge)
    mat = ease(.68, 1.53, ledge + .11 * sand + .19 * grit)
    patch = f.wave(26, 42) + .33 * grit + .12 * sand
    lichen = ease(1.33, 1.7, patch) * ease(.12, 1.2, fold - .21 * sand)
    leaf = ramp("1b3223 40592c 798d39 b9b84c e2ce73", .46 + .15 * grit + .106 * sand + .07 * run)
    crust = ramp("596742 9baa6d ecc474 f0db98", .48 + .12 * sand + .11 * patch)
    moss = mix(leaf, crust, lichen[:, :, None])
    cover = np.maximum.reduce((tassels, mat, lichen))
    height += .012 * calcite + .0033 * sand + cover * (.064 + .007 * grit)
    rough = .7 + .064 * shale + .092 * fracture + .08 * cover - .078 * calcite
    return Surface(base, moss, cover, height, rough)


def board_grain(f, side, row, warp):
    """Two growth centres per board deflect the fibres around a heartwood knot."""
    rings = heart = 0.
    flow = side + .005 * warp + .0037 * f.wave(4, 4, 13)
    for k in (0, 1):
        offset = f.rng.uniform(.045, .436, 7).astype("f")[row] + .5 * k
        u = (f.x - offset + .5) % 1 - .5
        v = side + f.rng.uniform(-.041, .041, 7).astype("f")[row]
        v += .001 * warp + u * f.rng.uniform(-.14, .14, 7).astype("f")[row]
        r = np.hypot(u * .4, v) + .0013 * warp
        grain = np.sin(tau * (r * 97 + .18 * warp))
        rings += ease(.046, .005, r) * grain
        heart += ease(.016, .004, r)
        flow -= v * np.exp(-633 * (.22 * u * u + v * v)) * 1.71
    fibre = f.wave(5, 39, 832) + .5 * f.wave(6, 191, 1314)
    phase = tau * (94 * flow + .114 * f.wave(7, 7, 133) + .032 * fibre)
    grain = np.sin(phase) + .32 * np.sin(phase * 2) + .19 * np.sin(phase * 3)
    split = ease(-1.01, -1.67, grain + .39 * fibre) * ease(-.78, .36, warp)
    stripe = .68 * grain + .29 * fibre + .91 * rings - 1.23 * heart
    return stripe, heart, split


def cedar(f):
    warp = f.wave(0, 4, 19) + .41 * f.wave(1, 13, 86)
    y = (f.y + .00147 * warp + .00033 * f.wave(2, 103, 436)) * 7
    row, side = np.floor(y).astype("i") % 7, (y % 1 - .5) / 7
    cut = np.array([.12, .68, .26, .79, .37, .82, .28], "f")[row]
    end = np.abs((f.x - cut + .5) % 1 - .5)
    edge = .5 / 7 - np.abs(side)
    dist = np.minimum(edge, end + .00079 * f.wave(3, 322))
    face = ease(.0019, .0049, dist)
    plane = ease(.003, .0126, dist)
    grain, knot, split = board_grain(f, side, row, warp)
    bleach = ease(.08, 2.23, f.wave(8, 6, 52) + .54 * warp)
    shade = np.array([.007, -.14, .08, .045, -.06, .126, -.101], "f")[row]
    value = .49 + .096 * grain + .057 * warp + .12 * bleach + shade - .208 * split
    base = ramp("53291a 864120 b9662d d78a41 e9ad62 f5d59a", value + .087 * (face - plane))
    base = tint(base, "d7c6ae", .32 * bleach)
    base = tint(base, "301b19", 1 - (.73 * face + .27 * plane))
    h = .078 + .37 * face + plane * (.234 + .31 * shade) + .056 * ease(.053, 0, np.abs(side))
    h += .016 * grain + .023 * warp - .059 * split - .05 * knot
    # Hammered bronze tacks, paired across each scarf. Recessed washer, convex cap.
    r = np.hypot(end - .032, edge - .024) + .00034 * f.wave(9, 414)
    seat, nail = ease(.014, .008, r), ease(.0086, .0076, r)
    base = tint(base, "513019", seat * .87)
    forged = ramp("45291b 936035 c88a4d ffda88", .77 - 54 * r + .089 * f.wave(10, 312))
    h += -.087 * seat + nail * (.104 + .132 * ease(.0094, 0, r))
    rough = .51 + .052 * warp + .073 * bleach - .034 * grain + .136 * split + .21 * (1 - face)
    return Surface(base, forged, nail, h, mix(rough, .28, nail), nail)


def footprint(n, x, y, angle, radius):
    """Small periodic brush in a local tangent frame, including corner wraps."""
    r = int(radius) + 2
    j, i = np.mgrid[-r:r + 1, -r:r + 1]
    i, j = i + int(x), j + int(y)
    u = (i - x) * cos(angle) + (j - y) * sin(angle)
    v = (j - y) * cos(angle) - (i - x) * sin(angle)
    return (j % n, i % n), u.astype("f"), v.astype("f")


def coat(s, patch, alpha, color, rise, rough):
    s.base[patch] = mix(s.base[patch], color, alpha[..., None])
    s.height[patch] += rise * alpha
    s.rough[patch] = mix(s.rough[patch], rough, alpha)


def roots(f, s, zone):
    rnd = random.Random(f.seed)
    for _ in range(120):
        x, y = rnd.randrange(f.n), rnd.randrange(f.n)
        if zone[y, x] > .85:
            continue
        angle, radius = rnd.uniform(0, tau), rnd.uniform(1.7, 4.7)
        for _ in range(rnd.randint(9, 29)):
            patch, u, v = footprint(f.n, x, y, angle, 10)
            dist = np.hypot(u * .39, v)
            cover = ease(radius + 1, radius - 1, dist)
            pigment = mix(rgb("734526"), rgb("c99c5c"), ease(radius, 0, dist)[..., None])
            coat(s, patch, cover * .75, pigment, .014 * radius, .73)
            x, y = x + 7 * cos(angle), y + 7 * sin(angle)
            radius *= .94
            angle += rnd.uniform(-.48, .48)


def stones(f, s):
    rnd = random.Random(f.seed + 11)
    for _ in range(1900):
        x, y = rnd.randrange(f.n), rnd.randrange(f.n)
        size = 2.2 + 23 * rnd.random()**3
        patch, u, v = footprint(f.n, x, y, rnd.uniform(0, tau), size * 1.25)
        direction = np.arctan2(v, u)
        r = np.hypot(u, v * rnd.uniform(1., 1.95)) / size
        r += .075 * np.sin(direction * 3) + .038 * np.sin(7 * direction)
        shade = 1 - sat(r)**2
        hue = rgb(rnd.choice(["80603e", "ae8848", "8f6133", "614622", "b99452"]))
        color = hue * (.65 + .49 * shade + .02 * np.sin(direction * 5))[..., None]
        coat(s, patch, ease(1.09, .89, r), color, (.072 + .009 * size) * shade, .57)


def blades(f, s, zone):
    rnd = random.Random(f.seed + 12)
    for _ in range(6800):
        x, y = rnd.randrange(f.n), rnd.randrange(f.n)
        if zone[y, x] < rnd.uniform(-1.35, .02):
            continue
        angle = -1.35 + rnd.uniform(-1.45, 1.43) + .63 * zone[y, x]
        hue = rgb(rnd.choice(["628039", "698839", "8a9b45", "a2ac49", "88913f", "bba548"]))
        for j in (-1, 0, 1):
            a = angle + .42 * j
            length = rnd.uniform(16, 49)
            patch, u, v = footprint(f.n, x + .5 * length * cos(a), y + .5 * length * sin(a),
                                    a, length * .56)
            t = sat(u / length + .5)
            v += rnd.uniform(-7, 7) * t * t
            width = rnd.uniform(2, 5) * np.sqrt(t * (1 - t)) * (2.1 - t)
            mask = ease(-.6, .75, width - np.abs(v)) * ease(0, .13, 4 * t * (1 - t))
            shade = .61 + .55 * t + .093 * ease(-.62, .62, v)
            coat(s, patch, mask, hue * shade[..., None], .065 * t, .58)


def clover(f, s, zone):
    rnd = random.Random(f.seed + 13)
    for _ in range(276):
        x, y = rnd.randrange(f.n), rnd.randrange(f.n)
        if zone[y, x] < -.61:
            continue
        for _ in range(rnd.randint(3, 10)):
            a, b = x + rnd.gauss(0, 56), y + rnd.gauss(0, 56)
            size = rnd.uniform(14, 33)
            phase = rnd.uniform(0, tau)
            hue = rgb(rnd.choice(["5d923c", "60943f", "84a940", "62953b", "86a738"]))
            for k in range(3):
                angle = phase + k * tau / 3 + rnd.uniform(-.15, .15)
                patch, u, v = footprint(f.n, a + .51 * size * cos(angle),
                                        b + .51 * size * sin(angle), angle, .77 * size)
                t, w = u / size + .5, np.abs(v / size)
                shape = np.hypot(2.06 * (t - .51 - .17 * w), 2.48 * v / size)
                shape += .22 * ease(.125, .0, w) * ease(.75, .95, t)
                mask = ease(1.05, .922, shape)
                vein = ease(.062, 0., w)
                mark = ease(.13, .024, np.abs(t + .73 * w - .70))
                light = .72 + .33 * t + .106 * np.sign(v) + .29 * mark + .12 * vein
                color = hue * light[..., None]
                rise = .13 - .058 * sat(shape) - .016 * vein
                s.accent[patch] = mix(s.accent[patch], color, mask[..., None])
                s.coverage[patch] = np.maximum(s.coverage[patch], mask)
                s.height[patch] += mask * rise
                s.rough[patch] = mix(s.rough[patch], .49 + .08 * w, mask)


def meadow(f):
    zone = f.rocks(0, 5, 5) - .36 * f.wave(5, 26, 11)
    grit = f.rocks(6, 233)
    gravel = f.wave(10, 87) + .35 * f.wave(11, 732)
    bed = f.rocks(12, 20)
    channels = ease(.31, .06, np.abs(zone + .22 * bed)) * ease(.93, -.34, bed)
    soil = ramp("33201a 754326 9a6940 c0915e", .46 + .125 * grit + .092 * gravel)
    moss = ramp("233620 495b2b 838f39 9ead45 bfc965", .423 + .132 * grit + .083 * zone)
    base = mix(soil, moss, ease(-1.3, .09, zone + .23 * gravel)[..., None])
    h = .387 + .056 * bed + .025 * grit + .019 * gravel + .044 * zone - .14 * channels
    rough = .76 - .148 * channels + .044 * gravel + .042 * grit
    s = Surface(base, np.zeros_like(base), np.zeros_like(h), h, rough)
    roots(f, s, zone)
    stones(f, s)
    blades(f, s, zone)
    clover(f, s, zone)
    return s


# Bake unlit pigment in Cycles and derive PBR data in physical units.


class Shader:
    def __init__(self, name):
        self.mat = bpy.data.materials.new(name)
        self.tree = self.mat.node_tree
        self.surface = self.tree.nodes["Principled BSDF"]

    def wire(self, socket, value):
        if isinstance(value, bpy.types.NodeSocket):
            self.tree.links.new(value, socket)
        elif socket.type == "RGBA" and np.isscalar(value):
            socket.default_value = (value, value, value, 1)
        else:
            socket.default_value = value

    def node(self, kind, *args, **props):
        node = self.tree.nodes.new("ShaderNode" + kind)
        for key, value in props.items():
            setattr(node, key, value)
        for pin, value in zip(node.inputs, args):
            self.wire(pin, value)
        return node.outputs[0]

    def finish(self, **params):
        for key, val in params.items():
            self.wire(self.surface.inputs[key.replace("_", " ")], val)
        return self.mat

    def paint(self, name, color, mask=1.):
        n = len(color)
        tex = bpy.data.images.new(name, n, n, float_buffer=True, is_data=True)
        tex.alpha_mode = "CHANNEL_PACKED"
        pixels = np.empty((n, n, 4), "f")
        pixels[::-1, :, :3] = linear(color)
        pixels[::-1, :, 3] = mask
        tex.pixels.foreach_set(pixels.ravel())
        return self.node("TexImage", image=tex, interpolation="Closest").node.outputs


def bake_pigment(s):
    """Use a float Cycles emission bake for unlit linear base and glaze layers."""
    bpy.ops.wm.read_factory_settings(use_empty=True)
    scene = bpy.context.scene
    scene.render.engine = "CYCLES"
    scene.cycles.samples = 1
    scene.cycles.use_denoising = False
    scene.cycles.seed = 31
    bpy.ops.mesh.primitive_plane_add()
    shader = Shader("Dawnbreak / weathering")
    bpy.context.object.data.materials.append(shader.mat)
    base = shader.paint("Pigment", s.base)
    accent = shader.paint("Accents", s.accent, s.coverage)
    pigment = shader.node("MixRGB", accent["Alpha"], base["Color"], accent["Color"])
    emission = shader.node("Emission", pigment)
    shader.wire(shader.tree.nodes["Material Output"].inputs["Surface"], emission)
    n = len(s.base)
    target = bpy.data.images.new("Base color", n, n, float_buffer=True, is_data=True)
    shader.tree.nodes.active = shader.node("TexImage", image=target).node
    result = bpy.ops.object.bake(type="EMIT", margin=0)
    check(result == {"FINISHED"}, "Cycles bake failed")
    rgba = np.empty((n, n, 4), "f")
    target.pixels.foreach_get(rgba.ravel())
    light = rgba[::-1, :, :3].copy()
    check(np.all(rgba[:, :, 3] == 1), "Unbaked texels")
    bpy.ops.wm.read_factory_settings(use_empty=True)
    err = 0
    for start in range(0, n, 128):
        r = slice(start, start + 128)
        expected = mix(linear(s.base[r]), linear(s.accent[r]), s.coverage[r, :, None])
        err = max(err, np.abs(light[r] - expected).max())
    print("Maximum linear layer bake error", float(err), flush=True)
    check(err < 1e-5, "Glaze or UV drift")
    return light


def relief(height, recipe):
    """Wrapped Sobel slopes in metres per metre and eight horizon integrals."""
    h = height * (len(height) * recipe.relief_mm / (1000 * recipe.metres))
    slopes = []
    for axis in (1, 0):
        d = (np.roll(h, -1, axis) - np.roll(h, 1, axis)) * .125
        slopes.append(2 * d + np.roll(d, 1, 1 - axis) + np.roll(d, -1, 1 - axis))
    dx, dy = slopes
    # Soften steep discontinuities and leave room for chroma codec error.
    slope2 = dx * dx + dy * dy
    scale = 1 / np.sqrt(1 + slope2 / .729)
    normal = np.stack((-dx * scale, dy * scale, np.sqrt(1 - slope2 * scale**2)), -1)
    sky = np.ones_like(height)
    for i, j in ((1, 0), (0, 1), (1, 1), (-1, 1)):
        for sign in (-1, 1):
            horizon = 0
            for r in (1, 3, 8, 20, 48):
                dh = np.roll(h, (i * r * sign, j * r * sign), (0, 1)) - h
                horizon = np.maximum(horizon, dh / (sqrt(i * i + j * j) * r))
            sky -= horizon / np.sqrt(1 + horizon * horizon) * .112
    return normal, np.maximum(sky, .32)


def footprint_filter(x, steps):
    """Separable, wrap-safe B-spline filter, no color-space conversion."""
    for r in steps:
        for axis in (0, 1):
            x = .5 * x + .25 * (np.roll(x, r, axis) + np.roll(x, -r, axis))
    return x


def prepare(recipe, h, rough, metal):
    smoothing = (.83, .95, .60, .95)[TILES.index(recipe)]
    macro = footprint_filter(h, (1, 2))
    h_rough = mix(h, macro, smoothing)
    normal, ao = relief(h_rough, recipe)
    data = np.empty((*h.shape, 4), "f")
    data[:, :, 0] = footprint_filter(ao, (1, 2, 3))
    data[:, :, 1] = footprint_filter(rough, (1, 2, 4, 4))
    data[:, :, 1] = mix(data[:, :, 1], .28, metal)
    data[:, :, 2] = metal
    data[:, :, 3] = footprint_filter(macro, (3,))
    return normal, data


def seam_origin(albedo, height):
    """Choose one low-curvature UV cut for all outputs. Never clone border pixels."""
    field = albedo[:, :, 1] + height * .32
    shifts = []
    for axis in (0, 1):
        diff = np.abs(field - np.roll(field, 1, axis)).mean(axis=1 - axis)
        moving = sum(np.roll(diff, i) for i in range(-10, 11))
        shifts.append(-int(np.argmin(moving + diff * 6)))
    return tuple(shifts)


def build_material(recipe, painter):
    print("Synthesizing", recipe.key, recipe.size, flush=True)
    s = painter(Field(recipe))
    light = bake_pigment(s)
    height = np.clip(s.height, .035, .98)
    normal, data = prepare(recipe, height, np.clip(s.rough, .19, .97), s.metal)
    shift = seam_origin(light, height)
    return tuple(np.roll(x, shift, (0, 1)) for x in (light, normal, data))


def downsample(light, normal, data):
    n = halve(normal)
    length = np.linalg.norm(n, axis=2)
    packed = halve(data)
    packed[:, :, 1] = np.sqrt(sat(halve(data[:, :, 1]**2) + .42 * (1 - length)))
    return halve(light), n / np.maximum(1e-6, length[:, :, None]), packed


# Fallback interchange, color projection and Basis Universal mip chains.


def encode_webp(data, lossless=False):
    """Raw PAM input preserves all four independent channels, including low alpha."""
    h, w, c = data.shape
    kind = "RGB_ALPHA" if c == 4 else "RGB"
    header = f"P7\nWIDTH {w}\nHEIGHT {h}\nDEPTH {c}\nMAXVAL 255\nTUPLTYPE {kind}\nENDHDR\n"
    opts = ["-lossless", "-exact", "-m", "6"] if lossless else ["-q", "92", "-m", "6", "-sharp_yuv"]
    cmd = ["cwebp", "-quiet", *opts, "-o", "-", "--", "-"]
    return subprocess.check_output(cmd, input=header.encode() + data.tobytes())


def decode_webp(path):
    raw = subprocess.check_output(["dwebp", "-quiet", str(path), "-pam", "-o", "-"])
    info, pixels = raw.split(b"ENDHDR\n", 1)
    dims = dict(pair.split() for pair in info.splitlines()[1:] if pair and not pair.startswith(b"#"))
    shape = tuple(int(dims[k]) for k in (b"HEIGHT", b"WIDTH", b"DEPTH"))
    return np.frombuffer(pixels, "u1").reshape(shape)


def chunk(tag, data):
    return struct.pack(">I", len(data)) + tag + data + struct.pack(">I", zlib.crc32(tag + data))


def png(data):
    height, width, channels = data.shape
    check(channels == 3, "Only RGB color is written as PNG")
    header = struct.pack(">IIBBBBB", width, height, 8, 2, 0, 0, 0)
    prefix = b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", header) + chunk(b"sRGB", b"\0")
    pixels = np.empty((height, width * 3 + 1), "u1")
    pixels[:, 0] = 1
    pixels[:, 1:4] = data[:, 0]
    pixels[:, 4:] = (data[:, 1:] - data[:, :-1]).reshape(height, -1)
    return prefix + chunk(b"IDAT", zlib.compress(pixels, 9)) + chunk(b"IEND", b"")


def quantize(data, steps):
    steps = np.array(steps, dtype="f")
    return unorm(np.rint(sat(data) * steps) / steps)


def pigment_axes(light):
    """Fit one affine pigment plane for the entire material, across all mips."""
    sample = srgb(light[::4, ::4]).reshape(-1, 3).astype("d")
    center = sample.mean(axis=0)
    _, vectors = np.linalg.eigh(np.cov(sample.T))
    axes = vectors[:, ::-1][:, :2].copy()
    axes *= np.where(axes[np.argmax(np.abs(axes), axis=0), [0, 1]] < 0, -1, 1)
    lo, hi = np.quantile((sample - center) @ axes, [.00002, .99998], axis=0)
    return np.vstack((center + axes @ lo, axes.T * (hi - lo)[:, None])).round(7).astype("f")


def paint_xy(light, normal, basis):
    weights = (srgb(light) - basis[0]) @ (basis[1:].T / np.sum(basis[1:]**2, axis=1))
    return unorm(np.dstack((normal[:, :, :2] * .5 + .5, weights[:, :, ::-1])))


def expand_color(packed, basis):
    return sat(basis[0] + (packed[:, :, 3:1:-1].astype("f") / 255) @ basis[1:])


ROLES = ("albedo", "normal", "ormh")
SCALARS = (15, 23, 255, 63)


def filenames(recipe, n):
    suffix = "512" if n == 512 else f"{n // 1024}k"
    return [f"{recipe.key}_{suffix}_{kind}.webp" for kind in ROLES]


def write_webp_set(folder, recipe, maps):
    light, normal, packed = maps
    paths = [folder / name for name in filenames(recipe, len(light))]
    arrays = (unorm(srgb(light)), unorm(normal * .5 + .5), quantize(packed, SCALARS))
    for path, data in zip(paths, arrays):
        lossless = path == paths[-1]
        path.write_bytes(encode_webp(data, lossless))
        decoded = decode_webp(path)
        if lossless:
            check(np.array_equal(data, decoded), f"{path.name}: ORMH changed")
        print(path.name, path.stat().st_size, flush=True)


def decode_normal(normal):
    xy = normal[:, :, :2].astype("f") / 127.5 - 1
    z = np.sqrt(sat(1 - np.sum(xy**2, axis=2)))
    return np.dstack((xy, z))


def read_maps(folder, recipe, size):
    a, n, o = (decode_webp(folder / name) for name in filenames(recipe, size))
    return linear(a[:, :, :3].astype("f") / 255), decode_normal(n), o.astype("f") / 255


def starter(base):
    light, normal, packed = downsample(*base)
    # Optical low pass on the emergency 512 tier before 4:2:0 encoding.
    normal = mix(normal, footprint_filter(normal, (1,)), .38)
    normal[:, :, :2] *= .93
    normal[:, :, 2] = np.sqrt(sat(1 - np.sum(normal[:, :, :2]**2, axis=2)))
    return light, normal, packed


def bake_maps(folder):
    for recipe, painter in zip(TILES, (limestone, strata, cedar, meadow), strict=True):
        maps = build_material(recipe, painter)
        write_webp_set(folder, recipe, maps)
        if recipe.size > 2048:
            write_webp_set(folder, recipe, downsample(*maps))
        del maps


MAGIC = b"\xabKTX 20\xbb\r\n\x1a\n"
HEADER = struct.Struct("<12s13I2Q")
LEVEL = struct.Struct("<QQQ")
BC7, ASTC_4X4, RGBA32 = 6, 10, 13
# VkFormat values for the three linear outputs of libktx.
FORMATS = {BC7: 145, ASTC_4X4: 157, RGBA32: 37}


def ktx_mip(path, image):
    """The Blender bridge accepts bottom-up RGBA float pixels, in whole blocks."""
    n = len(image)
    if n < 4:
        image = np.pad(image, ((0, 4 - n), (0, 4 - n), (0, 0)), mode="edge")
    result = KtxEncoder.encode_file({}, path, image[::-1].astype("f") / 255,
                                    max(n, 4), max(n, 4), 4, quality=60,
                                    is_data=True, use_uastc=1, compress=16)
    check(result == 0, f"UASTC encode {result}")
    raw = path.read_bytes()
    signature, *h = HEADER.unpack_from(raw)
    check(signature == MAGIC and h[7:9] == [1, 2], "Expected single UASTC/Zstd level")
    dfd = raw[h[9]:h[9] + h[10]]
    check(dfd[12] == 166 and dfd[14] == 1, "Expected linear UASTC")
    start, size, expanded = LEVEL.unpack_from(raw, HEADER.size)
    check(expanded == max(4, n)**2 and start + size == len(raw), "KTX2 length")
    return dfd, raw[start:]


def ktx_chain(levels, size):
    """One DFD. Index big to small. Independent Zstd frames small to big."""
    dfd = levels[0][0]
    count = len(levels)
    index_end = HEADER.size + LEVEL.size * count
    head = HEADER.pack(MAGIC, 0, 1, size, size, 0, 0, 1, count, 2,
                       index_end, len(dfd), 0, 0, 0, 0)
    data = bytearray(dfd)
    index = []
    for i in reversed(range(count)):
        desc, frame = levels[i]
        check(desc == dfd, f"DFD changed at {size} mip {i}")
        index.append(LEVEL.pack(index_end + len(data), len(frame), max(4, size >> i)**2))
        data.extend(frame)
    return head + b"".join(reversed(index)) + data


def inspect_levels(lib, handle, target, expected):
    check(lib.ktxTexture2_GetVkFormat(handle) == FORMATS[target], "Unexpected KTX GPU format")
    lib.ktxTexture_GetData.restype = ctypes.c_void_p
    lib.ktxTexture_GetDataSize.restype = ctypes.c_size_t
    lib.ktxTexture2_GetImageSize.restype = ctypes.c_size_t
    n = lib.ktxTexture_GetDataSize(handle)
    ptr = lib.ktxTexture_GetData(handle)
    check(ptr and n == sum(expected), f"Invalid transcode size {n}, target {target}")
    images = []
    for i, size in enumerate(expected):
        offset = ctypes.c_size_t()
        status = lib.ktxTexture2_GetImageOffset(handle, i, 0, 0, ctypes.byref(offset))
        check(status == 0 and offset.value + size <= n, f"Invalid mip {i}")
        check(lib.ktxTexture2_GetImageSize(handle, i) == size, f"Level size {i}")
        if target == RGBA32:
            raw = ctypes.string_at(ptr + offset.value, size)
            width = int(sqrt(size // 4))
            images.append(np.frombuffer(raw, "u1").reshape(width, width, 4))
    return images


def transcode(blob, target, expected, unpacked=None):
    """Validate all GPU mip extents. Decode ASTC blocks for a second pixel check."""
    lib = ctypes.CDLL(str(dll_path("ktx", "KTX")))
    handle = ctypes.c_void_p()
    status = lib.ktxTexture2_CreateFromMemory(blob, ctypes.c_size_t(len(blob)), 1,
                                             ctypes.byref(handle))
    check(status == 0, f"KTX read failed {status}")
    try:
        status = lib.ktxTexture2_TranscodeBasis(handle, target, 0)
        check(status == 0, f"KTX transcode {target}: {status}")
        images = inspect_levels(lib, handle, target, expected)
        if target == ASTC_4X4 and unpacked:
            check(lib.ktxTexture2_DecodeAstc(handle) == 0, "ASTC decode failed")
            return inspect_levels(lib, handle, RGBA32, unpacked)
        return images
    finally:
        lib.ktxTexture2_Destroy(handle)


def validate_ktx(blob, size, count):
    signature, *h = HEADER.unpack_from(blob)
    check(signature == MAGIC and h[:9] == [0, 1, size, size, 0, 0, 1, count, 2], "KTX header")
    check(h[9] == HEADER.size + count * LEVEL.size, "KTX DFD offset")
    check(blob[h[9] + 12] == 166 and blob[h[9] + 14] == 1, "Linear UASTC required")
    offsets, lengths = [], []
    end = len(blob)
    for i in range(count):
        pos, length, unpacked = LEVEL.unpack_from(blob, HEADER.size + LEVEL.size * i)
        check(pos + length == end and unpacked == max(4, size >> i)**2, f"KTX mip {i}")
        offsets.append(pos)
        lengths.append(unpacked)
        end = pos
    check(end == h[9] + h[10], "KTX2 padding or truncation")
    rgba_sizes = [4 * (size >> i)**2 for i in range(count)]
    transcode(blob, BC7, lengths)
    astc = transcode(blob, ASTC_4X4, lengths, rgba_sizes)
    raw = transcode(blob, RGBA32, rgba_sizes)
    for i, (a, b) in enumerate(zip(astc, raw, strict=True)):
        check(np.array_equal(a, b), f"ASTC mismatch at mip {i}")
    return offsets, raw


def read_prefix(prefix):
    """Reindex an isolated HTTP prefix as a complete 512 chain without level 0."""
    check(len(prefix) >= HEADER.size + LEVEL.size * 11, "Truncated prefix")
    signature, *h = HEADER.unpack_from(prefix)
    check(signature == MAGIC and h[:9] == [0, 1, 1024, 1024, 0, 0, 1, 11, 2], "Prefix header")
    check(h[9] == HEADER.size + LEVEL.size * 11 and 15 <= h[10] <= 256, "Prefix DFD")
    stop, _, _ = LEVEL.unpack_from(prefix, HEADER.size)
    check(stop == len(prefix), "Expected exact 512 prefix range")
    dfd = prefix[h[9]:h[9] + h[10]]
    levels = []
    for i in range(1, h[7]):
        pos, count, expanded = LEVEL.unpack_from(prefix, HEADER.size + LEVEL.size * i)
        check(pos + count == stop and expanded == max(4, 1024 >> i)**2, f"Prefix level {i}")
        levels.append((dfd, prefix[pos:stop]))
        stop = pos
    check(stop == h[9] + h[10], "Invalid first prefix mip")
    return validate_ktx(ktx_chain(levels, 512), 512, len(levels))[1]


def pairs(maps, basis, size):
    """Generate filtered mips in linear light and renormalize tangent normals."""
    while len(maps[0]) > size:
        maps = downsample(*maps)
    while True:
        light, normal, packed = maps
        yield paint_xy(light, normal, basis), quantize(packed, SCALARS)
        if len(light) == 1 or size > 1024:
            break
        maps = downsample(*maps)


def write_pair(folder, recipe, maps, basis, size):
    levels = ([], [])
    with tempfile.TemporaryDirectory(dir=folder) as temp:
        path = Path(temp) / "layer.ktx2"
        for pair in pairs(maps, basis, size):
            for chain, pixels in zip(levels, pair):
                chain.append(ktx_mip(path, pixels))
    for role, chain in zip(("pigment_xy", "ormh"), levels):
        name = f"{recipe.key}_{size // 1024}k_{role}.ktx2"
        blob = ktx_chain(chain, size)
        (folder / name).write_bytes(blob)
        print(name, len(blob), "bytes", len(chain), "levels", flush=True)


# Decode what ships, validate against the material contract and count bytes.


def edge_metrics(pixels, block):
    """Report differences in actual decoded texels. Adjacent samples straddle UV 0."""
    stats = []
    for axis in (1, 0):
        data = np.swapaxes(pixels, 0, axis)
        jump = np.abs(data[0].astype("i2") - data[-1])
        # A wrap always crosses a codec block. Compare like boundaries and
        # report the ordinary neighbour mean too. Striding aliases 4x4 blocks.
        interior = np.empty(len(data) - 1, "d")
        for a in range(1, len(data), 128):
            b = min(len(data), a + 128)
            diff = np.abs(data[a:b].astype("i2") - data[a - 1:b - 1])
            interior[a - 1:b - 1] = diff.mean(axis=(1, 2))
        matched = interior[block - 1::block]
        stats.append([round(float(v), 4) for v in (jump.mean(), matched.mean(),
                      interior.mean(), np.quantile(jump, .99), jump.max())])
    return stats


def seam_test(name, pixels, block=4):
    u, v = edge_metrics(pixels, block)
    for wrap, inside, ordinary, _, _ in (u, v):
        check(wrap <= 1.35 * inside + 1, f"{name}: seam {wrap} vs {inside}")
        check(wrap <= 3 * ordinary + 1, f"{name}: abnormal edge energy")
    score = 100 * (1 - max(u[0], v[0]) / 255)
    return {"score": round(score, 3), "u": u, "v": v}


def blob_info(blob):
    return {"bytes": len(blob), "sha256": hashlib.sha256(blob).hexdigest()}


def check_waterline(data, recipe):
    """Keep recessed pooling and isolated bronze aligned through codec changes."""
    heights = data[:, :, 3]
    metallic = data[:, :, 2] > 127
    pools = heights < recipe.fill * 255
    if recipe == TILES[2]:
        check(.002 < metallic.mean() < .015, "Bronze coverage")
        check(not np.any(metallic & pools), "Flooded bronze nail")
    else:
        check(not np.any(metallic), "Unexpected metallic surface")
    if recipe == TILES[0]:
        low = np.mean(heights < recipe.fill * 255 * .25)
        middle = np.mean(heights < recipe.fill * 255 * .5)
        check(.01 < low < .06 < middle < .18 < pools.mean() < .40, "Stone fill order")


def map_info(path, role, n, recipe):
    blob = path.read_bytes()
    check(blob[:4] == b"RIFF" and blob[8:12] == b"WEBP", f"{path}: expected WebP")
    data = decode_webp(path)
    check(data.shape == (n, n, 4), f"{path}: resolution")
    if role == "ormh":
        check(blob[12:16] == b"VP8L", f"{path}: require lossless ORMH")
        check(np.array_equal(quantize(data.astype("f") / 255, SCALARS), data), "Scalar encoding")
        channels = data.reshape(-1, 4)
        ao, rough, metal, height = np.ptp(channels, axis=0)
        check(ao >= 40 and rough >= 32 and height >= 120, f"{path}: insufficient relief")
        check(metal == (255 if recipe == TILES[2] else 0), f"{path}: metal range")
        check_waterline(data, recipe)
    else:
        check(blob[12:16] == b"VP8 " and np.all(data[:, :, 3] == 255), "Opaque q92 layer")
        data = data[:, :, :3]
        check(np.ptp(data) >= 55, f"{path}: constant map")
    if role == "normal":
        xy = data[:, :, :2].astype("f") / 127.5 - 1
        check(np.max(np.sum(xy**2, axis=2)) <= 1, f"{path}: invalid tangent XY")
        check(np.min(data[:, :, 2]) >= 121, f"{path}: back-facing normal")
        data = data[:, :, :2]
    metrics = seam_test(path.name, data, 1 if role == "ormh" else 16)
    return {"role": role, "file": path.name, **blob_info(blob), "seam": metrics}


def mean_error(a, b):
    return round(float(np.mean(np.abs(a.astype("f") - b), dtype="d")), 4)


def ktx_info(path, recipe, role, size, basis, maps):
    blob = path.read_bytes()
    levels = 11 if size == 1024 else 1
    offsets, images = validate_ktx(blob, size, levels)
    top = images[0]
    albedo, normal, packed = maps
    if role == "pigment_xy":
        a = mean_error(unorm(expand_color(top, basis)), unorm(srgb(albedo)))
        b = mean_error(top[:, :, :2], unorm(normal[:, :, :2] * .5 + .5))
        check(a < 8 and b < 10, f"Color/normal errors {a}, {b}")
        quality = {"albedoMae": a, "normalXyMae": b}
    else:
        err = mean_error(top, unorm(packed))
        check(err < 5, f"ORMH error {err}")
        check_waterline(top, recipe)
        quality = {"ormhMae": err}
    for mip in images[1:]:
        if len(mip) >= 128:
            seam_test(path.name + f"/{len(mip)}", mip)
    info = {"role": role, **blob_info(blob), "mipOffsets": offsets, "mae8": quality,
            "seam": seam_test(path.name, top)}
    if levels > 1:
        prefix = blob[:offsets[0]]
        tail = read_prefix(prefix)
        for a, b in zip(tail, images[1:], strict=True):
            check(np.array_equal(a, b), f"{path}: 512 prefix mismatch")
        info["prefix512"] = blob_info(prefix)
    return info


def stream_record(folder, recipe, basis, size, maps, emit):
    if emit:
        write_pair(folder, recipe, maps, basis, size)
    records = []
    for role in ("pigment_xy", "ormh"):
        path = folder / f"{recipe.key}_{size // 1024}k_{role}.ktx2"
        item = ktx_info(path, recipe, role, size, basis, maps)
        if size == 1024:
            item["file"] = path.name
        records.append(item)
    return records


def validate_gradient(normal, packed):
    h = packed[:, :, 3]
    coords = [(1, 0, -1), (0, 1, 1)]
    for axis, channel, sign in coords:
        delta = np.roll(h, -4, axis) - np.roll(h, 4, axis)
        agreement = np.mean(normal[:, :, channel] * (sign * delta))
        check(agreement > .0003, f"Normal/height orientation on axis {axis}: {agreement}")


def material_record(folder, recipe, generate, cdn, prior=None):
    sizes = [2048, 4096] if recipe.size > 2048 else [2048]
    basis = pigment_axes(read_maps(folder, recipe, recipe.size)[0])
    entry = {"id": recipe.key, "tileMetres": recipe.metres, "reliefMm": recipe.relief_mm,
             "maxWaterline": recipe.fill, "basis": basis.astype("d").round(7).tolist(), "tiers": {}}
    for size in sizes:
        maps = read_maps(folder, recipe, size)
        validate_gradient(maps[1], maps[2])
        if size == 2048:
            base = downsample(*maps)
            if generate:
                write_webp_set(folder, recipe, starter(base))
            small = [map_info(folder / name, role, 512, recipe)
                     for name, role in zip(filenames(recipe, 512), ROLES)]
            entry["tiers"]["512"] = {"pxPerM": round(512 / recipe.metres, 3), "webp": small}
            starter_pair = stream_record(folder, recipe, basis, 1024, base, generate)
            entry["tiers"]["1024"] = {"pxPerM": round(1024 / recipe.metres, 3), "ktx2": starter_pair}
        files = [map_info(folder / name, role, size, recipe)
                 for name, role in zip(filenames(recipe, size), ROLES)]
        if cdn:
            receipt = stream_record(cdn, recipe, basis, size, maps, True)
        else:
            receipt = prior["tiers"][str(size)]["deliveryRecipe"]
        entry["tiers"][str(size)] = {"pxPerM": round(size / recipe.metres, 3),
                                     "webp": files, "deliveryRecipe": receipt}
        print(recipe.key, size, "seams", [x["seam"]["score"] for x in files], flush=True)
        del maps
    return entry


def gpu_bytes(size):
    # Both BC7 and ASTC 4x4 use one 16-byte block even at 2x2 and 1x1.
    levels = range(size.bit_length())
    return (2 * sum(max(4, size >> i)**2 for i in levels),
            8 * sum((size >> i)**2 for i in levels))


def budgets(materials):
    mips = [m["tiers"] for m in materials]
    base = [f for m in mips for f in m["1024"]["ktx2"]]
    wire = sum(f["bytes"] for f in base)
    starter = sum(f["prefix512"]["bytes"] for f in base)
    check(starter <= 2560 * 1024, "512 range budget")
    result = {"prefix512Bytes": starter, "prefix512CapMiB": 2.5}
    fallback = 0
    for size, name, cap, webp_cap, aniso, upload_kib in (
        (1024, "Fast 1K", 9, 1.5, 8, 512),
        (2048, "Balanced 2K", 30, 13, 8, 1024),
        (4096, "Cinema 4K", 48, 20, 16, 2048),
    ):
        key = "512" if size == 1024 else str(size)
        fallback += sum(f["bytes"] for m in mips if key in m for f in m[key]["webp"])
        if size > 1024:
            wire += sum(f["bytes"] for m in mips if str(size) in m
                        for f in m[str(size)]["deliveryRecipe"])
        extents = [min(tile.size, size) for tile in TILES]
        compressed, raw = map(sum, zip(*(gpu_bytes(n) for n in extents)))
        check(wire <= cap * 1024**2, f"{name}: wire budget")
        check(fallback <= webp_cap * 1024**2, f"{name}: WebP budget")
        result[name] = {"extents": extents, "maxAnisotropy": aniso, "basisBytes": wire,
                        "basisCapMiB": cap, "webpBytes": fallback, "webpCapMiB": webp_cap,
                        "uploadBytesPerFrame": upload_kib * 1024,
                        "gpuBlockBytes": compressed, "gpuRgba8Bytes": raw}
    return result


def pack_manifest(materials):
    files = [f for m in materials for tier in m["tiers"].values()
             for f in tier.get("ktx2", tier.get("webp"))]
    content = sum(f["bytes"] for f in files)
    manifest = {
        "schema": "solvane.pbr.v1",
        "generator": "Blender 5.3.1 / Cycles / cwebp 1.6.0",
        "dimensions": "Tier keys are square width and height in px. Density in px/m on both axes.",
        "bootBytes": 0, "wasmBytes": 0, "packLimitBytes": LIMIT,
        "assetBytes": content, "packBytes": 0,
        "orientation": "Top left row first. UV repeat. Tangent +X right, +Y up, +Z out.",
        "channels": {
            "albedo": "WebP q92 RGB sRGB unlit",
            "normal": "WebP q92 linear RG OpenGL XY * 0.5 + 0.5. B is preview Z only.",
            "ormh": "Linear R AO, G perceptual roughness, B metallic, A height_puddle. Low pools first.",
            "pigment_xy": "Linear RG biased tangent XY, BA pigment weights 2 and 1",
        },
        "ormhWebp": {"encoding": "lossless straight RGBA", "quantizationDenominators": SCALARS},
        "decode": {"albedoSrgb": "saturate(basis[0] + A*basis[1] + B*basis[2])",
                   "normal": "xy = 2*RG - 1, normalize(vec3(xy, sqrt(max(0, 1-dot(xy,xy)))))",
                   "puddle": "1-smoothstep(waterline-0.023,waterline+0.038,A) on exposed substrate"},
        "sampler": {"address": "repeat", "mag": "linear", "min": "linear", "mipmap": "linear"},
        "stream": {
            "format": "KTX2 UASTC LDR 4x4 + Zstandard, linear UNORM",
            "targets": ["bc7-rgba-unorm", "astc-4x4-unorm"],
            "resident": "file is a relative path. KTX2 mipOffsets are absolute offsets, largest first.",
            "prefix512": "Verified HTTP range [0, mipOffsets[0]). Reindex levels 1 through 10.",
            "deliveryRecipe": "Verified build outputs only. Never fetch from this directory. See ADR-0032.",
            "upperLevels": [2048, 4096], "uploadsPerFrameBytes": 2097152, "requests": 2,
        },
        "seamMetric": {
            "score": "100 * (1 - max(u[0], v[0]) / 255)",
            "uv": ["wrapMAE", "blockBoundaryMAE", "allNeighborMAE", "wrapP99", "wrapMax"],
            "blockPx": {"VP8": 16, "VP8L": 1, "UASTC": 4},
        },
        "budget": budgets(materials),
        "materials": materials,
    }
    # Count the manifest itself. Its own byte count only changes decimal width.
    for _ in range(4):
        raw = (json.dumps(manifest, indent=2, allow_nan=False) + "\n").encode()
        total = content + len(raw)
        if total == manifest["packBytes"]:
            check(total <= LIMIT, f"{total} bytes exceeds {LIMIT}")
            check(len(raw) <= 65536, "Manifest exceeds 64 KiB")
            return raw
        manifest["packBytes"] = total
    raise ValueError("Unstable byte count")


def audit(folder, create=False, delivery=None):
    path = folder / MANIFEST.name
    old = [None] * len(TILES) if create else json.loads(path.read_bytes())["materials"]
    entries = [material_record(folder, tile, create, delivery, prior)
               for tile, prior in zip(TILES, old, strict=True)]
    raw = pack_manifest(entries)
    if create:
        path.write_bytes(raw)
    check(path.read_bytes() == raw, "Manifest or texture digest drift")
    total = sum(f.stat().st_size for f in folder.iterdir() if f.is_file())
    check(total == json.loads(raw)["packBytes"], "Unexpected files or bytes")
    check(len([f for f in folder.iterdir() if f.is_file()]) == 36, "Inventory mismatch")
    check_master(folder)
    print("Pack bytes", total, "manifest", len(raw), "headroom", LIMIT - total, flush=True)


def check_master(folder):
    stone = TILES[0]
    big = decode_webp(folder / filenames(stone, 4096)[0])[:, :, :3]
    small = decode_webp(folder / filenames(stone, 2048)[0])[:, :, :3]
    area = halve(big)
    difference = mean_error(area, small)
    detail = mean_error(big[::2, ::2], area)
    print("4K to 2K albedo MAE", difference, "sub-texel MAE", detail, flush=True)
    check(difference < 5 and detail > .37, "Hero master detail or registration lost")


# Cycles study. The studio uses the actual encoded WebPs, with no external assets.
CENTRES = (-3.81, -1.27, 1.27, 3.81)


def actor(name, data, at):
    obj = bpy.data.objects.new(name, data)
    bpy.context.scene.collection.objects.link(obj)
    obj.location = at
    return obj


def simple(name, code, rough=.42, metal=0, glow=0):
    color = (*linear(rgb(code)), 1.)
    return Shader(name).finish(Base_Color=color, Metallic=metal, Roughness=rough,
                               Emission_Color=color, Emission_Strength=glow)


def channel_map(shader, path, color=False):
    image = bpy.data.images.load(str(path), check_existing=True)
    image.alpha_mode = "CHANNEL_PACKED"
    image.colorspace_settings.name = "sRGB" if color else "Non-Color"
    return shader.node("TexImage", image=image, extension="REPEAT").node.outputs


def tangent(shader, texel, amount):
    """Match the two-coordinate runtime reconstruction, including the sqrt guard."""
    node = shader.node
    ch = node("SeparateXYZ", texel).node.outputs
    xy = node("CombineXYZ", ch[0], ch[1], .5)
    delta = node("VectorMath", xy, (.5, .5, .5), operation="SUBTRACT")
    square = node("VectorMath", delta, delta, operation="DOT_PRODUCT").node.outputs["Value"]
    z = node("Math", node("Math", .25, square, operation="SUBTRACT"), operation="SQRT")
    full = node("CombineXYZ", ch[0], ch[1], node("Math", z, .5, operation="ADD"))
    return node("NormalMap", amount, full, space="TANGENT", uv_map="World")


def sample_shader(folder, tile, rain):
    s = Shader(tile.label)
    n = s.node
    a, b, c = (folder / f for f in filenames(tile, tile.size))
    base = channel_map(s, a, True)["Color"]
    xy = channel_map(s, b)["Color"]
    ormh = channel_map(s, c)
    ao, rough, metal = n("SeparateXYZ", ormh["Color"]).node.outputs
    color = n("MixRGB", .74, base, ao, blend_type="MULTIPLY")
    k = TILES.index(tile)
    strength = (.96, .67, .92, .605)[k]
    if not rain:
        return s.finish(Base_Color=color, Metallic=metal, Roughness=rough,
                        Normal=tangent(s, xy, strength))
    height = ormh["Alpha"]
    pool = n("MapRange", height, tile.fill + .038, tile.fill - .023, 0., 1.,
             interpolation_type="SMOOTHSTEP")
    # Only horizontal slabs can collect standing water. Suppress wet grass rings.
    wet = (.43, .49, .57, .51)[k]
    soak = n("MixRGB", metal, wet, 1.)
    color = n("MixRGB", 1., color, soak, blend_type="MULTIPLY")
    film = n("Math", rough, (.55, .79, .61, .83)[k], operation="MULTIPLY")
    smooth = n("MixRGB", pool, film, .06)
    amount = n("MixRGB", pool, strength, .018)
    top = tangent(s, xy, amount)
    coat = n("MixRGB", pool, (.18, .07, .16, .04)[k], 1.)
    return s.finish(Base_Color=color, Roughness=smooth, Metallic=metal,
                    Normal=top, Coat_Weight=coat, Coat_Normal=top,
                    Coat_Roughness=n("MixRGB", pool, .146, .045), Coat_IOR=1.333)


def periodic(image, u, v):
    """North at the top of the file. Mesh UV +V runs up."""
    x = u * len(image) - .5
    y = (1 - v) * len(image) - .5
    i, j = np.floor(x).astype("i"), np.floor(y).astype("i")
    a, b = i % len(image), (i + 1) % len(image)
    c, d = j % len(image), (j + 1) % len(image)
    row0 = mix(image[c, a], image[c, b], x - i)
    row1 = mix(image[d, a], image[d, b], x - i)
    return mix(row0, row1, y - j)


def grid_mesh(name, xyz, uv, mat, at):
    rows, cols = xyz.shape[:2]
    base = np.arange(rows * cols, dtype="i").reshape(rows, cols)[:-1, :-1]
    faces = np.stack((base, base + 1, base + cols + 1, base + cols), 2).ravel()
    mesh = bpy.data.meshes.new(name)
    mesh.vertices.add(rows * cols)
    mesh.vertices.foreach_set("co", np.ascontiguousarray(xyz, "f").ravel())
    mesh.loops.add(len(faces))
    mesh.loops.foreach_set("vertex_index", faces)
    mesh.polygons.add(len(faces) // 4)
    mesh.polygons.foreach_set("loop_start", np.arange(0, len(faces), 4, dtype="i"))
    mesh.polygons.foreach_set("use_smooth", np.ones(len(faces) // 4, bool))
    mesh.update(calc_edges=True)
    layer = mesh.uv_layers.new(name="World")
    layer.uv.foreach_set("vector", uv.reshape(-1, 2).astype("f")[faces].ravel())
    mesh.materials.append(mat)
    return actor(name, mesh, at)


def globe(tile, mat, x, relief_map, steps):
    latitude = np.linspace(-.49998, .49998, steps + 1, dtype="f")[:, None]
    longitude = np.linspace(-.5, .5, 2 * steps + 1, dtype="f")[None, :]
    # Equidistant tangent chart about the front. The only singularity faces
    # directly away from the camera. Taper displacement there to close the mesh.
    x_axis = np.cos(latitude * pi) * np.sin(longitude * tau)
    y_axis = np.cos(latitude * pi) * np.cos(longitude * tau)
    z_axis = np.sin(latitude * pi)
    angle = np.arccos(np.clip(y_axis, -1, 1))
    k = TILES.index(tile)
    spread = (.401, .322, .325, .162)[k] * angle / np.maximum(.00001, np.sin(angle))
    spread = np.where(angle < .0001, (.401, .322, .325, .162)[k], spread)
    u = (.53, .52, .48, .545)[k] + spread * x_axis
    v = (.5, .52, .53, .478)[k] + spread * z_axis
    displacement = (periodic(relief_map, u, v) - .54) * ease(2.94, 2.45, angle)
    r = .989 + displacement * (.064, .133, .048, .046)[k]
    ring = r * np.cos(latitude * pi)
    xyz = np.stack((ring * np.sin(longitude * tau), -ring * np.cos(longitude * tau),
                    r * np.sin(latitude * pi)), 2)
    return grid_mesh(tile.key, xyz, np.dstack((u, v)), mat, (x, 0, 1.245))


def slab_uv(k, a, b):
    zoom = (.403, .427, .39, .222)[k]
    u = (.615, .52, .51, .548)[k] + a * zoom
    v = (.50, .51, .48, .457)[k] + b * zoom
    return u, v


def tile_slab(tile, mat, x, relief_map, steps):
    t = np.linspace(-1, 1, steps + 1, dtype="f")
    i, j = np.broadcast_arrays(t[None, :], t[:, None])
    # Straight mitred corners keep the top registered with the copper rim.
    cut = np.maximum(1, (np.abs(i) + np.abs(j)) / 1.935)
    a, b = i / cut, j / cut
    k = TILES.index(tile)
    u, v = slab_uv(k, a, b)
    h = periodic(relief_map, u, v)
    lip = np.maximum(np.maximum(np.abs(i), np.abs(j)), (np.abs(i) + np.abs(j)) / 1.935)
    height = np.maximum(h, tile.fill)
    z = .306 + (.072, .186, .049, .074)[k] * (height - .5) * ease(1., .974, lip)
    if k == 0:
        z += rain_relief(u, v, h)
    z -= .013 * ease(.989, 1, lip)
    xyz = np.dstack((a * 1.15, b * 1.15, z))
    return grid_mesh(tile.key, xyz, np.dstack((u, v)), mat, (x, 0, 0))


class Cast:
    """Batch turned brass, stone mouldings, leaves and lights as one static mesh."""
    def __init__(self):
        self.vertices, self.faces, self.ids, self.materials = [], [], [], []

    def face(self, coords, mat):
        if mat not in self.materials:
            self.materials.append(mat)
        start = len(self.vertices)
        self.vertices.extend(coords)
        self.faces.append(range(start, start + len(coords)))
        self.ids.append(self.materials.index(mat))

    def solid(self, rings, materials):
        self.face(rings[0][::-1], materials[0])
        for low, high, mat in zip(rings, rings[1:], materials):
            for i in range(len(high)):
                self.face([low[i - 1], low[i], high[i], high[i - 1]], mat)
        self.face(rings[-1], materials[-1])

    def lathe(self, x, y, profile, n=96, phase=0):
        points = [(cos(i * tau / n + phase), sin(i * tau / n + phase)) for i in range(n)]
        rings = [[(x + r * u, y + r * v, z) for u, v in points] for z, r, _ in profile]
        self.solid(rings, [mat for _, _, mat in profile[1:]])

    def bar(self, a, b, r, mat, sides=8):
        a, b = Vector(a), Vector(b)
        w = (b - a).normalized()
        u = w.orthogonal().normalized()
        v = w.cross(u)
        ring = [(u * cos(i * tau / sides) + v * sin(i * tau / sides)) * r for i in range(sides)]
        self.solid([[center + p for p in ring] for center in (a, b)], [mat])

    def finish(self):
        mesh = bpy.data.meshes.new("Sun-Bell arcade")
        mesh.from_pydata(self.vertices, [], self.faces)
        mesh.update()
        for mat in self.materials:
            mesh.materials.append(mat)
        mesh.polygons.foreach_set("material_index", np.asarray(self.ids, "i"))
        return actor("Sun-Bell arcade", mesh, (0, 0, 0))


def stoneware(name, color1, color2, wet=False):
    s = Shader(name)
    coord = s.node("TexCoord").node.outputs["Object"]
    tex = s.node("TexNoise", coord)
    for pin, value in (("Scale", 3.8), ("Detail", 5.), ("Roughness", .65)):
        tex.node.inputs[pin].default_value = value
    dark, light = [(*linear(rgb(code)), 1.) for code in (color1, color2)]
    color = s.node("MixRGB", tex, dark, light)
    bump = s.node("Bump", .23, .008, tex)
    return s.finish(Base_Color=color, Normal=bump, Roughness=.154 if wet else .41,
                    Metallic=.16, Coat_Weight=.51 if wet else .0)


def palette(rain):
    return {"gold": simple("Satin brass", "d79947", .25, .79),
            "old": simple("Aged bronze", "815235", .35, .76),
            "trim": simple("Light-catching lip", "ffdb86", .21, .71),
            "blue": stoneware("Glazed basalt", "082533", "285254", rain),
            "ink": stoneware("Deep verde", "041922", "154141", rain),
            "tile": stoneware("Flagstone", "102238" if rain else "425450",
                              "224059" if rain else "a09476", rain),
            "glass": simple("Lantern glass", "ffa13b", .3, 0, 5.3),
            "fire": simple("Flame", "ffaf3d", .24, 0, 8.6),
            "mica": simple("Motes", "ffdb80", .51, 0, 3.1),
            "leaf": simple("Laurel", "34482a", .78),
            "dew": Shader("Raindrops").finish(Base_Color=(.8, .91, 1., 1.), Roughness=.046,
                                                    IOR=1.333, Transmission_Weight=.93),
            "rain": simple("Silver rain", "91c9ef", .21, .14, .32)}


def plinth(m, x, pal):
    gold, old, edge = pal["gold"], pal["old"], pal["trim"]
    ink, blue = pal["ink"], pal["blue"]
    m.lathe(x, 0, [(-.015, .995, ink), (.017, 1.01, ink), (.042, 1.018, old),
                   (.061, 1.012, gold), (.094, .974, edge), (.107, .966, ink),
                   (.121, .97, gold), (.145, .954, old), (.18, .889, blue),
                   (.216, .903, blue), (.228, .921, gold), (.242, .917, edge),
                   (.254, .911, old), (.263, .875, ink), (.281, .637, blue),
                   (.291, .624, gold), (.304, .622, edge), (.307, .594, blue),
                   (.318, .411, ink), (.338, .391, old), (.354, .389, gold),
                   (.365, .356, old)], n=128)
    for i in range(84):
        ang = i * tau / 84
        a, b = cos(ang), sin(ang)
        m.bar((x + .954 * a, .954 * b, .142), (x + .889 * a, .889 * b, .187),
              .009 if i % 3 else .014, gold if i % 3 else edge, 5)


def chamfered(x, y, z, width, depth, cut):
    a, b = width - cut, depth - cut
    return [(x + u, y + v, z) for u, v in ((-a, -depth), (a, -depth), (width, -b),
                                          (width, b), (a, depth), (-a, depth),
                                          (-width, b), (-width, -b))]


def dais(m, x, pal):
    gold, old, edge = pal["gold"], pal["old"], pal["trim"]
    ink, blue = pal["ink"], pal["blue"]
    profile = [(-.066, 1.118, ink), (.015, 1.153, ink), (.039, 1.167, gold),
               (.057, 1.163, edge), (.081, 1.131, old), (.115, 1.121, blue),
               (.138, 1.121, ink), (.151, 1.13, gold), (.171, 1.149, old),
               (.236, 1.173, blue), (.257, 1.174, ink), (.276, 1.178, gold),
               (.287, 1.173, edge), (.293, 1.15, old)]
    rings = [chamfered(x, 0, z, w, w, .075) for z, w, _ in profile]
    # The upper ring is a hollow bezel. Keep its continuous floor below the
    # deepest displaced texel and its sides above the floor.
    rings.extend([chamfered(x, 0, z, 1.143, 1.143, .075) for z in (.293, .211)])
    m.solid(rings, [mat for _, _, mat in profile[1:]] + [gold, ink])
    for i in range(-10, 11):
        height = .064 if i % 5 == 0 else .024
        left = x + i * .099
        m.face([(left, -1.177, .208 + height), (left - .034, -1.177, .204),
                (left, -1.177, .204 - height), (left + .034, -1.177, .204)], gold)


def fixture(m, x, y, z, pal, k=1.):
    gold, old, edge = pal["gold"], pal["old"], pal["trim"]
    blue, fire, glass = pal["blue"], pal["fire"], pal["glass"]
    profile = [(0, .157, old), (.027, .182, gold), (.054, .165, edge), (.089, .134, blue),
               (.113, .145, gold), (.139, .127, old), (.161, .119, glass),
               (.436, .124, fire), (.46, .136, glass), (.485, .167, gold),
               (.499, .205, old), (.52, .208, edge), (.53, .181, gold),
               (.594, .11, blue), (.638, .064, blue), (.643, .052, gold),
               (.663, .044, old), (.698, .027, edge), (.718, .011, gold)]
    m.lathe(x, y, [(z + h * k, r * k, mat) for h, r, mat in profile], 8, pi / 8)
    for j in range(8):
        a = j * pi / 4 + pi / 8
        u, v = cos(a) * k, sin(a) * k
        m.bar((x + .126 * u, y + .126 * v, z + .119 * k),
              (x + .132 * u, y + .132 * v, z + .49 * k), .012 * k, old)
        m.bar((x + .196 * u, y + .196 * v, z + .53 * k),
              (x + .055 * u, y + .055 * v, z + .647 * k), .008 * k, gold)


def light(at, target, color, power, size, kind="AREA", width=1.):
    data = bpy.data.lights.new("Weather", kind)
    data.energy, data.color = power, color
    if kind == "SUN":
        data.angle = size
    elif kind == "POINT":
        data.shadow_soft_size = size
    else:
        data.shape = "RECTANGLE"
        data.size, data.size_y = size, size * width
    lamp = actor("Weather", data, at)
    lamp.rotation_euler = (Vector(at) - Vector(target)).to_track_quat("Z", "Y").to_euler()
    return lamp


def weather(rain):
    world = bpy.data.worlds.new("Sky")
    bpy.context.scene.world = world
    if rain:
        world.node_tree.nodes["Background"].inputs[0].default_value = (.023, .06, .168, 1.)
        light((-4, -.7, 5), (0, 0, 0), (.195, .41, 1.), 364, 5.3)
        light((5, -2.6, 1.43), (3.4, 0, .32), (.49, .81, 1.), 132, 3.2)
        light((4, 3, 5), (0, 0, 0), (.27, .52, 1.), 342, 9.4, width=.51)
        light((0, -6, 2), (0, 0, 0), (.39, .54, .82), 164, 8)
        for x in CENTRES:
            light((x - .835, .793, .661), (0, 0, 0), (1., .292, .053), 22, .095, "POINT")
        light((0, 5, 5), (0, 0, 0), (.36, .62, .99), 166, 12., width=.127)
    else:
        sky = world.node_tree
        rays = sky.nodes.new("ShaderNodeLightPath")
        background = sky.nodes["Background"]
        tint_node = sky.nodes.new("ShaderNodeMixRGB")
        sky.links.new(rays.outputs["Is Camera Ray"], tint_node.inputs[0])
        tint_node.inputs[1].default_value = (.139, .239, .397, 1.)
        tint_node.inputs[2].default_value = (.47, 1.03, 1.38, 1.)
        sky.links.new(tint_node.outputs[0], background.inputs[0])
        light((-6, -3, 5), (0, 0, 0), (1., .624, .26), 6.7, .066, "SUN")
        light((1.6, 5, 2.3), (0, 0, 0), (1., .66, .288), 8.6, .096, "SUN")
        light((3, -6, 4), (0, 0, 0), (.54, .76, 1.), 276, 6.6)
        light((-4, 2, 4), (0, 0, 0), (1., .68, .25), 370, 3.)


def arcade(m, pal):
    gold, old, edge = pal["gold"], pal["old"], pal["trim"]
    ink, blue = pal["ink"], pal["blue"]
    slab = pal["tile"]
    for i in range(-4, 5):
        x = i * 2.85
        m.lathe(x, 3.9, [(0, .35, ink), (.47, .33, blue), (.54, .281, gold),
                          (.64, .239, old), (.661, .265, edge), (.76, .203, blue),
                          (2.43, .18, ink), (2.49, .212, gold), (2.54, .221, edge),
                          (2.67, .304, ink), (2.82, .31, blue), (4.72, .243, slab)], 12)
        for j in range(10):
            a, b = (j * pi / 10, (j + 1) * pi / 10)
            for radius, r, mat in ((1.42, .138, blue), (1.263, .028, edge)):
                m.bar((x + 1.425 + radius * cos(a), 3.9, 2.54 + radius * sin(a)),
                      (x + 1.425 + radius * cos(b), 3.9, 2.54 + radius * sin(b)), r, mat)
        m.bar((x, 3.9, .51), (x + 2.85, 3.9, .51), .09, gold, 6)
        for j in range(6):
            pos = x + j * 2.85 / 6
            m.lathe(pos, 3.9, [(0, .096, ink), (.11, .073, old), (.31, .088, blue),
                                (.44, .049, blue), (.49, .071, gold)], 8)


def laurel(m, pal, seed):
    rng = random.Random(seed)
    leaves = [pal["leaf"], simple("Sage", "7c913f"), simple("Lemon", "b3ae36")]
    for _ in range(38):
        x, y = rng.uniform(-9, 9), rng.uniform(5.3, 12.5)
        z = rng.uniform(-2.2, 2.2)
        for _ in range(rng.randrange(45, 136)):
            a = Vector((x + rng.gauss(0, .67), y + rng.gauss(0, .38), z + rng.gauss(0, .62)))
            phi = rng.uniform(0, tau)
            u = Vector((cos(phi) * .28, .08, sin(phi) * .28)) * rng.uniform(.53, 1.88)
            v = Vector((-.109 * sin(phi), rng.uniform(-.11, .11), .094 * cos(phi)))
            m.face([a - u, a + v, a + u, a - v], rng.choice(leaves))
    # Leaves outside the frame cast broken light across the arcade.
    for _ in range(680):
        a = Vector((rng.uniform(-8, 2), rng.uniform(-3.9, -.95), rng.uniform(3.43, 4.7)))
        u = Vector((rng.uniform(-.28, .25), .083, .032))
        v = Vector((.054, rng.uniform(-.15, .16), .029))
        m.face([a - u, a + v, a + u, a - v], pal["leaf"])
    # Out-of-focus sun flecks in the distant laurel.
    amber = simple("Sun flecks", "ffde7f", .25, 0., 8.)
    for _ in range(190):
        x, y = rng.uniform(-8., 8.), rng.uniform(5.43, 13.28)
        a = Vector((x, y, rng.uniform(-.32, 1.55)))
        r = rng.uniform(.009, .044)
        u, v = Vector((r, 0, 0)), Vector((0, 0, r))
        m.face([a - u, a + v, a + u, a - v], amber)


def particles(m, pal, rain):
    rng = random.Random(199)
    for _ in range(1160 if rain else 400):
        x, y, z = rng.uniform(-6.3, 6.3), rng.uniform(-2.2, 4.3), rng.uniform(.34, 3.72)
        a = Vector((x, y, z))
        if rain:
            u = Vector((.014, 0, .117)) * rng.uniform(.29, 1.13)
            width = rng.uniform(.0006, .0028)
        else:
            width = rng.uniform(.0018, .0093)
            u = Vector((.54, 0, 1.)) * width
        v = Vector((width, 0, 0))
        m.face([a - u, a + v, a + u, a - v], pal["rain" if rain else "mica"])


def night_glass(m, pal):
    """Lantern bank above the camera crop. Actual ribs and glass reflect in the film."""
    pal = {**pal, "glass": simple("Sidelights", "ff832e", .23, .0, 18.),
           "fire": simple("Glowing lantern", "ff9a2c", .19, .0, 47.)}
    for x, dx, dy in zip(CENTRES, (-.51, .03, -.34, .57), (1.78, 2.34, 2.17, 1.77)):
        origin = Vector((x + dx, dy, 2.84))
        start = len(m.vertices)
        fixture(m, 0., 0., -.403, pal, 1.4)
        for i in range(start, len(m.vertices)):
            u, v, w = m.vertices[i]
            m.vertices[i] = origin + Vector((u, .67 * v - .742 * w, .742 * v + .67 * w))


def rain_relief(u, v, h):
    # Millimetre waves die at the shore of the recessed stone patches.
    delta = 0.
    for x, y, radius in ((.629, .307, .046), (.486, .145, .037),
                         (.298, .761, .027), (.558, .534, .024)):
        dist = np.hypot(u - x, v - y)
        t = (dist - radius) * 368
        delta += .00118 * np.cos(t) * np.exp(-.044 * t * t)
    return delta * ease(.646, .617, h)


def beads(m, tile, x, relief_map, pal):
    k = TILES.index(tile)
    rng = random.Random(738 + k)
    for _ in range((310, 52, 396, 62)[k]):
        a, b = rng.uniform(-.951, .951), rng.uniform(-.951, .951)
        if a < -.61 and b > .65:
            continue
        u, v = slab_uv(k, a, b)
        h = float(periodic(relief_map, np.array(u), np.array(v)))
        if h < tile.fill + .046:
            continue
        z = .306 + (.072, .186, .049, .074)[k] * (h - .5)
        r = .003 + .0133 * rng.random()**3
        glass = pal["dew"]
        m.lathe(1.15 * a + x, 1.15 * b, [(z - .27 * r, .84 * r, glass),
                (z + .076 * r, r, glass), (z + .46 * r, .68 * r, glass),
                (z + .59 * r, .32 * r, glass)], 9)


def set_dressing(m, pal, rain):
    m.face([(-12, -6, -.135), (12, -6, -.135), (12, 8, -.135), (-12, 8, -.135)], pal["ink"])
    for i in range(-6, 7):
        for j in range(-3, 6):
            pos = 1.38 * i + .69 * (j % 2)
            rings = [chamfered(pos, 1.11 * j, z, .687 - inset, .553 - inset, .038)
                     for z, inset in ((-.17, 0), (-.034, 0), (-.022, .017))]
            m.solid(rings, [pal["ink"], pal["tile"]])
    if rain:
        night_glass(m, pal)
        for x in CENTRES:
            m.lathe(x - .94, .962, [(.17, .19, pal["ink"]), (.361, .19, pal["ink"]),
                                     (.379, .18, pal["gold"])], 8, pi / 8)
            fixture(m, x - .94, .962, .379, pal, .91)
            dais(m, x, pal)
    else:
        for x in CENTRES:
            plinth(m, x, pal)
        arcade(m, pal)
        laurel(m, pal, 123)
    particles(m, pal, rain)
    m.finish()


def lens(scene, rain):
    cam = actor("Optics", bpy.data.cameras.new("Portrait"), (0, 0, 0))
    scene.camera = cam
    focus = Vector((0, .127, .275) if rain else (0, 0, 1.045))
    direction = Vector((0, -1, 1.22 if rain else .154)).normalized()
    cam.location = focus + direction * 34
    cam.rotation_euler = direction.to_track_quat("Z", "Y").to_euler()
    cam.data.lens = 34 * 36 / (10.62 if rain else 10.59)
    cam.data.dof.use_dof = True
    cam.data.dof.focus_distance = 34 if rain else 33.26
    cam.data.dof.aperture_fstop = 1.87 if rain else .266
    cam.data.dof.aperture_blades = 8


def cycles(rain, samples):
    bpy.ops.wm.read_factory_settings(use_empty=True)
    scene = bpy.context.scene
    scene.render.engine = "CYCLES"
    scene.cycles.seed = 3124
    scene.cycles.max_bounces = 4
    scene.cycles.diffuse_bounces = 2
    scene.cycles.glossy_bounces = 3
    scene.cycles.samples = samples
    scene.cycles.use_denoising = True
    scene.cycles.use_adaptive_sampling = samples >= 32
    scene.cycles.adaptive_threshold = .012
    scene.cycles.adaptive_min_samples = 16
    if sys.platform == "darwin":
        prefs = bpy.context.preferences.addons["cycles"].preferences
        if any(d.type == "METAL" for d in prefs.get_devices_for_type("METAL")):
            prefs.compute_device_type = "METAL"
            scene.cycles.device = "GPU"
    scene.render.resolution_percentage = 100
    scene.render.resolution_x = 3840
    scene.render.resolution_y = 932
    scene.render.image_settings.file_format = "PNG"
    scene.render.image_settings.color_mode = "RGB"
    scene.render.image_settings.color_depth = "8"
    scene.view_settings.view_transform = "AgX"
    scene.view_settings.look = "AgX - Medium High Contrast"
    lens(scene, rain)
    weather(rain)
    return scene


def read_png(path):
    src = oiio.ImageInput.open(str(path))
    check(src is not None, f"Unreadable {path}")
    data = src.read_image(format=oiio.UINT8)
    src.close()
    return data


def photograph(folder, path, rain, draft=False, samples=64):
    scene = cycles(rain, samples)
    scene.render.resolution_percentage = 50 if draft else 100
    m, pal = Cast(), palette(rain)
    for x, tile in zip(CENTRES, TILES):
        shader = sample_shader(folder, tile, rain)
        h = decode_webp(folder / filenames(tile, tile.size)[-1])[:, :, 3].astype("f") / 255
        model = tile_slab if rain else globe
        model(tile, shader, x, h, 216 if draft else 410)
        if rain:
            beads(m, tile, x, h, pal)
    set_dressing(m, pal, rain)
    scene.render.filepath = str(path)
    bpy.ops.render.render(write_still=True)
    return read_png(path)


def label(art, text, origin, size, ink, serif=False, tracking=0., center=False):
    """Render the plate type with Blender's font engine at double resolution."""
    root = Path("/System/Library/Fonts/Supplemental")
    path = root / ("Baskerville.ttc" if serif else "Arial Bold.ttf")
    font = blf.load(str(path)) if path.exists() else 0
    blf.size(font, size * 2)
    span = [blf.dimensions(font, ch)[0] + tracking * 2 for ch in text]
    width = round(sum(span) / 2)
    buf = imbuf.new((width * 2 + 32, size * 4))
    with blf.bind_imbuf(font, buf):
        blf.color(font, 1, 1, 1, 1)
        pos = 16.
        for char, advance in zip(text, span):
            blf.position(font, round(pos), size, 0)
            blf.draw_buffer(font, char)
            pos += advance
    with buf.with_buffer() as data:
        mask = halve(np.array(data)[::-1, :, 3]) / 255
    if font:
        blf.unload(str(path))
    x, y = origin
    x -= 8 + (width // 2 if center else 0)
    y -= round(1.5 * size)
    a, b = max(0, y), min(len(art), y + len(mask))
    region = art[a:b, x:x + width + 16]
    check(region.shape[:2] == (b - a, width + 16), f"Caption exceeds frame: {text}")
    region[:] = tint(region, ink, mask[a - y:b - y])
    return width


def emblem(art, cx, cy, r, kind):
    """A twelve-ray bell sun, a cut crescent or a diamond separator."""
    h = r + 2
    y, x = np.indices((h * 2, h * 2), "f") + .5 - h
    radius = np.hypot(x, y)
    angle = np.arctan2(y, x)
    if kind == "moon":
        mask = sat(r - radius) * sat(np.hypot(x - r * .36, y + r * .29) - r * .859)
        star = sat(r * .33 - abs(x - .46 * r) * 1.7 - abs(y + .37 * r))
        mask = np.maximum(mask, star)
    elif kind == "diamond":
        mask = sat(r - np.abs(x) - np.abs(y))
    else:
        wedge = np.abs((angle / tau * 12 + .5) % 1 - .5)
        reach = r * (.89 + .11 * np.cos(angle * 4))
        ray = sat(reach - radius - wedge * (r * 1.48)) * sat(radius - .55 * r)
        rim = sat(1.42 - abs(radius - r * .449))
        core = sat(r * .299 - radius)
        if kind == "seal":
            core = sat(.34 * r - abs(x) * 1.47 - abs(y))
            rim += .58 * sat(1. - abs(radius - r * .735))
        mask = sat(core + rim + ray)
    area = art[cy - h:cy + h, cx - h:cx + h]
    tint_code = "9bdced" if kind == "moon" else "efc77a"
    area[:] = tint(area, tint_code, mask)


def art_direction(day, night):
    """Compose the two Cycles exposures and type rail at 1920 by 1080."""
    x = np.broadcast_to(np.arange(1920, dtype="f"), (1080, 1920))
    art = tint(rgb("071825"), "17444b", .75 * np.exp(-((x - 562) / 639)**2))
    art += np.random.default_rng(3123).normal(0, .0031, x.shape).astype("f")[..., None]
    art[86:552], art[614:] = day, night
    for line in (84, 552, 613):
        art[line] = rgb("c69751")
    emblem(art, 64, 42, 34, "seal")
    label(art, "Dawnbreak Isle", (117, 58), 48, "fff0cf", True)
    art[23:63, 463:464] = rgb("c39651")
    label(art, "SOLVANE", (499, 36), 15, "e6c27a", tracking=4)
    label(art, "SUN-INK CINEMA  4K", (499, 61), 15, "f3e5cc", tracking=2)
    art[42, 740:1224] = rgb("99764a")
    emblem(art, 982, 42, 7, "diamond")
    emblem(art, 1281, 42, 16, "sun")
    label(art, "GOLDEN SUNLIGHT", (1313, 48), 16, "f3ce87", tracking=1.6)
    emblem(art, 1563, 42, 13, "moon")
    label(art, "LANTERN NIGHT RAIN", (1597, 48), 16, "a9d8e6", tracking=1.6)
    for k, tile in enumerate(TILES):
        center = 960 + round(CENTRES[k] * 181.6)
        label(art, tile.label.title(), (center, 593), 31, "f7e7c7", True, center=True)
        if k:
            emblem(art, center - 231, 583, 6, "diamond")
    return unorm(art)


def exposure(render, night):
    light = linear(render.astype("f") / 255)
    if len(render) == 932:
        light = halve(light)
    lum = light @ np.array([.38, .51, .11], "f")
    # Preserve the lantern's bright core during the half-stop night grade.
    adapt = ease(.28, .79, lum)
    exposure_scale = .635 if night else 1.103
    light *= mix(exposure_scale, 1., adapt)[..., None]
    bright = ease(.51 if night else .624, .88, lum)
    scattered = footprint_filter(bright, (1, 2, 4, 8, 8))
    glow = scattered * .29 + footprint_filter(scattered, (16, 16, 32, 32)) * .64
    light += glow[..., None] * np.array([1., .42, .097], "f") * (1.68 if night else .57)
    return srgb(light)


def compose(day, night, dest):
    art = art_direction(exposure(day, False), exposure(night, True))
    dest.write_bytes(png(art))
    check(np.array_equal(art, read_png(dest)), "Showcase encode error")


def studio(folder, dest):
    with tempfile.TemporaryDirectory(dir=folder) as temp:
        path = Path(temp) / "cycles.png"
        day = photograph(folder, path, False)
        night = photograph(folder, path, True)
        compose(day, night, dest)
    print(dest.name, "1920x1080 RGB", dest.stat().st_size, "bytes", flush=True)


# Command entry points. Promote only after the staged pack and studio pass.


def check_code():
    source = SOURCE.read_text()
    lengths = [node.end_lineno - node.lineno + 1 for node in ast.walk(ast.parse(source))
               if isinstance(node, (ast.FunctionDef, ast.AsyncFunctionDef))]
    dashes = sum(source.count(chr(c)) for c in (8211, 8212))
    print("Functions", len(lengths), "longest", max(lengths), "forbidden dashes", dashes)
    check(max(lengths) <= 85 and dashes == 0, "Code ratchet")


def check_studio(path):
    art = read_png(path)
    check(art.shape == (1080, 1920, 3), "Expected RGB showcase at 1920x1080")
    for start in range(0, 1920, 480):
        day = art[120:493, start + 80:start + 400]
        wet = art[712:1020, start + 80:start + 400]
        check(min(day.std(), wet.std()) > 18 and day.mean() > wet.mean(), "Studio exposure")
    print("Showcase", art.shape, path.stat().st_size, "bytes", flush=True)


def rebuild(temp, preview_only):
    stage, delivery = temp / "pack", temp / "delivery"
    stage.mkdir()
    delivery.mkdir()
    if preview_only:
        audit(PACK)
    else:
        bake_maps(stage)
        audit(stage, create=True, delivery=delivery)
    result = temp / PREVIEW.name
    studio(PACK if preview_only else stage, result)
    check_studio(result)
    if not preview_only:
        for path in sorted(stage.iterdir()):
            if path.name != MANIFEST.name:
                path.replace(PACK / path.name)
        (stage / MANIFEST.name).replace(MANIFEST)
    result.replace(PREVIEW)


def check_inventory(folder):
    """Prevent old deliveries, editor files or abandoned work from evading the cap."""
    permitted = {MANIFEST.name}
    for tile in TILES:
        for size in {512, 2048, tile.size}:
            permitted.update(filenames(tile, size))
        permitted.update(f"{tile.key}_1k_{role}.ktx2" for role in ("pigment_xy", "ormh"))
    for path in folder.iterdir():
        # The independent world detail release owns this directory and its own byte cap.
        if path.name == "world" and path.is_dir() and not path.is_symlink() and (path/"manifest.json").is_file():
            continue
        check(path.name in permitted and path.is_file() and not path.is_symlink(),
              f"Unexpected pack entry {path.name}. Move it outside the runtime directory.")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    modes = parser.add_mutually_exclusive_group()
    for flag in ("verify", "verify-delivery", "preview", "stage-cdn"):
        modes.add_argument("--" + flag, action="store_true")
    args = parser.parse_args(sys.argv[sys.argv.index("--") + 1:] if "--" in sys.argv else [])
    check_code()
    if PACK.exists():
        check_inventory(PACK)
    if args.verify:
        audit(PACK)
        check_studio(PREVIEW)
        return
    check(bpy.app.version == (5, 3, 1), "Use Blender 5.3.1")
    check(subprocess.check_output(["cwebp", "-version"]).startswith(b"1.6.0"), "Use libwebp 1.6.0")
    PACK.mkdir(exist_ok=True)
    with tempfile.TemporaryDirectory(dir=PACK) as work:
        temp = Path(work)
        if args.verify_delivery or args.stage_cdn:
            delivery = temp / "delivery"
            delivery.mkdir()
            audit(PACK, delivery=delivery)
            check_studio(PREVIEW)
            if args.stage_cdn:
                check(not (PACK / "delivery").exists(), "Move prior delivery before staging")
                delivery.rename(PACK / "delivery")
            return
        rebuild(temp, args.preview)


if __name__ == "__main__":
    main()
