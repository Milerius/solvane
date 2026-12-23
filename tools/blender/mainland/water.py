"""Recessed pools, forked falls with ballistic spillways, wet rocks and foam."""

from math import cos, pi, sin, sqrt, tau
from random import Random

from .flora import fruit, sectors
from .kit import (
    BROOK, CASCADE, FOAM, SIGNS, band, batch, face, lathe,
    rim, stone, tone,
)
from .layout import POND, SEA, SPRING, SPRING_WATER, WATER


def ripples(x, z, y, radius, rng, count, color="bcffef"):
    for i in range(count):
        r = (0.32 + 0.68 * (i + rng.uniform(0.15, 0.7)) / count) * radius
        a, span = rng.uniform(0, tau), rng.uniform(0.39, 1.84)
        h = y + 0.013 + 0.0045 * i
        def arc(w):
            return [(x + cos(a + i * span / 5) * (r + w * sin(i * pi / 5)),
                     z + 0.59 * sin(a + i * span / 5) * (r + w * sin(i * pi / 5)), h + 0.005 * sin(i)) for i in range(6)]
        band(arc(0), arc(0.085), color, FOAM, smooth=True, closed=False)


def pool(shop, key, x, z, y, radius):
    rng = Random(774 + shop.region)
    h = y - 0.82
    ring = rim(x, z, y, radius + 0.39, 32)
    shop.pivots[key] = (x, y, z)
    with batch(key):
        with shop.mark("spring" if shop.region else "pond", WATER, BROOK):
            for i, p in enumerate(ring):
                face([(x, z, y), ring[i - 1], p], ["1199a8", "93f6cd", "93f6cd"], BROOK, smooth=True)
        ripples(x, z, y, radius, rng, 12)
        with shop.mark("basin", "bed"):
            face(rim(x, z, h, radius + 0.61, 32), "167678")
        for i in range(12):
            a = tau * i / 12
            k = radius * rng.uniform(0.72, 0.97)
            u, v = x + k * cos(a), z + k * sin(a)
            if shop.region == 0:
                face(rim(u, v, y + 0.033 + 0.006 * i, rng.uniform(0.18, 0.36), 7), "83b944")
                if i % 2:
                    for j in range(5):
                        fruit(u + .091*sin(j*tau/5), v + .091*cos(j*tau/5), y+.17, .114, "ffcebd")
            else:
                stone(u, v, y - 0.51, (0.59, 0.49, 0.65), "237b76")


def spray(x, z, h, k):
    """Broken crests stream away from the impact, with their foot under the pool."""
    skirt, crest, _ = sectors(5)
    row = [(x + k * u * 1.33, z + k * v * 1.42, h - k * 0.37) for u, v, _ in skirt]
    top = (x + 0.42 * k * crest[0][0], z + 0.59 * k, h + k * (0.7 + 0.31 * crest[2][1]))
    for i, p in enumerate(row):
        face([row[i - 1], p, top], ["7ac3bf", "7ac3bf", "eafff8"], FOAM, smooth=True)


def fall(x, z, h, end, width, reach, rng):
    flight = sqrt(2 * (h - end) / 9.81)
    velocity = reach / flight

    def edge(j):
        if j in (0, 11):
            return j / 11 - 0.5
        return (j + 0.29 * sin(3.43 * j + h + x)) / 11 - 0.5

    def track(dx, t, run, offset=0):
        # A continuous curtain within each notch. Adjacent runs have
        # distinct throws but share vertices at the lip of the drop.
        time = t * flight
        y = h - 4.905 * time * time
        phase = 2.4 * run + x + h * 0.54
        spread = 1 - 0.09 * sin(t * pi)
        drift = t * (0.14 * sin(phase) + 0.087 * sin(phase * 1.7 + 4.6 * t))
        out = velocity * (1 + 0.22 * cos(phase) + 0.093 * sin(24 * dx + x) + 0.066 * cos(7 * dx + h))
        # A vein narrows after spilling over the edge and fans back out
        # near impact. The limestone ridges redirect the outer strands.
        center = (-0.36, 0.02, 0.38)[run]
        jet = dx + (center - dx) * (0.264 + 0.19 * cos(phase)) * sin(pi * 0.88 * t)
        return x + jet * width * spread + drift, z + out * time + offset, y + offset * (1 - t)

    for i in range(11):
        u, v = edge(i), edge(i + 1)
        run = int(i >= 3) + int(i >= 8)
        left = [track(u, t / 9, run) for t in range(10)]
        right = [track(v, t / 9, run) for t in range(10)]
        color = tone("65dceb", rng.uniform(0.8, 1.18))
        band(left, right, color, CASCADE, True, False)
        if i % 3 != 1:
            k = rng.uniform(0.011, 0.042)
            a, b = rng.uniform(0, 0.25), rng.uniform(0.66, 1)
            ts = [a + j / 6 * (b - a) for j in range(7)]
            band(
                [track(u + 0.009, t, run, 0.043) for t in ts],
                [track(u + 0.009 + k * sin(pi * j / 6), t, run, 0.044) for j, t in enumerate(ts)],
                ("82cfcb", "c4f1ed", "9bdcd9")[i % 3],
                FOAM,
                True,
                False,
            )
    ripples(x, z + reach, end, width * 0.86, rng, 7)
    for i in range(22):
        k = rng.uniform(0.11, 0.43)
        u = x + rng.uniform(-0.49, 0.49) * width
        v = z + reach + rng.uniform(-0.19, 0.59)
        spray(u, v, end + rng.uniform(-0.02, 0.19), k)


def falls(shop):
    rng = Random(1312)
    shop.pivots["Anim_Waterfall"] = (-45, 4.86, -1)
    with batch("Env_Island"):
        shop.occupy(-45, -5.8, 15, 5.5)
        for i in range(11):
            x = -52.5 + i * 1.5
            top = 13.42 + 0.71 * cos(1.38 * i) + rng.uniform(-0.51, 0.92)
            with shop.mark("headwaters"):
                lathe(x, -6.6 - 0.28 * cos(i), [(5, 1.75, "453f48"), (10.4, 1.47, "786661"),
                                                (top - 0.28, 1.36, "b29176"), (top, 1.24, "768248")],
                      6, 0.13 * i)
        for s in SIGNS:
            x = -45 + 3.2 * s
            with shop.mark("spillway"):
                lathe(x, -4.18, [(6, 2.8, "4c5145"), (11.2, 2.59, "938372"), (11.44, 2.43, "516841")], 8)
            with shop.mark("spillway"):
                lathe(x, -2.1, [(-2.51, 4.3, "215461"), (0.6, 4.08, "4c6356"), (4.9, 3.88, "98765d"),
                                  (5.34, 3.8, "987c64"), (5.59 + 0.043 * s, 3.68, "486744")], 9, 0.087 * s)
    with batch("Anim_Waterfall"):
        for s in SIGNS:
            x = -45 + 3.2 * s
            face([(x - 1.75, -6, 11.57), (x + 1.75, -6, 11.57),
                  (x + 1.75, -1.55, 11.57), (x - 1.75, -1.55, 11.57)], "67dfed", CASCADE)
            fall(x, -1.55, 11.57, 5.74, 3.5, 1.86, rng)
            face([(x - 2.38, -2.4, 5.74), (x + 2.38, -2.4, 5.74),
                  (x + 2.38, 1.64, 5.74), (x - 2.38, 1.64, 5.74)], "84ebe2", CASCADE)
            fall(x, 1.64, 5.74, SEA - 0.021, 4.76, 2.31, rng)
    with batch("Anim_Pond"):
        with shop.mark("river", WATER, BROOK):
            face([(-55, -3, SEA), (-35, -3, SEA), (-35, 29, SEA), (-55, 29, SEA)], "48d7cd", BROOK)
        with shop.mark("riverbed", "bed"):
            face([(-55, -4, -1.72), (-35, -4, -1.72), (-35, 28, -1.72), (-55, 28, -1.72)], "237770")


def build(shop):
    if shop.region == 0:
        pool(shop, "Anim_Pond", *POND, 3.77, 3.3)
        falls(shop)
    elif shop.region == 2:
        pool(shop, "Anim_Aethel_Spring", *SPRING, SPRING_WATER, 5.85)
