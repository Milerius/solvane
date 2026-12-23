"""One triangulation for the ride surface, scalloped cliff edges and wet-line seams."""

from functools import lru_cache
from math import cos, hypot, sin
from random import Random

from .kit import FOAM, batch, blend, face, tone
from .layout import GRASS, SEA, WATER
from .relief import BOUNDS, coast, height, path, smooth

GROUND = ("Env_Island", "Reef", "Forest_Floor")
GRASS_DYES = [("398454", "c3d754"), ("1a665f", "93c865"), ("11645d", "92c956")]
ROAD_DYES = [("c78652", "ffebb5"), ("907764", "f0dfa9"), ("9e6d44", "efc780")]
STRATA = [
    ("94b841", "977346", "f6d098", "b07963", "785164", "286474"),
    ("74a861", "666042", "c4ae7c", "698077", "32706b", "075468"),
    ("83b545", "35543b", "a19d69", "6b6259", "384854", "115068"),
]


def paint(r, x, z, d):
    noise = 0.21 * sin(x * 0.41 + z * 0.25) + 0.13 * cos(x * 0.19 - z * 0.62)
    noise += 0.095 * sin(x * 1.15 - z * 1.66) + 0.16 * sin(x * 0.16 + z * 0.13)
    turf = blend(*GRASS_DYES[r], smooth(0.52 + noise))
    if r == 0 and z > 31:
        grain = smooth((z - 31) / 8) * smooth((x + 29) / 9) * smooth((14 - x) / 9)
        turf = blend(turf, blend("c07624", "ffd552", 0.55 + 0.68 * noise), grain)
    if r == 1:
        turf = blend("a49267", turf, smooth((d + 0.3) / 3.6))
    if r == 2 and x < -51:
        turf = blend(turf, "edab3a", 0.37 * smooth((-x - 51) / 13))
    paving = blend(*ROAD_DYES[r], smooth(0.57 + 0.62 * noise + 0.16 * sin(x * 2.8 + z)))
    color = blend(turf, paving, smooth((0.66 - path(r, x, z)) / 1.22))
    return tone(color, 0.89 + 0.1 * smooth(d / 4) + 0.07 * cos(x * 2 + z * 3))


@lru_cache(None)
def vertex(r, x, z):
    d = coast(r, x, z)
    # Keep intersections off lattice vertices. Both triangles use the same sign.
    if abs(d) < 0.015:
        d = 0.015 if d >= 0 else -0.015
    return (x, z, height(r, x, z), d, *paint(r, x, z, d))


def cut(p, q):
    a, b = sorted((p, q))
    t = a[3] / (a[3] - b[3])
    return tuple(round(u + t * (v - u), 6) for u, v in zip(a, b))


def clip(row, shores):
    poly = []
    for a, b in zip(row[-1:] + row[:-1], row):
        if a[3] * b[3] < 0:
            poly.append(cut(a, b))
        if b[3] > 0:
            poly.append(b)
    if len(poly) >= 3:
        face([p[:3] for p in poly], [tuple(int(c) for c in p[4:]) for p in poly], smooth=True)
        for i, p in enumerate(poly):
            q = poly[i - 1]
            if p[3] == q[3] == 0:
                shores.append((q[:3], p[:3]))


@lru_cache(None)
def fault(r, p):
    x, z, h = p
    u, v = 0.14 * sin(1.37 * x + 0.92 * z), 0.19 * cos(1.8 * z - 1.26 * x)
    depth = h - SEA
    seam = 0.67 + 0.055 * sin(x + 2.1 * z)
    rings = [(h, 0), (h - min(0.32, depth * 0.19), 0.59),
             (SEA + depth * seam, 1.16), (SEA + depth * (seam - 0.136), 0.48),
             (SEA + 0.095, 1.61), (-2.4, 1.91)]
    tint = 0.91 + 0.16 * sin(x * 0.74 - z * 0.95) + 0.12 * cos(x * 2.3 + z)
    return [((x + u * k, z + v * k, y), tone(color, tint))
            for (y, k), color in zip(rings, STRATA[r])]


def walls(shop):
    r = shop.region
    for p, q in shop.shores:
        a, b = fault(r, p), fault(r, q)
        for i in range(len(a) - 1):
            ps, cs = zip(a[i], a[i + 1], b[i + 1], b[i])
            face(ps, list(cs), smooth=True)


def landscape(shop):
    r = shop.region
    west, east, north, south = BOUNDS[r]
    with batch(GROUND[r]):
        with shop.mark("coast", GRASS):
            for x in range(west, east):
                for z in range(north, south):
                    if coast(r, x, z) < -3.2:
                        continue
                    a, b = vertex(r, x, z), vertex(r, x + 1, z)
                    c, d = vertex(r, x + 1, z + 1), vertex(r, x, z + 1)
                    clip([a, b, c], shop.shores)
                    clip([a, c, d], shop.shores)
        with shop.mark("strata", "cliff"):
            walls(shop)
        if r != 1:
            edge = 36
            south = -41 if r == 2 else south
            with shop.mark("shelf", "bed"):
                face([(west, north, -2.29), (edge, north, -2.29), (edge, south, -2.29),
                      (west, south, -2.29)], "135168", smooth=True)


def tide(shop):
    """The renderer supplies a deep plane at -0.38. The authored reef takes the shallows."""
    with batch("Anim_Solmere_Water"):
        with shop.mark("tidal", WATER, 4):
            face([(9, -107, SEA), (105, -107, SEA), (105, -44, SEA), (9, -44, SEA)], "1f9fab", 4)
            face([(36, -44, SEA), (141, -44, SEA), (141, 68, SEA), (36, 68, SEA)], "48d7cd", 4)
    with batch("Reef"):
        # A low reef gives the submerged colonnade a floor and a blue-green depth gradient.
        with shop.mark("shelf", "bed"):
            for x in range(36, 140, 4):
                for z in range(-56, 68, 4):
                    pts, colors = [], []
                    for u, v in ((x, z), (x + 4, z), (x + 4, z + 4), (x, z + 4)):
                        t = smooth((-coast(1, u, v) - 0.6) / 11)
                        pts.append((u, v, -1.42 - 0.09 * cos(1.6 * u + v) - 0.79 * t))
                        colors.append(blend("66bca4", "114458", t))
                    face(pts, colors, smooth=True)


def surf(shop):
    r = shop.region
    rng = Random(606 + r)
    group = ("Anim_Pond", "Anim_Solmere_Water", "Anim_Aethel_Spring")[r]
    with batch(group):
        for p, q in shop.shores:
            a, b = fault(r, p)[-2][0], fault(r, q)[-2][0]
            x, z = a[:2]
            length = hypot(b[0] - x, b[1] - z)
            if length < 0.39 or rng.random() > 0.37:
                continue
            if (r == 0 and hypot(x + 27, z - 31) < 4) or (r == 2 and hypot(x + 23, z + 88) < 7):
                continue
            u, v = (b[0] - x) / length, (b[1] - z) / length
            k = rng.uniform(0.27, 0.59)
            y = SEA + rng.uniform(0.004, 0.031) - (0.03 if r != 1 else 0)
            face([(x + u * t + v * s, z + v * t - u * s, y + lift)
                  for t, s, lift in ((0, k, 0), (length * 0.6, k + 0.11, 0.027),
                                     (length, k - 0.03, 0.003), (length * 0.36, k - 0.05, 0.02))],
                 "b4ffee", FOAM)
