"""Dawnbreak Isle | bake the four nature maps and photograph a miniature in Cycles.

Blender 5.3.1, background mode. PNG rows start at the top. Tangents use OpenGL
(+Y up). With the texture uploaded bottom row first, use a bottom-left UV origin
and swap the atlas rows. Sample at quadrant_origin + .01 + .48 * fract(uv).
The outer eight pixels are periodic copies, including the corners. Limit the
sampler to mip 3 for isolated quadrants and take derivatives before fract().
"""
import ast
import random
import struct
import sys
import zlib
from math import cos, pi, sin, sqrt, tau
from pathlib import Path

import blf
import bpy
import imbuf
import numpy as np
import OpenImageIO as oiio
from mathutils import Vector

OUT = Path(__file__).resolve().parents[2] / "assets/runtime/textures"
SHEET = OUT / "nature_v2_showcase.png"
MAPS = ("terrain_albedo", "terrain_normal_ao", "cloud_mist", "vfx_sprites")
BUDGET = 1_677_721
PAD = 8
N = 512 - 2 * PAD
Y, X = np.indices((N, N), dtype="f")


def sat(x):
    return np.clip(x, 0, 1)


def smooth(a, b, x):
    t = sat((x - a) / (b - a))
    return t * t * (3 - 2 * t)


def mix(a, b, f):
    return a * (1 - f) + b * f


def rgb(code):
    return np.array(tuple(bytes.fromhex(code)), "f")


def tint(a, b, f):
    return mix(a, rgb(b), f[..., None])


def ramp(stops, value, steps=30):
    lut = np.array([rgb(c) for c in stops])
    u = np.rint(sat(value) * steps) * ((len(lut) - 1) / steps)
    i = np.minimum(u.astype(int), len(lut) - 2)
    return mix(lut[i], lut[i + 1], (u - i)[..., None])


def noise(seed, width, height=None, n=N):
    """Toroidal Gaussian fields. Width and height control the brush footprint."""
    rng = np.random.default_rng(seed)
    y = np.fft.fftfreq(n)[:, None] * (height or width)
    x = np.fft.rfftfreq(n) * width
    spectrum = np.fft.rfft2(rng.standard_normal((n, n)))
    result = np.fft.irfft2(spectrum * np.exp(-5 * (x * x + y * y)), s=(n, n))
    return ((result - result.mean()) / result.std()).astype("f")


def fbm(seed, radius, count=4, n=N):
    return sum(.54**i * noise(seed + i, radius / 2**i, n=n) for i in range(count))


def cells(seed, x, y, cols, rows):
    """Distance to the first two jittered sites, in cell units."""
    jitter = np.random.default_rng(seed).uniform(.08, .92, (rows, cols, 2))
    x, y = x * (cols / N), y * (rows / N)
    i, j = np.floor(x).astype(int), np.floor(y).astype(int)
    a = b = 9.
    for u in (-1, 0, 1):
        for v in (-1, 0, 1):
            dx, dy = jitter[(j + v) % rows, (i + u) % cols].transpose(2, 0, 1)
            d = (x - i - u - dx)**2 + (y - j - v - dy)**2
            a, b = np.minimum(a, d), np.minimum(b, np.maximum(a, d))
    return np.sqrt(a), np.sqrt(b)


def dab(layers, x, y, length, width, angle, bend, tip, values):
    """Curve a tapered brush stroke and paint its pigment and height together."""
    radius = int(length * .6 + width + abs(bend) + 2)
    j, i = np.mgrid[-radius:radius + 1, -radius:radius + 1]
    i, j = i + int(x), j + int(y)
    u = ((i - x) * cos(angle) + (j - y) * sin(angle)) / length + .5
    v = (j - y) * cos(angle) - (i - x) * sin(angle) - bend * u**2
    span = width * np.sqrt(sat(4 * u * (1 - u))) * (1 - tip * u)
    alpha = sat(span - np.abs(v) + .5) * sat(1.3 - np.abs(u - .5) * 2.5) * 1.65
    valid = (u > 0) & (u < 1) & (alpha > 0)
    idx = (j[valid] % N, i[valid] % N)
    for layer, (start, delta) in zip(layers, values):
        layer[idx] = mix(layer[idx], start + u[valid] * delta, sat(alpha[valid]))


def sward():
    seed = random.Random(1902)
    rand = seed.uniform
    light = fbm(4, 97) * .112 + noise(99, 22) * .061
    soil = noise(10, 52) + noise(7, 16) * .27
    pigment = .42 + light + fbm(11, 9, 3) * .064
    height = 1.4 * pigment + noise(23, 8) * .21
    for _ in range(1780):
        x, y = seed.randrange(N), seed.randrange(N)
        phi = -1.15 + .46 * soil[y, x] + rand(-.65, .65)
        base = .34 + light[y, x] + rand(-.16, .15)
        for k in (-1, 0, 1):
            angle = phi + k * rand(.25, .6)
            size = rand(6, 21)
            dab((pigment, height), x + .42 * size * cos(angle), y + .42 * size * sin(angle),
                size, rand(1.5, 3.8), angle, rand(-3, 3), .87,
                ((base, rand(.15, .41)), (base * 1.35, rand(.32, 1.1))))
    colors = ramp(["254e41", "397453", "689745", "a7bc52", "e2d77a"], pigment)
    dry = smooth(1.45, 2.55, soil) * smooth(.54, .12, pigment)
    colors = tint(colors, "9e693c", np.round(dry * 4) * .18)
    return height, colors


def meadow():
    height, colors = sward()
    seed = random.Random(330)
    rand = seed.uniform
    leaf = np.zeros_like(height)
    blossom = leaf.copy()
    for _ in range(43):
        x, y = rand(0, N), rand(0, N)
        for _ in range(seed.randrange(2, 7)):
            a, b = x + rand(-21, 21), y + rand(-21, 21)
            phase = rand(0, tau)
            shade = rand(.48, .98)
            for k in range(3):
                phi = phase + k * tau / 3
                dab((leaf, height), a + 3 * cos(phi), b + 3 * sin(phi),
                    6.7, rand(2.4, 3.5), phi, .4, .04, ((shade - .33, .39), (1.1, .6)))
    greens = ramp(["1d5742", "45904b", "c6dc6b"], leaf, 22)
    colors = mix(colors, greens, sat(leaf * 2.5)[..., None])
    for _ in range(26):
        x, y = rand(0, N), rand(0, N)
        for _ in range(seed.randrange(2, 6)):
            a, b = x + rand(-24, 24), y + rand(-19, 19)
            size = rand(1.15, 2.85)
            shade = seed.choice((.65, 1, 1))
            for k in range(5):
                phi = k * tau / 5 + x
                dab((blossom, height), a + size * cos(phi), b + size * sin(phi),
                    size * 1.65, size * .63, phi, 0, .1, ((shade, 0), (1.9, .18)))
            dab((blossom, height), a, b, size * 1.55, size * .68, 0, 0, 0,
                ((.36, 0), (2.31, 0)))
    petals = ramp(["b65c19", "ffbc2f", "ffe87d", "fffce2"], blossom, 24)
    return height, colors, np.dstack((petals, sat(blossom * 3) * 255))


def masonry(x, y, counts, seed, stagger=.5):
    """Running bond with varied widths, offset courses and clipped corners."""
    rng = np.random.default_rng(seed)
    depth = N / len(counts)
    row = np.floor(y / depth).astype(int) % len(counts)
    dy = np.minimum(y % depth, depth - y % depth)
    dx, block = np.zeros_like(x), np.zeros_like(x)
    for i, count in enumerate(counts):
        here = row == i
        pitch = N / count
        breaks = (np.arange(count) + rng.uniform(-.135, .135, count)) * pitch
        along = (x[here] + stagger * pitch * (i % 2) - breaks[0]) % N
        edges = np.append(breaks - breaks[0], N)
        col = np.searchsorted(edges[1:], along).clip(0, count - 1)
        dx[here] = np.minimum(along - edges[col], edges[col + 1] - along)
        block[here] = rng.uniform(-1, 1, count)[col]
    return dx, dy, block, row


def travertine():
    weather = fbm(89, 49)
    pits = fbm(36, 6, 3)
    x = X + .94 * fbm(42, 47) + .35 * pits
    y = Y + .8 * fbm(27, 38) + .34 * noise(55, 3)
    dx, dy, stone, _ = masonry(x, y, (4, 3, 4, 3, 4), 120)
    chips = np.maximum(0, .93 * pits + weather * .31 - .45)
    d = np.minimum(np.minimum(dx, dy), .707 * (dx + dy - 7)) - 1.3 * chips
    face = smooth(1.2, 8, d)
    bevel = smooth(1.05, 3.7, d)
    seam = smooth(2.65, .65, d)
    vein = np.abs(fbm(74, 59, 5) + .48 * weather)
    lime = smooth(.094, .01, vein) * smooth(.42, 1.43, weather)
    grain = noise(201, 31, 6) + .52 * noise(202, 7, 2.5)
    pits = smooth(2.03, 3.6, pits + .27 * grain)
    wear = smooth(5, 26, d)
    height = (2.1 + .28 * stone) * face + 1.68 * bevel + .23 * weather
    height += .11 * grain * (1 - .63 * wear) + .24 * lime - pits * .54
    light = .51 + .19 * stone + .064 * weather + grain * .032 + lime * .21 - .24 * pits
    colors = ramp(["ae8059", "d3ac7f", "e7c89e", "efdbb9", "fff5d8"],
                  light + .085 * wear + .14 * (bevel - face))
    mortar = ramp(["655039", "8f7657", "c1aa82"], .48 + .16 * grain, 23)
    colors = mix(colors, mortar, (1 - .67 * bevel - .33 * face)[..., None])
    moss = smooth(.5, 1.86, noise(232, 34) + .29 * grain) * sat(seam + .49 * (1 - face))
    lichen = np.broadcast_to(rgb("63753c"), colors.shape)
    return height + .74 * moss, colors, np.dstack((lichen, np.round(moss * 8) * (255 / 8)))


def strata():
    deep = fbm(59, 105, 5)
    grit = fbm(48, 9, 3)
    grit2 = noise(51, 24, 4)
    fold = 9.5 * deep + 2.4 * fbm(199, 27) + .55 * grit
    x = X + 16 * np.sin(tau * Y / N) + 6 * fbm(128, 40, 5) + 1.3 * grit
    y = Y + fold
    dx, dy, block, row = masonry(x, y, (4, 6, 3, 5, 4, 5), 77)
    d1, d2 = cells(245, x + 7 * deep, y, 5, 12)
    crack = smooth(.043, 0, d2 - d1) * smooth(.04, 1.12, deep + grit * .24)
    fault = dx - 1.1 * grit - .25 * dy
    joint = smooth(2.6, .2, dx) * smooth(-1.28, .4, deep + .6 * grit2)
    shelf = np.minimum(dy, .72 * (dy + dx) - 6) + 1.2 * grit2
    bed = smooth(-1, 12, shelf)
    split = smooth(-3, 10, fault)
    phase = tau * (y * 17 / N + .18 * deep + .043 * grit)
    flakes = np.sin(phase) + .46 * np.sin(phase * 2) + .39 * grit2
    band = smooth(-.24, -.82, flakes)
    cold = np.array([.03, .4, .84, .05, .25, .75])[row]
    pigment = .64 + block * .12 + deep * .082 + flakes * .073 + .038 * grit - cold * .31
    pigment += .12 * smooth(17, 7, shelf) - .41 * (1 - bed) - .23 * (1 - split)
    height = bed * (5.8 + block * 1.5 - cold) + 2.5 * split + 1.31 * deep
    height += .73 * flakes - .73 * band + .16 * grit - 2.4 * joint - 1.71 * crack
    colors = ramp(["303c46", "606571", "9c8b7b", "cb9e71", "edc789", "f9dfa6"],
                  pigment - .34 * joint - .23 * crack)
    growth = fbm(901, 34) + grit * .38
    moss = smooth(.31, 1.44, growth) * smooth(18, 5, np.abs(shelf - 4))
    leaves = ramp(["24453a", "357152", "88a93d", "c4c557"], .34 + .18 * grit + .21 * bed, 28)
    return height + moss * 1.31, colors, np.dstack((leaves, np.rint(moss * 8) * (255 / 8)))


def cedar():
    rng = np.random.default_rng(42)
    warp = noise(456, 56, 13)
    y = Y + .7 * warp + .22 * noise(457, 12, 4)
    pitch = N / 7
    row = (y // pitch).astype(int) % 7
    cut = rng.uniform(0, N, 7)[row]
    side = y % pitch - pitch / 2
    across = (X - cut + N / 2) % N - N / 2
    dy, dx = pitch / 2 - np.abs(side), np.abs(across)
    d = np.minimum(dy, dx + .27 * noise(462, 4))
    joint = smooth(1.3, 3.15, d)
    face = smooth(1.55, 6.8, d)
    flowing = noise(6, 70, 13)
    rings = 0
    knot = 0
    curve = side + 1.72 * warp + 2.3 * flowing
    for _ in range(2):
        u = (X - rng.uniform(0, N, 7)[row] + N / 2) % N - N / 2
        v = side + rng.uniform(-13, 13, 7)[row]
        r = np.hypot(u * .49, v) + .49 * warp
        rings += smooth(20, 6, r) * np.sin(r * 1.59)
        knot += smooth(5, 1, r)
        curve -= v * np.exp(-.0025 * (u * u * .37 + v * v)) * 1.77
    phase = .82 * curve + .36 * noise(63, 24, 4)
    fiber = noise(413, 36, 1.7)
    veins = np.sin(phase) + .45 * np.sin(phase * 2) + .62 * fiber
    veins = .39 * veins + .61 * rings - .77 * smooth(.91, 1.67, -veins)
    fade = smooth(.31, 2.2, noise(327, 99, 12) + .35 * fiber)
    tone = rng.uniform(-.12, .13, 7)[row] + .57 + .063 * flowing + .097 * veins
    tone += .13 * fade + .23 * (joint - face) - .42 * knot
    colors = ramp(["61321e", "975027", "c47b3f", "e3a464", "f5cd92"], tone)
    colors = tint(colors, "dfc3a0", np.rint(fade * 5) / 13)
    colors = tint(colors, "482622", 1 - .65 * joint - .35 * face)
    height = 2.74 * joint + face * 1.86 + .24 * veins + .27 * flowing - .45 * knot
    radius = np.hypot(dx - 12, dy - 13)
    peg = smooth(4.1, 2.8, radius)
    iron = ramp(["333138", "736150", "bbb496"], .99 - radius * .21 + fiber * .09, 14)
    colors = tint(colors, "5e3a23", smooth(5, 3, radius))
    return height - .86 * smooth(5, 3, radius) + 1.42 * peg, colors, np.dstack((iron, peg * 255))


def relief(height, strength):
    """Sobel gradients, then an eight-direction horizon integral in texel units."""
    h = height * strength
    gradients = []
    for axis in (1, 0):
        slope = (np.roll(h, -1, axis) - np.roll(h, 1, axis)) * .125
        gradients.append(2 * slope + np.roll(slope, 1, 1 - axis) + np.roll(slope, -1, 1 - axis))
    dx, dy = gradients
    inv = 1 / np.sqrt(1 + dx * dx + dy * dy)
    occlusion = 0
    for i, j in ((1, 0), (0, 1), (1, 1), (-1, 1)):
        for sign in (-1, 1):
            horizon = 0
            for r in (1, 2, 4, 8, 15):
                delta = np.roll(h, (i * r * sign, j * r * sign), (0, 1)) - h
                horizon = np.maximum(horizon, delta / (sqrt(i * i + j * j) * r))
            occlusion += horizon / np.sqrt(1 + horizon * horizon)
    ao = np.clip(1 - occlusion * .19, .35, 1)
    return np.stack((.5 - .5 * dx * inv, .5 + .5 * dy * inv, ao), axis=-1) * 255


def wrap(data):
    # The .48 window sits 2.24 px inside the 496 px period. Match the
    # opposing filter footprints through mip 3, then ease into the interior.
    # Filter all pigment and vector layers in lockstep before quantization.
    weight = .5 * smooth(14, PAD, np.arange(14))[:, None, None]
    data = data.copy()
    for view in (data, data.transpose(1, 0, 2)):
        a = view[:14].copy()
        b = view[:-15:-1].copy()
        view[:14] = mix(a, b, weight)
        view[:-15:-1] = mix(b, a, weight)
    return np.pad(data, ((PAD, PAD), (PAD, PAD), (0, 0)), mode="wrap")


def terrain():
    albedo = np.empty((1024, 1024, 3), "f")
    glaze = np.empty((1024, 1024, 4), "f")
    normal = np.empty_like(albedo)
    for k, (painter, strength) in enumerate(zip((meadow, travertine, strata, cedar), (.83, 1, .84, 1))):
        height, color, accents = painter()
        x, y = 512 * (k % 2), 512 * (k // 2)
        # Place UV cuts in low-gradient regions away from nails and flower heads.
        shift = ((-151, -16), (-357, -317), (-40, -215), (-468, -277))[k]
        albedo[y:y + 512, x:x + 512] = wrap(np.roll(color, shift, (0, 1)))
        glaze[y:y + 512, x:x + 512] = wrap(np.roll(accents, shift, (0, 1)))
        normal[y:y + 512, x:x + 512] = wrap(np.roll(relief(height, strength), shift, (0, 1)))
    return pigment_bake(albedo, glaze), normal


def cloud_bank():
    n = 512
    # Build billows from the upper envelope of domes, blending smaller
    # turrets into their sunward shoulders. Warp in both directions.
    y, x = np.indices((n, n), dtype="f")
    x += 6 * fbm(18, 55, n=n)
    y += 5 * fbm(28, 48, n=n)
    veil = noise(457, 96, 38, n=n) + .36 * fbm(400, 40, n=n)
    rng = random.Random(590)
    field = np.zeros_like(y) - 2
    for _ in range(13):
        cx, cy = rng.uniform(0, n), rng.uniform(0, n)
        size = rng.uniform(52, 94)
        for k in range(8):
            radius = size if not k else rng.uniform(23, 55)
            u = (x - cx + rng.uniform(-size, size) + 256) % n - 256
            v = (y - cy + rng.uniform(-44, 44) + 256) % n - 256
            h = (1 - np.hypot(u * .81, v) / radius) * radius / 69
            field = np.maximum(field, h) + .07 * sat(1 - np.abs(h - field) / .28)**2
    h = field + .17 * veil
    alpha = smooth(-.29, .41, h) + .21 * smooth(-.3, 1.6, veil)
    shade = .41 + .33 * h + .079 * veil
    for dist, power in ((6, .35), (17, .24), (43, .14)):
        offset = (dist, int(dist * .62))
        shade += power * (field - np.roll(field, offset, (0, 1)))
    for channel in (shade, alpha):
        channel[0] = channel[-1] = (channel[0] + channel[-1]) * .5
        channel[:, 0] = channel[:, -1] = (channel[:, 0] + channel[:, -1]) * .5
    colors = ramp(["78b7ca", "a6d9df", "d3ecec", "fff9df", "fffefa"], shade, 108)
    return np.dstack((colors, np.rint(sat(alpha) * 127) * (255 / 127)))


def sprite(color, alpha, r):
    return np.dstack((color, sat(alpha) * smooth(.96, .81, r) * 255))


def sprites():
    y, x = (np.indices((128, 128), dtype="f") - 63.5) / 64
    r = np.hypot(x, y)
    angle = np.arctan2(y, x)
    halo = np.exp(-3.85 * r) + .23 * np.exp(-9 * r * r)
    star = np.exp(-np.abs(x * y) * 281 - r * 4)
    glow = sprite(ramp(["ff8213", "ffbc2d", "fff898", "ffffff"], halo + .29 * star),
                  halo + star * .47, r)
    u, v = .788 * x - .616 * y, .616 * x + .788 * y
    v += .61 * u**2 - .11
    t = sat(.5 + u * .65)
    width = np.sqrt(sat(1 - (u * 1.28)**2)) * (.092 + .37 * t)
    edge = width - np.abs(v) - smooth(.57, .81, u) * .17 * np.exp(-(v * 10)**2)
    fold = v - .11 * np.sin(u * 4)
    light = .34 + .29 * t - v * .86 + .21 * smooth(.04, -.03, fold)
    light += .26 * smooth(.064, .01, edge) + .12 * np.exp(-np.abs(fold) * 58)
    coral = ramp(["932642", "dc3751", "ff6863", "ffaea0", "ffe3bd"], light)
    petal = sprite(coral, smooth(-.012, .012, edge) * smooth(.793, .765, np.abs(u)), r)
    wisps = fbm(67, 24, n=128) * .131
    mist = smooth(.92, .13, np.hypot(x * .88, y - .11 * np.cos(x * 5)) + wisps)
    spray = np.zeros_like(x)
    rng = random.Random(430)
    for _ in range(58):
        a, b = rng.uniform(-.89, .89), rng.uniform(-.89, .89)
        d = np.hypot(x - a, (y - b) * .7)
        spray = np.maximum(spray, smooth(rng.uniform(.016, .055), 0, d))
    puff = sprite(ramp(["83c8de", "c0f1f6", "ffffff"], mist + spray - y * .48), .91 * mist + spray, r)
    r1 = r + .017 * np.sin(7 * angle) + .008 * np.sin(13 * angle)
    lace = .5 + .5 * np.sin(angle * 5 + np.cos(angle * 11))
    ring = np.exp(-((r1 - .674) / (.017 + lace * .027))**2)
    ring += np.exp(-((r1 - .733) * 76)**2) * (1 - lace) + .39 * spray * smooth(.64, .77, r)
    foam = .47 * np.exp(-((r1 - .62) * 13)**2) + .46 * np.exp(-((r - .47) * 49)**2) * lace
    ripple = sprite(ramp(["5dbeda", "a5f4fc", "ffffff"], ring + foam), ring + foam, r)
    return np.vstack((np.hstack((glow, petal)), np.hstack((puff, ripple))))


def byte(data):
    return np.clip(np.rint(data), 0, 255).astype(np.uint8)


def png_chunk(tag, payload):
    return struct.pack(">I", len(payload)) + tag + payload + struct.pack(">I", zlib.crc32(tag + payload))


def png(data, srgb):
    """Write straight alpha, truecolor PNG. Pick the best lossless scanline predictor."""
    h, w, c = data.shape
    header = struct.pack(">2I5B", w, h, 8, 2 if c == 3 else 6, 0, 0, 0)
    prefix = b"\x89PNG\r\n\x1a\n" + png_chunk(b"IHDR", header)
    if srgb:
        prefix += png_chunk(b"sRGB", b"\0")
    left = np.pad(data[:, :-1], ((0, 0), (1, 0), (0, 0))).astype("i2")
    up = np.pad(data[:-1], ((1, 0), (0, 0), (0, 0))).astype("i2")
    prior = np.pad(left[:-1], ((1, 0), (0, 0), (0, 0)))
    a, b = np.abs(up - prior), np.abs(left - prior)
    d = np.abs(left + up - 2 * prior)
    paeth = np.where((a <= b) & (a <= d), left, np.where(b <= d, up, prior))
    best = None
    for tag, predictor in ((0, 0), (1, left), (2, up), (4, paeth)):
        scan = np.empty((h, w * c + 1), np.uint8)
        scan[:, 0] = tag
        scan[:, 1:] = (data - predictor).reshape(h, -1)
        packed = zlib.compress(scan, 9)
        if best is None or len(packed) < len(best):
            best = packed
    return prefix + png_chunk(b"IDAT", best) + png_chunk(b"IEND", b"")


def bake():
    OUT.mkdir(exist_ok=True)
    colors, vectors = terrain()
    step = np.array([255 / 22, 255 / 22, 11])
    packed = np.round((vectors - 255) / step) * step + 255
    packed[:, :, 2] = np.maximum(90, packed[:, :, 2])
    data = [colors, packed, cloud_bank(), sprites()]
    for name, pixels in zip(MAPS, data):
        blob = png(byte(pixels), name != MAPS[1])
        (OUT / (name + ".png")).write_bytes(blob)
        print(name, len(blob), flush=True)



def actor(name, data, at=(0, 0, 0)):
    item = bpy.data.objects.new(name, data)
    bpy.context.scene.collection.objects.link(item)
    item.location = at
    return item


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

    def channel(self, data, name):
        tex = bpy.data.images.new(name, 1024, 1024, float_buffer=True, is_data=True)
        tex.alpha_mode = "CHANNEL_PACKED"
        buffer = np.ones((1024, 1024, 4), "f")
        buffer[:, :, :data.shape[2]] = data[::-1] / 255
        tex.pixels.foreach_set(buffer.ravel())
        return self.node("TexImage", image=tex, interpolation="Closest").node.outputs


def pigment_bake(base, glaze):
    """Bake the pigment and the masking pass (flowers, lichen, iron) without lighting."""
    bpy.ops.wm.read_factory_settings(use_empty=True)
    scene = bpy.context.scene
    scene.render.engine = "CYCLES"
    scene.cycles.samples = 1
    scene.cycles.use_denoising = False
    bpy.ops.mesh.primitive_plane_add()
    plate = bpy.context.object
    shader = Shader("Enamel over stone and fibre")
    plate.data.materials.append(shader.mat)
    a = shader.channel(base, "Ground")
    b = shader.channel(glaze, "Detail")
    pigment = shader.node("MixRGB", b["Alpha"], a["Color"], b["Color"])
    emit = shader.node("Emission", pigment)
    shader.connect(shader.tree.nodes["Material Output"].inputs["Surface"], emit)
    target = bpy.data.images.new("Albedo", 1024, 1024, float_buffer=True, is_data=True)
    shader.tree.nodes.active = shader.node("TexImage", image=target).node
    bpy.ops.object.bake(type="EMIT", margin=0)
    pixels = np.empty((1024, 1024, 4), "f")
    target.pixels.foreach_get(pixels.ravel())
    result = pixels[::-1, :, :3] * 255
    residual = np.max(np.abs(result - mix(base, glaze[:, :, :3], glaze[:, :, 3:] / 255)))
    print("Cycles pigment bake maximum residual", residual, flush=True)
    assert residual < .01
    return result


def read_png(path):
    options = oiio.ImageSpec()
    options.attribute("oiio:UnassociatedAlpha", 1)
    src = oiio.ImageInput.open(str(path), options)
    data = src.read_image(format=oiio.UINT8)
    src.close()
    return data


def difference(a, b):
    return int(np.abs(a.astype("i2") - b).max())


def mip_edges(tile):
    """Check all four bilinear taps at the two UV limits on both axes."""
    errors = []
    for level in range(4):
        size = tile.shape[0]
        start = int(.01 * size * 2 - .5)
        end = size - start
        assert 0 <= start and start + 1 < size
        errors.append(max(difference(a[start:start + 2], a[end - 2:end][::-1])
                          for a in (tile, tile.transpose(1, 0, 2))))
        half = size // 2
        tile = byte(tile.reshape(half, 2, half, 2, 3).mean(axis=(1, 3)))
    return errors


def seams(data):
    errors = []
    for y in (0, 512):
        for x in (0, 512):
            q = data[y:y + 512, x:x + 512]
            inner = q[PAD:-PAD, PAD:-PAD]
            gutter = difference(q, np.pad(inner, ((PAD, PAD), (PAD, PAD), (0, 0)), mode="wrap"))
            errors.append((gutter, *mip_edges(q)))
    print("TL TR BL BR (gutter, mip 0, 1, 2, 3) max deltas", errors)
    assert not np.any(errors)


def verify():
    code = Path(__file__).read_text()
    lengths = [n.end_lineno - n.lineno + 1 for n in ast.walk(ast.parse(code))
               if isinstance(n, (ast.FunctionDef, ast.AsyncFunctionDef))]
    dashes = sum(code.count(chr(c)) for c in (8211, 8212))
    print("Functions", len(lengths), "longest", max(lengths), "forbidden dashes", dashes)
    assert not dashes and max(lengths) <= 85
    total = 0
    maps = []
    for name, size, channels in zip(MAPS, (1024, 1024, 512, 256), (3, 3, 4, 4)):
        path = OUT / (name + ".png")
        count = path.stat().st_size
        data = read_png(path)
        print(path.name, data.shape, count, "bytes")
        assert data.shape == (size, size, channels)
        header = path.read_bytes()[:45]
        assert header[24:26] == bytes((8, 2 if channels == 3 else 6))
        assert (b"sRGB" in header) == (name != MAPS[1])
        if size == 1024:
            seams(data)
        if name == MAPS[1]:
            ao = data[:, :, 2]
            length = np.linalg.norm(data[:, :, :2] / 127.5 - 1, axis=2)
            print("AO range", ao.min(), ao.max(), "max tangent XY length", length.max())
            assert ao.min() >= .35 * 255 and length.max() <= 1
        if name == MAPS[2]:
            errors = difference(data[0], data[-1]), difference(data[:, 0], data[:, -1])
            print("Cloud Y/X max deltas", errors)
            assert not any(errors) and np.ptp(data[:, :, 3]) == 255
        if name == MAPS[3]:
            assert not data[[0, 127, 128, 255], :, 3].any()
            assert not data[:, [0, 127, 128, 255], 3].any()
        total += count
        maps.append(data)
    print("Runtime bytes", total, "headroom", BUDGET - total, flush=True)
    assert total <= BUDGET
    return maps



# Cycles study. The studio reads the same PNG bytes as the runtime.
MEADOW, PATH, CLIFF, WOOD, PAINT, WATER, GLOW = range(7)
RNG = random.Random(19023)
rand, pick = RNG.uniform, RNG.choice


def ground_material(index, images):
    s = Shader(("Sun-dew", "Travertine", "Strata", "Cedar")[index])
    uv = s.node("UVMap", uv_map="World")
    fract = s.node("VectorMath", uv, operation="FRACTION")
    scaled = s.node("VectorMath", fract, (.48, .48, 0), operation="MULTIPLY")
    offset = (.01 + .5 * (index % 2), .51 - .5 * (index // 2), 0)
    coords = s.node("VectorMath", scaled, offset, operation="ADD")
    color, packed = [s.node("TexImage", coords, image=img) for img in images]
    channels = s.node("SeparateXYZ", packed).node.outputs
    ink = s.node("VertexColor", layer_name="Wash")
    shade = s.node("MixRGB", 1., color, channels[2], blend_type="MULTIPLY")
    lit = s.node("MixRGB", 1., shade, ink, blend_type="MULTIPLY")
    xy = s.node("CombineXYZ", channels[0], channels[1], .5)
    signed = s.node("VectorMath", xy, (.5, .5, .5), operation="SUBTRACT")
    squared = s.node("VectorMath", signed, signed, operation="DOT_PRODUCT").node.outputs["Value"]
    z = s.node("Math", s.node("Math", .25, squared, operation="SUBTRACT"), operation="SQRT")
    normal = s.node("CombineXYZ", channels[0], channels[1], s.node("Math", z, .5, operation="ADD"))
    tangent = s.node("NormalMap", 1., normal, space="TANGENT", uv_map="World")
    s.connect(s.surface.inputs["Base Color"], lit)
    s.connect(s.surface.inputs["Normal"], tangent)
    s.connect(s.surface.inputs["Roughness"], (.78, .48, .72, .59)[index])
    return s.mat


def studio_materials():
    images = [bpy.data.images.load(str(OUT / (name + ".png"))) for name in MAPS[:2]]
    images[1].colorspace_settings.name = "Non-Color"
    mats = [ground_material(i, images) for i in range(4)]
    for name, rough, emit in (("Gouache", .71, .028), ("Brook", .24, .26), ("Lanterns", .28, 4.8)):
        shader = Shader(name)
        ink = shader.node("VertexColor", layer_name="Wash")
        shader.connect(shader.surface.inputs["Base Color"], ink)
        shader.connect(shader.surface.inputs["Roughness"], rough)
        shader.connect(shader.surface.inputs["Emission Color"], ink)
        shader.connect(shader.surface.inputs["Emission Strength"], emit)
        mats.append(shader.mat)
    return mats


class Model:
    def __init__(self):
        self.vertices, self.faces, self.ids, self.uv, self.paint = [], [], [], [], []

    def face(self, points, color="ffffff", mat=PAINT, uv=None):
        k = len(self.vertices)
        self.vertices.extend(points)
        self.faces.append(tuple(range(k, k + len(points))))
        self.ids.append(mat)
        self.paint.extend([color] * len(points))
        self.uv.extend(uv if uv is not None else [(0, 0)] * len(points))

    def finish(self):
        mesh = bpy.data.meshes.new("Sun-Dew Brook")
        mesh.from_pydata(self.vertices, [], self.faces)
        mesh.update()
        for mat in studio_materials():
            mesh.materials.append(mat)
        mesh.polygons.foreach_set("material_index", np.asarray(self.ids, "i"))
        mesh.uv_layers.new(name="World").uv.foreach_set("vector", np.array(self.uv, "f").ravel())
        palette = {c: (*((rgb(c) / 255)**2.2), 1.) for c in set(self.paint)}
        paint = np.asarray([palette[c] for c in self.paint], "f")
        attr = mesh.color_attributes.new(name="Wash", type="FLOAT_COLOR", domain="CORNER")
        attr.data.foreach_set("color", paint.ravel())
        return actor("Dawnbreak Isle", mesh)


def beam(m, a, b, r, color, end=None, n=8):
    a, b = Vector(a), Vector(b)
    axis = (b - a).normalized()
    u = axis.orthogonal().normalized()
    v = axis.cross(u)
    unit = [u * cos(i * tau / n) + v * sin(i * tau / n) for i in range(n)]
    base = [a + p * r for p in unit]
    cap = [b + p * (r if end is None else end) for p in unit]
    for i in range(n):
        m.face([base[i - 1], base[i], cap[i], cap[i - 1]], color)
    m.face(cap, color)
    m.face(base[::-1], color)


def gem(m, pos, size, color, n=7, mat=PAINT, rough=.12):
    x, y, z = pos
    rx, ry, rz = size
    phase = rand(0, tau)
    last = []
    for high, radius in ((-.85, .56), (-.24, 1), (.48, .89), (.92, .48)):
        ring = []
        phase += .31
        for i in range(n):
            angle = phase + i * tau / n
            reach = radius * (1 + rand(-rough, rough))
            ring.append((x + rx * reach * cos(angle), y + ry * reach * sin(angle),
                         z + rz * (high + rand(-rough, rough))))
        if last:
            for i in range(n):
                m.face([last[i - 1], last[i], ring[i]], color, mat)
                m.face([ring[i], ring[i - 1], last[i - 1]], color, mat)
        else:
            m.face(ring[::-1], color, mat)
        last = ring
    m.face(last, color, mat)


def slab(m, x, y, z, w, d, depth, mat, color="ffffff", slope=0):
    bevel = min(.052, depth / 4)
    previous = []
    for inset, dz in ((.02, -depth), (0, -depth + bevel), (0, -bevel), (bevel, 0)):
        a, b = w / 2 - inset, d / 2 - inset
        pts = [(x + u, y + v, z + dz + slope * u) for u, v in ((-a, -b), (a, -b), (a, b), (-a, b))]
        if previous:
            for i in range(4):
                wall = [previous[i - 1], previous[i], pts[i], pts[i - 1]]
                m.face(wall, color, mat, [((u if i % 2 else v) / 2.6, h / 2.6) for u, v, h in wall])
        else:
            m.face(pts[::-1], color)
        previous = pts
    if mat == WOOD:
        uv = [(v / 2.38 + .29, -u / 2.38 + .14) for u, v, _ in pts]
    else:
        uv = [(u / 3.5 + .13, v / 3.5 + .4) for u, v, _ in pts]
    m.face(pts, color, mat, uv)


def land(x, y):
    step = min(1., max(0., (-x - 2.25) / 2.9))
    return .54 + step * 1.24 + .12 * sin(y * 2 + x) + .11 * cos(3 * y - x * 1.4) + .07 * y


def bank(side, t, s):
    x = side * (1.22 + 5.85 * t) + .27 * sin(5 * s + t * 9) + .13 * cos(19 * s + 5 * t)
    width = (3.17 + .86 * sin(t * pi)) * sqrt(1 - .91 * t**3) + .23 * sin(17 * t + side) + .12 * sin(34 * t)
    y = (2 * s - 1) * width + .28 * sin(t * 5 + side)
    return (x, y, land(x, y))


def cliffs(m, loop, center, size=1.):
    """Continuous perimeter UVs, recessed shelves and tapering island roots."""
    cx, cy = center
    n = len(loop)
    depths = [rand(.87, 1.09) for _ in loop]
    periods = [0]
    for i in range(1, n + 1):
        periods.append(periods[-1] + (Vector(loop[i % n]) - Vector(loop[i - 1])).length)
    periods = [p / periods[-1] * max(1, round(periods[-1] / 5.6)) for p in periods]
    last = loop
    for radius, low, color in ((1.008, -.14, "93b962"), (1., -.29, "dbbf84"),
                               (.985, -.92, "ffffff"), (.93, -1.02, "f4e3cd"),
                               (.954, -1.21, "ffffff"), (.89, -2.31, "dfdfef"),
                               (.68, -3.1, "bfc6da"), (.43, -4.01, "8796ac"), (.06, -4.7, "668093")):
        ring = []
        for i, (x, y, z) in enumerate(loop):
            jitter = rand(-.035, .035) * min(1, -low)
            r = radius + jitter
            h = z + size * low * depths[i]
            ring.append((cx + r * (x - cx), cy + r * (y - cy), h))
        for i in range(n):
            j = (i + 1) % n
            pts = [last[i], ring[i], ring[j], last[j]]
            tex = [(periods[k], p[2] / 5.6) for p, k in zip(pts, (i, i, i + 1, i + 1))]
            if low > -.2:
                m.face(pts, color)
            else:
                m.face(pts, color, CLIFF, tex)
        last = ring
    m.face(last[::-1], "526580")


def shore(m, side):
    n = 27
    grid = [[bank(side, i / n, j / n) for i in range(n + 1)] for j in range(n + 1)]
    for j in range(n):
        for i in range(n):
            a, b = grid[j], grid[j + 1]
            pts = [a[i], a[i + 1], b[i + 1], b[i]][::side]
            m.face(pts, "ffffff", MEADOW, [(x / 3.6, y / 3.6) for x, y, z in pts])
    loop = grid[0][:-1] + [row[-1] for row in grid[:-1]] + grid[-1][:0:-1] + [row[0] for row in grid[:0:-1]]
    cliffs(m, loop[::side], (side * 3.85, 0))

def deck(x):
    return .82 + .38 * (1 - (x / 2.21)**2)


def bridge(m):
    for i in range(-6, 7):
        x = i * .34
        slab(m, x, -.28, deck(x), .335, 1.84 + rand(-.03, .04), .23, WOOD, slope=-.155 * x)
    for side in (-1, 1):
        y = -.28 + side * .83
        for i in range(-6, 6):
            a, b = i * .34, (i + 1) * .34
            beam(m, (a, y, deck(a) - .21), (b, y, deck(b) - .21), .132, "764129")
        for x in (-2.05, 0, 2.05):
            z = deck(x)
            beam(m, (x, y, z - .62), (x, y, z + .77), .105, "8c4d2e", .087)
            for h in (.06, .53, .74):
                beam(m, (x, y, z + h), (x, y, z + h + .073), .116, "e3a342")
            beam(m, (x, y, z + .82), (x, y, z + .95), .127, "1b5660", .025)
        for start in (-2.05, 0):
            for high, radius in ((.67, .044), (.36, .025)):
                for j in range(10):
                    pair = []
                    for t in (j / 10, (j + 1) / 10):
                        x = start + 2.05 * t
                        pair.append((x, y, deck(x) + high - .77 * t * (1 - t)))
                    beam(m, *pair, radius, "e8b769")
    for j in range(7):
        x = -2.52 - j * .51
        y = -.28 + .026 * j**2
        slab(m, x, y, .88 + j * .212, .57, 1.79, .64, PATH)
    for j in range(5):
        x, y = 2.57 + j * .695, -.29 + j**2 * .069
        slab(m, x, y, .84 + j * .023, .72, 1.71, .47, PATH)


def lamp(m, x, y):
    z = land(x, y)
    beam(m, (x, y, z - .28), (x, y, z + 1.69), .118, "613422", .073)
    for h, r, length, color in ((0, .23, .31, "deac67"), (.27, .165, .1, "20535a"),
                                (1.45, .107, .1, "f3b14b"), (1.63, .28, .09, "20535a")):
        beam(m, (x, y, z + h), (x, y, z + h + length), r, color)
    gem(m, (x, y, z + 1.98), (.235, .235, .315), "ffb334", 8, GLOW, 0)
    for i in range(4):
        u, v = x + .19 * cos(i * pi / 2), y + .19 * sin(i * pi / 2)
        beam(m, (u, v, z + 1.72), (u, v, z + 2.21), .022, "7e4627")
    beam(m, (x, y, z + 2.19), (x, y, z + 2.25), .37, "efaa37")
    beam(m, (x, y, z + 2.25), (x, y, z + 2.55), .4, "1c6971", .053)
    gem(m, (x, y, z + 2.59), (.069, .069, .1), "ffbb39")


def wave(i, j):
    x = -1.73 + i * .25 + .062 * sin(i * 19 + j * 7)
    y = -3.085 + j * .19 + .041 * cos(j * 14 + i * 7)
    z = .222 + .012 * sin(x * 13 + y * 7) + .008 * cos(y * 15 - x * 2)
    return x, y, z


def stream(m):
    # A shallow, faceted jade run, breaking into separate ribbons over the lip.
    for j in range(32):
        y = -3.1 + j * .19
        for i in range(14):
            x = -1.73 + i * .25
            color = pick(("168d94", "149496", "1f9c99", "269e9e", "269898"))
            if abs(x + .1) > .95:
                color = pick(("196573", "1c7981", "318e8b"))
            center = (x + rand(.08, .17), y + rand(.076, .124), rand(.21, .229))
            glint = rand(0, 1)
            corners = [wave(i, j), wave(i + 1, j), wave(i + 1, j + 1), wave(i, j + 1)]
            for k, point in enumerate(corners):
                hue = "33b6b5" if glint > .7 and k == 1 else color
                m.face([corners[k - 1], point, center], hue, WATER)
    for _ in range(94):
        x, y = rand(-1.22, 1.07), rand(-3, 2.9)
        dx, dy = rand(.009, .044), rand(.055, .266)
        m.face([(x - dx, y, .251), (x, y - dy, .251), (x + dx, y, .251), (x, y + dy, .251)],
               pick(("a1fff1", "57d7d2", "eaffff", "59c7b9")), WATER)
    for i in range(46):
        x = i * .059 - 1.31
        color = pick(("49afbc", "8ce4e1", "57ccdb", "acece7", "409fba"))
        reach, sway = rand(.97, 1.05), rand(-.058, .058)
        if i % 4 == 0:
            color = "e9fffb"
        for k in range(17):
            strip = []
            for t in (k / 17, (k + 1) / 17):
                width = (.079 + .017 * sin(i * 47 + t * 5)) * (1 - .37 * t**4)
                y = -2.95 - reach * t * 1.15
                z = .243 - 7.3 * reach * t**2
                u = x * (1 - .098 * t) + sway * t * t
                strip.extend([(u, y, z), (u + width, y, z)])
            m.face([strip[0], strip[2], strip[3], strip[1]], color, WATER)
            if rand(0, 1) < .132:
                tip = Vector(strip[2]) + Vector((.018, -.033, -.15))
                left = Vector(strip[0]) + Vector((.01, -.023, .01))
                m.face([left, tip, left + Vector((.032, 0, -.037))], "d5ffff", WATER)
    for _ in range(85):
        x, y = rand(-1.23, 1.36), rand(-3.17, -2.92)
        r = rand(.015, .098)
        gem(m, (x, y, .235 + rand(0, .07)), (r, .85 * r, .8 * r), "e1fffc", 5, WATER)


def cypress(m, x, y, height):
    z = land(x, y)
    beam(m, (x, y, z - .2), (x, y, z + height * .63), .093, "7b4627")
    for i in range(4):
        base = z + height * (.15 + i * .17)
        width = height * (.183 - .024 * i)
        top = z + height * (.68 + i * .117)
        hue = ("19624e", "36804a", "71a336", "adbf41")[i]
        beam(m, (x, y, base), (x, y, top), width, hue, .022, 10)
        beam(m, (x, y, base - .21), (x, y, base), width * .56, "296448", width, 10)
        for _ in range(24):
            phi, t = rand(0, tau), rand(-.15, .81)
            r = width * (1 - t)
            u, v = cos(phi), sin(phi)
            a = Vector((x + r * u, y + r * v, base + t * (top - base)))
            b = Vector((v, -u, 0)) * width * .21
            leaf = a + Vector((u * .19, v * .19, .45)) * width
            m.face([a + b, a - b, leaf], pick((hue, "69962e", "95b742")))


def bloom(m, x, y, z, size, colors):
    gem(m, (x, y, z), (size, size * .85, size * .79), colors[0], 10)
    for _ in range(26):
        a, t = rand(0, tau), rand(-.46, 1.32)
        r = size * rand(.21, .5)
        u, v = cos(a) * cos(t) * size * .84, sin(a) * cos(t) * size * .76
        hue = pick(colors[:2] if t < .06 else colors[1:])
        gem(m, (x + u, y + v, z + sin(t) * .7 * size), (r, r, r * .91), hue, 7, rough=.23)
    for _ in range(94):
        a, t = rand(0, tau), rand(-.42, 1.39)
        radius = size * rand(1.02, 1.32)
        u, v = cos(a) * cos(t) * radius, sin(a) * cos(t) * radius * .9
        h = z + sin(t) * radius * .88
        leaf = Vector((x + u, y + v, h))
        d = Vector((cos(a), sin(a), .58)) * (.16 * radius)
        b = Vector((-sin(a), cos(a), .11)) * (.086 * radius)
        m.face([leaf - d, leaf - b, leaf + d, leaf + b], pick(colors[1:]))


def flowering_tree(m):
    root = Vector((-5.38, 1.45, land(-5.38, 1.45)))
    for i in range(7):
        a = i * tau / 7
        end = root + Vector((cos(a) * .92, sin(a) * .92, -.16))
        beam(m, root + Vector((0, 0, .54)), end, .229, "753725", .065)
    elbow = root + Vector((-.27, .03, .93))
    beam(m, root - Vector((0, 0, .18)), elbow, .4, "6f352a", .271)
    joint = elbow + Vector((.45, -.13, .86))
    beam(m, elbow, joint, .286, "8c462c", .205)
    blossom = ("c74647", "f56853", "ff9478", "ffb599", "ffd3b8")
    for i, (x, y, z, r) in enumerate(((-1.44, .12, 2.33, .92), (.17, .58, 2.82, 1.12),
                                     (1.41, .15, 2.68, .84), (-.58, -.35, 3.35, 1.04),
                                     (.52, -.53, 2.5, .76), (-1.36, -.7, 1.84, .64))):
        target = root + Vector((x, y, z))
        start = elbow if x < -1 else joint
        fork = start.lerp(target, .64) - Vector((0, 0, .34))
        beam(m, start, fork, .176, "833d2c", .112)
        beam(m, fork, target, .12, "923e25", .053)
        bloom(m, *target, r, blossom)
    for _ in range(104):
        x, y = rand(-6.34, -2.5), rand(-1.49, 1.8)
        h = rand(.05, 2.25) if rand(0, 1) < .33 else .068
        z = land(x, y) + h
        r = rand(.023, .058)
        m.face([(x - r, y, z), (x, y - r, z - r), (x + r, y, z), (x, y + r, z + r)],
               pick(blossom[1:]))

def tufts(m, x, y, z, size):
    for _ in range(8):
        a = rand(0, tau)
        r = rand(.06, .27) * size
        base = Vector((x + cos(a) * r * .34, y + sin(a) * r * .34, z - .061))
        tip = base + Vector((cos(a) * r, sin(a) * r, rand(.164, .352) * size))
        b = Vector((-sin(a), cos(a), .11)) * (.043 * size)
        mid = base.lerp(tip, .52) + Vector((0, 0, .04))
        color = pick(("519132", "90b32a", "bfcb41", "b0cf59", "4f8531", "dece5b"))
        m.face([base - b * .37, base + b * .37, mid + b, tip, mid - b], color)


def flowers(m, x, y, z):
    gold = pick(("fff6da", "ffd040", "fffaf2", "ffb121"))
    for _ in range(5):
        a, b = rand(-.22, .22), rand(-.22, .22)
        top = Vector((x + a, y + b, z + rand(.15, .37)))
        beam(m, (x, y, z - .08), top, .011, "578526", .007, 4)
        r = rand(.036, .081)
        for k in range(5):
            phi = k * tau / 5 + a
            u = Vector((cos(phi), sin(phi), .32)) * r
            v = Vector((sin(phi), -cos(phi), 0)) * (.41 * r)
            m.face([top, top + .68 * u + v, top + u, top + .68 * u - v], gold)
        gem(m, top, (.31 * r, .31 * r, .4 * r), "ff9221", 4)


def ivy(m):
    for side, index in ((-1, 4), (-1, 17), (-1, 24), (1, 6), (1, 17), (1, 22)):
        x, y, z = bank(side, index / 27, 0)
        for offset in (-.11, 0, .13):
            anchor = Vector((x + offset, y - .052, z + .032))
            for i in range(RNG.randint(4, 12)):
                next_tip = anchor + Vector((rand(-.038, .046), -.025 if i < 3 else .004, -.095))
                beam(m, anchor, next_tip, .013, "577029", n=4)
                u = Vector(((-1)**i * rand(.065, .136), -.045, -.116))
                v = Vector((.064, 0, (.5 - i % 2) * .094))
                leaf = [anchor, anchor + u * .36 + v, anchor + u, anchor + u * .36 - v]
                m.face(leaf, pick(("94ae3d", "618533", "809f31", "adbf43")))
                anchor = next_tip


def populate(m):
    for side in (-1, 1):
        shore(m, side)
        for _ in range(276):
            x, y, z = bank(side, rand(.02, .98), rand(.014, .99))
            path_y = -.28 + (.106 if side < 0 else .146) * (abs(x) - 2.45)**2
            if abs(y - path_y) < 1 and abs(x) < 6.05:
                continue
            if -3.1 < y < -1.32 and rand(0, 1) < .77:
                continue
            tufts(m, x, y, z, rand(.44, 1.35))
            if rand(0, 1) < .193:
                flowers(m, x, y, z)
        for _ in range(35):
            t, s = rand(.03, 1), pick((rand(0, .08), rand(.91, 1)))
            x, y, z = bank(side, t, s)
            r = rand(.09, .38)
            gem(m, (x, y, z - .052), (r, .85 * r, .68 * r), pick(("979375", "70755c", "ac8b61")))
            gem(m, (x, y, z + r * .3), (r, .84 * r, .42 * r), pick(("74992b", "abb931", "4d892d")))
        for _ in range(47):
            x, y, z = bank(side, rand(0, .049), rand(0, 1))
            r = rand(.125, .378)
            gem(m, (x - side * .17, y, .263), (r, r, .75 * r), pick(("757765", "677568", "928073")))
    bridge(m)
    stream(m)
    flowering_tree(m)
    lamp(m, 3.02, .91)
    for x, y, h in ((4.66, 2.18, 3.15), (5.42, 1.7, 2.1), (6.13, -.66, 1.84), (-2.72, 2.12, 1.85)):
        cypress(m, x, y, h)
    for x, y, size in ((3.85, 1.91, .61), (-4.2, 1.91, .69), (5.65, -1.35, .63), (-6.14, -.96, .52)):
        bloom(m, x, y, land(x, y) + .27, size, ("417338", "529341", "8ba73b", "c4c842"))
    ivy(m)


def photograph(draft):
    bpy.ops.wm.read_factory_settings(use_empty=True)
    RNG.seed(19023)
    scene = bpy.context.scene
    item = Model()
    populate(item)
    item.finish()
    scene.world = bpy.data.worlds.new("Sky")
    scene.world.color = (.74, .94, 1.29)
    for position, power, hue, angle in (((-6, -6, 9), 4.9, (1., .826, .612), .115),
                                        ((3, 5, 4), 3.15, (1., .75, .48), .21)):
        sun = bpy.data.lights.new("Morning", "SUN")
        sun.energy, sun.angle, sun.color = power, angle, hue
        actor("Sun", sun, position).rotation_euler = Vector(position).to_track_quat("Z", "Y").to_euler()
    scene.render.engine = "CYCLES"
    scene.cycles.max_bounces = 4
    scene.cycles.diffuse_bounces = 2
    scene.cycles.samples = 4 if draft else 32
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
    scene.camera = actor("Plate", bpy.data.cameras.new("Isometric"))
    cam = scene.camera
    cam.data.type = "ORTHO"
    cam.data.ortho_scale = 21.3
    look = Vector((0, 0, 1.34))
    direction = Vector((.34, -1, .61))
    cam.location = look + direction * 38
    cam.rotation_euler = direction.to_track_quat("Z", "Y").to_euler()
    k = 1 if draft else 2
    scene.render.resolution_x, scene.render.resolution_y = 1200 * k, 762 * k
    bpy.ops.render.render(write_still=True)
    return read_png(SHEET)

def sample(image, u, v):
    """Bilinear periodic lookup in pixel space, at texel centres."""
    x, y = np.floor(u).astype(int), np.floor(v).astype(int)
    fx, fy = (u - x).astype("f")[..., None], (v - y).astype("f")[..., None]
    w, h = image.shape[1], image.shape[0]
    a = mix(image[y % h, x % w], image[y % h, (x + 1) % w], fx)
    b = mix(image[(y + 1) % h, x % w], image[(y + 1) % h, (x + 1) % w], fx)
    return mix(a, b, fy)


def over(background, rgba, opacity=1.):
    return mix(background, rgba[:, :, :3], rgba[:, :, 3:] * (opacity / 255))


def stamp(art, sprite, x, y, radius, alpha, rotation=0):
    x, y, r = round(x), round(y), round(radius)
    left, top = max(x - r, 0), max(y - r, 0)
    target = art[top:y + r, left:x + r]
    v, u = np.indices(target.shape[:2], "f")
    u, v = (u + left - x) * 64 / r, (v + top - y) * 64 / r
    a, b = cos(rotation), sin(rotation)
    data = sample(sprite, a * u - b * v + 63.5, a * v + b * u + 63.5)
    target[:] = over(target, data, alpha)


def sky(render, cloud, vfx):
    h, w = render.shape[:2]
    k = w // 1200
    y, x = np.indices((h, w), "f")
    x, y = x / w, y / h
    air = tint(rgb("c2ecdf"), "3488b0", smooth(.055, .96, y))
    air = tint(air, "fff4c9", np.exp(-3.9 * (x**2 + (y + .14)**2)))
    air = tint(air, "f3ffea", .51 * np.exp(-9 * ((x - .77)**2 + (y - .07)**2)))
    for scale, offset, power in ((2.34, 26, .53), (1.42, 244, .86)):
        layer = sample(cloud, x * 512 * scale + offset, y * 230 * scale - offset)
        air = over(air, layer, (power * smooth(.14, .67, y))[..., None])
    # Atmospheric perspective below the grass line, before the nearer cloud deck.
    scene = render.astype("f")
    fog = smooth(.69, 1.07, y)
    scene[:, :, :3] = tint(scene[:, :, :3], "89d1db", .69 * fog)
    art = over(air, scene)
    bank = sample(cloud, x * 838 + 141, y * 492 + 155)
    art = over(art, bank, smooth(.786, .991, y)[..., None])
    puff = vfx[128:, :128]
    for x0, y0, r, a in ((449, 746, 137, .65), (544, 757, 117, .73), (498, 779, 147, .95)):
        stamp(art, puff, x0 * k, y0 * k, r * k, a)
    stamp(art, vfx[:128, :128], 779 * k, 332 * k, 74 * k, .57)
    rng = random.Random(30)
    for _ in range(32):
        x0, y0 = rng.uniform(61, 605), rng.uniform(119, 388)
        stamp(art, vfx[:128, 128:], x0 * k, y0 * k, rng.uniform(3, 10) * k,
              rng.uniform(.53, .95), rng.uniform(0, tau))
    for _ in range(85):
        x0, y0 = rng.uniform(180, 1030), rng.uniform(270, 523)
        stamp(art, vfx[:128, :128], x0 * k, y0 * k, rng.uniform(2, 7) * k, rng.uniform(.54, 1.))
    return byte(art)


def label(art, text, x, baseline, size, color, font="Georgia", center=False):
    path = Path("/System/Library/Fonts/Supplemental") / (font + ".ttf")
    key = blf.load(str(path)) if path.exists() else 0
    blf.size(key, size)
    width = int(blf.dimensions(key, text)[0])
    buf = imbuf.new((width + 12, size * 2))
    with blf.bind_imbuf(key, buf):
        blf.color(key, 1, 1, 1, 1)
        blf.position(key, 4, size // 2, 0)
        blf.draw_buffer(key, text)
    with buf.with_buffer() as data:
        mask = np.array(data)[::-1, :, 3].astype("f") / 255
    x = x - 4 - (width // 2 if center else 0)
    y = baseline - 2 * size + size // 2
    target = art[y:y + size * 2, x:x + width + 12]
    target[:] = tint(target, color, mask)
    if key:
        blf.unload(str(path))


def ornament(art, x, y, k):
    for side in (-1, 1):
        a, b = sorted([x + side * n * k for n in (10, 104)])
        art[y:y + k, a:b] = rgb("639792")
    for j in range(-5 * k, 5 * k):
        half = 5 * k - abs(j)
        art[y + j, x - half:x + half] = rgb("c08736")


def panel(image, index, size):
    y, x = np.indices((size, size), dtype="f") + .5
    x, y = x / size, y / size
    if index < 2:
        # Put the repeat boundary through the centre of each swatch.
        def axis(t):
            return 512 * np.floor(t * 2) + 10.24 + 491.52 * (((t * 2 % 1) - .5) * 1.32 % 1) - .5
        result = np.zeros((size, size, 3), "f")
        for u in (-.32, .32):
            for v in (-.32, .32):
                result += sample(image, axis(x + u / size), axis(y + v / size)) * .25
        mid = size // 2
        result[:, mid - 1:mid + 1] = result[mid - 1:mid + 1, :] = rgb("142d39")
        return byte(result)
    if index == 2:
        clouds = sample(image, x * 670 + 100, y * 670 + 81)
        return byte(over(tint(rgb("7ac5cd"), "31749a", y), clouds))
    sprites = sample(image, x * 256 - .5, y * 256 - .5)
    return byte(over(tint(rgb("294853"), "182f42", y), sprites))


def showcase(render, maps):
    k = render.shape[1] // 1200
    art = np.full((1128 * k, 1200 * k, 3), rgb("102a38"), np.uint8)
    art[:762 * k] = sky(render, *maps[2:])
    label(art, "S O L V A N E", 847 * k, 67 * k, 14 * k, "357574", "Arial Bold", True)
    label(art, "Dawnbreak Isle", 847 * k, 124 * k, 52 * k, "124153", center=True)
    ornament(art, 847 * k, 147 * k, k)
    art[762 * k:764 * k] = rgb("d9b677")
    titles = ["Terrain albedo", "Normal XY + AO", "Cloud bank", "VFX sprites"]
    info = ["1024 × 1024    /    sRGB", "1024 × 1024    /    LINEAR",
            "512 × 512    /    RGBA", "256 × 256    /    RGBA"]
    for i, data in enumerate(maps):
        start = (30 + i * 290) * k
        art[788 * k:1058 * k, start:start + 270 * k] = panel(data, i, 270 * k)
        label(art, titles[i], start, 1087 * k, 21 * k, "fff0cf")
        label(art, info[i], start, 1109 * k, 11 * k, "91c9c7", "Arial Bold")
    dst = oiio.ImageOutput.create(str(SHEET))
    dst.open(str(SHEET), oiio.ImageSpec(art.shape[1], art.shape[0], 3, oiio.UINT8))
    dst.write_image(art)
    dst.close()
    assert np.array_equal(read_png(SHEET), art)
    print(SHEET.name, art.shape, SHEET.stat().st_size, "bytes", flush=True)


if __name__ == "__main__":
    if "--preview" not in sys.argv:
        bake()
    textures = verify()
    showcase(photograph("--draft" in sys.argv), textures)
