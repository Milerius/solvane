"""Limestone paving, sunburst inlays, grand stair flights and balcony."""

from math import cos, pi, sin, tau
from random import Random

from .layout import (
    FOOT,
    LANDING,
    NORTH,
    RISE,
    SIDES,
    SOUTH,
    STAIR_X,
    STEPS,
    WING,
    WING_NORTH,
    WING_SOUTH,
)
from .mesh import (
    BRASS,
    BRONZE,
    CEDAR,
    CLAY,
    GILT,
    GLEAM,
    HONEY,
    INK,
    IVORY,
    OAK,
    PLUM,
    RED,
    ROSEWOOD,
    SAND,
    SEA,
    STONE,
    TEAL,
    UMBER,
    WALNUT,
    WINE,
    band,
    beam,
    box,
    face,
    instance,
    local,
    loft,
    plate,
    post,
    rect,
    star,
)


def paving(x, north, south, width, cols, rows, colors):
    rng = Random(x)
    w, d = width / cols, (south - north) / rows
    for i in range(cols):
        for j in range(rows):
            p = (x + (i + 0.5 - cols / 2) * w, north + (j + 0.5) * d, -2)
            plate(p, w - 12, d - 12, rng.choice(colors), 24 if (i + j) % 3 == 0 else 0)


def base():
    # Separate stone courses for the central nave and projecting side chapels.
    for x, north, south, width in [
        (0, NORTH, SOUTH, 13000),
        (-9750, WING_NORTH, WING_SOUTH, 6500),
        (9750, WING_NORTH, WING_SOUTH, 6500),
    ]:
        at = (north + south) / 2
        with local((x, at, 0)):
            rows = [
                [(u, v, y) for u, v in rect(width - d, south - north - d, 125)]
                for d, y in [(96, -820), (59, -504), (36, -465), (53, -156), (22, -98), (17, -32)]
            ]
            loft(rows, [INK, BRASS, WALNUT, GILT, UMBER])
    paving(0, LANDING, SOUTH, 13000, 13, 17, [STONE, SAND, "d2ae88", "c6a186", "ba8f6c"])
    for s in SIDES:
        paving(s * 9750, WING_NORTH, WING_SOUTH, 6500, 7, 15, ["a77c63", "b68766", "c2996c", "bf9370"])
        plate((s * WING, 1500, 5), 1280, 2870, ROSEWOOD, 100)
        plate((s * WING, 1500, 10), 1130, 2700, GILT, 85)
        plate((s * WING, 1500, 15), 1050, 2630, TEAL, 70)
        for z in (600, 1500, 2400):
            star((s * WING, z, 20), 280, 4, (IVORY, HONEY), (0, 0, 1))
        plate((s * 3680, 5500, 8), 3470, 4450, ROSEWOOD, 250)
        plate((s * 3680, 5500, 14), 3320, 4300, GILT, 205)
        plate((s * 3680, 5500, 20), 3220, 4200, SEA, 185)
        # Wing thresholds lead into two smaller, differently dyed mosaics.
        ink = WINE if s > 0 else SEA
        for radius, width, mat in [(1785, 49, BRASS), (1680, 82, ink), (1520, 36, GILT)]:
            band((s * 9670, 1375, 8), radius, width, mat, 12)
        star((s * 9670, 1375, 13), 1460, 8, (HONEY, ink), (0, 0, 1), 0.29, relief=5)
        band((s * 9670, 1375, 24), 751, 95, GILT, 16)
        star((s * 9670, 1375, 31), 622, 4, (IVORY, ink), (0, 0, 1), relief=3)
    # The brass threshold projects past the grid edge under the exit arch.
    box((0, 9890, -90), (3450, 680, 198), BRASS, 85)
    plate((0, 9890, 15), 3120, 552, CEDAR, 68)
    for x in (-1020, -510, 0, 510, 1020):
        plate((x, 9890, 21), 128, 128, GLEAM, yaw=45)
    runner()
    landing()


def runner():
    for w, d, h, color in [
        (3560, 7350, 5, PLUM),
        (3410, 7220, 10, GILT),
        (3320, 7130, 15, WINE),
        (2690, 6900, 20, RED),
    ]:
        plate((0, 5850, h), w, d, color, 160)
    for s in SIDES:
        for i in range(13):
            plate((s * 1490, 2920 + i * 500, 20), 167, 167, HONEY, yaw=45)
    # A compass in the weft leads up the runner to the model continent.
    for z in (4800, 7900):
        for radius, width, color in [(1010, 38, GILT), (856, 12, IVORY), (660, 32, GILT)]:
            band((0, z, 25), radius, width, color)
        star((0, z, 30), 1130, 8, (IVORY, HONEY), (0, 0, 1), 0.22, relief=2)
        star((0, z, 36), 510, 4, (TEAL, SEA), (0, 0, 1), relief=2)
    for r, width, color in [
        (2880, 130, BRONZE),
        (2750, 90, GILT),
        (2660, 440, SEA),
        (2220, 50, GILT),
        (2170, 290, TEAL),
    ]:
        band((0, 0, 25), r, width, color, 32)
    face([(1880 * cos(i * tau / 32), 1880 * sin(i * tau / 32), 25) for i in range(32)], SEA)
    for i in range(24):
        with local(yaw=i * 15):
            face([(-178, 2290, 30), (178, 2290, 30), (0, 2615, 30)], IVORY if i % 3 == 0 else HONEY)
    star((0, 0, 30), 2160, 12, (HONEY, IVORY), (0, 0, 1), 0.59, relief=2)


def landing():
    # Each board is a single visible face above a recessed slab.
    box((0, -9595, RISE - 211), (12860, 4800, 384), ROSEWOOD)
    for i in range(15):
        for j in range(3):
            x = (j - 1) * 4310
            plate(
                (x, NORTH + (i + 0.5) * 4750 / 15, RISE),
                4298,
                4750 / 15 - 11,
                (OAK, CEDAR, HONEY, CEDAR)[(i + j) % 4],
            )
    for w, d, h, color in [(6050, 3800, 8, SEA), (5880, 3650, 14, GILT), (5780, 3550, 20, "154b56")]:
        plate((0, -9740, RISE + h), w, d, color, 240)
    for x in (-2480, 2480):
        for z in (-10800, -9800, -8800):
            plate((x, z, RISE + 27), 280, 280, HONEY, yaw=45)
    box((0, -7240, RISE - 188), (7210, 355, 393), WALNUT)
    box((0, -7051, RISE - 207), (7220, 80, 113), BRASS)
    box((0, -7012, RISE - 196), (6980, 35, 47), GLEAM)
    for i in range(-8, 9):
        x = i * 388
        post(
            (x, -7280, RISE),
            [(-18, 77), (128, 95), (333, 44), (491, 75), (794, 41), (887, 70)],
            [OAK, HONEY, BRASS, ROSEWOOD, OAK],
            4,
            caps=False,
        )
    for h, w, d, color in [(88, 165, 151, BRONZE), (878, 145, 124, ROSEWOOD), (968, 191, 82, GILT)]:
        box((0, -7280, RISE + h), (6950 + d, w, d), color)
    for s in SIDES:
        box((s * 2880, -7427, 1595), (1410, 700, 3325), CLAY)
        column(s * 2700, -6430, 3030, 360)


def column(x, z, height, radius):
    collar = [
        (-43, 1.14),
        (137, 1.21),
        (230, 1.03),
        (290, 0.86),
        (437, 0.71),
        (height - 530, 0.62),
        (height - 435, 0.79),
        (height - 290, 0.83),
        (height - 179, 1.13),
        (height - 104, 1.16),
        (height, 1.28),
    ]
    post(
        (x, z, 0),
        [(y, radius * r) for y, r in collar],
        [UMBER, SAND, GILT, CLAY, STONE, BRASS, IVORY, SAND, BRONZE, IVORY],
        8,
        caps=False,
    )
    for h in (559, height - 720):
        post((x, z, h), [(-46, radius * 0.756), (38, radius * 0.746)], GILT, 8, caps=False)
    post((x, z, height - 5), [(0, radius * 1.25), (39, radius * 1.24)], HONEY, 8)


def arch(p, inner, width, depth, colors, n=15, rise=1.0, gap=0.006):
    """Segmental voussoirs. Radial joints remain open for the dark grout."""
    with local(p):
        for i in range(n):
            angle = i * pi / n + gap, (i + 1) * pi / n - gap
            r = inner + width * (1.18 if i * 2 == n - 1 else 1)
            near = depth / 2 + (27 if i * 2 == n - 1 else 0)
            ring = [
                (radius * cos(a), radius * sin(a) * rise)
                for radius, a in [(inner, angle[0]), (r, angle[0]), (r, angle[1]), (inner, angle[1])]
            ]
            rear, front = [[(x, z, y) for x, y in ring] for z in (-near, near)]
            col = colors[i % len(colors)]
            face(rear, col)
            face(front[::-1], col)
            for k in (0, 2):
                face([rear[k - 1], front[k - 1], front[k], rear[k]], col)


def flight():
    # 21 real 160 mm risers on a 7 m run. Half-treads at floor and deck
    # centre the visible steps on the continuously interpolated boot height.
    run, rise = (FOOT - LANDING) / STEPS, RISE / STEPS
    for i in range(1, STEPS + 1):
        z = FOOT - (i - 0.5) * run
        h = i * rise
        length = run if i < STEPS else run / 2
        face([(-1480, z, h - rise), (-1480, z, h), (1480, z, h), (1480, z, h - rise)], STONE)
        plate((0, z - length / 2, h), 2960, length, CEDAR if i % 2 else HONEY)
        plate((0, z - length / 2, h + 6), 1590, length, SEA if i % 2 else TEAL)
        for x in (-727, 727):
            plate((x, z - length / 2, h + 12), 55, length, GILT)
        face([(-795, z + 6, h - rise), (-795, z + 6, h + 6), (795, z + 6, h + 6), (795, z + 6, h - rise)], SEA)
        face(
            [(-1460, z + 12, h - 39), (-1460, z + 12, h - 12), (1460, z + 12, h - 12), (1460, z + 12, h - 39)],
            BRASS,
        )
    for x in (-1480, 1480):
        face([(x, FOOT, -24), (x, LANDING, -24), (x, LANDING, RISE + 81), (x, FOOT, 81)], WALNUT, (x, 0, 0))
        for h, w, d, color in [
            (51, 227, 234, OAK),
            (191, 235, 67, BRASS),
            (1000, 186, 148, OAK),
            (1092, 226, 71, GILT),
        ]:
            beam((x, FOOT, h), (x, LANDING, h + RISE), w, d, color)
        for i in range(1, 14):
            z, h = FOOT - i * 500, i * 240
            post(
                (x, z, h),
                [(137, 66), (356, 78), (594, 36), (900, 62), (990, 55)],
                [BRONZE, HONEY, OAK, BRASS],
                4,
                caps=False,
            )
        for z, h in [(FOOT, 0), (LANDING, RISE)]:
            post(
                (x, z, h),
                [(-112, 233), (170, 228), (300, 148), (870, 139), (1010, 210), (1150, 201), (1240, 126)],
                [CLAY, BRASS, OAK, BRONZE, GILT, HONEY],
                8,
            )
    # A narrow gold arrow at the foot of the runner.
    for sign in SIDES:
        face([(0, -85, 14), (sign * 665, 196, 14), (sign * 630, 268, 14), (0, 5, 14)], GILT, (0, 0, 1))


def stairs(instances):
    with local(part="Guild_Stair"):
        flight()
    instances["Guild_Stair"] = [instance((side * STAIR_X, 0, 0)) for side in SIDES]
