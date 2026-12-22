"""Brass-bound relief atlas, council benches and the Guildmaster's desk."""

from math import cos, sin, tau

from .layout import RISE, SIDES, TABLE
from .mesh import (
    AMBER,
    BRASS,
    BRONZE,
    CEDAR,
    FIRE,
    GILT,
    GLEAM,
    HONEY,
    ICE,
    INK,
    IVORY,
    OAK,
    PAPER,
    POPPY,
    RED,
    ROSEWOOD,
    RUBY,
    SAND,
    SEA,
    SHALE,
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
    plate,
    post,
    rod,
    star,
)

UP = (0, 0, 1)


def scroll():
    rod((-170, 0, 0), (170, 0, 0), 58, PAPER, 10)
    for x in (-117, 107):
        rod((x, 0, 0), (x + 18, 0, 0), 63, WINE, 10)
    for s in SIDES:
        rod((s * 162, 0, 0), (s * 198, 0, 0), 28, GILT)


def island(x, z, w, d, r, grass, pin):
    with local((x, z, 0)):
        # Cut bays into the shore and slope it toward the raised central relief.
        def coast(i, scale, h):
            a = tau * i / 18
            v = r[i % len(r)] * scale
            return (w * v * cos(a), d * v * sin(a), h)

        for i in range(18):
            face([coast(i, 0.97, 12), coast(i + 1, 0.97, 12), coast(i + 1, 0.78, 56), coast(i, 0.78, 56)], SAND)
            face([coast(i, 0.78, 56), coast(i + 1, 0.78, 56), (0, 0, 67)], grass)
        for i in range(4):
            px, pz = w * (i - 1.6) * 0.23, d * (-0.24 if i % 2 else -0.37)
            post((px, pz, 42), [(0, 61), (49 + i * 9, 34), (92 + i * 12, 4)], [SHALE, IVORY], 5, caps=False)
        post((0, 0, 53), [(0, 52), (32, 34), (51, 11), (219, 12)], [BRONZE, GILT, GLEAM], 8)
        jewel((0, 0, 266), 62, 62, 86, pin)
        band((0, 0, 87), 88, 13, GLEAM, 14)


def relief():
    for dx in range(-4, 5):
        plate((dx * 225, 0, 5), 4, 1180, "417685")
    for dz in range(-2, 3):
        plate((0, dz * 209, 10), 2170, 4, "417685")
    valdoria, forest, coast = (-228, 209), (-432, -351), (667, 302)
    island(*valdoria, 492, 358, [1, 0.85, 1.08, 0.97, 0.74, 0.98], "76a46a", AMBER)
    island(*forest, 421, 271, [1, 0.82, 0.96, 0.96, 0.81, 0.94], TEAL, ICE)
    island(*coast, 368, 289, [0.98, 1.06, 0.75, 0.93, 0.87, 1], HONEY, RUBY)
    for x, z in (forest, coast):
        # Suspended ley threads join the pins above coast and mountain ranges.
        rod((*valdoria, 240), (x, z, 240), 8, ICE, 4, caps=False)
    with local((784, -324, 0)):
        for r in (234, 184):
            band((0, 0, 14), r, 13, GLEAM)
        star((0, 0, 22), 258, 8, (IVORY, BRASS), UP, 0.31)
        star((0, 0, 39), 144, 4, (RUBY, GILT), UP)
    for x, z, a in [(-1006, 302, 78), (-849, 332, 70), (201, -485, 5)]:
        with local((x, z, 75), yaw=a):
            scroll()


def map_table():
    # Keep every corner inside the shared 3 by 2 metre collider.
    for s in SIDES:
        for t in SIDES:
            post(
                (s * 919, t * 504, 11),
                [(0, 224), (112, 207), (156, 157), (266, 112), (459, 87), (625, 148), (672, 179), (831, 186)],
                [BRONZE, GILT, OAK, ROSEWOOD, CEDAR, BRASS, OAK],
                8,
            )
    box((0, 0, 383), (1901, 316, 250), WALNUT, 65)
    for y, w, d, h, col in [
        (749, 2260, 1220, 147, BRASS),
        (826, 2410, 1360, 153, OAK),
        (922, 2550, 1510, 135, WALNUT),
        (1003, 2590, 1550, 69, GILT),
        (1045, 2510, 1480, 64, HONEY),
    ]:
        box((0, 0, y), (w, d, h), col, 183)
    for s in SIDES:
        for i in range(7):
            jewel(((i - 3) * 281, s * 747, 915), 84, 36, 57, GLEAM if i % 2 else TEAL)
        for t in SIDES:
            post((s * 1128, t * 614, 945), [(0, 128), (136, 97), (185, 62)], GILT, 6)
            jewel((s * 1128, t * 614, 1162), 48, 48, 62, ICE)
    plate((0, 0, 1082), 2360, 1406, GLEAM, 161)
    plate((0, 0, 1087), 2310, 1350, SEA, 144)
    with local((0, 0, 1087)):
        relief()


def goblet(x, z, y):
    post(
        (x, z, y),
        [(0, 72), (13, 74), (29, 21), (101, 14), (156, 76), (243, 87)],
        [BRONZE, BRASS, GILT, BRASS, GILT],
        6,
    )
    medallion((x, z, y + 249), 73, WINE, 6, UP)


def council():
    for s in SIDES:
        for z in (-1090, 1090):
            box((s * 444, z, 482), (234, 208, 875), ROSEWOOD, 38)
            box((s * 1063, z, 254), (378, 165, 453), OAK, 55)
        box((s * 1063, 0, 496), (502, 3010, 139), CEDAR, 45)
        box((s * 1063, 0, 571), (418, 2880, 62), WINE, 30)
        box((s * 1063, 0, 347), (312, 2790, 107), BRASS)
    box((0, 0, 822), (1370, 3210, 209), ROSEWOOD, 150)
    box((0, 0, 900), (1410, 3240, 104), GILT, 144)
    for i in range(-2, 3):
        plate((i * 267, 0, 959), 259, 3117, [OAK, HONEY, CEDAR][i % 3], 69)
    plate((0, 0, 965), 381, 3229, GLEAM, 41)
    plate((0, 0, 971), 308, 3220, WINE, 27)
    for s in SIDES:
        for z in (-958, 0, 958):
            post((s * 438, z, 956), [(0, 113), (23, 166), (41, 163)], [BRASS, IVORY], 10)
            medallion((s * 438, z, 1003), 114, SAND, 10, UP)
            goblet(s * 391, z + 288, 942)
            rod((s * 629, z - 79, 981), (s * 629, z + 85, 981), 14, GLEAM, 4)
        for dx in range(-1, 2):
            jewel((dx * 76, s * (699 + dx * 71), 1067), 72, 87, 104, [RED, "afd354", POPPY][dx % 3])
        post((0, s * 710, 966), [(0, 111), (66, 216)], BRASS, 8, caps=False)
        for x in (-100, 64):
            h = 177 + (80 if x > 0 else 0)
            post((x, s * 1362, 948), [(0, 38), (h, 35)], IVORY, 6)
            jewel((x, s * 1362, 1013 + h), 25, 25, 59, FIRE)


def book(x, z, y, angle):
    with local((x, z, y), yaw=angle):
        box((0, 0, 3), (625, 403, 54), RED, 24)
        for s in SIDES:
            box((s * 148, 0, 65), (282, 370, 78), PAPER, 14)
            for i in range(6):
                plate((s * 148, 109 - i * 43, 111), 148 if i == 5 else 211, 9, UMBER)
        plate((9, 60, 117), 26, 418, WINE)


def desk():
    # Writing surface at 935 mm. Leave the south edge free to approach it.
    for s in SIDES:
        box((s * 850, 0, 434), (520, 737, 861), OAK, 69)
        for i in range(3):
            box((s * 850, 359, 182 + i * 245), (417, 61, 195), ROSEWOOD, 25)
            jewel((s * 850, 405, 193 + i * 245), 51, 34, 41, GILT)
    box((0, 0, 797), (2272, 798, 107), BRASS, 62)
    box((0, 0, 888), (2420, 930, 94), CEDAR, 70)
    plate((0, 0, 941), 1930, 743, SEA, 77)
    book(-558, 37, 945, -9)
    with local((591, 151, 1005), yaw=16):
        scroll()
    post((813, -134, 931), [(0, 98), (85, 103), (131, 48), (167, 57)], INK, 8)
    rod((813, -134, 1050), (1041, -187, 1472), 13, GLEAM)
    face([(885, -151, 1186), (907, -201, 1455), (1081, -195, 1549), (1045, -171, 1355)], IVORY)
    with local((0, -632, 0)):
        for x in (-335, 335):
            for z in (-278, 278):
                box((x, z, 301), (92, 95, 624), WALNUT)
        box((0, 0, 586), (798, 685, 131), CEDAR, 79)
        box((0, 0, 670), (715, 637, 74), WINE, 68)
        box((0, -293, 1140), (799, 116, 1120), ROSEWOOD, 53)
        box((0, -236, 1180), (658, 74, 787), WINE, 28)
        star((0, -177, 1260), 212, 6, (GILT, GLEAM))


def build(instances):
    x, h, z = TABLE
    with local((x, z, h - 1077), part="Continent_Map_Table"):
        map_table()
    with local(part="Guild_Council"):
        council()
    instances["Guild_Council"] = [instance((s * 3700, 5500, 0)) for s in SIDES]
    with local(part="Guild_Writing_Desk"):
        desk()
    instances["Guild_Writing_Desk"] = [instance((0, -10530, RISE)), instance((-9250, -2590, 0))]
