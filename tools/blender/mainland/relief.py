"""Signed rocky coasts, level courts and broad worn roads between them."""

from functools import lru_cache
from math import cos, hypot, sin

import numpy as np

from .grade import relax
from .layout import CLEARINGS, POND, PORTAL, SPRING, SPRING_RIM, TOWER_BASE

BOUNDS = [(-96, 38, -41, 71), (38, 141, -48, 69), (-96, 28, -133, -40)]

# Headlands and coves. Adjacent coastlines need not touch at bridge abutments.
SHORES = (
    [(-72, 39, 19, 18), (-58, -16, 20, 15), (-4, -23, 23, 14), (-69, 19, 22, 27), (-65, 1, 18, 23), (-47, -11, 20, 17),
     (-24, -13, 24, 25), (-2, -12, 31, 24), (13, -9, 19, 24), (10, 13, 22, 23),
     (-13, 17, 26, 26), (3, 43, 21, 21), (-16, 43, 21, 22), (0, 42, 23, 17), (14, 33, 14, 17)],
    [(68, 13, 18, 19), (76, 9, 15, 20), (81, -11, 13, 18), (88, -26, 16, 16),
     (115, -23, 18, 19), (119, -7, 11, 18), (118, 13, 19, 21), (116, 35, 13, 20),
     (118, 43, 16, 14), (87, 47, 17, 18), (60, 36, 17, 20), (66, 29, 11, 18)],
    [(-29, -64, 20, 16), (-43, -66, 17, 20), (-66, -65, 20, 19), (-64, -82, 24, 22), (-66, -104, 17, 16),
     (-71, -94, 19, 18), (-54, -111, 18, 17), (-41, -93, 18, 25), (-22, -86, 26, 22),
     (-24, -113, 19, 16), (-8, -108, 16, 15), (-4, -93, 15, 16), (-14, -71, 13, 16)],
)

# Short interpolated arcs avoid right-angle turns at gallop.
ROUTES = (
    [[(-74, 63), (-74, 47), (-69, 34), (-66, 20), (-63, 18), (-58, 18), (-32, 18),
      (-16, 18), (2, 16), (13, 14), (26, 14)],
     [(-69, 34), (-76, 21), (-69, 4), (-58, 0), (-54, -10), (-40, -14), (-26, -17)],
     [(-69, 4), (-62, 10), (-63, 18)],
     [(-26, -34), (-26, -15), (-31, 0), (-32, 12), (-32, 18)],
     [(-26, -16), (-12, -16), (-1, -10), (7, -13), (7, -21)],
     [(-13, 8), (-13, 18), (-17, 31), (-25, 40), (-11, 48), (6, 46), (16, 36),
      (16, 23), (20, 14), (17, -4), (7, -13)],
     [(-8, 46), (4, 24), (4, 15), (0, 5), (1, -6), (7, -13)]],
    [[(52, 14), (74, 14), (88, 14)], [(104, 14), (117, 14), (125, 9)],
     [(60, 15), (58, 24), (60, 36), (69, 41), (80, 46), (87, 47), (100, 44),
      (115, 44), (116, 34), (114, 18), (118, 5), (117, -8), (115, -23), (88, -23)],
     [(70, 14), (69, 1), (80, -8), (88, -26), (88, -48)],
     [(76, 14), (83, 6), (82, -4), (80, -8)],
     [(87, 47), (76, 35), (73, 21), (76, 14)]],
    [[(-26, -50), (-26, -60), (-23, -70), (-23, -80)],
     [(-26, -60), (-41, -62), (-54, -72), (-66, -64), (-76, -80), (-69, -91),
      (-54, -113), (-40, -110), (-23, -115), (-5, -103), (-1, -95), (18, -95)],
     [(-69, -91), (-54, -83), (-40, -90), (-31, -88)],
     [(-41, -62), (-38, -75), (-40, -90), (-46, -100), (-54, -113)],
     [(-31, -88), (-27, -96), (-19, -96), (-15, -88), (-20, -80), (-28, -81), (-31, -88)],
     [(-23, -97), (-23, -115)], [(-15, -88), (-6, -92), (0, -95)],
     [(-15, -88), (-10, -75), (-23, -70)]],
)
COURTS = (
    [(-16, 18, 11), (-12, 9, 8), (-74, 46, 7), (7, -17, 7), (7, 8, 6), (23, 14, 5)],
    [(76, 14, 10), (114, 9, 8), (88, -33, 6), (123, 8, 5)],
    [(-6, -106, 7), (-23, -70, 6), (-23, -88, 10.5), (6, -95, 4)],
)


def smooth(t):
    t = min(1, max(0, t))
    return t * t * (3 - 2 * t)


def softened(route):
    points = [route[0]]
    for a, b in zip(route, route[1:]):
        points.extend((a[0] + (b[0] - a[0]) * k, a[1] + (b[1] - a[1]) * k) for k in (0.17, 0.83))
    return points + [route[-1]]


def sections(routes):
    for line in routes:
        path = softened(softened(line))
        for (x, z), (u, v) in zip(path, path[1:]):
            a, b = u - x, v - z
            yield x, z, a, b, 1 / (a * a + b * b)


TRAILS = [list(sections(lines)) for lines in ROUTES]


@lru_cache(None)
def path(r, x, z):
    best = 100
    for u, v, a, b, inv in TRAILS[r]:
        dx, dz = x - u, z - v
        if abs(dx) > abs(a) + 10 or abs(dz) > abs(b) + 10:
            continue
        t = min(1, max(0, (a * dx + b * dz) * inv))
        best = min(best, (dx - t * a) ** 2 + (dz - t * b) ** 2)
    width = (2.92, 2.45, 2.54)[r] + 0.21 * sin(0.7 * x + 0.34 * z) + 0.11 * sin(1.3 * z)
    courts = min(hypot(x - u, z - v) - radius for u, v, radius in COURTS[r])
    return min(best ** 0.5 - width, courts)


def rect(x, z, a, b, w, d):
    return min(w - abs(x - a), d - abs(z - b))


def inlet(r, x, z, d):
    if r == 0:
        mid = -45 + 4.7 * sin(max(0, z - 22) * 0.115)
        half = 7.1 + 1.6 * cos(z * 0.31) + max(0, (z - 24) * 0.095)
        river = min(half - abs(x - mid), z + 3.5)
        d = min(d, -river + 0.56 * sin(0.73 * x + 0.51 * z))
        d = min(d, hypot(x - POND[0], z - POND[1]) - 3.3)
        d = max(d, rect(x, z, -26, -30, 6, 5), rect(x, z, 23, 14, 6, 6))
        d = max(d, rect(x, z, -74, 47, 7, 5), rect(x, z, 24, 2, 6, 9.5))
        return min(d, max(abs(x + 26) - 6, z + 34.8), max(30.1 - x, abs(z - 14) - 6),
                   max(abs(x + 74) - 6, 53.2 - z))
    if r == 1:
        d = max(d, rect(x, z, 57, 14, 4, 5), rect(x, z, 84, 14, 4, 6))
        d = max(d, rect(x, z, 110, 14, 6, 6), rect(x, z, 88, -34, 6, 5))
        d = min(d, max(x - 53.5, abs(z - 14) - 6), max(z + 38.1, abs(x - 88) - 6))
        # Two inlets under the salt-reed walk and coral crossing.
        d = min(d, max(abs(x - 101) - 5, abs(z + 23) - 13),
                max(abs(x - 102) - 5, abs(z - 44) - 13))
        return min(d, max(abs(x - 96) - 8.6, abs(z - 14) - 7))
    d = min(d, hypot(x - SPRING[0], z - SPRING[1]) - 5.85)
    d = max(d, rect(x, z, -26, -56, 6, 5), rect(x, z, 6, -95, 5, 5))
    return min(d, max(abs(x + 26) - 7, -51.2 - z), max(8.09 - x, abs(z + 95) - 6))


@lru_cache(None)
def coast(r, x, z):
    d = max((1 - hypot((x - a) / w, (z - b) / h)) * min(w, h) for a, b, w, h in SHORES[r])
    d += 1.21 * sin(x * 0.34 - z * 0.21) + 0.83 * cos(x * 0.16 + z * 0.53)
    d += 0.5 * sin(x * 0.97 + z * 0.46) + 0.29 * sin(x * 1.62 - z * 1.25)
    for k, _, _, _, a, b, _ in CLEARINGS:
        if k // 3 == r:
            d = max(d, rect(x, z, a, b, 8.25, 8.25))
    return inlet(r, x, z, d)


# Each terrace extends into a slope with a fixed maximum grade. Intersect
# upper and lower envelopes so that every marked plateau stays level.
PLATEAUS = (
    [(-74, 49, 7, 5, 3), (-45, 18, 15, 4, 4), (-14, 15, 14, 14, 4),
     (7, -22, 5, 5, PORTAL[1]), (26, 14, 5, 3, 4), (-26, -32, 5, 5, 8),
     (-27, 31, 5, 5, 4), (13, 41, 5, 4, 6), (-45, -8, 7, 5, 8.5)],
    [(54, 14, 4, 4, 2), (76, 13, 11, 10, 2), (111, 14, 8, 5, 6),
     (117, 7, 11, 5, 6), (88, -37, 6, 3, 1), (97, 44, 2, 3, 1),
     (105, 44, 2, 3, 2), (101, -23, 4, 3, 1.5)],
    [(-26, -54, 5, 4, 6), (*SPRING, 10, 10, SPRING_RIM), (-23, -70, 5, 3, 6),
     (-6, -109, 2, 4, TOWER_BASE), (-6, -104, 2, 4, TOWER_BASE),
     (-9, -105.5, 3, 3.5, TOWER_BASE), (9, -95, 3, 3, 4)],
)
for district, _, _, _, a, b, y in CLEARINGS:
    PLATEAUS[district // 3].append((a, b, 7, 7, y))


@lru_cache(None)
def terrain(r):
    west, east, north, south = BOUNDS[r]
    x, z = np.meshgrid(np.arange(west, east + 1), np.arange(north, south + 1))
    # Bound the 500 by 500 mm weighted sum in FreeWorldMap::sample_height_mm.
    low, high = x * 0 + 0.45, x * 0 + 8.5
    for a, b, w, d, h in PLATEAUS[r]:
        delta = 0.465 * np.maximum(0, np.maximum(abs(x - a) - w, abs(z - b) - d))
        low, high = np.maximum(low, h - delta), np.minimum(high, h + delta)
    assert (low <= high).all()
    swell = 0.42 * np.sin(0.24 * x + 0.21 * z) + 0.31 * np.sin(0.3 * z - 0.14 * x)
    swell += 0.15 * np.sin(x * 0.46 - z * 0.35)

    def slope(a):
        t = np.clip(a, 0, 1)
        return t * t * (3 - 2 * t)

    if r == 0:
        h = 4 + 3.94 * slope((-z + 6) / 27) + 1.8 * slope((z - 29) / 24)
    elif r == 1:
        h = 1.25 + 3 * slope((x - 102) / 17) * slope((z + 11) / 21)
    else:
        # The orchard crowns the western ridge. The stair starts in the lee of the cove.
        h = 6 + 1.6 * slope((-z - 60) / 56) - 4.1 * slope((x + 52) / 47) * slope((-z - 60) / 43)
    grid = np.clip(h + swell, low, high)
    relax(grid, low != high)
    return grid.round(4).tolist()


def height(r, x, z):
    west, _, north, _ = BOUNDS[r]
    return terrain(r)[z - north][x - west]


def sample(r, x, z, field=height):
    """Match the NW to SE diagonal of each one metre tile in the packed scene."""
    a, b = int(x // 1), int(z // 1)
    u, v = x - a, z - b
    p, q = field(r, a, b), field(r, a + 1, b + 1)
    if u > v:
        return p * (1 - u) + q * v + field(r, a + 1, b) * (u - v)
    return p * (1 - v) + q * u + field(r, a, b + 1) * (v - u)
