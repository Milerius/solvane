"""Orchards, tidal willows and sunlit oak crowns. All scales are in metres."""

from math import cos, hypot, sin, tau
from random import Random

from .ground import BOUNDS, GROUND
from .kit import BARK, EARTH, HONEY, LEAVES, batch, blend, face, foundry, local, stone, tone
from .layout import CLEARINGS, GATHER, OAK, PLACES
from .relief import coast, path, sample

# Shadow, midtone and the lit tips of the outer crown.
CROWNS = {
    "lime": ("134936", "4d9d35", "c4e844"),
    "oak": ("12422f", "247d3b", "8ace36"),
    "willow": ("0c4650", "18876f", "97da67"),
    "apple": ("29542f", "659b32", "dedf54"),
    "blossom": ("873751", "ee637d", "ffe5cb"),
    "maple": ("a03a27", "eb8327", "ffe866"),
    "cypress": ("14393f", "176757", "96b946"),
    "elder": ("0c4041", "137857", "a8dc47"),
}
KEEP_FREE = [
    [(-12, 14, 17.5, 18), (8, 6, 6, 6), (-81, 43, 5, 4), (7, -21, 10, 9),
     (-45, -4, 10, 6), (-62, 22, 4, 3), (12, 38, 4, 5), (26, 14, 5, 6)],
    [(76, 11, 12, 14), (117, 6, 11, 5), (88, -37, 7, 5), (102, -23, 9, 4), (102, 44, 9, 4)],
    [(-6, -109, 9, 9), (-23, -88, 10, 10), (7, -95, 4, 6)],
]


def clear(shop, x, z, margin):
    r = shop.region
    if coast(r, x, z) < margin + 0.6 or path(r, x, z) < margin:
        return False
    if any(max(abs(x - a - 0.25), abs(z - b - 0.25)) < 7 + margin
           for d, _, _, _, a, b, _ in CLEARINGS if d // 3 == r):
        return False
    if any(abs(x - a) < w + margin and abs(z - b) < h + margin for a, b, w, h in KEEP_FREE[r]):
        return False
    if any(hypot(a - x, b - z) < 1 + margin for a, b in PLACES.values()):
        return False
    if any(hypot(a - x, b - z) < 1 + margin for _, _, a, b in GATHER):
        return False
    return all(hypot(x - u, z - v) > 0.6 + margin for u, _, v in shop.lights)


def leaf(x, z, h, angle, reach, width, rise, base, tip, mat=EARTH):
    """Fold a tapering blade along its centre vein."""
    dx, dz = cos(angle), sin(angle)
    u, v = x + 0.5 * reach * dx, z + 0.5 * reach * dz
    y = h + 0.54 * rise + width * 0.41
    mid = blend(base, tip, 0.35)
    face([(x, z, h), (u + dz * width, v - dx * width, y),
          (x + dx * reach, z + dz * reach, h + rise), (u - dz * width, v + dx * width, y - 0.03)],
         [base, mid, tip, tone(mid, 1.15)], mat, True)


def limb(row, sizes, colors, n):
    foundry.sweep([local(p) for p in row], sizes, colors, n, bark=True)


def fruit(x, z, y, w, color, mat=EARTH):
    """Petal folds around a continuous sunlit cap."""
    tip = (x + 0.02, z - w * 0.13, y + w * 1.31)
    row = [(x + cos(x + i * tau / 4) * w, z + sin(x + i * tau / 4) * w, y + w * 0.28 * sin(i)) for i in range(4)]
    for i, p in enumerate(row):
        face([p, row[i - 1], (x, z, y - w * 1.22)], [color, color, tone(color, 0.53)], mat, True)
        face([row[i - 1], p, tip], [color, color, tone(color, 1.62)], mat, True)


def spray(rng, pos, k, variety, sun, n):
    x, z, h = pos
    base, mid, tip = CROWNS[variety]
    light = blend(mid, tip, sun)
    shadow = blend(base, mid, 0.31 * sun)
    start = rng.uniform(0, tau)
    # Radial fans, with two offset tiers of leaves on each whorl. The far
    # edge is never a straight cut even on trees viewed in profile.
    for j in range(2):
        r = k * (1 if j == 0 else 0.71)
        top = (x, z, h + k * (0.27 + 0.43 * j))
        bottom = (x, z, h - k * (0.53 - 0.51 * j))
        glow = tone(light, 1.47 if j else 0.92)
        ring, colors = [], []
        for i in range(2 * n):
            a = start + i * tau / (2 * n) + 0.41 * j
            length = r * rng.uniform(0.82, 1.24) * (0.74 if i % 2 else 1.11)
            rise = k * (-0.12 + 0.43 * j + rng.uniform(-0.15, 0.15) - 0.14 * (i % 2 == 0))
            ring.append((x + length * cos(a), z + length * sin(a), h + rise))
            dye = blend(shadow, glow, rng.uniform(0.13, 0.43) if i % 2 else rng.uniform(0.61, 0.99))
            colors.append(dye)
        for i, p in enumerate(ring):
            a, b = colors[i - 1], colors[i]
            face([ring[i - 1], p, top], [a, b, glow], smooth=True)
            face([p, ring[i - 1], bottom], [b, a, shadow], smooth=True)
            if j or i % 4:
                continue
            angle = start + tau * i / (2 * n) + 0.51
            if variety == "willow":
                leaf(*p, angle, k * 0.2, k * 0.18, -k * rng.uniform(0.59, 1.12), mid, "66c389")
            elif variety == "apple":
                fruit(*p, k * 0.097, "da2724")
            else:
                leaf(*p, angle, k * 0.39, k * 0.14, k * rng.uniform(-0.07, 0.3), b, tone(tip, 1.11))


def cypress(x, z, h, k, fx, fz):
    for j in range(7):
        r = k * (1.42 - 0.179 * j)
        a, b, y = x + fx * j / 7, z + fz * j / 7, h + k * (1.41 + 1.04 * j)
        top = (a, b, y + k * (2.49 if j < 5 else 1.96))
        bottom = (a, b, y - k * 0.47)
        dye = blend("0d5247", "76ab29", 0.085 * j)
        row, ink = [], []
        for i in range(14):
            angle = j + i * tau / 14
            w = r * (0.74 if i % 2 else 1.11) * (1 + 0.13 * cos(j + i * 0.84))
            row.append((a + w * cos(angle), b + w * sin(angle), y + 0.31 * k * sin(i + j)))
            ink.append(tone(dye, 0.64 + 0.65 * (i % 2)))
        for i, p in enumerate(row):
            face([p, row[i - 1], bottom], [ink[i], ink[i - 1], "16392d"], smooth=True)
            face([row[i - 1], p, top], [ink[i - 1], ink[i], tone(dye, 1.79)], smooth=True)


def crown(shop, rng, x, z, k, variety, focus=None):
    y = sample(shop.region, x, z)
    fx, fz = rng.uniform(-0.55, 0.55) * k, rng.uniform(-0.55, 0.55) * k
    # Give a mounted rider room below even the shortest apple trees.
    lift = max(0, 4.36 - 2.67 * k) + (0.94 if variety == "willow" else 0)
    apex = (x + fx, z + fz, y + lift + 6.93 * k)
    fork = (x - fx * 0.29, z - fz * 0.33, y + lift + 2.98 * k)
    with batch(BARK[shop.region]):
        with shop.mark("heartwood" if focus else "tree"):
            limb([(x, z, y - k), (x, z, y + 0.4 * k), fork, (x + fx, z, y + lift + 4.21 * k), apex],
                 [k * r for r in (0.81, 0.57, 0.37, 0.29, 0.08)],
                 ["453739", "624130", "985436", "80412c", "48302f"], 9 if focus else 6)
        for i in range(7 if focus else 3):
            a = 2.4 * i + fz
            u, v = x + k * 1.64 * cos(a), z + k * 1.64 * sin(a)
            limb([(x, z, y + k * 1.42), (x + k * 0.68 * cos(a + 0.27), z + k * 0.68 * sin(a + 0.27),
                  y + 0.39 * k), (u, v, sample(shop.region, u, v) - 0.12)],
                 [0.35 * k, 0.31 * k, 0.04 * k], ["764332", "956239", "476041"], 5)
    leaves = focus or LEAVES[shop.region]
    if focus:
        shop.pivots[focus] = (x, 10.4 if shop.region == 0 else fork[2], z)
    if variety == "cypress":
        with batch(leaves):
            cypress(x, z, y + lift * 0.21, k, fx, fz)
        return
    for i in range(7 if focus else 4):
        a = i * 2.4 + fx
        reach = k * rng.uniform(1.71, 2.69)
        end = (x + reach * cos(a), z + reach * sin(a), y + lift + k * (4.39 + 0.6 * (i % 4)))
        bend = (x + 0.64 * reach * cos(a - 0.26), z + 0.64 * reach * sin(a - 0.26), end[2] - k * 1.14)
        with batch(BARK[shop.region]):
            limb([fork, bend, end], [k * 0.25, k * 0.18, k * 0.09], ["613628", "9a6044", "794036"], 5)
        with batch(leaves):
            spray(rng, end, k * rng.uniform(1.52, 2.18), variety, 0.16 + 0.116 * (i % 4), 7)
            if focus or i % 2 == 0:
                u, v, h = end
                spray(rng, (u - fx, v + fz, h + 1.21 * k), 1.47 * k, variety, 0.55, 5)
    with batch(leaves):
        spray(rng, apex, 2.1 * k, variety, 0.76, 8)


def trees(shop, rng):
    r = shop.region
    if r == 0:
        crown(shop, rng, *OAK, 1.24, "oak", "Anim_Canopy")
    if r == 2:
        crown(shop, rng, -55, -78, 2.54, "elder", "Anim_Aethel_Canopy")
    west, east, north, south = BOUNDS[r]
    palette = [("oak", "lime", "cypress", "cypress", "blossom", "maple"),
               ("willow", "willow", "cypress", "lime"),
               ("elder", "elder", "blossom", "lime", "oak")][r]
    for _ in range(12000):
        x, z = rng.uniform(west, east), rng.uniform(north, south)
        k = rng.uniform(0.69, 1.18) * (1.42 if r == 2 else 1)
        if not clear(shop, x, z, 1.68 * k):
            continue
        if any(hypot(x - u, z - v) < 2.3 * (s + k) for u, v, s in shop.trees):
            continue
        if (r == 0 and -28 < x < 11 and z > 34) or (r == 2 and hypot(x + 55, z + 78) < 9):
            continue
        variety = rng.choice(palette)
        if r == 2 and x < -55:
            variety = rng.choice(("apple", "apple", "blossom"))
            k *= 0.79
        crown(shop, rng, x, z, k, variety)
        shop.trees.append((x, z, k))
        if len(shop.trees) == (46, 48, 65)[r]:
            break
    print(len(shop.trees), "trees in addition to focal canopies", flush=True)


def tussock(rng, x, z, h, s, r, bloom=False):
    for i in range(6):
        a = i * 2.4 + x
        high = s * rng.uniform(0.4, 1)
        leaf(x, z, h - 0.062, a, s * rng.uniform(0.44, 1.04), s * 0.096, high,
             ("496125", "135e5a", "14533a")[r], ("e1e337", "b6df5c", "70e6a3")[r])
    if bloom:
        for i in range(3):
            a = tau * i / 3 + x + 0.32
            u, v = x + s * 0.48 * cos(a), z + s * 0.48 * sin(a)
            leaf(x, z, h - 0.064, a, s * 0.48, 0.032, (1.14 + 0.11 * i) * s, "36712e", "bdcb58")
            fruit(u, v, h - 0.07 + (1.14 + 0.11 * i) * s, 0.081 + 0.006 * i, ("ffaf2b", "dc7ad9", "ffa7b5")[r],
                HONEY if r == 0 else EARTH)


def terrain_detail(shop, rng):
    r = shop.region
    west, east, north, south = BOUNDS[r]
    candidates = []
    for _ in range(30000):
        x, z = rng.uniform(west, east), rng.uniform(north, south)
        if clear(shop, x, z, 0.23):
            candidates.append((x, z, sample(r, x, z)))
        if len(candidates) == (355, 485, 480)[r]:
            break
    with batch(GROUND[r]):
        for i, (x, z, h) in enumerate(candidates[:72]):
            w = rng.uniform(0.47, 1.46)
            if clear(shop, x, z, w):
                with shop.mark("outcrop"):
                    stone(x, z, h, (w, 0.84 * w, w * 0.67), ("b57956", "668779", "677261")[r], 7)
    with batch(LEAVES[r]):
        with shop.mark("verge", "grass"):
            for i, (x, z, h) in enumerate(candidates):
                if i < 72 or i % 5 == 0:
                    k = rng.uniform(0.48, 1.1)
                    stone(x, z, h + 0.14, (k, 0.82 * k, k * 0.76), ("57a239", "238762", "2e9b51")[r], 6)
                else:
                    s = rng.uniform(0.31, 0.66) + (0.57 if r == 1 and coast(r, x, z) < 4 else 0)
                    tussock(rng, x, z, h, s, r, i % 6 == 0)


def grain(shop, rng):
    with batch(LEAVES[0]):
        with shop.mark("sunwheat", "grass"):
            for i in range(39):
                for j in range(30):
                    x = -24 + 0.86 * i + 0.21 * sin(i * 3.75 + j)
                    z = 33 + 0.82 * j + rng.uniform(-0.28, 0.28)
                    if not clear(shop, x, z, 0.39):
                        continue
                    h = sample(0, x, z) - 0.14
                    for a in range(3):
                        w = rng.uniform(0.87, 1.22)
                        leaf(x, z, h, 2 * a + j, 0.33, 0.11, w, "ae611d", "fff296")
                    leaf(x, z, h + 0.6, j, 0.31, 0.152, w * 0.64, "db8623", "ffec72")


def build(shop):
    rng = Random(7789 + shop.region * 19)
    trees(shop, rng)
    terrain_detail(shop, rng)
    if shop.region == 0:
        grain(shop, rng)
