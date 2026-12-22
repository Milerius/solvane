"""Grand hearth, wick lights and suspended pierced brass chandeliers."""

import itertools
from math import cos, sin, tau
from random import Random

from .layout import CROWNS, HEARTH, LAMPS, SIDES, WING
from .masonry import arch
from .mesh import (
    AMBER,
    BRASS,
    BRONZE,
    CEDAR,
    CLAY,
    FIRE,
    FLAME,
    GILT,
    GLEAM,
    HONEY,
    INK,
    IVORY,
    OAK,
    ROSEWOOD,
    RUBY,
    SAND,
    STONE,
    UMBER,
    WALNUT,
    band,
    beam,
    box,
    face,
    instance,
    jewel,
    local,
    medallion,
    post,
    rod,
    star,
)


def firebox():
    # The great lintel carries the gallery above an open arch of voussoirs.
    box((0, -7192, 1512), (4860, 530, 3200), WALNUT)
    box((0, -6820, 1320), (3170, 421, 2320), INK, 160)
    box((0, -6480, 196), (4360, 1820, 526), UMBER, 310)
    box((0, -6390, 392), (4130, 1510, 181), SAND, 205)
    box((0, -6290, 481), (3120, 1020, 105), INK, 211)
    for s in SIDES:
        for i in range(6):
            box((s * 1820, -6600, 632 + i * 367), (916, 1147, 355), [STONE, CLAY, SAND][i % 3], 52)
        box((s * 1810, -6556, 1350), (991, 1181, 188), IVORY, 77)
        box((s * 1841, -6580, 1474), (1009, 1210, 73), BRASS, 38)
        post((s * 1284, -5950, 398), [(89, 60), (410, 52), (520, 102), (649, 12)], BRASS, 6)
    arch((0, -6440, 1494), 1340, 390, 988, [STONE, IVORY, SAND], n=13, rise=0.65)
    arch((0, -6405, 1506), 1230, 82, 1031, [BRASS], n=13, rise=0.65)
    for y, w, d, h, col in [
        (2672, 4690, 1390, 252, OAK),
        (2820, 4840, 1530, 86, GILT),
        (2921, 5020, 1710, 163, ROSEWOOD),
    ]:
        box((0, -6630, y), (w, d, h), col, 115)
    # The front of the minstrel gallery is carried by the two hearth capitals.
    box((0, -6460, 3168), (6230, 1407, 275), ROSEWOOD, 125)
    box((0, -6443, 3330), (6320, 1488, 84), BRASS, 133)
    for i in range(-7, 8):
        jewel((i * 366, -5754, 3157), 87, 31, 96, GILT if i % 2 else HONEY)
    medallion((0, -5764, 2624), 374, BRONZE)
    star((0, -5752, 2624), 383, 10, (GILT, GLEAM))
    jewel((0, -5687, 2624), 111, 54, 143, RUBY)
    for x in range(-1100, 1200, 220):
        rod((x, -6150, 520), (x, -5790, 754), 22, BRONZE)
    rod((-1310, -5807, 724), (1310, -5807, 724), 39, GILT)
    for i in range(5):
        z, xx = -6346 + (i % 3) * 139, 1104 - (i // 3) * 290
        rod((-xx, z - 170, 588 + i * 45), (xx, z + 189, 755 - i * 43), 144, [ROSEWOOD, INK][i % 2], 7)


def blaze():
    rng = Random(21)
    with local((0, HEARTH[2], 555), part="Anim_Interior_Fire"):
        for i in range(-6, 7):
            h = rng.randrange(670, 1160) + 450 - 80 * abs(i)
            x, z = i * 170, rng.randrange(-174, 91)
            for k, colour in enumerate([FLAME, FIRE]):
                with local((x, z + k * 119, 0), yaw=rng.randrange(0, 90), scale=1 - 0.33 * k):
                    skew = rng.randrange(-170, 230)
                    rows = []
                    for t, w, sway in [(0, 141, 0), (0.28, 205, 0.36), (0.65, 103, -0.24), (1, 8, 1)]:
                        rows.append(
                            [(w * cos(j * tau / 5) + sway * skew, w * sin(j * tau / 5), t * h) for j in range(5)]
                        )
                    for a, b in itertools.pairwise(rows):
                        for n in range(5):
                            face([a[n - 1], a[n], b[n], b[n - 1]], colour)
            jewel((x, z, rng.randint(1244, 1580)), 19, 23, 61, FIRE)


def lantern():
    post(
        (0, 0, 0),
        [(-301, 138), (-237, 181), (-188, 140), (140, 170), (224, 202), (289, 147), (358, 53), (417, 28)],
        [BRONZE, GILT, AMBER, BRASS, OAK, GILT, GLEAM],
        6,
    )
    for i in range(6):
        a = (i + 0.5) * tau / 6
        rod((162 * cos(a), 162 * sin(a), -216), (181 * cos(a), 181 * sin(a), 175), 19, BRONZE, 5, False)
    for y in (-139, 96):
        post((0, 0, y), [(-18, 171 if y < 0 else 181), (10, 174 if y < 0 else 184)], GILT, 6, caps=False)


def crown():
    for h, r, w, col in [(-227, 976, 116, BRONZE), (-134, 982, 89, GILT), (-54, 939, 95, BRASS)]:
        post((0, 0, h), [(-w / 2, r), (w / 2, r)], col, 12, caps=False)
    for y in (-285, -3):
        band((0, 0, y), 975, 140, GLEAM, 12)
    for i in range(12):
        with local(yaw=30 * i):
            if i % 3 == 0:
                rod((816, 0, -169), (0, 0, 1342), 22, BRASS)
            post((965, 0, -92), [(-101, 52), (45, 118), (85, 74), (282, 66)], [GILT, BRONZE, IVORY], 6)
            jewel((965, 0, 266), 62, 61, 97, FIRE)
            jewel((950, 0, -375), 70, 65, 123, GLEAM)
    post(
        (0, 0, 0),
        [(-403, 37), (-192, 247), (239, 315), (410, 124), (1370, 52), (1485, 127), (1680, 40)],
        [BRASS, AMBER, GILT, BRONZE, GILT, BRASS],
        8,
    )


def mountings():
    for x, y, z in LAMPS:
        a = abs(x)
        if a in (7460, 11960):
            post(
                (x, z, -14),
                [(0, 283), (92, 284), (190, 155), (230, 68), (1190, 46), (1423, 116), (1510, 76), (1697, 148)],
                [BRONZE, GILT, OAK, BRASS, GILT, CEDAR, BRASS],
            )
        if a in (2200, 5870, 6440, 7070):
            s = 1 if x > 0 else -1
            base = (s * WING, z if a != 2200 else 9670, y - 383)
            if a == 2200:
                base = (x, 9670, y - 346)
            rod(base, (x, z, y - 273), 61, BRONZE)
            if a == 6440:
                post((s * WING, z, 2360), [(0, 117), (872, 81), (993, 137)], OAK, 6)
        if a in (3700, 0):
            high = 930 if a else 4260
            post((x, z, high), [(0, 175), (84, 144), (117, 76), (y - high - 273, 61)], GILT, 8, caps=False)
    for s in SIDES:
        # A corbel under each end of the pendant beam.
        beam((s * 6430, -950, 5250), (s * 12880, -950, 5160), 278, 310, ROSEWOOD)
        beam((s * 6470, -950, 5090), (s * 12845, -950, 5010), 82, 332, BRASS)
        rod((s * 9640, -950, 4991), (s * 9640, -950, 5210), 35, BRASS)
        for x, t in ((6500, 1), (12840, -1)):
            beam((s * x, -950, 1800), (s * x, -950, 5310), 230, 292, OAK)
            beam((s * x, -950, 3800), (s * (x + t * 1179), -950, 5130), 196, 236, CEDAR)
            jewel((s * x, -763, 5225), 146, 55, 213, GLEAM)
    rod((0, 3450, 6450), (0, 3450, 9670), 46, BRASS)


def build(instances):
    with local(part="Guild_Hearth"):
        firebox()
    blaze()
    with local(part="Guild_Lantern"):
        lantern()
    instances["Guild_Lantern"] = [instance((x, z, y)) for x, y, z in LAMPS]
    with local(part="Guild_Chandelier"):
        crown()
    instances["Guild_Chandelier"] = [instance((x, z, y), scale=0.69 if x else 1) for x, y, z in CROWNS]
    with local(part="Guild_Sconces"):
        mountings()
