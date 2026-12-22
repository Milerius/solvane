"""Broken tide race, cliff gardens, foreground cloister and distant skerries."""

from math import cos, sin, tau
from random import Random

from guild_hall.mesh import ZERO, band, box, face, local, plate
from .abbey import roof, turret
from .carving import MOSS, ivy, jewel, turn
from .vault import cypress, sentinel
from .layout import BELFRY, CRYPT, SIGNS

SLATE = ("30405a", "4f6173", "586c78", "738389")
BRINE = ("1b4959", "2b7378", "4fa3a0", "78b4b1")


def stack(rng, origin, r, depth, garden, n=7):
    """Undercut the columns of rock, alternating salt-stained bands and turf."""
    with local(origin, rng.randrange(360)):
        shape = [
            (
                cos(tau * i / n) * rng.uniform(0.83, 1.14),
                sin(tau * i / n) * rng.uniform(0.88, 1.09),
                rng.uniform(-0.13, 0.08),
            )
            for i in range(n)
        ]

        def profile(k, y):
            return [(x * r * k, z * r * k, y + h * r * 0.67) for x, z, h in shape]

        crown = profile(0.89, 0)
        base = profile(1.13, -depth)
        edge = profile(0.98, -r * 0.155)
        face(crown, rng.choice(MOSS if garden else SLATE[2:]), (0, 0, 1))
        col = rng.choice(SLATE)
        rim = rng.choice(MOSS[:2]) if garden else SLATE[2]
        for i in range(n):
            sides = [(x, z, 0.04) for x, z, _ in (shape[i - 1], shape[i])]
            bevel = [(x, z, 0.68) for x, z, _ in (shape[i - 1], shape[i])]
            face([base[i - 1], base[i], edge[i], edge[i - 1]], col, normals=sides + sides[::-1])
            face([edge[i - 1], edge[i], crown[i], crown[i - 1]], rim, normals=bevel + bevel[::-1])


def pine(theme, p, k, scale):
    if not theme.bell:
        cypress(p, k, scale)
        return
    with local(p, k * 127, scale=scale):
        dark = ("214555", "2e625e", "427a65")
        turn((0, 0, 0), [(-637, 107), (1757, 67)], "462e3a", 4, caps=False)
        for i in range(3):
            y, r = 690 + i * 709, 805 - i * 119
            turn(
                (47 * i, -27 * i, y),
                [(-80, r), (1560, 34)],
                dark[i],
                6,
                phase=0.21 * k + i * 0.56,
                caps=False,
            )


def aqueduct(theme, p, angle, bays, broken):
    """Fallen watercourse. The masonry and exposed arch soffits form one draw."""
    with local(p, angle):
        w = 7090
        for i in range(bays + 1):
            x = i * w
            turn((x, 0, 0), [(-8850, 1253), (-136, 847), (189, 1132)], theme.stone[:2], 4)
            if i == bays:
                break
            if i not in broken:
                box((x + w / 2, 0, 3237), (w - 45, 1365, 751), theme.stone[1])
                box((x + w / 2, 0, 3672), (w - 29, 1517, 251), theme.stone[2])
                if i % 2 == 0:
                    ivy((x + 1430, 812, 3779), i + 19, 3038, 1187)
            for k in range(7):
                if i in broken and k in range(2, 5):
                    continue
                a, b = tau * (k + 0.008) / 14, tau * (k + 0.992) / 14
                rings = [
                    [
                        (x + w * 0.5 + r * cos(u), z, 161 + r * sin(u) * 0.93)
                        for r, u in [(2752, a), (3524, a), (3524, b), (2752, b)]
                    ]
                    for z in (-647, 647)
                ]
                front, back = rings
                face(front, theme.stone[2], (0, -1, 0))
                face(back, theme.stone[2 - k % 2], (0, 1, 0))
                face([front[0], back[0], back[3], front[3]], theme.stone[0], (0, 0, -1))
                face([front[1], front[2], back[2], back[1]], theme.stone[1], (0, 0, 1))


def causeway(theme, rng):
    for j, (z, h, r) in enumerate([(0, -371, 7730), (-19000, 640, 8412), (-40200, 1940, 9671)]):
        stack(rng, (0, z, h - 591), r, 10270, False, 10)
        for s in SIGNS:
            for t in range(4):
                x = r + 625 + rng.randint(-733, 1547)
                y = h + rng.randint(-1998, 130)
                p = (s * x, z + (t - 1.6) * r * 0.58, y)
                stack(rng, p, rng.randrange(1737, 3281), 8900, True)
                if (j + t + s) % 3:
                    pine(theme, p, t, rng.uniform(0.85, 1.51))
                spray = Random(87 * t + j + s * 43)
                for k in range(6):
                    col = spray.choice(MOSS) if k % 4 else ("dd7437" if theme.bell else "8c83a5")
                    jewel(
                        (
                            p[0] + spray.randrange(-1160, 1128),
                            p[1] + spray.randrange(-1019, 1017),
                            p[2] + 343,
                        ),
                        731,
                        629,
                        spray.randrange(613, 1253),
                        col,
                    )
    for k in range(6):
        x = (k - 2.5) * 3560
        stack(rng, (x, -50933, 2172), 3072, 9742, True)
    for k in (0, 1):
        for s in SIGNS:
            with local((s * 11620, -9912 - 17960 * k + s * 941, -1632 + 800 * k), 14 * s):
                stack(rng, ZERO, 2601, 7210, True)
                if s == (1 if k else -1):
                    turret(theme, ZERO, k + 79)
                else:
                    pine(theme, ZERO, k + 8, 1.51)


def garden(theme, rng):
    # Offset sightlines between the two runs across the chasm.
    aqueduct(theme, (-24310, -48944, 1662), 81, 8, (1, 5))
    aqueduct(theme, (16412, -4344, -422), -87, 6, (1, 2, 5))
    aqueduct(theme, (-13832, -57717, 3325), 4, 5, (3,))
    if not theme.bell:
        for i in range(5):
            sentinel(theme, (-24310 + 1109 * i * 2, -48944 + 7003 * i * 2, 5100), -70)
        for i in (0, 3, 6):
            sentinel(theme, (16412 + 371 * i, -4344 - 7078 * i, 2957), 96)
    for side in SIGNS:
        for i in range(17):
            x = side * rng.randrange(16230, 41530)
            z = rng.randrange(-79054, 39320)
            y = rng.randrange(-4810, 4811 if abs(x) > 23660 else -1038)
            r = rng.randrange(1247, 5398)
            stack(rng, (x, z, y), r, 11840, y > 0)
            if y > 0:
                pine(theme, (x, z, y), i, rng.uniform(0.82, 1.73))
            elif y < -2500:
                band((x, z, -5390 + i * 9), r * 1.3, 149, BRINE[3], 8)
    for i in range(13):
        stack(
            rng,
            (
                rng.randrange(-15142, 17146),
                rng.choice([-77112, 32214]) + rng.randint(-5780, 5049),
                rng.randrange(-3478, 1128),
            ),
            rng.randrange(1873, 4745),
            10600,
            False,
        )


def exterior(theme):
    rng = Random(2709 if theme.bell else 8262)
    with local(part="Sea_Cliffs"):
        causeway(theme, rng)
        garden(theme, rng)
    with local(part="South_Foreground"):
        for s in SIGNS:
            with local((s * 7364, 10210, -889), 18 * s):
                stack(rng, ZERO, 3741, 7361, True)
                for k in SIGNS:
                    box((k * 1812, 0, 1341), (721, 1061, 3929), theme.stone[1])
                    ivy((k * 1833, 562, 3133), 9 + s + 11 * k, 2763, 1031)
                roof(CRYPT if theme.bell else BELFRY, (0, 0, 2951), 6442, 3020, 1492, 430 + s)
                pine(theme, (s * 1820, -1401, 30), 3 * s, 1.71)
        for i in range(8):
            x = (i - 3.5) * 3910
            stack(rng, (x, 16424, -1271), 3529, 6139, True)
            pine(theme, (x, 16130, -1110), i, rng.uniform(1, 1.79))
    with local(part="Tidal_Horizon"):
        plate((0, -21000, -5410), 300000, 300000, BRINE[1])
