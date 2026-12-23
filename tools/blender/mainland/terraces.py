"""Stonework in the Z-up foundry. Keep the top course separate from the soil."""

from collections import defaultdict
from itertools import pairwise
from math import ceil, cos, floor, sin, tau
from random import Random


def margin(ground, x, y, height):
    """Feather the stone pigment one row before a level course meets a grade."""
    ring = ((1, 0), (1, 1), (0, 1), (-1, 0), (-1, -1), (0, -1))
    flat = [abs(ground(x + u, y + v) - height) < 0.001 for u, v in ring]
    return not all(flat) and any(side and flat[i - 1] for i, side in enumerate(flat))


def ashlar(shop, a, b, level, width, rise, length=1.04):
    """Divided retaining courses with an inset bed and individually cut arrises."""
    x, y = a
    u, v = b[0] - x, b[1] - y
    span = (u * u + v * v) ** 0.5
    count = max(1, round(span / length))
    rng = Random(round(x * 31 + y * 17 + level * 1000))
    u, v = u / span, v / span
    for i in range(count):
        start, end = span * i / count, span * (i + 1) / count
        mid = (start + end) / 2
        half = (end - start) / 2 - 0.007
        dye = rng.choice(("b89e81", "b19b7f", "c4ae8e", "c4aa85", "bbaa95"))
        rings = [
            (-0.085, 0, "4b4235"),
            (rise * 0.54, 0, shop.tone(dye, 0.61)),
            (rise, min(0.038, width * 0.19), shop.tone(dye, 1.18)),
        ]
        lower = shade = None
        for j, (h, bevel, pigment) in enumerate(rings):
            row = []
            for s, t in [(-1, -1), (1, -1), (1, 1), (-1, 1)]:
                along = mid + (half - bevel) * s
                cross = (width / 2 - bevel) * t
                row.append((x + along * u - cross * v, y + along * v + cross * u, level + h))
            if j:
                shop.link(lower, row, [shade, shade, pigment, pigment], smooth=True)
            lower, shade = row, pigment
        shop.face(row, pigment, smooth=True)


def rosette(shop, x, y, h, size, seed, bloom=False):
    """Folded leaves and a small inflorescence anchored to the local substrate."""
    random = Random(seed)
    foot = (x, y, h - 0.046)
    for i in range(5):
        a = i * 2.4 + seed
        r = random.uniform(0.34, 0.68) * size
        z = random.uniform(0.38, 0.82) * size
        tip = shop.polar(x, y, h + z, r, a)
        left = shop.polar(x, y, h + z * 0.61, r * 0.79, a - 0.37)
        m = shop.polar(x, y, h + z * 0.78, r * 0.58, a)
        q = shop.polar(x, y, h + z * 0.61, r * 0.79, a + 0.37)
        shop.face(
            [m, q, foot, left, tip, q], ["62803d", "386545", "24382b", "608543", "b5bf65", "386545"], smooth=True
        )
    if bloom:
        p = (x, y, h + size * 0.87)
        tint = random.choice(("f7bc4c", "faf0cc", "cc8bbb", "a3b8ff"))
        shop.face([foot, (x + 0.026, y, p[2]), p], "69813e")
        petal = [shop.polar(x, y, p[2] + 0.04, size * 0.155, tau * i / 5) for i in range(5)]
        for i in range(5):
            shop.face([p, petal[i - 1], petal[i]], ["f8b640", tint, tint], smooth=True)


def clover(shop, x, y, h, size, seed):
    """Three cupped leaflets with a pale chevron and a shared shaded crown."""
    foot = (x, y, h - 0.023)
    for i in range(3):
        a = seed + tau * i / 3
        r = size * (0.89 + 0.17 * cos(seed + i))
        tip = shop.polar(x, y, h + r * 0.55, r, a)
        left = shop.polar(x, y, h + r * 0.49, r * 0.65, a - 0.56)
        right = shop.polar(x, y, h + r * 0.53, r * 0.69, a + 0.51)
        centre = shop.polar(x, y, h + r * 0.61, r * 0.58, a)
        shop.face(
            [centre, left, tip, right, foot, left],
            ["a4c26a", "426535", "659146", "457747", "1a3830", "426535"],
            smooth=True,
        )


def socket(shop, u, v, bed):
    """Recess a level octagonal shoe where a bank is steeper than the plinth is deep."""
    x, y, h = bed
    boundary = [(-1, -1), (0, -1), (1, -1), (1, 0), (1, 1), (0, 1), (-1, 1), (-1, 0)]
    lip = shop.circle(x, y, h - 0.018, 0.625, 8, 5 * tau / 8)
    outer = [shop.vertex(u + i, v + j) for i, j in boundary]
    shop.group("Sanctuary_Ground")
    for i, p in enumerate(outer):
        q = outer[i - 1]
        shop.face([q[:3], p[:3], lip[i], lip[i - 1]], [q[4:], p[4:], "716146", "574732"], smooth=True)
    shop.group("Limestone_Curbs")
    seat = shop.circle(x, y, h, 0.57, 8, 5 * tau / 8)
    shop.link(lip, seat, ["514735", "514735", "d1b995", "d1b995"])
    for i, p in enumerate(seat):
        shop.face([seat[i - 1], p, (x, y, h)], ["81745c", "81745c", "302a21"], smooth=True)


def corbel(shop, x, y, h):
    """Seat the exposed corner of a rim lantern on two projecting courses."""
    shop.group("Limestone_Curbs")
    shop.lathe(
        x,
        y,
        [
            (h - 0.85, 0.29, "485246"),
            (h - 0.38, 0.46, "807965"),
            (h - 0.24, 0.54, "62543f"),
            (h - 0.20, 0.63, "92806a"),
            (h - 0.10, 0.63, "b7a081"),
            (h - 0.068, 0.57, "6a7046"),
        ],
        8,
        x + y,
    )


def abutment(shop, p, q, high, low):
    """Close the interval between a level tread and the neighbouring grade exactly."""
    a, b = high
    c, d = low
    if (a - c) * (b - d) < 0:
        t = (a - c) / (a - c - b + d)
        mid = tuple(x + (y - x) * t for x, y in zip(p, q))
        z = a + (b - a) * t
        abutment(shop, p, mid, (a, z), (c, z))
        abutment(shop, mid, q, (z, b), (z, d))
    elif a + b < c + d:
        abutment(shop, q, p, (d, c), (b, a))
    elif a != c or b != d:
        shop.face([(*p, c), (*q, d), (*q, b), (*p, a)], ["675343", "675343", "ad9778", "ad9778"])


def quarry(floors, sample):
    """Fit the saddle to the actual probe heights. Keep the lamp shoes on their survey marks."""

    def bed(x, end, b, t, level=None):
        if level is None:
            values = [
                round(sample(i / 2 + 0.25, j / 2 + 0.25) * 1000)
                for i in range(round(2 * x), round(2 * end))
                for j in range(round(2 * b), round(2 * t))
            ]
            if max(values) - min(values) > 38:
                assert end - x > 0.5, (x, b, values)
                mid = x + (end - x) / 2
                bed(x, mid, b, t)
                bed(mid, end, b, t)
                return
            level = (max(values) + min(values)) / 2000
        for i in range(round(2 * x), round(2 * end)):
            for j in range(round(2 * b), round(2 * t)):
                floors[i / 2, j] = level

    # Landing at the head of the old market, then the turn down to the gardens.
    bed(57, 58, 32, 35)
    bed(57, 61, 35, 38, 4)
    bed(61, 62, 35, 36, 4)
    bed(62, 65, 35, 35.5, 3.993)
    bed(62, 65, 35.5, 36, 3.968)
    # The lanterns stand on separate terraces. The stair between them sits
    # outside the navigation grid and takes three equal rises.
    bed(63, 65, 30, 32.5, 4.1422)
    bed(63, 65, 32.5, 33, 4.1082)
    bed(63, 65, 33, 33.5, 4.0742)
    bed(63, 65, 33.5, 35, 4.0403)
    # Run the longer flight across the fall line, widening at its turn.
    for j in range(58, 70):
        b = j / 2
        if b >= 33:
            bed(58, 59, b, b + 0.5)
            bed(59, 61, b, b + 0.5)
        bed(61, 63, b, b + 0.5)


# Anchor the low and high ends of each flight on the surveyed grid.
# Axes are easting, northing. The width is measured across a horizontal
# tread. A half-metre miter keeps the coping clear of the probe centres.
WIDTH = 2.5
FLIGHTS = (
    ((-61, -32), (-53, -16)),  # Awakening Dais and meadow
    ((-50, 21), (-50, 24), (-53.5, 31)),  # Blossom Grove
    ((46.5, 17), (54, 32)),  # Cloister to the forge
    ((58, -28), (58, -25), (62, -17), (62, -13)),  # Cloister to the harbour
)
BROOK = (FLIGHTS[0][-1], (-55.5, -11))
# The grade beyond these edges is cut away. Run the flat paving up to the nosing.
APRONS = {
    (x, y)
    for run in (*FLIGHTS[1:], BROOK)
    for u, y in (run[0], run[-1])
    if (u, y) != BROOK[0]
    for x in range(floor(u), ceil(u + WIDTH) + 1)
}


def stair_plan(sample):
    """Key the quarry landing and its winding treads by the half-metre probe grid."""
    floors = {}
    quarry(floors, sample)
    # Every square removed from the common grid is filled by four quarters.
    for x, j in floors:
        assert all((x // 1 + u, j - j % 2 + v) in floors for u in (0, 0.5) for v in (0, 1))
    return floors


def flight_rows(run):
    for (x, b), (u, t) in pairwise(run):
        drift = (u - x) / (t - b)
        for y in range(b, t):
            yield y, x + (y - b) * drift, drift


def cuts():
    by_cell = {}
    for run in (*FLIGHTS, BROOK):
        for y, x, drift in flight_rows(run):
            for i in range(floor(min(x, x + drift)), ceil(max(x, x + drift) + WIDTH)):
                by_cell[i, y] = x, y, drift
    return by_cell


def banks(clip, row, cut):
    """Cut the two verges out of a terrain triangle, sharing the original grade."""
    x, y, drift = cut
    return [
        clip(row, lambda p: x + (p[1] - y) * drift - p[0]),
        clip(row, lambda p: p[0] - x - (p[1] - y) * drift - WIDTH),
    ]


def retain(shop, p, q, h):
    """Follow every ground-triangle crossing along an oblique retaining face."""
    a, b = p
    c, d = q
    # Ground triangles have edges at integer X, Y and X-Y. Each segment
    # lies inside a single Y row, so only two families can cross it.
    steps = {0, 1}
    for lo, hi in [(a, c), (a - b, c - d)]:
        for k in range(floor(min(lo, hi)) + 1, ceil(max(lo, hi))):
            steps.add((k - lo) / (hi - lo))
    points = [(a + f * (c - a), b + f * (d - b)) for f in sorted(steps)]
    for start, end in pairwise(points):
        abutment(shop, start, end, (h, h), (shop.sample(*start), shop.sample(*end)))


def grades(shop, run):
    for y, x, drift in flight_rows(run):
        for offset in (0, 0.5):
            b = y + offset
            west = x + offset * drift
            mid = west + 0.25 * drift
            easting = [
                i / 2 + 0.25
                for i in range(floor(mid * 2), ceil((mid + WIDTH) * 2))
                if mid < i / 2 + 0.25 < mid + WIDTH
            ]
            values = [round(shop.sample(u, b + 0.25) * 1000) for u in easting]
            assert len(values) == 5 and max(values) - min(values) <= 38, (west, b, values)
            assert all(min(u - mid, mid + WIDTH - u) > 0.11 for u in easting)
            yield west, b, drift, (max(values) + min(values)) / 2000


def brook_landing(shop, last):
    """Turn in one level course. The fifty walk centres range from 4978 to 5000 mm."""
    h = 4.989
    shop.group("Limestone_Steps")
    (x, y), (a, b) = BROOK
    abutment(shop, (x, y), (x + WIDTH, y), (h, h), (last, last))
    retain(shop, (a + WIDTH, b), (a, b), h)
    for v, u, drift in flight_rows(BROOK):
        west, east = (u, v), (u + WIDTH, v)
        left, right = (u + drift, v + 1), (u + WIDTH + drift, v + 1)
        shop.group("Sanctuary_Ground")
        shop.face([(*q, h) for q in (west, east, right, left)], "dfbd96")
        shop.group("Limestone_Curbs")
        retain(shop, left, west, h)
        retain(shop, east, right, h)
    for side in (-1, 1):
        shift = WIDTH if side == 1 else 0
        # A half-metre drift per metre keeps both edges between the walk centres.
        shop.group("Limestone_Curbs")
        ashlar(shop, (x + shift - 0.03, y + 0.06), (a + shift, b), h, 0.168, 0.073)
        shop.group("Bank_Herbarium")
        for i in range(5):
            d = i + 0.44 + 0.23 * cos(i + side)
            u, v = x + shift + 0.24 * side - 0.5 * d, y + d
            rosette(shop, u, v, shop.sample(u, v), 0.26 + 0.086 * sin(i), i + 5 * side, i % 2 == 0)


def avenues(shop):
    """Mitred side curbs follow the avenue. The nose of every tread remains horizontal."""
    for run in FLIGHTS:
        steps = list(grades(shop, run))
        for i, (x, b, drift, h) in enumerate(steps):
            t = b + 0.5
            top = x + 0.5 * drift
            right = x + WIDTH
            end = top + WIDTH
            uphill = steps[0][3] < steps[-1][3]
            tread(shop, x, right, b, t, h, uphill, drift)
            if i:
                abutment(shop, (x, b), (right, b), (h, h), (steps[i - 1][3],) * 2)
            else:
                retain(shop, (x, b), (right, b), h)
            if i == len(steps) - 1:
                if run[-1] == BROOK[0]:
                    brook_landing(shop, h)
                    shop.group("Limestone_Steps")
                else:
                    retain(shop, (end, t), (top, t), h)
            retain(shop, (top, t), (x, b), h)
            retain(shop, (right, b), (end, t), h)
            shoulder(shop, x, b, t, h, 1, drift)
            shoulder(shop, right, b, t, h, -1, drift)
            if i % 3 == 1:
                # Plant just beyond the coping on the original inclined ground.
                shop.group("Bank_Herbarium")
                side = -1 if i % 2 else 1
                u = x + 0.25 * drift + WIDTH / 2 + side * (WIDTH / 2 + 0.24)
                v = b + 0.25
                seed = round(53 * u + v)
                if i % 4 == 1:
                    rosette(shop, u, v, shop.sample(u, v), 0.275, seed, True)
                else:
                    clover(shop, u, v, shop.sample(u, v), 0.223, seed)


def shoulder(shop, x, b, t, h, side, drift):
    """A low curb cut with the same rise as its step. Bevel the inside edge."""
    shop.group("Limestone_Curbs")
    p = [(x + side * u, h + z) for u, z in [(0.005, 0), (0.005, 0.072), (0.077, 0.072), (0.11, 0.041), (0.11, 0)]]
    colors = ["594c39", "d3bc96", "ded0a9", "b19d7f", "524531"]
    # Reflect the profile and reverse the rim together to keep the outside winding.
    if side < 0:
        p.reverse()
        colors.reverse()
    front = [(u + drift * 0.006, b + 0.006, z) for u, z in p]
    back = [(u + drift * (t - b - 0.006), t - 0.006, z) for u, z in p]
    for i in range(4):
        shop.face(
            [front[i], front[i + 1], back[i + 1], back[i]],
            [colors[i], colors[i + 1], colors[i + 1], colors[i]],
            smooth=True,
        )
    shop.face(front[::-1], colors[::-1], smooth=True)
    shop.face(back, colors, smooth=True)


def tile(shop, x, end, b, t, h, uphill, light, drift):
    """The high polish on the nose wears away towards the back of each slab."""
    lip = min(0.046, (t - b) * 0.2)
    rows = [(0, "8c745d"), (lip, "ecd3ad"), (t - b - lip, "c1aa89"), (t - b, "766248")]
    last = old = None
    for j, (d, pigment) in enumerate(rows):
        v = b + d if uphill else t - d
        ink = shop.tone(pigment, light)
        dx = (v - b) * drift
        points = [(x + dx, v, h), (end + dx, v, h)]
        if j:
            strip = last + points[::-1]
            colors = [old, old, ink, ink]
            shop.face(strip if uphill else strip[::-1], colors if uphill else colors[::-1])
        old, last = ink, points


def tread(shop, x, end, b, t, h, uphill, drift=0):
    """Running bond. A flush mortar insert keeps the grade closed even between stones."""
    shop.group("Limestone_Steps")
    count = max(1, round(end - x))
    stagger = 0.19 * sin(7.5 * b + h * 5)
    start = x
    for i in range(count):
        edge = end if i + 1 == count else x + (end - x) * (i + 1) / count + stagger
        stop = edge if edge == end else edge - 0.016
        shade = 0.91 + 0.095 * sin(h * 74 + start * 2.8 + b * 1.47)
        tile(shop, start, stop, b, t, h, uphill, shade, drift)
        if edge != end:
            dx = (t - b) * drift
            shop.face([(stop, b, h), (edge, b, h), (edge + dx, t, h), (stop + dx, t, h)], "6e5e47")
        start = edge


def landing(shop, x, end, b, t, h):
    """Contact stains on the level paving at the two lantern shoes."""
    shop.group("Sanctuary_Ground")
    dye = shop.tone("d9b891", 0.97 + 0.034 * cos(x + 24.8 * b))
    if x < 63:
        shop.face([(x, b, h), (end, b, h), (end, t, h), (x, t, h)], dye)
        return

    def vertex(u, v):
        distance = min((u - 64.25) ** 2 + (v - y) ** 2 for y in (31.25, 34.25))
        shade = 0.41 + 0.59 * shop.smooth((distance - 0.052) / 0.48)
        return (u, v, h), shop.tone(dye, shade)

    for i in range(round(4 * (end - x))):
        for j in range(round(4 * (t - b))):
            points, ink = zip(
                *(vertex(x + 0.25 * (i + a), b + 0.25 * (j + d)) for a, d in [(0, 0), (1, 0), (1, 1), (0, 1)])
            )
            shop.face(points, list(ink))


def tread_mesh(shop, floors):
    """Merge contiguous horizontal treads. Only the cut boundaries need vertical fill."""
    pending = set(floors)
    for x, j in sorted(floors):
        if (x, j) not in pending:
            continue
        h = floors[x, j]
        k = j + 1
        if k % 2 and (x, k) in pending and floors[x, k] == h:
            k += 1
        strip = [x]
        end = x + 0.5
        while all(floors.get((end, t)) == h and (end, t) in pending for t in range(j, k)):
            strip.append(end)
            end += 0.5
        b, t = j / 2, k / 2
        if t - b == 0.5:
            tread(shop, x, end, b, t, h, floors.get((x, k), h) >= h)
        else:
            landing(shop, x, end, b, t, h)
        if x >= 58 and end <= 63 and t <= 35 and b >= 29:
            shop.group("Limestone_Curbs")
            if b == 33 and x < 61:
                ashlar(shop, (x, b + 0.112), (end, b + 0.112), h, 0.21, 0.061)
            if x < 62 and (x - 0.5, j) not in floors:
                ashlar(shop, (x + 0.114, b), (x + 0.114, t), h, 0.216, 0.072)
            if end == 63:
                lip = 0.061 if (end, j) not in floors else 0.014
                ashlar(shop, (end - 0.114, b), (end - 0.114, t), h, 0.216, lip)
        shop.group("Limestone_Steps")
        for u in strip:
            for m in range(j, k):
                pending.remove((u, m))
            for m, n, s in [(j, j - 1, 1), (k, k, -1)]:
                other = floors.get((u, n))
                if s < 0 and other is not None:
                    continue
                edge = ((u, m / 2), (u + 0.5, m / 2))[::s]
                low = (other, other) if other is not None else tuple(shop.sample(*p) for p in edge)
                abutment(shop, *edge, (h, h), low)
        for u, v, s in [(x, x - 0.5, -1), (end, end, 1)]:
            m = j
            while m < k:
                z = floors.get((v, m))
                n = m + 1
                while n < k and floors.get((v, n)) == z:
                    n += 1
                if s > 0 or z is None:
                    edge = ((u, m / 2), (u, n / 2))[::s]
                    low = (z, z) if z is not None else tuple(shop.sample(*p) for p in edge)
                    abutment(shop, *edge, (h, h), low)
                m = n


def measure(path, points):
    """Probe the topmost exported floor, including curbs. Retain ties across cell boundaries."""
    from .geometry import Plane
    from .runtime import Scene

    decks = {
        "Sanctuary_Ground",
        "Village_Quay",
        "Sky_Pier",
        "Sunroad_Viaduct",
        "Honey_Cedar_West",
        "Honey_Cedar_East",
        "Awakening_Dais",
        "Resonance_Floor",
        "Limestone_Steps",
        "Limestone_Curbs",
    }
    buckets = defaultdict(list)
    for x, z in points:
        buckets[floor(x), floor(z)].append((x, z))
    top = {}
    treads = 0
    for part in Scene(path).primitives(decks.__contains__):
        for tri in part.triangles():
            try:
                plane = Plane(tri)
            except ZeroDivisionError:
                continue  # Vertical riser or wall.
            if part.name == "Limestone_Steps":
                assert plane.dx == plane.dz == 0, ("Non-level tread", tri)
                treads += 1
            xs, _, zs = zip(*tri)
            for i in range(floor(min(xs) - 1e-5), floor(max(xs) + 1e-5) + 1):
                for j in range(floor(min(zs) - 1e-5), floor(max(zs) + 1e-5) + 1):
                    for key in buckets.get((i, j), ()):
                        h = plane.height(*key)
                        if h is not None:
                            top[key] = max(top.get(key, -1e9), h * 1000)
    missing = points.difference(top)
    assert treads and not missing, ("Missing floor", sorted(missing)[:10])
    return top, treads


def verify_island(path, meta, layout):
    """Read the actual GLB back before publishing it over the live world."""

    def centre(x, z):
        size = meta["cell_size"]
        return meta["origin_x"] + (x + 0.5) * size, meta["origin_z"] + (z + 0.5) * size

    width = meta["grid_width"]
    walk = {
        centre(i % width, i // width): meta["heights_mm"][i]
        for i, t in enumerate(meta["surfaces"])
        if t in (1, 2, 3, 5)
    }
    assert len(walk) == meta["walkable_cell_count"]
    targets, stands, roots, rims = {}, {}, {}, {}
    for item in meta["interactions"].values():
        x, z = item["target_cell"]
        targets[centre(x, z)] = meta["heights_mm"][x + z * width]
        at = item["stand"]
        assert centre(*item["stand_cell"]) == (at["x"], at["z"])
        stands[at["x"], at["z"]] = 1000 * at["y"]
    assert stands.keys() <= walk.keys() and centre(*meta["spawn_cell"]) in walk
    for name, rows in layout.items():
        if not name.startswith(("Tree_", "Rock_", "Prop_")):
            continue
        for x, h, z, yaw, scale in rows:
            roots[x, z] = 1000 * h
            if name == "Prop_LanternPost":
                for i in range(8):
                    a = yaw + tau * (i + 0.5) / 8
                    rims[x + 0.428 * scale * cos(a), z - 0.428 * scale * sin(a)] = 1000 * h

    top, treads = measure(path, walk.keys() | targets.keys() | roots.keys() | rims.keys())
    print(f"Dawnbreak: {treads} horizontal stair triangles", flush=True)
    for key, points, limit in [
        ("walkable centres", walk, 20),
        ("targets", targets, 20),
        ("stands", stands, 20),
        ("planted origins", roots, 20),
        ("lamp foot corners", rims, 230),
    ]:
        error, cell = max((abs(top[p] - h), p) for p, h in points.items())
        assert error <= limit, (key, "Shoe clearance exceeded in mm", error, cell)
        print(f"{len(points)} {key}, maximum error {error:.4f} mm (limit {limit} mm)", flush=True)
