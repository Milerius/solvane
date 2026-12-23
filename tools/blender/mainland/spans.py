"""Ribbed masonry spans, rope-lashed decks, coral causeway and harbour stairs."""

from dataclasses import dataclass
from itertools import pairwise
from math import cos, pi, sin
from random import Random

from .kit import (AZURE, BRASS, CEDAR, CREAM, DARK, EARTH, GOLD, JADE, LEY, LIME, METAL,
                  OAK, SAND, SIGNS, band, batch, beam, block, face, frame, gem, lathe, tone)
from .lanterns import globe
from .layout import BRIDGE, STONE, WOOD
from .relief import smooth


@dataclass(frozen=True)
class Span:
    key: str
    x: float
    z: float
    angle: float
    length: int
    width: float
    start: float
    end: float
    rise: float
    arches: int
    paving: str
    wall: str

    def level(self, u):
        t = u / self.length
        return self.start + 0.065 + (self.end - self.start) * smooth(t) + self.rise * sin(t * pi) ** 2

    def toe(self, u):
        # Flattened elliptical soffits meet battered piers.
        t = u * self.arches / self.length
        q = min(1, max(0, ((t - int(t)) - 0.075) / 0.85))
        f = (4 * q * (1 - q)) ** 0.54
        return 0.08 + (self.level(u) - 1.06) * f


KIP = Span("river", -58, 18, 0, 26, 6.7, 4, 4, 1.23, 3, "Env_Island", "Env_Archway")
CAUSEWAY = Span("causeway", 26, 14, 0, 30, 6.8, 4, 2, 1.09, 5,
                "Bridge_Valdoria_Solmere", "Stone_Parapets")
SEA_ARCH = Span("sea_arch", 85, 14, 0, 22, 6.1, 2, 6, 1.12, 3, "Sea_Arch_Bridge", "Stone_Parapets")
ROOTS = Span("living_root", -26, -54, pi / 2, 22, 6.7, 6, 8, 0.79, 3,
             "Watchtower_Terrace", "Root_Arch")


def strip(at, a, b, width, heights, dye):
    y, h = heights
    face([at(a, -width, y), at(b, -width, h), at(b, width, h), at(a, width, y)], dye)


def deck_courses(span):
    """Centre the level treads on the surveyed probes of the original bays."""
    for i in range(span.length):
        y, h = span.level(i), span.level(i + 1)
        for a, b in ((0, 0.5), (0.5, 1)):
            t = (a + b) * 0.5
            level = span.level(i + t) if span == SEA_ARCH else y + (h - y) * t
            yield i + a, i + b, level


def inlay(shop, span, at, k, runs):
    # The long strip is now interrupted by risers. Keep the full batter of
    # each metre of the original border clear of the playable bridge lane.
    for i in range(span.length):
        a = at(i, k, span.level(i) + 0.016)
        b = at(i + 1, k + 0.13, span.level(i + 1) + 0.016)
        shop.setbacks["rail"].append((a, b, at(i, k + 0.13, a[2])))
    for i, (a, b, level) in enumerate(runs):
        if i % 3:
            continue
        h = level + 0.014
        face(
            [at(a, k, h), at(b, k, h), at(b, k + 0.13, h), at(a, k + 0.13, h)],
            BRASS if i % 4 else JADE,
            METAL if shop.region == 0 else EARTH,
        )
        if i % 12 == 0 and shop.region == 0:
            gem(*at((a + b) / 2, k + 0.065, h + 0.01), (0.069, 0.118, 0.026), AZURE, LEY, 4)


def bridge_floor(shop, span, at):
    width = span.width / 2
    runs = list(deck_courses(span))
    with batch(span.paving):
        with shop.mark(span.key, BRIDGE):
            for i, (a, b, y) in enumerate(runs):
                dye = tone("e2c6a1", 0.97 + 0.052 * cos(i * 2.7))
                strip(at, a, b, width, (y, y), [tone(dye, 0.84), dye, dye, tone(dye, 0.84)])
        with shop.mark("stair", "riser"):
            for (_, u, a), (_, _, b) in pairwise(runs):
                face(
                    [at(u, -width, a), at(u, -width, b), at(u, width, b), at(u, width, a)],
                    ["715743", "b29a7a", "b29a7a", "715743"],
                )
        if span != SEA_ARCH:
            for s in SIGNS:
                inlay(shop, span, at, s * (width - 0.74), runs)


def rib(span, at, i, a, b, wet):
    width = span.width / 2
    ya, yb = span.toe(a), span.toe(b)
    # Continuous arch undercroft. Heel blocks extend beyond its faces.
    face([at(a, width, ya), at(b, width, yb), at(b, -width, yb), at(a, -width, ya)], "825c54")
    for s in SIGNS:
        k = s * width
        panel = [at(a, k, ya), at(b, k, yb), at(b, k, span.level(b)), at(a, k, span.level(a))]
        face(panel if s == 1 else panel[::-1], "b4946d" if wet else "d09c70")
        # Individual projecting voussoirs follow the arch rather than its deck.
        d = s * (width + (0.24 if i == 6 else 0.135))
        top = 0.71 if i == 6 else 0.48
        low = [at(a, k - 0.03 * s, ya - 0.05), at(b, k - 0.03 * s, yb - 0.05),
               at(b, d, yb - 0.05), at(a, d, ya - 0.05)]
        high = [(x, z, h + top) for x, z, h in low]
        face(high, CREAM)
        face(low[::-1], SAND)
        face([low[3], low[2], high[2], high[3]], (LIME, CREAM, "d9bc97")[i % 3])
        if i == 6:
            gem(*at((a + b) / 2, d + 0.04 * s, (ya + yb) / 2 + 0.31),
                (0.21, 0.22, 0.34), GOLD, METAL, 4)


def parapet(shop, span, at, u, s):
    v = s * (span.width / 2 - 0.22)
    y = span.level(u)
    x, z, _ = at(u, v, y)
    block(x, z, y - 0.148, 0.7, 0.69, 1.22, "98836a", bevel=0.079, angle=span.angle)
    block(x, z, y + 0.945, 0.86, 0.82, 0.29, "baa58a", bevel=0.073, angle=span.angle, bottom=True)
    globe(shop, x, z, y + 1.562, 1.08)


def bridge(shop, span):
    at = frame(span.x, span.z, span.angle)
    bridge_floor(shop, span, at)
    step = span.length / span.arches
    with batch(span.wall):
        for i in range(span.arches + 1):
            with shop.mark(span.key):
                u = i * step
                x, z, _ = at(u, 0, 0)
                block(x, z, -2.66, 1.48, span.width + 0.49, 3.34, "947260", bevel=0.14,
                      angle=span.angle)
                for s in SIGNS:
                    x, z, _ = at(u, s * span.width / 2, 0)
                    lathe(x, z, [(-2.78, 1.18, "485656"), (0.26, 1, "78635b"), (0.62, 0.87, SAND),
                                 (span.level(u) - 0.212, 0.58, LIME)], 7, span.angle)
                    parapet(shop, span, at, u, s)
        for j in range(span.arches):
            for i in range(13):
                rib(span, at, i, step * (j + i / 13), step * (j + (i + 1) / 13), shop.region == 1)
        for s in SIGNS:
            k = s * (span.width / 2 - 0.21)
            for i in range(span.length):
                a, b = span.level(i), span.level(i + 1)
                color = "97a27c" if span == ROOTS else LIME
                face([at(i, k - 0.17, a + 0.7), at(i + 1, k - 0.17, b + 0.7),
                      at(i + 1, k + 0.17, b + 0.7), at(i, k + 0.17, a + 0.7)], CREAM)
                for d in (-0.17, 0.17):
                    v = k + d
                    face([at(i, v, a - 0.18), at(i + 1, v, b - 0.18), at(i + 1, v, b + 0.7),
                          at(i, v, a + 0.7)], tone(color, 0.84 + 0.07 * (i % 3)))
                beam(at(i, k, a + 0.728), at(i + 1, k, b + 0.728), 0.095, BRASS, METAL)


def braid():
    at = frame(ROOTS.x, ROOTS.z, ROOTS.angle)
    with batch("Suspension_Roots"):
        for s in SIGNS:
            for j in range(3):
                prev = None
                for i in range(41):
                    u = (i - 1) * 0.58
                    a = u * 1.32 + j * 2.094
                    y = ROOTS.level(u) + 1.02 + 0.29 * sin(a)
                    y += 0.76 * sin(u * 0.3) - max(0, abs(u - 11) - 9) ** 2 * 0.32
                    p = at(u, s * (3.37 + 0.29 * cos(a)), y)
                    if prev:
                        beam(prev, p, (0.26, 0.183, 0.15)[j], ("744027", "945634", "b77841")[j], n=6)
                    prev = p
    with batch("Bridge_Valdoria_Aethelwood"):
        for s in SIGNS:
            for i in range(1, 22, 2):
                block(*at(i, s * 3, ROOTS.level(i) - 0.12), 0.41, 0.33, 1.51, OAK, bevel=0.05)


def green_vault(shop):
    """Two stems meet above the road, twining further in as they gain height."""
    from .flora import limb, spray
    from .shore import vine

    at = frame(ROOTS.x, ROOTS.z, ROOTS.angle)
    rng = Random(310)
    for portal, rise in ((4.7, 7.72), (16.3, 7.14)):
        for strand in SIGNS:
            path, thickness, color = [], [], []
            for i in range(25):
                a = pi * i / 24
                offset = strand * (0.27 + 0.042 * sin(a * 2))
                u = portal + offset * cos(a * 8) + 1.21 * sin(a)
                v = (3.17 + offset * sin(a * 8)) * cos(a) * (1 + 0.26 * sin(a)**2)
                h = ROOTS.level(u) - 0.42 + rise * sin(a)**0.78 + offset * sin(8 * a) * sin(a)
                path.append(at(u, v, h))
                thickness.append(0.39 - 0.17 * sin(a))
                color.append("72411d" if strand < 0 else "a36432")
            with batch("Suspension_Roots"):
                with shop.mark("root_bough"):
                    limb(path, thickness, color, 7)
            with batch("Env_FoliageStatic"):
                for j in (6, 9, 12, 15, 18):
                    dye = "blossom" if (j + strand) % 4 == 0 else "elder"
                    spray(rng, path[j], rng.uniform(0.73, 1.29), dye, 0.66, 6)
                    if j % 2:
                        vine(*path[j], 1.24, j + strand, "c1e84c")


def timber(shop, key, at, width, levels, angle):
    """Half-metre planks share their walk edges, with no internal end caps."""
    w = width / 2
    with shop.mark(key, WOOD):
        for i, (a, b) in enumerate(zip(levels, levels[1:])):
            strip(at, i / 2, (i + 1) / 2, w, (a, b), tone(CEDAR, 0.83 + 0.07 * (i % 4)))
    for s in SIGNS:
        for i in range(1, len(levels), 5):
            with shop.mark(key):
                x, z, h = at(i / 2, s * (w - 0.12), levels[i])
                lathe(x, z, [(-3.1, 0.19, DARK), (h + 0.23, 0.146, OAK), (h + 0.36, 0.17, BRASS)], 7)
        for i, (a, b) in enumerate(zip(levels, levels[1:])):
            v = s * (w - 0.15)
            p, q = i / 2, (i + 1) / 2
            face([at(p, s * w, a - 0.22), at(q, s * w, b - 0.22), at(q, s * w, b), at(p, s * w, a)], OAK)
            if 2 < i < len(levels) - 4:
                beam(at(p, v, a + 0.28), at(q, v, b + 0.28), 0.05, SAND)
    for i in (0, len(levels) - 1):
        block(*at(i / 2, 0, levels[i] - 0.31), 0.19, width - 0.03, 0.28, OAK, angle=angle)


def coral(shop):
    with batch("Abbey_Terrace"):
        for j in range(8):
            x = 95 + j * 1.75
            h = 1.042 + j * 0.207
            w = 5 + (j % 3) * 0.28
            with shop.mark("coral", STONE):
                face([(x, 44 - w / 2, h), (x + 1.75, 44 - w / 2, h),
                      (x + 1.75, 44 + w / 2, h), (x, 44 + w / 2, h)], "f4b998")
            with shop.mark("coral"):
                bottom = [(x + 0.012, 44 - w / 2, -2.72), (x + 1.738, 44 - w / 2, -2.72),
                          (x + 1.738, 44 + w / 2, -2.72), (x + 0.012, 44 + w / 2, -2.72)]
                band(bottom, [(u, v, h) for u, v, _ in bottom], "b87360")


def walkways(shop):
    if shop.region == 0:
        bridge(shop, KIP)
        with batch("Env_Island"):
            with shop.mark("quay", STONE):
                strip(frame(-74, 49, pi / 2), 0, 18, 5, (3.072, 3.072), LIME)
            with shop.mark("quay"):
                block(-74, 58, -2.45, 9.91, 17.91, 5.506, SAND, bevel=0.18)
    elif shop.region == 1:
        bridge(shop, CAUSEWAY)
        bridge(shop, SEA_ARCH)
        coral(shop)
        with batch("Ferry_Quay"):
            levels = [-0.1 + 1.16 * smooth((i - 8) / 16) for i in range(31)]
            timber(shop, "ferry", frame(88, -50, pi / 2), 5.6, levels, pi / 2)
            levels = [1.052 + smooth(i / 28) for i in range(29)]
            timber(shop, "reed_walk", frame(94, -23, 0), 5.2, levels, 0)
    else:
        bridge(shop, ROOTS)
        braid()
        green_vault(shop)
        with batch("Eastern_Cove_Timber_Pier"):
            levels = [4.06 - 3.96 * min(1, i / 18) for i in range(24)]
            timber(shop, "cove", frame(8, -95, 0), 5.5, levels, 0)
