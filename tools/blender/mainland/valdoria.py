"""Sky-Harbor, Kip's wheel, the sun court and the bell-makers' hill."""

from math import cos, pi, sin, tau

from .architecture import (
    SHELL, SLATE, arch, awning, banner, flag, gate, lancet, medallion, pier, roof, rose,
    shopfront, spire,
)
from .flora import leaf
from .kit import (
    AZURE, BRASS, BRONZE, CEDAR, CLAY, CREAM, DARK, EARTH, GOLD, JADE, LEY,
    LEAVES, LIME, METAL, OAK, SAND, SIGNS, batch, beam, bell, block, face,
    frame, gem, hoop, lathe, stone, tone,
)
from .layout import PORTAL
from .limestone import patina
from .relief import sample


def guild(shop):
    with batch("Env_Shrine"):
        shop.stakes("guild_hall", -13, 3.5, 12.48, 8.82, 2.71, 5.61, LIME)
        block(-13, 3.5, 5.54, 12.13, 8.51, 6.78, SHELL)
        block(-13, 3.5, 9.16, 12.37, 8.76, 0.39, CREAM)
        roof(-13, 3.5, 11.96, 13.41, 9.84, 4.27, CLAY, courses=8)
        # South entrance. The dark recess stops behind the interaction cell.
        block(-13, 7.96, 3.87, 3.65, 0.36, 4.1, OAK)
        for i in range(-4, 5):
            block(-13 + i * 0.364, 8.156, 4.015, 0.35, 0.088, 3.68, CEDAR if i % 2 else OAK)
        arch(-13, 7.88, 7.71, 1.65, 0.64, 1.02, rise=1.43)
        rose(-13, 8.51, 8.57, 0.82, 0, inset=LEY)
        for s in SIGNS:
            pier(shop, -13 + s * 2.02, 7.98, 4, 7.75, 0.49, label="guild_gate")
            gem(-13 + s * 0.28, 8.281, 5.67, 0.15, GOLD, METAL)
            hoop(-13 + s * 0.28, 8.327, 5.49, 0.17, 0.037, BRASS, n=10)
            for h in (4.39, 6.96):
                block(-13 + s * 0.83, 8.204, h, 1.53, 0.072, 0.125, BRONZE, METAL)
                for d in (0.25, 0.84, 1.42):
                    gem(-13 + s * d, 8.253, h + 0.06, 0.071, GOLD, METAL, 4)
            x = -13 + s * 5.91
            with shop.mark("guild_minaret"):
                lathe(x, 6.25, [(2.84, 1.99, SAND), (5.76, 1.93, LIME), (5.93, 1.77, BRASS),
                                (12.09, 1.61, CREAM), (12.54, 1.94, SAND),
                                (13.11, 1.89, LIME), (13.39, 2.05, CREAM)], 8, pi / 8)
            spire(x, 6.25, 13.34, 2.42, 4.79, SLATE, 8)
            banner(shop, frame(x, 8.13, 0), 12.29, 4.3, "ab3038", 0.82)
            for i in range(2):
                lancet(-13 + s * (2.96 + 1.27 * i), 7.8, 6.28, 0.9, 2.32)
            lancet(-13 + s * 3.13, 7.808, 9.89, 1.28, 1.82)
        rose(-13, 8.071, 10.96, 0.93, 0)
        flag(shop, frame(-7.09, 6.25, 0), 1, 18.93, 2.19, JADE)


def trade_signs():
    """A sheaf of sunwheat across Baker's Court, a working bell outside the foundry."""
    with batch("Env_Shrine"):
        for x, z, depth, is_bell in [(-1.6, 6.1, 3.215, False), (8.4, 3.8, 2.55, True)]:
            h = sample(0, x, z) + 5.36
            v = z + depth + 1.57
            beam((x, v - 1.75, h), (x, v + 0.23, h), 0.088, BRONZE, METAL, 6, caps=True)
            beam((x, v - 1.76, h - 0.91), (x, v - 0.37, h), 0.066, BRASS, METAL)
            beam((x, v, h), (x, v, h - 0.47), 0.047, GOLD, METAL)
            if is_bell:
                bell(x, v, h - 0.5, 1.48)
                continue
            hoop(x, v, h - 1.2, 0.79, 0.074, BRASS)
            for t in (-1, 0, 1):
                beam((x, v, h - 1.91), (x + 0.36 * t, v, h - 0.76 - 0.23 * abs(t)), 0.033, GOLD, METAL)
                for i in range(5):
                    u = x + t * (0.235 + 0.036 * i) + (-1)**i * 0.075
                    gem(u, v + 0.042 * (i % 2), h - 1.32 + 0.145 * i - abs(t) * 0.17,
                        (0.121, 0.094, 0.153), GOLD if i % 2 else BRASS, METAL, 4 + i % 2)


def bazaar(shop):
    with batch("Env_Shrine"):
        for x, z, w, d, h, pigment, angle in [
            (-24, 2, 6.8, 6.4, 6.92, JADE, 0), (-1.6, 6.1, 6.4, 6.43, 6.59, CLAY, 0),
            (8.4, 3.8, 6.25, 5.1, 6.42, "378ca5", 0), (-8, 29, 7.83, 6.8, 6.39, JADE, pi),
            (-81.2, 42, 6.2, 5.26, 5.9, "c93c2b", -pi / 2),
        ]:
            shopfront(shop, x, z, w, d, h, pigment, angle)
        for x, z, rot, color in [(-23, 24.7, pi, CLAY), (-18, 26.2, pi, JADE), (-7.6, 11.8, 0, CLAY),
                                 (-26, 21.8, pi, JADE), (8.5, 10.8, 0, "e8a733")]:
            stall(shop, x, z, rot, color)
    with batch("Env_Island"):
        medallion(-16, 18, 4, 4.74)
        medallion(-21, 12, 4, 1.54)
        medallion(-74, 59, 3.072, 3.09)
    with batch("Env_Archway"):
        gate(shop, 25, 14, 4, 3.43, pi / 2)
        for x in (-22.53, -19.47):
            pier(shop, x, 10.47, 4, 6.74, 0.31, label="tally_court")
            gem(x, 10.47, 7.02, (0.25, 0.25, 0.46), GOLD, METAL)
        beam((-22.51, 10.48, 6.74), (-19.48, 10.48, 6.74), 0.12, BRONZE, METAL)
    with batch("Anim_Runes"):
        hoop(-21, 10.41, 6.38, 0.81, 0.069, GOLD)
        gem(-21, 10.42, 6.38, (0.27, 0.22, 0.43), AZURE)


def stall(shop, x, z, rot, color):
    at = frame(x, z, rot)
    y = sample(0, x, z)
    with shop.mark("merchant"):
        block(x, z, y - 0.48, 3.4, 1.07, 1.29, OAK, angle=rot)
    block(x, z, y + 0.77, 3.81, 1.16, 0.17, CEDAR, angle=rot)
    for s in SIGNS:
        beam(at(1.61 * s, -0.37, y), at(1.61 * s, -0.37, y + 3.28), 0.075, OAK)
    awning(shop, *at(0, -0.49, y + 2.55), 3.98, 1.92, color, rot)
    for i in range(8):
        gem(*at((i - 3.5) * 0.389, 0.11, y + 1.08), (0.21, 0.27, 0.18),
            ("ee7f26", "bad03c", "d9332d")[i % 3], EARTH, 4)


def pier_crane(shop):
    # The rescue line leads from the sleeping hound past the empty sling to Kip.
    with batch("Env_Bridge"):
        x, z = -60.3, 21.24
        y = sample(0, x, z)
        with shop.mark("rescue_winch"):
            block(x, z, y - 0.63, 0.62, 0.7, 5.89, OAK)
        beam((x - 1.4, z, y + 4.85), (x + 2, z, y + 5.52), 0.16, CEDAR)
        beam((x, z, y + 2.51), (x + 1.46, z, y + 5.39), 0.137, OAK)
        hoop(x, z + 0.51, y + 1.59, 1.07, 0.119, CEDAR, mat=EARTH, n=16)
        for i in range(5):
            u, v = cos(pi * i / 5), sin(pi * i / 5)
            beam((x - u, z + 0.5, y + 1.59 - v), (x + u, z + 0.5, y + 1.59 + v), 0.058, BRASS, METAL)
        gem(x, z + 0.531, y + 1.59, 0.22, AZURE)
        beam((x + 1.85, z, y + 5.42), (x + 1.85, z, y + 3.18), 0.039, SAND)
        hoop(x + 1.85, z, y + 2.93, 0.33, 0.054, BRASS)
        block(x + 2.1, z, y + 2.72, 0.31, 0.19, 0.55, CLAY, bevel=0.052, angle=0.15)
        u, v = -63, 22.54
        ground = sample(0, u, v)
        with shop.mark("rescue_hound"):
            stone(u, v, ground + 0.23, (0.68, 0.46, 0.36), "c3672b", 7)
        stone(u + 0.52, v - 0.05, ground + 0.26, (0.38, 0.39, 0.31), "ffe7c4", 7)
        for side in SIGNS:
            stone(u + 0.39, v + side * 0.29, ground + 0.35, (0.17, 0.13, 0.23), DARK, 5)
        stone(u + 0.86, v - 0.03, ground + 0.28, (0.106, 0.11, 0.093), DARK, 5)
        beam((u + 0.78, v, ground + 0.18), (x, z + 0.48, y + 1.64), 0.031, CREAM)


def wheel(shop):
    """The big drum takes the strain, the small west-rail winch keeps the line taut."""
    x, z, y, r = -56.06, 1.8, 10.77, 5.22
    with batch("Env_Bridge"):
        for s in SIGNS:
            with shop.mark("axle"):
                block(x, z + s * 1.36, 2.64, 0.6, 0.53, 8.53, OAK, bevel=0.07)
            beam((x - 1.46, z + s * 1.37, 4.93), (x, z + s * 1.37, y - 0.42), 0.159, CEDAR)
            hoop(x, z + s * 0.77, y, r, 0.232, OAK, mat=EARTH, n=24)
            hoop(x, z + s * 0.84, y, r - 0.46, 0.129, BRASS, n=24)
            for i in range(6):
                a = pi * i / 6
                u, v = r * cos(a), r * sin(a)
                beam((x + u, z + s * 0.73, y + v), (x - u, z + s * 0.73, y - v), 0.16, CEDAR)
        for i in range(24):
            a = tau * i / 24
            def corner(rad, side, offset):
                return x + rad * cos(a + offset), z + side * 0.94, y + rad * sin(a + offset)
            face([corner(rad, side, 0) for rad, side in [(r - 0.1, 1), (r + 0.47, 1),
                  (r + 0.47, -1), (r - 0.1, -1)]], CEDAR)
            face([corner(r + 0.39, side, t) for t, side in ((0, 1), (0.111, 1), (0.111, -1), (0, -1))],
                 "cc7740" if i % 2 else "a64925")
        beam((x, z - 1.94, y), (x, z + 1.94, y), 0.52, BRASS, METAL, 10, caps=True)
        gem(x, z + 1.99, y, (0.41, 0.32, 0.41), AZURE)
        beam((x, z + 1.77, y + 0.46), (-60.21, 21.24, 9.16), 0.052, CREAM)


def pennants(shop):
    with batch("Env_Shrine"):
        for p, q in [((-10.62, 25.63, 10.24), (-4.2, 9.21, 10.17)),
                     ((-23.4, 5.14, 10.72), (-18.91, 8.1, 11.51))]:
            def rope(t):
                x, z, h = [a + (b - a) * t for a, b in zip(p, q)]
                return x, z, h - 1.44 * sin(pi * t)
            for i in range(12):
                a, b = rope(i / 12), rope((i + 1) / 12)
                beam(a, b, 0.036, OAK, n=4)
                u, v, h = rope((i + 0.5) / 12)
                with shop.mark("bunting", "cloth"):
                    face([a, b, (u + 0.21, v + 0.14, h - 0.91)], [GOLD, CREAM, (CLAY, JADE)[i % 2]])


def harbor(shop):
    with batch("Env_Archway"):
        gate(shop, -74, 51, 3.072, 3.45)
        for side in SIGNS:
            x = -74 + 4.56 * side
            for z in (55, 60, 65):
                pier(shop, x, z, 3.072, 6.54, 0.54, label="customs")
            for z in (57.5, 62.5):
                arch(x, z, 6.53, 1.94, 0.54, 0.91, pi / 2, 1.45, 9)
            block(x, 60, 8.21, 1.39, 11.3, 0.46, CREAM, bevel=0.08)
            for z in (55, 65):
                banner(shop, frame(x, z + 0.64, 0), 7.67, 2.63, "d64d2b")
    with batch("Env_Shrine"):
        for side in SIGNS:
            roof(-74 + 4.56 * side, 60, 8.58, 11.95, 2.21, 1.05, CLAY, pi / 2, 3)
    with batch("Env_Bridge"):
        for z in (54, 59, 64):
            for side in SIGNS:
                x = -74 + 5.04 * side
                with shop.mark("fenders"):
                    lathe(x, z, [(-2.87, 0.39, DARK), (3.23, 0.31, OAK), (3.4, 0.32, BRASS)], 7)
        for x in (-76.94, -71.06):
            block(x, 66.04, 2.97, 0.51, 0.52, 0.71, OAK, bevel=0.058)
            hoop(x, 66.25, 3.75, 0.25, 0.05, BRASS)
    pier_crane(shop)
    wheel(shop)
    pennants(shop)


def chalk_spur(shop, x, z, y, height, seed):
    """Keep the foundation and shoulder survey. Let the weather split the upper beds."""
    shop.beds.append((x, z, 3.27))
    rings = [[] for _ in range(5)]
    for i in range(7):
        a = seed * 0.21 + i * tau / 7
        u, v = cos(a), sin(a)
        tilt = 0.39 * cos(a + seed * 2.4) + 0.095 * sin(i * 5 + seed)
        fault = 0.5 + 0.5 * cos(a * 2 - seed)
        beds = (
            (-3, 2.26, 0.18, 0),
            (0.44 * height + tilt, 2.33, 1.01, 0.19),
            (0.49 * height + tilt, 2.14 - 0.34 * fault, 0.32, 0.07),
            (0.53 * height + tilt, 2.22 - 0.11 * fault, 0.84, 0),
            (0.91 * height + 1.61 * tilt, 1.38 + 0.57 * fault, 1.04, 0.94),
        )
        for ring, (h, width, ao, growth) in zip(rings, beds):
            p = (x + width * u, z + width * v, y + h)
            ink = tone(patina((width * u, width * v, h * 0.43), ao, 1, growth), 255)
            ring.append((p, ink))
    tip = (x + 0.42 * cos(seed), z - 0.39, y + height + 0.21)
    for j, ring in enumerate(rings):
        for i, vertex in enumerate(ring):
            if j:
                prev = rings[j - 1]
                pts, ink = zip(prev[i - 1], prev[i], vertex, ring[i - 1])
                face(pts, list(ink), smooth=True)
            if j == len(rings) - 1:
                pts, ink = zip(ring[i - 1], vertex, (tip, "897d56"))
                face(pts, list(ink), smooth=True)


def belfry(shop):
    x, y, z = PORTAL
    shop.occupy(x, z - 1.2, 8.45, 4)
    for s in SIGNS:
        shop.occupy(x + s * 3.3, z + 1.3, 1.45, 1.56)
    with batch("Env_Island"):
        # A chalk outcrop wraps around the two foundation piers of the separate facade.
        for i, size in enumerate((2.3, 2.7, 3.2, 4.43, 4.9, 4, 3.35, 2.97, 2.35)):
            dx = (i - 4) * 1.89
            u, v = x + dx, z - 4.1 + 0.053 * dx * dx
            with shop.mark("belfry_hill"):
                chalk_spur(shop, u, v, y, size, i)
    with batch(LEAVES[0]):
        with shop.mark("belfry_ferns", "grass"):
            for side in SIGNS:
                for off, reach in ((7.44, 0.56), (6.48, 0.42)):
                    u, v = x + side * off, z + 0.98 + 0.36 * (off - 6.2)
                    for j in range(4):
                        leaf(u, v, sample(0, u, v) - 0.04, j * 0.98, reach, 0.103,
                             reach * (0.83 + 0.32 * sin(j + u)), "1a4736", "90a85b")
    with batch("Env_Archway"):
        for s in SIGNS:
            for i in range(4):
                u, v = x + s * 4.96, -20.1 + 1.7 * i
                base = sample(0, u, v)
                with shop.mark("belfry_guard"):
                    block(u, v, base - 0.48, 1.06, 1.65, 1.33 - i * 0.06, LIME, bevel=0.098)


def lookout(shop):
    with batch("Env_Shrine"):
        x, z = 12.21, 37.41
        y = sample(0, x, z)
        shop.stakes("ruined_bell_tower", x, z, 4.93, 4.92, y - 2.03, y + 1.07, SAND)
        block(x, z, y + 0.91, 4.52, 4.52, 6.2, LIME)
        block(x, z, y + 6.93, 5.12, 5.12, 0.59, CREAM, bevel=0.08)
        lancet(x, z + 2.28, y + 1.85, 1.41, 4.29, 0, EARTH)
        for i, (a, b) in enumerate(((1, 1), (-1, 1), (1, -1), (-1, -1))):
            block(x + 1.74 * a, z + 1.75 * b, y + 7.41, 1, 0.94, (0.71, 1.89, 3.65, 3.65)[i],
                  LIME, bevel=0.071)
        arch(x, z - 1.75, y + 10.95, 1.29, 0.85, 1.1, rise=1.13)
        bell(x, z - 1.75, y + 11.94, 1.85)
        beam((x - 1.75, z - 1.74, y + 10.13), (x - 1.75, z - 1.74, y + 15.13), 0.085, OAK)
        flag(shop, frame(x - 1.75, z - 1.74, 0.29), 1, y + 15.07, 2.78, "c84328")


def build(shop):
    guild(shop)
    bazaar(shop)
    trade_signs()
    harbor(shop)
    belfry(shop)
    lookout(shop)
