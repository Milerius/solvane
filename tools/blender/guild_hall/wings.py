"""The Archivist's stacks and armillary globe opposite a gallery of arms."""

from math import radians
from random import Random

from mathutils import Matrix

from . import heraldry
from .layout import RISE, SIDES
from .mesh import (
    BLUE,
    BRASS,
    BRONZE,
    CEDAR,
    GILT,
    GLEAM,
    HONEY,
    ICE,
    INK,
    IVORY,
    OAK,
    PAPER,
    PLUM,
    RED,
    ROSEWOOD,
    RUBY,
    SAND,
    SEA,
    SHALE,
    STEEL,
    STONE,
    TEAL,
    UMBER,
    WALNUT,
    WINE,
    band,
    box,
    face,
    instance,
    jewel,
    local,
    medallion,
    plaque,
    plate,
    post,
    rod,
    star,
)

UP = (0, 0, 1)


def bookcase():
    rng = Random(34)
    bindings = [SEA, RED, BRONZE, WINE, OAK, HONEY, "466664", TEAL, BLUE, PLUM, PAPER]
    box((0, -176, 1341), (2183, 117, 2650), WALNUT, 40)
    for s in SIDES:
        box((s * 1080, 0, 1360), (169, 565, 2700), OAK, 55)
        box((s * 1080, 279, 1390), (113, 85, 2390), CEDAR, 27)
        for h in (211, 2500):
            jewel((s * 1080, 339, h), 62, 49, 100, GILT)
    for h, w, d, height, col in [
        (120, 2380, 581, 175, ROSEWOOD),
        (2463, 2260, 549, 127, BRASS),
        (2600, 2390, 624, 201, CEDAR),
        (2729, 2430, 645, 86, GILT),
    ]:
        box((0, 0, h), (w, d, height), col, 59)
    for j in range(5):
        h = 235 + j * 440
        box((0, 7, h), (2136, 518, 95), ROSEWOOD)
        box((0, 258, h), (2028, 56, 41), BRASS)
        x = -996
        while x < 878:
            w = min(991 - x, rng.randint(87, 188))
            front = rng.randint(157, 244)
            height = rng.randint(205, 319)
            bottom = h + 43
            # Open backs shared by the case, visible page edges and gilt title strips.
            col = rng.choice(bindings)
            plaque(
                x + w / 2,
                front,
                bottom,
                [(6 - w / 2, 0), (w / 2 - 5, 0), (w / 2 - 5, height), (6 - w / 2, height)],
                col,
            )
            plate((x + w / 2, front - 137, bottom + height), w - 14, 274, STONE)
            for s in SIDES:
                a = x + w / 2 + s * (w / 2 - 6)
                face(
                    [
                        (a, -107, bottom),
                        (a, front, bottom),
                        (a, front, bottom + height),
                        (a, -107, bottom + height),
                    ],
                    col,
                    (s, 0, 0),
                )
            plaque(
                x + w / 2,
                front + 6,
                bottom + 0.7 * height,
                [(-w * 0.32, 0), (w * 0.32, 0), (w * 0.32, 29), (-w * 0.32, 29)],
                GILT,
            )
            x += w
    star((0, 331, 2590), 165, 8, (GILT, GLEAM))


def pedestal(x):
    dye = SEA if x < 0 else WINE
    with local((x, 5000, 0)):
        for y, r, col in [(6, 1770, PLUM), (12, 1660, GILT), (18, 1600, dye)]:
            medallion((0, 0, y), r, col, 16, UP)
        band((0, 0, 24), 1362, 32, IVORY, 16)
        star((0, 0, 30), 1470, 12, (HONEY, IVORY), UP, 0.42, relief=3)
        post(
            (0, 0, -13),
            [
                (0, 886),
                (128, 911),
                (182, 848),
                (255, 748),
                (319, 706),
                (674, 577),
                (722, 740),
                (828, 785),
                (888, 734),
            ],
            [UMBER, BRASS, SAND, GILT, ROSEWOOD, BRONZE, GILT, WALNUT],
            10,
        )
        for i in range(10):
            with local(yaw=i * 36):
                jewel((0, 608, 508), 109, 38, 148, GILT)


def armillary():
    """Tilted azure globe with hammered latitude circles and an ecliptic ring."""
    post((0, 0, 832), [(0, 299), (143, 306), (425, 129), (519, 198)], [GILT, OAK, BRASS], 10)
    with local((0, 0, 1950), rotation=Matrix.Rotation(radians(24), 4, "Y")):
        post(
            (0, 0, 0),
            [(-633, 45), (-570, 283), (-387, 501), (-132, 620), (132, 620), (387, 501), (570, 283), (633, 45)],
            [BLUE, SEA, TEAL, BLUE, SEA, TEAL, BLUE],
            16,
        )
        rod((0, 0, -1030), (0, 0, 1047), 37, GILT)
        for s in SIDES:
            jewel((0, 0, s * 975), 118, 118, 182, GLEAM)
            post((0, 0, s * 273), [(-16, 598), (17, 593)], GILT, 16, caps=False)
        post((0, 0, 0), [(-45, 658), (50, 658)], GILT, 16, caps=False)
        for a in range(0, 180, 30):
            with local(yaw=a):
                band((0, 0, 0), 669, 26, BRASS, 24, (0, 1, 0))
        for a in range(10):
            with local(yaw=a * 36):
                jewel((0, 587, 172 if a % 2 else -159), 45, 71, 77, IVORY)
        band((0, 0, 0), 953, 70, GLEAM, 32, (0, 1, 0))
        with local(rotation=Matrix.Rotation(radians(30), 4, "X")):
            band((0, 0, 0), 1024, 73, GILT, 32)
            for i in range(8):
                with local(yaw=i * 45):
                    jewel((0, 983, 0), 69, 69, 106, ICE)


def archon():
    """Gilded, winged bell trophy with a suspended ruby clapper."""
    for s in SIDES:
        post(
            (s * 802, 0, 853),
            [(0, 160), (212, 147), (1424, 84), (1596, 151), (1720, 74)],
            [BRASS, ROSEWOOD, BRONZE, GILT],
            6,
        )
    box((0, 0, 2417), (1940, 274, 218), OAK, 56)
    for s in SIDES:
        for i in range(3):
            x = 440 + i * 153
            plaque(
                0,
                -173 - i * 21,
                2110,
                [
                    (s * x, -485 + i * 62),
                    (s * (x + 199), -204 + i * 75),
                    (s * (x + 263), 682 - i * 161),
                    (s * x, 221 - i * 34),
                ],
                GILT if i % 2 else GLEAM,
            )
    post(
        (0, 0, 1120),
        [
            (0, 694),
            (83, 705),
            (178, 559),
            (295, 482),
            (799, 374),
            (876, 390),
            (952, 361),
            (1119, 213),
            (1178, 85),
            (1310, 67),
        ],
        [GLEAM, GILT, BRONZE, GILT, BRASS, GLEAM, GILT, BRASS, GILT],
        16,
        caps=False,
    )
    for i in range(12):
        with local(yaw=i * 30):
            jewel((0, 429, 1680), 71, 42, 158, GLEAM)
    rod((0, 0, 991), (0, 0, 1290), 40, BRONZE)
    jewel((0, 0, 1025), 139, 139, 112, RUBY)
    star((0, 154, 2455), 422, 8, (GILT, GLEAM))
    jewel((0, 222, 2455), 99, 53, 128, RUBY)


def armor():
    """A faceted plate harness hung on a wooden mannequin."""
    post((0, 0, -8), [(0, 529), (151, 522), (201, 469)], [ROSEWOOD, BRASS], 8)
    post((0, 0, 163), [(0, 205), (146, 101), (1255, 78), (1620, 132)], OAK, 6)
    for s in SIDES:
        post(
            (s * 177, 27, 178),
            [(0, 126), (150, 149), (491, 92), (589, 147), (864, 126)],
            [SHALE, STEEL, GILT, STEEL],
            6,
        )
        post((s * 456, 42, 969), [(0, 107), (171, 126), (326, 85), (561, 122)], [SHALE, BRASS, STEEL], 6)
        post((s * 392, 0, 1410), [(0, 211), (70, 203), (211, 157), (274, 79)], [GILT, STEEL, SHALE], 8)
    post(
        (0, 0, 901),
        [(0, 374), (75, 347), (247, 243), (319, 266), (557, 402), (679, 338), (756, 166)],
        [GILT, SHALE, BRASS, STEEL, SHALE, GILT],
        8,
    )
    star((0, 358, 1468), 202, 7, (GILT, GLEAM))
    post(
        (0, 0, 1647),
        [(0, 134), (161, 221), (249, 233), (344, 214), (410, 139), (460, 58)],
        [STEEL, INK, GILT, STEEL, STEEL],
        8,
    )
    jewel((0, 223, 1879), 29, 38, 207, GILT)
    jewel((0, 20, 2160), 69, 116, 172, RED)


def rack():
    box((0, 0, 1230), (2140, 91, 2540), WALNUT)
    for y in (335, 1404, 2342):
        box((0, 143, y), (2177, 219, 181), CEDAR, 45)
    for x in (-940, 940):
        box((x, 158, 1211), (122, 263, 2508), BRASS, 43)
    for i in range(5):
        with local(((i - 2) * 345, 320, 0)):
            rod((0, 0, 144), (0, 0, 966), 36, ROSEWOOD)
            jewel((0, 0, 220), 73, 73, 109, GILT)
            if i % 2:
                rod((0, 0, 926), (0, 0, 2061), 46, BRASS)
                jewel((0, 0, 2094), 132, 53, 333, STEEL)
            else:
                jewel((0, 0, 1512), 99, 48, 841, STEEL)
                box((0, 0, 808), (311, 111, 85), GILT, 25)
                jewel((0, 43, 853), 48, 34, 90, ICE)


def build(instances):
    with local(part="Guild_Archive"):
        bookcase()
    instances["Guild_Archive"] = [instance((x, -5630, 0)) for x in (-11073, -8427)]
    instances["Guild_Archive"] += [instance((-12260, z, 0), -90) for z in (-2410, 245, 5220)]
    instances["Guild_Archive"] += [instance((s * 4170, -11441, RISE), scale=0.627) for s in SIDES]
    with local(part="Guild_Arms"):
        rack()
    instances["Guild_Arms"] = [instance((12490, z, 0), 90) for z in (-2470, 164, 5280)]
    with local(part="Guild_Armor"):
        armor()
    instances["Guild_Armor"] = [instance((8175, -3640, 0), -14), instance((10835, -3640, 0), 14)]
    with local(part="Guild_Orders"):
        box((9750, -5899, 1390), (5330, 241, 2187), WALNUT, 67)
        for h in (360, 2410):
            box((9750, -5720, h), (5340, 173, 104), GILT, 39)
        for i in range(6):
            x = 9750 + (i - 2.5) * 867
            for sign in SIDES:
                rod((x + sign * 306, -5734, 619), (x - sign * 269, -5734, 2045), 33, BRASS)
                jewel((x - sign * 302, -5734, 2121), 78, 63, 193, STEEL)
            with local((9750 + (i - 2.5) * 867, -5700, 1500), scale=0.92):
                heraldry.shield(i)
    for x, name, sculpt in [(-10250, "Armillary", armillary), (10250, "Bell_Archon", archon)]:
        with local(part="Guild_" + name):
            pedestal(x)
            with local((x, 5000, 0)):
                sculpt()
