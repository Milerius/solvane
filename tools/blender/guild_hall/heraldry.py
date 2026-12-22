"""Six Order standards, carved shield devices and the leaded sun-rose."""

import itertools
from math import cos, sin, tau

from .layout import SIDES
from .mesh import (
    AMBER,
    BLUE,
    BRASS,
    BRONZE,
    GILT,
    GLEAM,
    ICE,
    INK,
    IVORY,
    LAPIS,
    MINT,
    OAK,
    POPPY,
    RED,
    ROSEWOOD,
    RUBY,
    SEA,
    STEEL,
    TEAL,
    WALNUT,
    WINE,
    band,
    box,
    face,
    jewel,
    local,
    medallion,
    plaque,
    rod,
    star,
)

SOUTH = (0, 1, 0)
DYES = [BLUE, "714689", TEAL, RED, "773458", "187e99"]
THREADS = [GLEAM, "ffc2eb", MINT, IVORY, "f6a1a1", "bcf4ff"]


def crest(order):
    """The same heraldry is embroidered into cloth and hammered into the arms."""
    c = THREADS[order]
    if order == 0:  # Aegiswarden, sun and tower
        plaque(0, 0, -13, [(-156, 125), (156, 125), (119, -82), (0, -219), (-119, -82)], c)
        star((0, 9, 11), 105, 6, (BLUE, SEA))
    elif order == 1:  # Riftweaver, split lens
        for s in SIDES:
            plaque(0, 0, 0, [(s * 14, 208), (s * 189, -8), (s * 35, -153)], c)
        jewel((0, 7, 0), 69, 26, 135, WINE)
    elif order == 2:  # Hearthdruid, three leaves
        for s in SIDES:
            plaque(0, 0, 0, [(s * 28, -100), (s * 158, -54), (s * 203, 65), (s * 89, 36)], c)
        jewel((0, 0, 74), 75, 31, 151, c)
        jewel((0, 0, -148), 32, 24, 91, GLEAM)
    elif order == 3:  # Golemsmith, anvil
        plaque(0, 0, 0, [(-221, 102), (185, 102), (156, 12), (-105, 12)], c)
        plaque(0, 0, 0, [(-38, 11), (77, 11), (129, -106), (-90, -106)], c)
        jewel((0, 0, 185), 52, 25, 67, GLEAM)
    elif order == 4:  # Briarhex, thorn flower
        star((0, 0, 0), 224, 6, (c, POPPY), inner=0.43)
        medallion((0, 26, 0), 75, GLEAM, 6)
    else:  # Galeblade, winged sword
        jewel((0, 0, 12), 34, 26, 238, c)
        for s in SIDES:
            plaque(0, 0, 0, [(s * 42, -71), (s * 42, 44), (s * 220, 118), (s * 153, -9)], c)


def banner(order):
    rod((-534, 0, 0), (534, 0, 0), 33, GILT)
    for s in SIDES:
        jewel((s * 543, 0, 0), 75, 55, 80, GLEAM)
    # Pleats run through dyed centre, selvedge and chevrons.
    xs = [-447, -390, -298, -177, 0, 177, 298, 390, 447]

    def knot(k, offset):
        u = xs[k]
        return (u, 32 + (-1) ** k * 34, -2520 + abs(u) * 0.94 + offset)

    for j, (x, xx) in enumerate(itertools.pairwise(xs)):
        a = [(x, knot(j, 0)[1], -9), (xx, knot(j + 1, 0)[1], -9)]
        for dy, color in [(330, DYES[order]), (252, GILT), (93, DYES[order]), (0, BRASS)]:
            b = [knot(j, dy), knot(j + 1, dy)]
            face(a + b[::-1], GILT if j in (0, 7) else color, SOUTH)
            a = b
    band((0, 84, -973), 349, 27, GLEAM, 20, SOUTH)
    with local((0, 111, -973), scale=1.28):
        crest(order)
    for y in (-1630, -1820):
        jewel((0, 88, y), 44, 20, 78, IVORY)


def shield(order):
    for radius, z, color in [(1.13, 0, INK), (1.05, 15, GILT), (0.88, 23, DYES[order])]:
        outline = [
            (-380, 371),
            (0, 489),
            (380, 371),
            (314, -108),
            (184, -362),
            (0, -529),
            (-184, -362),
            (-314, -108),
        ]
        plaque(0, z, 0, [(x * radius, h * radius) for x, h in outline], color)
    with local((0, 45, 24)):
        crest(order)
    for x in (-320, 320):
        jewel((x, 33, 295), 24, 21, 24, STEEL)


def rose():
    """Sun-ink tracery. The dark spaces left between panes are the leading."""
    for r, z, color in [(2455, 0, WALNUT), (2350, 34, BRONZE), (2250, 65, INK)]:
        medallion((0, z, 0), r, color, 48)
    for radius, width in [(2370, 55), (2180, 83), (1860, 32), (1730, 52), (690, 58)]:
        band((0, 89, 0), radius, width, GILT, 48, SOUTH)

    def pane(angle, points, z, color):
        plaque(0, z, 0, [(r * cos(angle + b), r * sin(angle + b)) for r, b in points], color)

    for i in range(24):
        a = tau * i / 24
        pane(
            a, [(1910, -0.116), (2068, -0.116), (2068, 0.116), (1910, 0.116)], 83, (RUBY, AMBER, LAPIS, ICE)[i % 4]
        )
        pane(a, [(711, 0), (1360, -0.102), (1645, 0), (1360, 0.102)], 84, (AMBER, LAPIS, ICE, LAPIS)[i % 4])
        pane(a, [(733, 0.13), (1250, 0.052), (1640, 0.13), (1250, 0.208)], 77, SEA)
        if i % 2 == 0:
            pane(a, [(654, 0), (1280, -0.022), (1610, 0), (1280, 0.022)], 96, GLEAM)
            x, h = 1780 * cos(a), 1780 * sin(a)
            jewel((x, 131, h), 87, 70, 94, GLEAM)
    medallion((0, 102, 0), 607, RUBY, 24)
    star((0, 137, 0), 846, 12, (AMBER, GLEAM), inner=0.43, relief=115)
    medallion((0, 252, 0), 291, BRASS, 24)
    medallion((0, 264, 0), 237, AMBER, 24)


def lancet():
    """A repeating tall, narrow glass light in a pointed wooden frame."""
    for k, color in enumerate([ROSEWOOD, BRASS, INK]):
        w = 545 - k * 69
        top = 2330 - k * 77
        plaque(0, 13 * k, 0, [(-w, 50 * k), (w, 50 * k), (w, top - 526), (0, top), (-w, top - 526)], color)
    for a in range(-1, 2):
        for b in range(5):
            x, h = a * 229, 323 + b * 306
            plaque(x, 45, h, [(0, -147), (104, 0), (0, 147), (-104, 0)], (LAPIS, ICE, AMBER)[(a + b) % 3])
    star((0, 74, 1750), 285, 6, (AMBER, GLEAM))
    for x in (-458, 458):
        box((x, 36, 876), (53, 149, 1814), OAK)
    box((0, 50, 5), (1170, 223, 124), GILT, 55)
