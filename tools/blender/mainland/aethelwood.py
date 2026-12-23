"""Orchard of the Root-Warden. One open winding stair, two slow stone orbits."""

from math import cos, pi, sin, tau

from .architecture import SLATE, arch, banner, flag, lancet, rose, spire
from .kit import (
    AZURE, BRASS, BRONZE, CEDAR, CREAM, DARK, EARTH, GOLD, JADE, LEY, LIME, METAL,
    OAK, SAND, SIGNS, batch, beam, block, face, frame, gem, hoop, lathe,
    stone, stripe, tone,
)
from .lanterns import globe
from .layout import SPRING, SPRING_RIM, STONE, TOWER_BASE
from .shore import vine

TOWER = (-6, -109)
STEPS = 33
LOW, RISE = TOWER_BASE + 0.06, 0.172
HIGH = LOW + 28 * RISE


def polar(r, step, h):
    a = pi * (0.5 + 1.5 * step / STEPS)
    return TOWER[0] + r * cos(a), TOWER[1] + r * sin(a), round(h, 5)


def level(i):
    return LOW + RISE * min(i, 28)


def spiral(shop):
    # Three quarters of a revolution. No second storey above another walk cell.
    inner, outer = 3.66, 7.83
    with batch("Watchtower_Terrace"):
        with shop.mark("spiral", STONE):
            for i in range(STEPS):
                h = level(i)
                face([polar(inner, i, h), polar(outer, i, h), polar(outer, i + 1, h),
                      polar(inner, i + 1, h)], tone(LIME, 0.92 + 0.08 * (i % 3)))
        with shop.mark("spiral", "riser"):
            for i in range(STEPS):
                h = level(i)
                if i < 29:
                    lo = LOW - 0.22 if i == 0 else level(i - 1)
                    face([polar(inner, i, lo), polar(inner, i, h), polar(outer, i, h), polar(outer, i, lo)], SAND)
                face([polar(outer, i, LOW - 2.06), polar(outer, i + 1, LOW - 2.06),
                      polar(outer, i + 1, h), polar(outer, i, h)], "9f725b")
            face([polar(inner, STEPS, LOW - 1.93), polar(outer, STEPS, LOW - 1.93), polar(outer, STEPS, HIGH),
                  polar(inner, STEPS, HIGH)], OAK)
    with batch("Cove_Mooring"):
        for i in range(STEPS + 1):
            h = level(i)
            with shop.mark("watch_post"):
                beam(polar(outer - 0.1, i, LOW - 3.46), polar(outer - 0.1, i, h + 1.15), 0.175, OAK, n=6, caps=True)
            if i < STEPS:
                for dh, w in [(0.96, 0.09), (0.3, 0.057)]:
                    beam(polar(outer - 0.1, i, h + dh), polar(outer - 0.1, i + 1, level(i + 1) + dh), w, CEDAR)
            if i % 6 == 0:
                x, z, y = polar(outer - 0.1, i, h)
                globe(shop, x, z, y + 1.49)
        beam(polar(inner, STEPS, HIGH + 0.9), polar(outer, STEPS, HIGH + 0.9), 0.1, CEDAR)


def tower(shop):
    x, z = TOWER
    with batch("Tower_Joinery"):
        with shop.mark("watchtower"):
            lathe(x, z, [(LOW - 3.1, 3.92, DARK), (LOW + 0.41, 3.86, SAND), (HIGH, 3.77, LIME),
                         (HIGH + 0.46, 3.85, CREAM), (HIGH + 1.04, 3.64, SAND),
                         (HIGH + 4.02, 3.93, CREAM), (HIGH + 4.38, 4.32, OAK),
                         (HIGH + 4.55, 4.57, BRASS)], 14)
        shop.occupy(x, z, 5.2, 5.2)
        for i in range(14):
            a = tau * i / 14
            u, v = cos(a), sin(a)
            beam((x + 3.84 * u, z + 3.84 * v, HIGH + 3.32),
                 (x + 5.72 * u, z + 5.72 * v, HIGH + 4.51), 0.18, OAK, n=6)
        lathe(x, z, [(HIGH + 4.41, 5.84, OAK), (HIGH + 4.73, 5.89, CEDAR),
                     (HIGH + 4.91, 4.21, GOLD), (HIGH + 9.34, 4.21, "f0bb8f")], 12, pi / 12, bottom=True)
        for i in range(12):
            a = tau * i / 12
            at = frame(x, z, a)
            beam(at(-1.06, 4.08, HIGH + 4.68), at(-1.06, 4.08, HIGH + 9.45), 0.168, OAK, n=6)
            lancet(*at(0, 4.11, HIGH + 5.33), 1.56, 3.56, a)
            beam(at(-1.57, 5.56, HIGH + 4.61), at(-1.57, 5.56, HIGH + 5.91), 0.107, CEDAR, n=6)
            beam(at(-1.64, 5.56, HIGH + 5.92), at(1.59, 5.56, HIGH + 5.92), 0.083, BRASS)
        spire(x, z, HIGH + 9.49, 6.46, 7.76, SLATE, 12)
        beam((x, z, HIGH + 17.45), (x, z, HIGH + 19.13), 0.093, GOLD, METAL)
        flag(shop, frame(x, z, -0.51), 1, HIGH + 19.02, 4.73, "ec6335")
        for a in (0, pi / 2, pi, 1.5 * pi):
            at = frame(x, z, a)
            u, v, _ = at(0, 5.92, 0)
            banner(shop, frame(u, v, a), HIGH + 5.86, 2.37, "157b63", 0.84)
        rose(x + 3.96, z, HIGH + 3.78, 0.69, -pi / 2, inset=LEY)
    spiral(shop)


def monolith(x, z, y, angle, tall):
    at = frame(x, z, angle)
    rows = [(-0.88, 0.08, BRONZE, METAL), (-0.23, 0.58, GOLD, METAL), (0, 0.69, "273945", EARTH),
            (0.25, 0.81, "43636a", EARTH), (tall * 0.78, 0.68, "336767", EARTH),
            (tall * 0.81, 0.74, BRASS, METAL), (tall * 0.85, 0.68, GOLD, METAL),
            (tall, 0.16, "384558", EARTH)]
    lathe(x, z, [(y + h, r, c, mat) for h, r, c, mat in rows], 6, angle, bottom=True)
    for s in SIGNS:
        for i in range(3):
            h = y + tall * (0.23 + 0.202 * i)
            d = s * (0.68 - i * 0.025)
            for t in SIGNS:
                beam(at(0, d, h + 0.31), at(0.28 * t, d, h), 0.053, AZURE, LEY, 4)
                beam(at(0, d, h - 0.33), at(0.28 * t, d, h), 0.053, AZURE, LEY, 4)
        beam(at(0, 0.705 * s, y + 0.15), at(0, 0.701 * s, y + 0.67), 0.056, GOLD, METAL)
    gem(x, z, y + tall + 0.134, (0.183, 0.183, 0.4), AZURE)
    gem(x, z, y - 0.89, (0.134, 0.134, 0.31), AZURE)


def ritual(shop):
    x, z = SPRING
    y = SPRING_RIM
    with batch("Ritual_Circle"):
        # The ancient brass meridian crosses the southward path at the ritual stand.
        stripe(x, z, y + 0.034, 6.56, 6.83, GOLD, METAL, 64)
        stripe(x, z, y + 0.031, 8.68, 8.92, JADE, EARTH, 64)
        stripe(x, z, y + 0.027, 9.1, 9.174, BRASS, METAL, 64)
        for i in range(24):
            at = frame(x, z, tau * i / 24)
            face([at(0, 6.97, y + 0.03), at(0.23, 7.55, y + 0.03), at(0, 8.39, y + 0.03),
                  at(-0.23, 7.55, y + 0.03)], AZURE if i % 3 == 0 else BRASS, LEY if i % 3 == 0 else METAL)
    with batch("Spring_Basin"):
        with shop.mark("spring_core"):
            lathe(x, z, [(y - 1.67, 1.4, "13485a"), (y - 0.06, 1.27, JADE),
                          (y + 0.18, 1.05, GOLD, METAL)], 8)
        for i in range(7):
            a = tau * i / 7
            gem(x + cos(a) * 0.77, z + sin(a) * 0.77, y + 0.59, (0.39, 0.41, 0.88 + 0.37 * sin(i)),
                "76e8ed", EARTH)
        gem(x, z, y + 1.67, (0.67, 0.67, 2.32), AZURE)
        for i in range(14):
            a = tau * i / 14
            stone(x + 5.73 * cos(a), z + 5.73 * sin(a), y - 0.25, (0.58, 0.54, 0.58), "498779")
    for j in (0, 1):
        key = f"Anim_Aethel_Monolith_{j}"
        shop.pivots[key] = (x, y + 3.6, z)
        with batch(key):
            for i in range(j, 6, 2):
                a = tau * i / 6 + 0.14
                monolith(x + cos(a) * 4.09, z + sin(a) * 4.09, y + 2.91 - 0.58 * sin(a),
                         a - pi / 2, 4.87 - 1.17 * sin(a))


def timber_ribs():
    """Carry the lantern room on timber ribs. Leave the spiral clear."""
    x, z = TOWER
    with batch("Tower_Joinery"):
        for i in range(14):
            a = tau * i / 14
            at = frame(x, z, a)
            u, v, _ = at(0, 3.81, HIGH)
            beam((u, v, LOW - 1.04), (u, v, HIGH + 4.28), 0.146, OAK, n=6)
            if i % 2:
                at = frame(x, z, a + pi / 14)
                lancet(*at(0, 3.78, HIGH + 1.27), 0.98, 2.4, a + pi / 14)
            beam(at(-0.74, 3.81, HIGH + 3.47), at(0.76, 3.87, HIGH + 4.23), 0.11, CEDAR, n=5)
        for h in (HIGH - 0.51, HIGH + 1.08, HIGH + 3.91):
            lathe(x, z, [(h - 0.18, 3.86, DARK), (h - 0.11, 4.08, OAK),
                          (h + 0.09, 4.04, CEDAR), (h + 0.15, 3.86, BRASS)], 14, cap=False)
        # Recessed door and hood from the last landing into the lantern room.
        block(x + 3.81, z, HIGH - 0.04, 0.28, 1.94, 2.87, DARK)
        for j in range(5):
            block(x + 3.96, z + (j - 2) * 0.326, HIGH, 0.16, 0.302, 2.58, CEDAR if j % 2 else OAK)
        gem(x + 4.03, z - 0.33, HIGH + 1.21, 0.143, GOLD, METAL)
        for j in range(STEPS):
            h = level(j) - 0.38
            beam(polar(7.84, j, h), polar(7.84, j + 1, h), 0.142, CEDAR, n=5)


def lookout_wall():
    """The stone store beneath the final five steps faces the cove."""
    x, z = TOWER
    with batch("Tower_Joinery"):
        for i in range(3):
            u = x + 3.98 + i * 1.81
            block(u, z + 0.046, LOW - 1.85, 0.29, 0.29, HIGH - LOW + 1.62, CEDAR, bevel=0.034)
            if i < 2:
                lancet(u + 0.92, z + 0.084, HIGH - 3.84, 0.93, 2.68)
                arch(u + 0.92, z + 0.095, HIGH - 1.47, 0.58, 0.28, 0.21, rise=0.78, count=7)
        beam((x + 3.83, z + 0.094, HIGH - 0.17), (x + 7.79, z + 0.094, HIGH - 0.17), 0.158, OAK)
    with batch("Env_FoliageStatic"):
        for j in range(9):
            vine(x + 4.06 + j * 0.46, z + 0.189, HIGH - 0.11, 0.44 + 2.13 * cos(j * 0.82)**4, j, "addb45")


def garlands():
    """Star moss hangs from the drum and the outer guard rail."""
    from .flora import leaf, fruit

    with batch("Env_FoliageStatic"):
        for i in range(17):
            j = (3 + 7 * i) % 32 + 0.47
            lo, h = 2.7 + 1.75 * sin(i * 5), level(int(j)) - 0.13
            a = pi * (0.5 + 1.5 * j / STEPS)
            q = polar(7.77, j, h)
            for k in range(9):
                p = polar(7.94 + 0.19 * cos(k * 0.75), j + 0.13 * sin(k), h - lo * (k + 1) / 9)
                beam(q, p, 0.043, "39643e", n=4)
                leaf(*p, a + (-1)**k * 1.16, 0.59, 0.24, -0.38, "1c764a", "91c936")
                if k % 5 == 0:
                    fruit(*p, 0.138, "ff9952")
                q = p


def spring_garden(shop):
    from .flora import leaf, fruit

    x, z = SPRING
    y = SPRING_RIM
    with batch("Spring_Basin"):
        for i in range(24):
            at = frame(x, z, tau * (i + 0.5) / 24)
            for t, dye in ((5.99, "8d714c"), (6.2, "c4ba7e")):
                face([at(-0.73, t - 0.088, y + 0.011), at(0.73, t - 0.088, y + 0.011),
                      at(0.74, t + 0.108, y + 0.041), at(-0.74, t + 0.108, y + 0.041)], dye)
        for i in range(6):
            a = tau * i / 6 + 0.14
            u, v = x + 4.09 * cos(a), z + 4.09 * sin(a)
            stripe(u, v, y - 0.096, 0.78, 0.851, AZURE, LEY, 20)
            stripe(u, v, y - 0.075, 1.09, 1.14, GOLD, METAL, 20)
    with batch("Env_FoliageStatic"):
        with shop.mark("reeds", "grass"):
            for i in range(29):
                t = tau * i / 29
                u, v = x + 5.79 * cos(t), z + 5.79 * sin(t)
                for j in range(9):
                    a = t + j * 2.4
                    h = 0.69 + 0.34 * sin(i + j * 0.754)
                    leaf(u, v, y - 0.32, a, 0.74, 0.143, h, "135759", "90df76")
                    if j % 4 == 0:
                        fruit(u + 0.73 * cos(a), v + 0.73 * sin(a), y - 0.35 + h, 0.115, "fcacbb")


def landing(shop):
    with batch("Cove_Mooring"):
        for s in SIGNS:
            for x in (8, 12, 16, 19.13):
                y = 4.06 - min(3.96, 0.44 * (x - 8))
                z = -95 + s * 2.61
                with shop.mark("hawsers"):
                    lathe(x, z, [(-3, 0.17, DARK), (y + 0.72, 0.13, CEDAR), (y + 0.86, 0.19, BRASS)], 6)
        for z in (-97.46, -92.54):
            block(18.47, z, 0.059, 0.4, 0.45, 0.37, OAK, bevel=0.038)
            hoop(18.48, z, 0.45, 0.151, 0.031, BRASS, pi / 2, EARTH, 8)


def build(shop):
    tower(shop)
    timber_ribs()
    lookout_wall()
    garlands()
    spring_garden(shop)
    ritual(shop)
    landing(shop)
