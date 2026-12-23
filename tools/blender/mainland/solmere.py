"""Glazed roofs behind salt arches, flooded nave, and pearl ferry berth."""

from math import cos, pi, sin
from random import Random

from .architecture import SLATE, arch, awning, banner, flag, lancet, medallion, pier, roof, rose, spire
from .kit import (
    AZURE, BRASS, BRONZE, CEDAR, CLAY, CREAM, DARK, EARTH, GOLD, JADE, LEY,
    LIME, METAL, OAK, SAND, SEA_BLUE, SIGNS, batch, beam, bell, block,
    face, frame, gem, hoop, lathe, rim,
)
from .layout import SEA
from .relief import sample
from .water import ripples


def arcade(shop, x, z, bays, pitch, floor, tall, angle=0, cap=True):
    at = frame(x, z, angle)
    for i in range(bays + 1):
        a, b, _ = at(i * pitch, 0, floor)
        pier(shop, a, b, floor, floor + tall, 0.59, "dbd3bc", "cloister")
    for i in range(bays):
        arch(*at((i + 0.5) * pitch, 0, floor + tall - 0.06), pitch / 2 - 0.51, 0.49, 0.98, angle,
             1.77, 9, ("dad1b1", CREAM, JADE))
    if cap:
        h = floor + tall + 2.08
        block(*at(bays * pitch / 2, 0, h), bays * pitch + 1.48, 1.51, 0.53, LIME, angle=angle)
        roof(*at(bays * pitch / 2, 0, h + 0.42), bays * pitch + 1.83, 2.55, 1.07, SLATE, angle, 3)


def tower(shop, x, z, base, tall, style):
    shop.stakes("abbey" if style else "lookout", x, z, 5.79, 5.62, base - 2.3, base + 1.02, "a79b83")
    top = base + tall
    block(x, z, base + 0.87, 5.14, 5.02, tall - 1.01, "efc78f")
    for s in SIGNS:
        for t in SIGNS:
            block(x + 2.41 * s, z + 2.38 * t, base + 0.79, 0.59, 0.62, tall - 0.82, CREAM)
        for i in SIGNS:
            lancet(x + 0.94 * i, z + 2.56 * s, base + 2.31, 1.32, tall * 0.55, 0 if s > 0 else pi)
            lancet(x + 2.61 * s, z + 0.94 * i, base + 2.72, 1.25, tall * 0.5, -s * pi / 2)
    for h, w, d, color in [(top - 0.85, 5.57, 0.32, JADE), (top - 0.35, 5.7, 0.52, LIME),
                            (top + 0.07, 6.24, 0.49, CREAM)]:
        block(x, z, h, w, w, d, color, bevel=0.055)
    for s in SIGNS:
        for t in SIGNS:
            u, v = x + s * 2.18, z + t * 2.18
            lathe(u, v, [(top + 0.38, 0.68, SAND), (top + 0.84, 0.65, LIME),
                         (top + 3.78, 0.47, CREAM), (top + 4.12, 0.69, SAND)], 8, pi / 8)
        arch(x, z + s * 2.18, top + 3.85, 1.58, 0.56, 1.22, 0, 1.41)
        arch(x + s * 2.18, z, top + 3.85, 1.57, 0.56, 1.18, pi / 2, 1.38)
    block(x, z, top + 5.59, 6.23, 6.19, 0.42, "e3c88a", bottom=True)
    beam((x - 2.5, z, top + 4.79), (x + 2.5, z, top + 4.79), 0.18, BRONZE, METAL)
    bell(x, z, top + 4.51, 3.18 if style else 2.28)
    spire(x, z, top + 6.19, 5.18, 5.52, SLATE if style else CLAY, 4)
    for s in SIGNS:
        for t in SIGNS:
            beam((x + 3.62 * s, z + 3.62 * t, top + 6.21), (x + 0.21 * s, z + 0.21 * t, top + 11.43), 0.087, BRASS, METAL)
    flag(shop, frame(x, z, 0.26), 1, top + 12.51, 3.9, CLAY if style else JADE)
    rose(x, z + 3.24, top - 0.16, 0.91, 0, inset=LEY)


def abbey(shop):
    with batch("Bell_Tower"):
        tower(shop, 76, 1.9, 2, 9.18, True)
        tower(shop, 124.55, 3.95, 6, 8.15, False)
    with batch("Abbey_Masonry"):
        arcade(shop, 65, 6.83, 3, 7, 2, 4.47)
        arcade(shop, 68.64, 21.76, 3, 5, 2, 3.81, cap=False)
        arcade(shop, 107.5, 4.15, 2, 6.25, 5.72, 4.29)
        for x in (65, 86):
            banner(shop, frame(x, 7.63, 0), 8.71, 4.48, JADE, 0.81)
        for x in (72, 79):
            rose(x, 7.54, 7.59, 0.593, 0)
        for x in (107.35, 113.36, 120.42):
            block(x, 5.76, 4.77, 2.36, 1.32, 1.77, LIME, bevel=0.092)
            for i in range(10):
                u = x + 0.17 * (i - 4.5)
                beam((u, 5.76, 6.52), (u, 5.81, 6.9 + 0.07 * sin(i)), 0.046, "578350")
                gem(u, 5.81, 6.93 + 0.07 * sin(i), (0.117, 0.124, 0.24), "9960cf", EARTH, 4)
    with batch("Abbey_Terrace"):
        medallion(76, 14, 2, 5.48, SEA_BLUE)


def flooded(shop):
    """Repeat the cloister bay out to sea. Its lower register descends below the tide."""
    rng = Random(8291)
    with batch("Drowned_Colonnade"):
        arcade(shop, 90, 1.45, 3, 4.4, -1.84, 5.41, cap=False)
        for u, v, bays, axis in [(89, 24, 3, 0), (93, 29, 2, 0), (93, -3, 2, 0), (100.14, 3.9, 2, pi / 2)]:
            axis_at = frame(u, v, axis)
            for i in range(bays + 1):
                x, z, _ = axis_at(4.65 * i, 0, 0)
                h = 2.91 if i < 2 else rng.uniform(0.29, 2.15)
                with shop.mark("drowned"):
                    lathe(x, z, [(-3.87, 1, "154654"), (-0.48, 0.89, "4b7565"),
                                 (-0.08, 0.79, "77906c"), (h - 0.1, 0.63, "d2be9e"),
                                 (h + 0.04, 0.74, "c1be90")], 8, i * 0.14)
                for j in range(5):
                    a = j * 2 * pi / 5
                    gem(x + 0.8 * cos(a), z + 0.8 * sin(a), SEA + rng.random() * 0.48,
                        rng.uniform(0.09, 0.17), CREAM, EARTH, 4)
            arch(*axis_at(2.325, 0, 2.84), 1.83, 0.71, 1.23, axis, 1.43, 9, ("c7b9a2", LIME, "64a590"))
    with batch("Anim_Solmere_Water"):
        for x, z in [(91, 0), (95, 26), (99, 5), (95, 32), (82, -41)]:
            ripples(x, z, SEA, 3.19, rng, 8)
    with batch("Anim_Solmere_Runes"):
        for x, z in ((91.325, 24.7), (95.325, 29.7), (95.325, -2.3)):
            hoop(x, z, 4.49, 0.58, 0.056, GOLD)
            gem(x, z, 4.49, (0.17, 0.18, 0.42), AZURE)


def drowned_eaves(shop):
    """Only the green tiles, chimney crowns and a few roof ribs clear the water."""
    with batch("Abbey_Masonry"):
        for x, z, angle in [(100.1, -10.64, 1.75), (101.94, 35.64, 1.44)]:
            at = frame(x, z, angle)
            with shop.mark("submerged_nave"):
                block(x, z, -2.72, 10.1, 4.53, 1.87, "155366", angle=angle)
            roof(x, z, -0.98, 11.1, 5.81, 2.07, "167967", angle, 6)
            for s in SIGNS:
                u, v, _ = at(3.57 * s, -0.38, 0)
                block(u, v, -1.08, 1.06, 1.12, 3.42, "bdab8b", angle=angle)
                block(u, v, 2.19, 1.31, 1.35, 0.29, LIME, angle=angle)
                lathe(u, v, [(2.41, 0.39, DARK), (2.84, 0.41, CLAY), (2.97, 0.47, SAND)], 7, angle)
                face(rim(u, v, 2.98, 0.33, 7, angle), DARK)


def quay(shop):
    with batch("Cove_Mooring"):
        for x in (85.6, 90.4):
            for z, h in ((-49, -0.1), (-44, -0.1), (-37, 1.06)):
                with shop.mark("bollard"):
                    lathe(x, z, [(h - 0.31, 0.24, OAK), (h + 0.44, 0.18, CEDAR),
                                 (h + 0.53, 0.28, BRASS), (h + 0.61, 0.27, OAK)], 8)
                hoop(x, z + 0.19, h + 0.27, 0.16, 0.039, BRASS, mat=EARTH)
        for x, z in ((83, -36.1), (93.5, -36)):
            y = sample(1, x, z)
            with shop.mark("salt_loft"):
                block(x, z, y - 1.23, 3.98, 3.37, 1.49, OAK)
            for side in SIGNS:
                u = x + 2.19 * side
                for v, rise in ((z + 1.54, 3.89), (z - 1.93, 3.18)):
                    with shop.mark("salt_loft_post"):
                        beam((u, v, -2.96), (u, v, y + rise), 0.098, OAK, n=6)
                beam((u, z + 1.54, y + 3.81), (u, z - 2.1, y + 3.08), 0.071, CEDAR)
                beam((u - side * 0.29, z + 1.51, y + 0.18), (u, z + 1.54, y + 0.37), 0.095, BRASS)
            awning(shop, x, z + 1.54, y + 3.12, 4.63, 3.67, JADE if x < 88 else "e79636", pi)
            for i in range(4):
                u = x + (i - 1.5) * 0.85
                block(u, z, y + 0.23, 0.79, 1.1, 0.81, CEDAR, bevel=0.043)
        for x in (84.4, 91.66):
            with shop.mark("pennant"):
                beam((x, -36.75, -1.82), (x, -36.75, 8.6), 0.134, OAK, n=7, tip=0.084)
            flag(shop, frame(x, -36.75, 1.08), 1, 8.47, 3.78, "db5a31" if x < 88 else SEA_BLUE)


def build(shop):
    abbey(shop)
    flooded(shop)
    drowned_eaves(shop)
    quay(shop)
