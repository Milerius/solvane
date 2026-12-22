"""An open cutaway, with a timber hammerbeam vault above the three rooms."""

from . import heraldry
from .layout import NORTH, SIDES, WING, WING_NORTH, WING_SOUTH
from .masonry import arch, column
from .mesh import (
    BRASS,
    CEDAR,
    CLAY,
    GILT,
    GLEAM,
    HONEY,
    IVORY,
    OAK,
    ROSEWOOD,
    SAND,
    SEA,
    STONE,
    TEAL,
    UMBER,
    WALNUT,
    beam,
    box,
    instance,
    jewel,
    local,
    medallion,
    plaque,
    post,
    star,
)

ASHLAR = [SAND, STONE, "e7d3b6", IVORY, "d5af82"]


def gallery():
    box((0, NORTH + 65, 5250), (12982, 280, 10580), UMBER)
    box((0, -11758, 6880), (12820, 114, 7106), SEA)
    for s in SIDES:
        box((s * 4370, -11680, 6240), (3540, 115, 5420), OAK)
        for i in range(10):
            box((s * (2790 + i * 356), -11594, 6270), (345, 66, 5290), [WALNUT, ROSEWOOD][i % 2])
        for h, dep, w, col in [
            (3670, 125, 408, OAK),
            (3920, 246, 117, GILT),
            (4860, 127, 83, BRASS),
            (8650, 220, 192, HONEY),
            (8800, 245, 69, GILT),
            (9100, 203, 405, WALNUT),
        ]:
            if h in (3920, 4860):
                for x, width in ((3030, 652), (5490, 978)):
                    box((s * x, -11540, h), (width, dep, w), col)
            else:
                box((s * 4370, -11540, h), (3360 + dep, dep, w), col)
        for x in (2590, 6100):
            column(s * x, -11565, 9560, 285)
        for i in range(3):
            order = i if s < 0 else i + 3
            with local((s * (3210 + i * 1130), -11346, 8260 - 280 * (i % 2))):
                heraldry.banner(order)
    with local((0, -11506, 7360), part="Guild_Sun_Rose"):
        heraldry.rose()
        arch((0, -16, 0), 2465, 287, 374, ASHLAR, n=23)
        for s in SIDES:
            box((s * 2456, -26, -1636), (141, 195, 3340), CEDAR)
        box((0, 3, -2600), (4830, 236, 191), HONEY, 61)
    # The upper gable is open between the crown and the rose.
    plaque(0, -11810, 10483, [(-6390, 0), (6390, 0), (0, 1950)], WALNUT)
    for s in SIDES:
        beam((s * 6610, -11658, 10313), (s * 66, -11658, 12336), 338, 473, ROSEWOOD)
        beam((s * 6580, -11622, 10170), (s * 65, -11622, 12180), 130, 534, GILT)
    box((0, -11519, 10470), (13056, 357, 316), CEDAR)
    box((0, -11657, 12268), (302, 545, 345), BRASS, 85)
    star((0, -11303, 11190), 709, 8, (GILT, GLEAM))
    medallion((0, -11278, 11190), 229, TEAL)


def partition():
    # Receding stone parapets leave a clear view of both flights from the aisle.
    x = 0
    for z, d, h in [(-9350, 5300, 6010), (-3400, 6440, 2420), (6100, 5700, 1750)]:
        box((x, z, h / 2 - 82), (242, d, h), CLAY)
        box((x, z, h - 31), (391, d + 32, 135), ROSEWOOD)
        box((x, z, h + 50), (412, d + 17, 62), BRASS)
    for z in (-10460, -8930):
        box((-50, z, 4300), (183, 106, 2370), HONEY)
    for z in (-5300, -3690, -1960, 4620, 6010, 7460):
        h = 2360 if z < 0 else 1610
        box((x, z, h / 2), (358, 216, h + 107), CEDAR, 40)
    # Pointed portal with stepped voussoirs, splayed jambs and sun key.
    with local((x, 1500, 0), yaw=90):
        for j in SIDES:
            column(j * 1920, 0, 2950, 252)
            box((j * 1785, 0, 3172), (538, 622, 515), ROSEWOOD, 70)
        arch((0, 0, 2930), 1360, 432, 648, ASHLAR, n=13, rise=1.12)
        arch((0, 0, 2932), 1250, 73, 699, [GILT], n=13, rise=1.12)
        for j in SIDES:
            star((0, j * 369, 4720), 342, 8, (GILT, GLEAM), axis=(0, j, 0))
    # Landing arch supports and the double-height aisle cornice.
    for z in (-6920, 3450):
        column(0, z, 7320 if z < 0 else 6780, 404)
    beam((x, -11550, 9220), (x, -6920, 7120), 344, 375, OAK)
    beam((x, -6920, 7130), (x, 3450, 6680), 312, 390, WALNUT)
    beam((x, -6920, 6920), (x, 3450, 6470), 385, 104, BRASS)


def hammerbeam():
    # Paired curved braces and gilt bosses. No roof sheet over the playable area.
    for s in SIDES:
        beam((s * 6390, 0, 0), (s * 3853, 0, 0), 260, 366, OAK)
        beam((s * 6411, 0, -169), (s * 3930, 0, -169), 110, 388, GILT)
        beam((s * 6364, 0, -1630), (s * 4224, 0, -193), 253, 292, ROSEWOOD)
        beam((s * 4320, 0, -522), (s * 4320, 0, 1860), 235, 228, CEDAR)
        beam((s * 6477, 0, 126), (s * 626, 0, 3250), 302, 436, ROSEWOOD)
        beam((s * 6470, 0, -28), (s * 690, 0, 3040), 82, 454, GILT)
        post((s * 4320, 0, -30), [(-789, 25), (-517, 165), (-296, 128), (-64, 187)], GILT, 6)
        for j in SIDES:
            jewel((s * 4320, j * 256, 16), 187, 67, 280, GLEAM)
    box((0, 0, 3085), (1566, 442, 382), OAK, 88)
    box((0, 0, 2860), (1526, 476, 124), BRASS)
    for j in SIDES:
        star((0, j * 251, 3040), 434, 8, (GILT, GLEAM), axis=(0, j, 0))


def side_room():
    # Stone and oak north wall carries the archive stacks or display arms.
    x = 0
    box((x, WING_NORTH + 136, 2920), (6444, 279, 5940), CLAY)
    box((x, -6195, 3000), (6176, 114, 5730), SAND)
    for h, d, w, col in [
        (262, 224, 432, ROSEWOOD),
        (2800, 246, 179, OAK),
        (2920, 270, 99, BRASS),
        (5660, 253, 237, WALNUT),
        (5840, 297, 138, BRASS),
    ]:
        box((x, -6150, h), (6024 + d, d, w), col)
    for dx in (-2910, 2910):
        column(x + dx, -6060, 5680, 278)


def side_wall():
    # The long wall is stepped down toward the viewer like a dollhouse.
    for i in range(5):
        z, h = -5000 + 3000 * i, 5520 - i * 757
        box((0, z, h / 2 - 28), (202, 2970, h), SAND)
        for y, w, d, color in [
            (170, 341, 296, OAK),
            (440, 314, 110, BRASS),
            (h - 102, 385, 132, ROSEWOOD),
            (h - 8, 367, 74, GILT),
        ]:
            box((0, z, y), (w, 2850 + d / 3, d), color)
        column(0, z + 1390, h, 225)


def front_wall():
    for i in range(6):
        x1 = (i - 2.5) * 1020
        box((x1, WING_SOUTH - 147, 344), (981, 229, 712), STONE)
        box((x1, WING_SOUTH - 140, 747), (1005, 274, 145), CEDAR)
        plaque(x1, WING_SOUTH + 6, 363, [(-266, 0), (0, 194), (266, 0), (0, -194)], GILT)
    box((0, 8375, 834), (6240, 288, 61), BRASS)


def entry():
    for s in SIDES:
        for i in range(4):
            x = s * (2890 + 1015 * i)
            box((x, 9750, 591), (1005, 406, 1230), CLAY)
            box((x, 9770, 1228), (997, 472, 130), CEDAR)
            box((x, 9780, 1324), (980, 499, 100), BRASS)
            plaque(x, 9964, 670, [(-437, -404), (437, -404), (437, 406), (-437, 406)], WALNUT)
            star((x, 9984, 670), 289, 4, (BRASS, GILT))
        column(s * 2200, 9640, 2560, 391)
        column(s * 6216, 9618, 2530, 312)
        # Recessed inner oak leaf at the sides of the actual exit.
        with local((s * 2330, 9470, 0), yaw=-s * 17):
            box((0, 0, 1170), (763, 165, 2330), WALNUT, 70)
            for h in (260, 1240, 2060):
                box((0, 0, h), (788, 200, 132), BRASS, 25)
    arch((0, 9640, 2521), 1710, 437, 624, ASHLAR, n=17, rise=0.85)
    arch((0, 9640, 2522), 1590, 104, 678, [HONEY, OAK], n=17, rise=0.85)
    for s in SIDES:
        star((0, 9640 + s * 357, 4220), 523, 10, (GILT, GLEAM), axis=(0, s, 0))
        jewel((0, 9640 + s * 423, 4220), 129, 72, 232, TEAL)


def build(instances):
    with local(part="Guild_Gallery"):
        gallery()
    instances["Guild_Lancet"] = windows = []
    with local(part="Guild_Lancet"):
        heraldry.lancet()
    for s in SIDES:
        for i in range(4):
            windows.append(instance((s * 9750 + (i - 1.5) * 1440, -6112, 3120)))
            windows.append(instance((s * 12760, -5000 + 3000 * i, 1184 if i < 3 else 643), s * 90))
    for label, fn, x in [
        ("Arcade", partition, WING),
        ("North_Wall", side_room, 9750),
        ("Front_Wall", front_wall, 9750),
        ("Side_Wall", side_wall, 12865),
    ]:
        name = "Guild_" + label
        with local(part=name):
            fn()
        instances[name] = [instance((s * x, 0, 0)) for s in SIDES]
    with local(part="Guild_Vault"):
        hammerbeam()
    instances["Guild_Vault"] = [instance((0, -10810, 8960)), instance((0, 3450, 6740))]
    with local(part="Guild_Exit"):
        entry()
