"""Orchards, tidal willows and sunlit oak crowns. All scales are in metres."""

from math import atan2, cos, hypot, sin, tau
from random import Random

from . import limestone, terraces
from .ground import BOUNDS, GROUND
from .kit import BARK, EARTH, HONEY, LEAVES, batch, blend, face, foundry, local, tone
from .layout import CLEARINGS, GATHER, OAK, PLACES
from .relief import coast, path, sample

# Shadow, midtone and the lit tips of the outer crown.
CROWNS = {
    "lime": ("104642", "46804c", "bbb95b"),
    "oak": ("0c4246", "357747", "97b055"),
    "willow": ("0c4650", "18876f", "90c284"),
    "apple": ("29542f", "659b32", "dbce69"),
    "blossom": ("662949", "d16a86", "ffc2b8"),
    "maple": ("a03a27", "eb8327", "ffe866"),
    "cypress": ("14393f", "176757", "96b946"),
    "elder": ("0b3236", "11654e", "9fb861"),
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

    def bent(s):
        return tuple(foundry.Vector((dx + s * dz, 0.81 * dz - s * dx, 0.71)).normalized())

    face(
        [
            (x, z, h),
            (u + dz * width, v - dx * width, y),
            (x + dx * reach, z + dz * reach, h + rise),
            (u - dz * width, v + dx * width, y - 0.03),
        ],
        [base, mid, tip, tone(mid, 1.15)],
        mat,
        normals=[(0, 0, 1), bent(0.46), bent(0), bent(-0.46)],
    )


def limb(row, sizes, colors, n):
    foundry.sweep([local(p) for p in row], sizes, colors, n, bark=True)


def fruit(x, z, y, w, color, mat=EARTH):
    """Petal folds around a continuous sunlit cap."""
    tip = (x + 0.02, z - w * 0.13, y + w * 1.31)
    row = [(x + cos(x + i * tau / 4) * w, z + sin(x + i * tau / 4) * w, y + w * 0.28 * sin(i)) for i in range(4)]
    for i, p in enumerate(row):
        face([p, row[i - 1], (x, z, y - w * 1.22)], [color, color, tone(color, 0.53)], mat, True)
        face([row[i - 1], p, tip], [color, color, tone(color, 1.62)], mat, True)


def leaf_mass(pos, tiers, tip, foot, axis, pigment):
    """Ellipsoid normals combine the branch volume with the light field of the crown."""

    def vertex(q, dye):
        a, b, c = q
        x, z, h = pos
        radial = foundry.Vector((a - x, b - z, (c - h) * 1.48)).normalized()
        u, v, w = axis
        wrap = foundry.Vector((a - u, b - v, (c - w) * 1.19)).normalized()
        n = (radial * 0.62 + wrap * 0.38 + foundry.Vector((0, 0, 0.088))).normalized()
        return q, dye, tuple(n)

    def crease(a, b, c, d):
        diagonal = c - a
        left = (b - a).cross(diagonal).normalized()
        right = diagonal.cross(d - a).normalized()
        return left.dot(right)

    def patch(*row):
        if len(row) == 4:
            # A rolled edge can be concave. Split on the diagonal that
            # keeps the two triangles facing the same side of the bough.
            a, b, c, d = (foundry.Vector(p) for p, _, _ in row)
            if crease(a, b, c, d) < crease(b, c, d, a):
                row = (*row[1:], row[0])
        coords, inks, normals = zip(*row)
        face(coords, list(inks), normals=normals)

    base = vertex(foot, pigment[0])
    peak = vertex(tip, pigment[1])
    last = []
    for j, row in enumerate(tiers):
        ring = [vertex(*v) for v in row]
        if j == 0:
            for i, p in enumerate(ring):
                patch(p, ring[i - 1], base)
        elif len(last) == len(ring):
            for i, p in enumerate(ring):
                patch(last[i - 1], last[i], p, ring[i - 1])
        elif len(last) < len(ring):
            for i, p in enumerate(last):
                patch(last[i - 1], p, ring[2 * i - 1])
                patch(last[i - 1], ring[2 * i - 1], ring[2 * i - 2])
                patch(p, ring[2 * i], ring[2 * i - 1])
        else:
            for i, p in enumerate(ring):
                patch(last[2 * i - 1], p, ring[i - 1])
                patch(last[2 * i - 2], last[2 * i - 1], ring[i - 1])
                patch(last[2 * i - 1], last[2 * i], p)
        last = ring
    for i, p in enumerate(last):
        patch(last[i - 1], p, peak)


def billow(pos, rim, k, shift, drop, sway, hue, seed, twice):
    """Roll a bough under itself. Split alternate lobes around a darker recessed notch."""
    x, z, h = pos
    row = []
    for i, (q, ink) in enumerate(rim):
        u, v, y = q[0] - x, q[1] - z, q[2] - h
        lobe = sin(seed + 2.416 * i)
        grain = cos(seed * 0.61 + 5.38 * i)
        width = shift * (1.04 + 0.142 * lobe)
        tip = (x + width * u - sway * v, z + width * v + sway * u, h + drop * k + y * 0.72 + k * 0.12 * grain)
        row.append((tip, blend(ink, hue, 0.25 + 0.16 * lobe)))
        if twice:
            r, dye = rim[(i + 1) % len(rim)]
            a, b = 0.51 * (r[0] + q[0] - 2 * x), 0.51 * (r[1] + q[1] - 2 * z)
            width = shift * (0.84 + 0.14 * grain)
            scoop = 0.59 * y + (0.063 + 0.18 * lobe) * k
            recess = (x + width * a - sway * b, z + width * b + sway * a, h + drop * k + scoop)
            row.append((recess, tone(blend(dye, hue, 0.47 - 0.17 * grain), 0.74)))
    if drop > 0 and twice:
        # Fair the top of a bough, leaving the hanging shoots scalloped.
        def fair(i):
            return tuple(
                0.64 * b + 0.18 * (a + c) for a, b, c in zip(row[i - 1][0], row[i][0], row[(i + 1) % len(row)][0])
            )

        return [(fair(i), ink) for i, (_, ink) in enumerate(row)]
    return row


def frond(p, k, heading, hue, light):
    """Five sun-catching blades fan out from a vein attached to the lip."""
    x, z, h = p
    u, v = cos(heading), sin(heading)
    base = x - 0.21 * k * u, z - 0.21 * k * v, h + 0.06 * k
    mid = x + 0.066 * k * u, z + 0.066 * k * v, h + 0.105 * k
    n = (u * 0.6, v * 0.6, 0.8)
    edge = []
    for i in range(11):
        a = heading + (i - 5) * 0.274
        r = (0.16 if i % 2 == 0 else 0.32) * (1 + 0.22 * cos(heading + 2 * i))
        q = x + k * r * cos(a), z + k * r * sin(a), h + k * (0.12 - 0.58 * r + 0.087 * sin(i + heading))
        direction = tuple(foundry.Vector((cos(a), sin(a), 0.33 + 0.46 * sin(i + heading))).normalized())
        edge.append((q, light if i % 2 else hue, direction))
    for a, b in zip([(base, hue, n), *edge], [*edge, (base, hue, n)]):
        points, inks, bent = zip((mid, light, n), a, b)
        face(points, list(inks), normals=bent)


def pendant(lip, axis, k, shade, light):
    """Hook two scalloped sprays under the exposed rim of a large branch."""
    x, z, _ = axis
    j = max(range(len(lip)), key=lambda i: hypot(lip[i][0][0] - x, lip[i][0][1] - z))
    for side in (-1, 1):
        (u, v, h), dye = lip[(j + side) % len(lip)]
        angle = atan2(v - z, u - x) + side * 0.26
        dx, dz = cos(angle), sin(angle)
        root = (u, v, h), dye, (dx, dz, 0)
        mid = (u + 0.12 * k * dx, v + 0.12 * k * dz, h - 0.14 * k), light, (0.8 * dx, 0.8 * dz, 0.6)
        last = root
        for i in range(-4, 5):
            a = angle + i * 0.28
            length = (0.32 if i % 2 else 0.19) * (1.0 + 0.22 * sin(a + i))
            down = length * (1.23 - 0.067 * i * i)
            point = (u + k * length * cos(a), v + k * length * sin(a), h - k * down)
            normal = tuple(foundry.Vector((cos(a), sin(a), 0.36 - 1.45 * down)).normalized())
            tip = point, blend(dye, light, 0.75) if i % 2 else shade, normal
            points, inks, normals = zip(mid, last, tip)
            face(points, list(inks), normals=normals)
            last = tip
        points, inks, normals = zip(mid, last, root)
        face(points, list(inks), normals=normals)


def spray(rng, pos, k, variety, sun, n, axis=None, focus=False):
    """Rolled tiers with an irregular, overhanging exterior and shaded understorey."""
    x, z, h = pos
    base, mid, tip = CROWNS[variety]
    light = blend(mid, tip, sun)
    shadow = blend(base, mid, 0.13 * sun)
    start = rng.uniform(0, tau)
    tiers = []
    for j in range(2):
        rim = []
        for i in range(n):
            radius, raise_by, lightness = (
                rng.uniform(0.87, 1.14),
                rng.uniform(-0.17, 0.17),
                rng.uniform(0.41, 0.89),
            )
            turn, swell, warmth = rng.uniform(-0.22, 0.22), rng.uniform(0.93, 1.08), rng.uniform(-0.13, 0.14)
            a = start + (i + turn + 0.19 * j) * tau / n
            length = k * radius * (1.0 if not j else 0.81) * (1.0 + 0.061 * cos(i * 2.95 + start))
            drop = k * ((-0.13 if not j else 0.41) + raise_by) * swell
            p = (x + length * cos(a), z + length * sin(a), h + drop)
            ink = blend(shadow, light, lightness * (0.61 + 0.55 * j) + warmth)
            rim.append((p, ink))
        if not j:
            tiers.append(billow(pos, rim, k, 0.65, -0.32, -0.087, shadow, start, False))
            lip = billow(pos, rim, k, 1.0, -0.01, 0.02, shadow, start, True)
            if focus and sun < 0.55:
                pendant(lip, axis, k, shadow, light)
            for i in range(0, n, 2):
                p, dye = lip[2 * i]
                angle = start + tau * i / n + 0.25
                if variety == "willow":
                    leaf(*p, angle, k * 0.24, k * 0.156, -k * rng.uniform(0.49, 0.88), mid, "68ad86")
                elif variety == "apple":
                    fruit(*p, k * 0.097, "c0442c")
                else:
                    rise = rng.uniform(-0.11, 0.29)
                    if focus or (i == 0 and n == 7 and sun < 0.4):
                        frond(p, k, angle + rise, dye, blend(light, tip, 0.21))
            tiers.append(lip)
            continue
        if focus:
            # Tuck a warm, narrower tier below the peak. The turn of each
            # branch catches light on a different row of outer leaves.
            tiers.append(billow(pos, rim, k, 1.13, -0.147, -0.093, mid, start + 1.23, True))
            tiers.append(billow(pos, rim, k, 0.98, 0.061, 0.03, light, start + 3.1, True))
            tiers.append(billow(pos, rim, k, 0.59, 0.274, 0.14, tip, start + 2.35, True))
        else:
            tiers.append(billow(pos, rim, k, 0.95, 0.03, 0.098, light, start + 1.23, False))
    peak = (x + 0.13 * k * cos(start), z + 0.21 * k * sin(start), h + (0.788 + 0.097 * sin(start * 1.39)) * k)
    leaf_mass(pos, tiers, peak, (x, z, h - 0.53 * k), axis or pos, (shadow, blend(light, tip, 0.49)))


def cypress(x, z, h, k, fx, fz):
    for j in range(7):
        r = k * (1.42 - 0.179 * j)
        a, b, y = x + fx * j / 7, z + fz * j / 7, h + k * (1.41 + 1.04 * j)
        top = (a, b, y + k * (2.49 if j < 5 else 1.96))
        bottom = (a, b, y - k * 0.47)
        dye = blend("155049", "7fa340", 0.085 * j)
        rim = []
        for i in range(14):
            angle = j + i * tau / 14
            w = r * (0.74 if i % 2 else 1.11) * (1 + 0.13 * cos(j + i * 0.84))
            p = (a + w * cos(angle), b + w * sin(angle), y + 0.31 * k * sin(i + j))
            rim.append((p, tone(dye, 0.79 + 0.31 * (i % 2))))
        leaf_mass((a, b, y), [rim], top, bottom, (x, z, y - 0.47 * k), ("103933", tone(dye, 1.85)))


def crown(shop, rng, x, z, k, variety, focus=None):
    y = sample(shop.region, x, z)
    shop.beds.append((x, z, 2.26 * k))
    fx, fz = rng.uniform(-0.55, 0.55) * k, rng.uniform(-0.55, 0.55) * k
    # Give a mounted rider room below even the shortest apple trees.
    lift = max(0, 4.36 - 2.67 * k) + (0.94 if variety == "willow" else 0)
    apex = (x + fx, z + fz, y + lift + 6.93 * k)
    axis = (x + fx * 0.47, z + fz * 0.47, y + lift + 5.25 * k)
    fork = (x - fx * 0.29, z - fz * 0.33, y + lift + 2.98 * k)
    with batch(BARK[shop.region]):
        with shop.mark("heartwood" if focus else "tree"):
            limb(
                [(x, z, y - k), (x, z, y + 0.4 * k), fork, (x + fx, z, y + lift + 4.21 * k), apex],
                [k * r for r in (0.81, 0.57, 0.37, 0.29, 0.08)],
                ["27211d", "6e4a32", "ba7849", "8c5333", "56362c"],
                9 if focus else 6,
            )
        for i in range(7 if focus else 3):
            a = 2.4 * i + fz
            u, v = x + k * 1.64 * cos(a), z + k * 1.64 * sin(a)
            root = [
                (x, z, y + k * 1.42),
                (x + k * 0.68 * cos(a + 0.27), z + k * 0.68 * sin(a + 0.27), y + 0.39 * k),
                (u, v, sample(shop.region, u, v) - 0.12),
            ]
            radii = [0.35 * k, 0.31 * k, 0.04 * k]
            bark = ["86532f", "74482e", "263b31"]
            limb(root, radii, bark, 5)
    leaves = focus or LEAVES[shop.region]
    with batch(LEAVES[shop.region]):
        with shop.mark("root florets", "grass"):
            for i in range(14 if focus else 2):
                a = 2.4 * i + fz + 1.17
                r = k * (1.24 + 0.37 * sin(1.59 * i))
                u, v = x + r * cos(a), z + r * sin(a)
                terraces.rosette(
                    foundry,
                    u,
                    -v,
                    sample(shop.region, u, v),
                    (0.54 + 0.25 * cos(a)) * k,
                    i + round(x + z),
                    i % 3 == 0,
                )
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
            spray(rng, end, k * rng.uniform(1.52, 2.18), variety, 0.16 + 0.116 * (i % 4), 7, axis, focus)
            if focus or i % 2 == 0:
                u, v, h = end
                spray(rng, (u - fx, v + fz, h + 1.21 * k), 1.47 * k, variety, 0.55, 5, axis, focus)
    with batch(leaves):
        spray(rng, apex, 2.1 * k, variety, 0.76, 8, axis, focus)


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
             ("496125", "135e5a", "14533a")[r], ("c5c659", "a8c86b", "7dc292")[r])
    if bloom:
        for i in range(3):
            a = tau * i / 3 + x + 0.32
            u, v = x + s * 0.48 * cos(a), z + s * 0.48 * sin(a)
            leaf(x, z, h - 0.064, a, s * 0.48, 0.032, (1.14 + 0.11 * i) * s, "36712e", "bdcb58")
            fruit(u, v, h - 0.07 + (1.14 + 0.11 * i) * s, 0.081 + 0.006 * i, ("ffaf2b", "dc7ad9", "ffa7b5")[r],
                HONEY if r == 0 else EARTH)


def sectors(sides):
    """Three samples per facet retain both the seeded footprint and the succeeding plants."""
    heading = foundry.rand(0, tau)
    rings = []
    for z, scale in [(-0.32, 0.94), (0.46, 0.82), (1, 0.56)]:
        row = []
        for i in range(sides):
            a = heading + i * tau / sides + z * 0.36
            k = scale * foundry.rand(0.88, 1.12)
            row.append((k * cos(a), k * sin(a), z + k * foundry.rand(-0.14, 0.14)))
        rings.append(row)
    return rings


def outcrop(shop, x, z, h, w):
    """Preserve the surveyed ankle and shoulder, then cut a fault into the exposed cap."""
    shop.beds.append((x, z, 1.94 * w))
    foot, shoulder, crown = sectors(7)

    def ring(row, s, t, ao, growth):
        pts = [(u * s, v * s, c * t) for u, v, c in row]
        return [
            (
                (x + u * w, -z + v * 0.84 * w, h + c * 0.67 * w),
                foundry.tone(limestone.patina((u, v, c), ao, 1, growth), 255),
            )
            for u, v, c in pts
        ]

    crown = [(u * (0.65 + 0.08 * a), v * (0.65 + 0.08 * b), c) for (u, v, _), (a, b, c) in zip(shoulder, crown)]
    beds = [
        ring(foot, 1, 1, 0.32, 0),
        ring(shoulder, 1, 1, 0.91, 0.06),
        ring(shoulder, 0.87, 1.14, 0.39, 0),
        ring(shoulder, 0.97, 1.32, 0.88, 0.18),
        ring(crown, 1, 0.93, 1.02, 0.86),
    ]
    # The upper crown has a broken, recessed lip. Retain the surveyed
    # clearance from shoulder to summit even where stone has fallen away.
    shoulder_points = [(a, -b, c) for (a, b, c), ink in beds[1]]
    for i, p in enumerate(shoulder_points):
        shop.setbacks["outcrop"].append((shoulder_points[i - 1], p, (x, z, h + 0.67 * w)))
    last = []
    for j, row in enumerate(beds):
        for i, p in enumerate(row):
            if j:
                points, inks = zip(last[i - 1], last[i], p, row[i - 1])
                foundry.face(points, list(inks), smooth=True)
            if j == len(beds) - 1:
                points, inks = zip(row[i - 1], p, ((x, -z, h + 0.71 * w), "76734f"))
                foundry.face(points, list(inks), smooth=True)
        last = row


def brushwood(x, z, h, k):
    shade, mid, tip = "113f3d", "458044", "a5ba5c"
    tiers = []
    for j, ring in enumerate(sectors(6)[:2]):
        row = []
        for u, v, c in ring:
            p = (x + k * u, z - 0.82 * k * v, h + k * (0.35 + 0.68 * c))
            row.append((p, blend(shade if j == 0 else mid, mid if j == 0 else tip, 0.51 + 0.37 * u)))
        tiers.append(row)
    leaf_mass(
        (x, z, h + 0.39 * k),
        tiers,
        (x + 0.083 * k, z, h + 0.94 * k),
        (x, z, h - 0.28 * k),
        (x, z, h + 0.41 * k),
        (shade, tip),
    )
    for j in (0, 2, 4):
        p, c = tiers[1][j]
        leaf(*p, j + k, 0.26 * k, 0.14 * k, 0.23 * k, mid, tip)


def skirt(shop, x, z, w):
    for j in range(3):
        a = x + 2.4 * j
        u, v = x + w * 0.88 * cos(a), z + w * 0.79 * sin(a)
        h = sample(shop.region, u, v)
        if j == 0:
            terraces.rosette(foundry, u, -v, h, 0.33 * w, round(x * 19 - z), True)
        else:
            t = w * (0.22 if j == 1 else 0.14)
            rim = foundry.circle(u, -v, h - t * 0.63, t, 5, a)
            for i in range(5):
                foundry.face(
                    [rim[i - 1], rim[i], (u + 0.02, -v, h + t * 0.62)],
                    ["494434", "494434", "b7a688"],
                    smooth=True,
                )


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
    rocks = {}
    with batch(GROUND[r]):
        for i, (x, z, h) in enumerate(candidates[:72]):
            w = rng.uniform(0.47, 1.46)
            if clear(shop, x, z, w):
                with shop.mark("outcrop"):
                    outcrop(shop, x, z, h, w)
                rocks[i] = w
        with shop.mark("gravel", "grass"):
            for i, w in rocks.items():
                x, z, _ = candidates[i]
                skirt(shop, x, z, w)
    with batch(LEAVES[r]):
        with shop.mark("verge", "grass"):
            for i, (x, z, h) in enumerate(candidates):
                if i < 72 or i % 5 == 0:
                    k = rng.uniform(0.48, 1.1)
                    if i in rocks:
                        x, z = x + rocks[i] * cos(z), z + rocks[i] * sin(z)
                        h, k = sample(r, x, z), k * 0.54
                    brushwood(x, z, h, k)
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
                        u, v = cos(2 * a + j), sin(2 * a + j)
                        b = (x + 0.16 * u + 0.10 * v, z + 0.16 * v - 0.10 * u, h + w * 0.62)
                        tip = (x + 0.36 * u, z + 0.36 * v, h + w)
                        face(
                            [(x, z, h), b, tip],
                            ["995a1e", "f9b72a", "fff296"],
                            normals=[(0, 0, 1), (0.6 * u, 0.6 * v, 0.8), (0.8 * u, 0.8 * v, 0.6)],
                        )
                    leaf(x, z, h + 0.23, j, 0.31, 0.152, w * 0.98, "db8623", "ffec72")


def build(shop):
    rng = Random(7789 + shop.region * 19)
    trees(shop, rng)
    terrain_detail(shop, rng)
    if shop.region == 0:
        grain(shop, rng)
