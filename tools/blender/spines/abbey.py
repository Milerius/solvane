"""Tidal masonry: open galleries, watchtowers, a tide clock and a salt vault."""

from math import tau
from random import Random

from guild_hall.mesh import (
    ZERO,
    band,
    beam,
    box,
    face,
    local,
    rod,
    star,
)
from .carving import (
    GILT,
    BRIGHT,
    IRON,
    jewel,
    BRONZE,
    WOOD,
    arch,
    bell,
    flag,
    gate_leaf,
    ivy,
    pier,
    seal,
    turn,
    wick,
)
from .vault import scales
from .layout import ROOMS, GATES, SIGNS, LAMPS, mm


def roof(theme, p, w, depth, peak, seed):
    """Hipped roof of staggered tapered slate shingles. The ridges wear a gold cap."""
    rng = Random(seed)
    with local(p):
        box((0, 0, -117), (w + 74, depth + 124, 219), theme.dark)
        box((0, 0, -38), (w + 113, depth + 170, 45), theme.trim)
        for side in SIGNS:
            face(
                [
                    (side * x, z, y)
                    for x, z, y in [
                        (w * 0.5, -depth * 0.5, 0),
                        (w * 0.5, depth * 0.5, 0),
                        (w * 0.28, 0, peak),
                    ]
                ],
                theme.roof[1],
                (side, 0, 1),
            )
            face(
                [
                    (x, side * z, y)
                    for x, z, y in [
                        (-w * 0.5, depth * 0.5, -12),
                        (w * 0.5, depth * 0.5, -12),
                        (w * 0.28, 0, peak - 12),
                        (-w * 0.28, 0, peak - 12),
                    ]
                ],
                theme.roof[0],
                (0, side, 1),
            )
            for course in range(4):
                t = course * 0.25
                a = w * (0.5 - t * 0.22)
                n = round(2 * a / 445)
                for i in range(n):
                    pts = []
                    for col, u in [(i, t), (i + 0.978, t), (i + 0.978, t + 0.243), (i, t + 0.243)]:
                        pts.append(
                            (
                                (col / n * 2 - 1) * w * (0.5 - u * 0.22),
                                side * (1 - u) * depth * 0.5,
                                peak * u + 12,
                            )
                        )
                    face(pts, theme.roof[rng.choice((0, 1, 1, 2, 2, 3))], (0, side, 1))
            for s in SIGNS:
                beam(
                    (s * w * 0.5, side * depth * 0.5, 37),
                    (s * w * 0.276, 0, peak + 31),
                    89,
                    84,
                    theme.roof[3],
                )
        box((0, 0, peak + 55), (w * 0.61, 147, 132), theme.trim)
        if seed % 2:
            for s in SIGNS:
                jewel((s * w * 0.295, 0, peak + 116), 134, 184, 369, theme.trim)


def turret(theme, p, seed):
    """The nave has a copper bell turret. An urn and a split needle mark the vault."""
    with local(p):
        a, b, c, _ = theme.stone
        turn(ZERO, [(-2780, 1320), (2720, 1140), (2940, 1410), (3280, 1470)], [b, a, c], 8)
        if theme.bell:
            for s in SIGNS:
                pier(theme, s * 809, 0, 3270, 1843, 312, False)
            bell(theme, (0, 0, 4122), 1.28)
            turn(
                (0, 0, 5048),
                [(-60, 1510), (179, 1520), (700, 908), (1315, 653), (2120, 64)],
                [theme.trim, theme.roof[0], theme.roof[2], theme.roof[1]],
                8,
            )
            jewel((0, 0, 7183), 167, 167, 514, theme.trim)
        else:
            for s in SIGNS:
                jewel((s * 748, 0, 4441), 446, 662, 2113, theme.dark)
                jewel((s * 746, 212, 5141), 260, 338, 1321, theme.trim)
            bell(theme, (0, 0, 4203), 1.54)
        ivy((0, 1376, 3350), seed, 2650, 773)


def lintel(theme, p, clear, h, count, tall=1, carved=True):
    with local(p):
        for s in SIGNS:
            pier(theme, s * (clear + 325), 0, 0, h, 405, False)
        arch(theme, (0, 0, h), clear, 554, 752, count, tall)
        if carved:
            lift = clear + 252 if theme.bell else (clear + 252) * 1.36
            seal(theme, (0, 447, h + lift * tall), 298)


def passage(theme, i):
    _, width, z, low, high, pivot = GATES[i]
    w, z = width * 500, z * 1000
    with local((0, z, low * 1000), part="Cloister_Masonry"):
        lintel(theme, (0, -700, 158), w, 2610, 11, 0.83)
        lintel(theme, (0, -4580, (high - low) * 1000), w, 2390, 9, 0.71, False)
        for s in SIGNS:
            x = s * (w + 325)
            # A ribbed half vault carries the illuminated stone walk.
            with local((x, -2495, 950), 90):
                arch(theme, ZERO, 1450, 244, 406, 7, 0.82)
            beam((x, -347, 636), (x, -4875, 635 + (high - low) * 1000), 463, 438, theme.stone[1])
            beam((x, -343, 880), (x, -4895, 862 + (high - low) * 1000), 522, 91, theme.trim)
            beam((x, -360, 2879), (x, -4842, 2700 + (high - low) * 1000), 157, 167, theme.enamel)
            with local(part="Spine_Pennants"):
                flag(theme, (s * (w + 685), -267, 2909), 2093, 867)
            for k in (0, 1):
                box((x, -765 - 3730 * k, -779), (847, 895, 1848 + k * 2150), theme.stone[0], 102)
        for j in range(2 if i else 1):
            arch(theme, (0, -2370 - j * 971, 3168 + j * 217), w + 6, 209, 195, 7, 0.72)
    with local(part="Iron_Leaf"):
        if i == 0:
            gate_leaf(theme)


def portico(theme):
    with local(part="South_Entry_Arch"):
        lintel(theme, (0, 755, 0), 1740, 2429, 11, 0.85)
        for s in SIGNS:
            box((s * 3217, 793, 369), (2024, 478, 880), theme.stone[1])
            box((s * 3269, 798, 850), (2119, 598, 134), theme.stone[3])
            ivy((s * 2358, 399, 2399), 130 + s, 1714, 511)
        bell(theme, (0, 775, 3354), 0.86)
        for s in SIGNS:
            with local(part="Spine_Pennants"):
                flag(theme, (s * 2806, 7318, 2176), 1899, 841)
    with local(part="Bronze_Leaf"):
        gate_leaf(theme, True)


def chamber(theme, i):
    z0, base, w, h = ROOMS[i]
    with local((0, z0 * 1000, base * 1000), part="Cloister_Masonry"):
        for s in SIGNS:
            x = s * (w * 1000 + 1255)
            with local((x, 0, 0), 90 * s):
                # Open windows leave the broken aqueduct visible behind the parapet.
                half = (h - 1) * 844
                box((0, -160, -581), (2 * half + 282, 994, 2016), theme.stone[0])
                box((0, -155, 453), (2 * half + 454, 1148, 168), theme.stone[2])
                box((0, -157, 574), (2 * half + 404, 970, 64), theme.enamel)
                for k in range(3):
                    a = (k - 1) * half
                    high = 2491 + i * 195
                    pier(theme, a, -192, 559, high, 496, k == 1)
                    if k != 2:
                        arch(
                            theme, (a + half * 0.5, -192, high + 570), half * 0.5 - 576, 528, 731, 9, 0.59
                        )
                    if k != 1:
                        ivy((a, 291, high + 511), 120 * i + 12 * k + s, 1720, 472)
                with local(part="Spine_Pennants"):
                    flag(theme, (0, 432, 3111 + i * 223), 2454, 1173)
                    flag(theme, (0, -868, 3314 + i * 174), 2687, 1293, 180)
                for k in SIGNS:
                    if theme.bell and (s, i, k) in [(1, 0, 1), (-1, 1, 1), (1, 2, -1)]:
                        continue
                    height = (
                        (3050 if theme.bell else 3133)
                        + i * 195
                        + (half * 0.5 - 48) * (0.59 if theme.bell else 0.79)
                    )
                    if not theme.bell:
                        scales(theme, k * half * 0.515, height - 204, -188, s + i)
                        if k == s:
                            continue
                    roof(
                        theme,
                        (k * half * 0.534, -216, height),
                        half + 100,
                        2422,
                        1341 if theme.bell else 2471,
                        128 * i + 2 * s + k,
                    )
                    ivy((k * half * 0.395, -1491, height - 36), 81 * k + i, 1832, 654, 180)
            # Low chamfered wing walls with a separate dark sill and bronze crest.
            for k in SIGNS:
                if i == 0 and k == 1:
                    continue
                edge = k * (h * 1000 + 852)
                offset = 66 if k == s == 1 else 588
                with local((s * (w * 1000 - offset), k * (h * 1000 - offset), 188), -k * s * 45):
                    box((0, 0, -613), (4155, 663, 2190), theme.stone[1])
                    box((0, 0, 545), (4271, 779, 227), theme.stone[3])
                box((s * 3435, edge, -218), (2583, 524, 1520), theme.stone[0])
                box((s * 3422, edge, 604), (2546, 639, 181), theme.stone[2])
                ivy((s * 3963, edge + k * 349, 680), k * 234 + s + i, 1927, 727, 90 * (1 - k))
            if i != 2:
                for n, (a, b) in enumerate(theme.cover(i)):
                    if a * s <= 0 or (a, b) == (-4, 4):
                        continue
                    pier(theme, a * 1000, b * 1000, 0, 1550 + 270 * ((n + i) % 2), 462)
                    with local((a * 1000, b * 1000, 0)):
                        seal(theme, (0, 340, 622), 149)
            if i == 2:
                with local((s * 4760, -8760, 550)):
                    pier(theme, 0, 0, 0, 4260, 614)
                    with local(part="Spine_Pennants"):
                        flag(theme, (0, 603, 3911), 2494, 1221)
        if i == 2:
            for s in SIGNS:
                box((s * 3870, -9426, 2374), (3847, 526, 6671), theme.stone[0])
            lintel(theme, (0, -8805, 577), 1615, 2763, 13, 0.94)
            roof(theme, (0, -9108, 5968), 10520, 2946, 1820, 71)
            for s in SIGNS:
                turret(theme, (s * 7381, -8375, 711), 188 + s)


def stele(theme):
    with local(part="Stele_Resonance"):
        turn(
            ZERO,
            [(-77, 478), (152, 472), (267, 332), (1961, 236), (2354, 41)],
            [theme.stone[0], theme.trim, theme.dark, theme.enamel],
            6,
        )
        jewel((0, 0, 2556), 172, 172, 350, "7de6d0")
        for s in SIGNS:
            jewel((s * 413, 0, 903), 94, 94, 698, theme.trim)
    with local(part="Tier_Ring"):
        turn(ZERO, [(-45, 326), (-16, 362), (47, 343)], ["96ffe3", "fffaaa"], 10)


def device(theme):
    with local(part="Resonant_Bell"):
        turn(
            ZERO,
            [(-84, 493), (148, 482), (265, 388), (359, 421)],
            [theme.dark, theme.trim, theme.enamel],
            8,
        )
        bell(theme, (0, 0, 780), 0.82)
        turn((0, 0, 1060), [(-52, 124), (74, 299), (212, 76)], [theme.trim, theme.dark], 6)
        jewel((0, 0, 1356), 94, 94, 175, BRIGHT)
    with local(part="Relic_Coffer"):
        box((0, 0, 246), (995, 660, 614), WOOD, 62)
        box((0, 0, 607), (1054, 679, 211), theme.enamel, 79)
        for s in SIGNS:
            box((s * 372, 0, 381), (108, 698, 724), GILT)
        seal(theme, (0, 353, 470), 177)


def centerpieces(theme):
    with local((0, -19000, 1000), part="Cloister_Masonry"):
        turn(
            ZERO,
            [(-54, 473), (215, 461), (373, 330), (1830, 192), (1949, 397)],
            [theme.dark, BRONZE, theme.enamel, theme.trim],
            8,
        )
        if theme.bell:
            for k in range(12):
                with local((0, 0, 2310), rotation=spin(k * tau / 12), scale=0.81):
                    box((0, 0, 774), (134, 166, 218), GILT)
            seal(theme, (0, 139, 2310), 570)
            band((0, 46, 2310), 691, 116, theme.trim, 24, (0, 1, 0))
            beam((0, 228, 2300), (366, 228, 2677), 65, 72, BRIGHT)
        else:
            turn((0, 0, 1840), [(-38, 300), (373, 443), (548, 217)], [theme.dark, theme.trim], 6)
            jewel((0, 0, 2708), 211, 211, 576, "68e4d7")
            for s in SIGNS:
                jewel((s * 453, 0, 2366), 134, 141, 743, theme.enamel)
    with local((-500, -40500, 2400), part="Cloister_Masonry"):
        for y, r, h, col in [
            (144, 1861, 347, theme.stone[0]),
            (412, 1533, 266, theme.stone[1]),
            (590, 1658, 159, theme.trim),
            (841, 1456, 389, theme.enamel),
        ]:
            box((0, 0, y), (r, r + 4, h), col, 233)
        if theme.bell:
            bell(theme, (0, 0, 1562), 1.52)
        else:
            box((0, 0, 1285), (1530, 1660, 563), theme.dark, 227)
            star((0, 0, 1573), 589, 4, (theme.trim, GILT), (0, 0, 1))
            jewel((0, 0, 1702), 122, 122, 262, "79cdb7")
    with local(part="Zenith_Oculus"):
        for k, r in enumerate([1903, 2375, 2610]):
            band((0, 0, k * 124), r, 134 if k != 2 else 68, [theme.trim, theme.enamel, BRIGHT][k], 32)
        for j in range(12):
            with local(yaw=30 * j):
                jewel((0, 2280, 128), 132, 342, 282 if j % 3 else 608, theme.trim)
                if j % 3 == 0:
                    rod((0, 2300, -135), (0, 2300, -947), 34, IRON, 4)
                    jewel((0, 2300, -1029), 91, 91, 234, BRIGHT)


def spin(r):
    from mathutils import Matrix

    return Matrix.Rotation(r, 4, "Y")


def build(theme):
    for i, lights in enumerate(LAMPS):
        chamber(theme, i)
        for p in lights:
            with local(part="Cloister_Masonry"):
                wick(theme, mm(p), "Sconce_Flames", 0.69 if p[2] in (-8.42, -28.42) else 1.0)
    for i in range(2):
        passage(theme, i)
    portico(theme)
    stele(theme)
    centerpieces(theme)
    device(theme)
