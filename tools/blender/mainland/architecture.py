"""The same bell-makers left different masonry in each province."""

from math import cos, pi, sin, tau

from .kit import (
    AZURE, BRASS, BRONZE, CLAY, CREAM, DARK, EARTH, GOLD, HONEY, JADE, LEY,
    LIME, METAL, OAK, RUNES, SAND, SEA_BLUE, SIGNS, SUN, band, batch, beam, block,
    face, frame, gem, hoop, lathe, rim, stripe, tone,
)
from .layout import WAYSTONES
from .relief import sample

SLATE = "1c7181"
SHELL = "f0ba7b"


def arch(x, z, y, radius, thick, depth, angle=0, rise=None, count=11, colors=(LIME, CREAM, SAND)):
    """Each voussoir has its own recessed joint, with a deeper centre key."""
    at = frame(x, z, angle)
    height = radius if rise is None else rise
    for i in range(count):
        middle = i == count // 2
        w = thick * (1.32 if middle else 1)
        d = depth * (0.59 if middle else 0.5)
        a, b = (i + 0.01) * pi / count, (i + 0.99) * pi / count
        def slab(offset):
            return [at((radius + t) * cos(arc), offset, y + (height + t) * sin(arc))
                    for arc, t in ((a, 0), (a, w), (b, w), (b, 0))]
        front, back = slab(d), slab(-d)
        color = colors[2] if middle else colors[i % 2]
        face(front[::-1], color)
        face(back, color)
        band(front, back, tone(color, 0.82))


def pier(shop, x, z, base, top, r, color=LIME, label="arcade"):
    with shop.mark(label):
        lathe(x, z, [(base - 0.54, 1.24 * r, SAND), (base + 0.22, 1.25 * r, SAND),
                     (base + 0.46, 1.04 * r, CREAM), (base + 0.59, 0.93 * r, BRONZE),
                     (top - 0.56, 0.75 * r, color), (top - 0.38, 0.91 * r, SAND),
                     (top - 0.21, 0.94 * r, JADE), (top + 0.074, 1.22 * r, CREAM)], 8, pi / 8)


def rose(x, z, h, r, angle, mat=METAL, inset=HONEY):
    """Eight pointed sun with a wire rim, centre jewel and short alternating rays."""
    at = frame(x, z, angle)
    hoop(x, z, h, r, 0.063 * r, GOLD, angle, mat, 16)
    for i in range(8):
        a = i * pi / 4
        def p(offset, k):
            return at(r * k * cos(a + offset), 0.02, h + r * k * sin(a + offset))
        face([p(0, 0.26), p(0.30, 0.47), p(0, (0.78, 1.15)[i % 2]), p(-0.3, 0.47)],
             GOLD if i % 2 else BRASS, mat)
    gem(x, z, h, (r * 0.29, r * 0.29, r * 0.34), SUN if inset == HONEY else AZURE, inset, 6)


def flag(shop, at, side, height, size, dye):
    """Split pennant in three windswept folds with woven golden edges."""
    prev = None
    with shop.mark("flag", "cloth"):
        for i, (k, drift) in enumerate(((0, 0), (0.39, 0.18), (0.76, -0.07), (1, 0.09))):
            row = []
            for t in (0, 0.07, 0.5, 0.93, 1):
                cut = 0.18 * (1 - abs(2 * t - 1)) if i == 3 else 0
                offset = 0.105 * k - 0.54 * t - 0.08 * sin(k * pi)
                row.append(at(side * size * (k - cut), drift * size, height + offset * size))
            if prev:
                for j, color in enumerate((GOLD, tone(dye, 1.17), dye, GOLD)):
                    face([prev[j], row[j], row[j + 1], prev[j + 1]], color)
            prev = row


def banner(shop, at, h, length, dye, w=0.68):
    beam(at(-w, 0, h), at(w, 0, h), 0.061, GOLD, METAL)
    with shop.mark("banner", "cloth"):
        for s in SIGNS:
            face([at(0, 0.03, h), at(s * w * 0.86, 0, h), at(s * w * 0.86, 0.11, h - 0.89 * length),
                  at(0, 0.21, h - length)], tone(dye, 1 + 0.11 * s))
            for t in (0.53, 0.65):
                face([at(0, 0.18, h - length * (t + 0.12)), at(s * w * 0.86, 0.12, h - length * t),
                      at(s * w * 0.86, 0.12, h - length * (t + 0.042)),
                      at(0, 0.18, h - length * (t + 0.16))], GOLD, METAL)
    gem(*at(0, 0.12, h - length * 0.34), (w * 0.33, 0.063, w * 0.38), GOLD, METAL, 4)


def medallion(x, z, y, radius, accent=JADE):
    """A flush brass compass, with separate insets for the four cardinal points."""
    for k, w, c in ((1, 0.037, BRASS), (0.93, 0.084, accent), (0.8, 0.022, GOLD), (0.27, 0.043, BRASS)):
        stripe(x, z, y + 0.027, radius * (k - w), radius * k, c, METAL, 48)
    for i in range(16):
        a = tau * i / 16
        def ray(b, scale):
            return (x + cos(a + b) * radius * scale, z + sin(a + b) * radius * scale, y + 0.03)
        face([ray(0, 0.28), ray(-0.131, 0.36), ray(0, (0.768, 0.48, 0.63, 0.48)[i % 4]),
              ray(0.131, 0.36)], GOLD if i % 2 == 0 else BRONZE, METAL)
    face(rim(x, z, y + 0.031, radius * 0.148, 8), AZURE, LEY)


def gate(shop, x, z, y, width, angle=0, painted=True):
    at = frame(x, z, angle)
    arch(x, z, y + 3.86, width - 0.46, 0.95, 1.2, angle, 2.48, 13)
    for s in SIGNS:
        a, b, _ = at(width * s, 0, y)
        pier(shop, a, b, y, y + 3.87, 0.75, label="gate")
        lathe(a, b, [(y + 3.73, 0.73, LIME), (y + 5.69, 0.55, CREAM),
                     (y + 5.82, 0.76, CLAY), (y + 6.03, 0.63, BRASS),
                     (y + 6.85, 0.13, JADE)], 8)
        gem(a, b, y + 6.98, 0.24, GOLD, METAL)
        if painted:
            p, q, _ = at(width * s, 0.78, y)
            banner(shop, frame(p, q, angle), y + 5.59, 2.75, "b03c32" if s < 0 else JADE)
    rose(*at(0, 0.81, y + 6.55), 0.77, angle, inset=LEY)


def rune_arch(at, y):
    """Thirteen stones share recessed seams. Only the two feet need end caps."""
    def section(k, inner, outer, depth):
        a = k * pi / 13
        return [at((2.43 + t) * cos(a), side, y + (2.23 + t) * sin(a))
                for t, side in ((outer, depth), (inner, depth), (inner, -depth), (outer, -depth))]

    start = section(0, 0.045, 0.925, 0.67)
    face(start[::-1], SAND)
    for i in range(13):
        color = SAND if i == 6 else (LIME, CREAM)[i % 2]
        width, depth = (1.28, 0.844) if i == 6 else (0.97, 0.715)
        first = section(i + 0.057, 0, width, depth)
        last = section(i + 0.943, 0, width, depth)
        end = section(i + 1, 0.045, 0.925, 0.67)
        band(start, first, tone(color, 0.81))
        band(first, last, color)
        band(last, end, tone(color, 0.74))
        start = end
    face(start, SAND)


def waystone(shop):
    r = shop.region
    x, z = WAYSTONES[r]
    y = sample(r, x, z)
    key = ("Env_Archway", "Solmere_Waystone_Arch", "Aethelwood_Waystone_Arch")[r]
    angle = pi / 2 if r == 1 else 0
    at = frame(x, z, angle)
    with batch(key):
        for s in SIGNS:
            a, b, _ = at(2.94 * s, 0, y)
            base = sample(r, a, b)
            pier(shop, a, b, base, y + 3.85, 0.69, label="waystone")
            gem(*at(2.94 * s, 0.5, y + 2.29), (0.22, 0.22, 0.61), AZURE)
        rune_arch(at, y + 3.8)
        gem(x, z, y + 7.72, (0.33, 0.33, 0.86), GOLD, METAL)
    with batch(RUNES[r]):
        rose(*at(0, 0.87, y + 5.76), 1.16, angle, inset=LEY)
        for i in range(13):
            a = (i + 0.5) * pi / 13
            p = at(2.86 * cos(a), 0.792, y + 3.8 + 2.58 * sin(a))
            gem(*p, 0.154, AZURE if i % 2 else SUN, LEY if i % 2 else HONEY, 4)


def roof(x, z, y, w, d, rise, color, angle=0, courses=5):
    """Overhung gable, with tile lips and a copper ridge."""
    at = frame(x, z, angle)
    for s in SIGNS:
        face([at(s * w * 0.46, -d * 0.46, y - 0.28), at(s * w * 0.46, 0, y + rise - 0.19),
              at(s * w * 0.46, d * 0.46, y - 0.28)], SHELL)
        for i in range(courses):
            u, v = i / courses, (i + 1) / courses
            a, b = s * d * (0.5 - u * 0.5), s * d * (0.5 - v * 0.5)
            h, k = y + u * rise, y + v * rise
            row = [at(-w / 2, a, h), at(w / 2, a, h), at(w / 2, b, k - 0.053), at(-w / 2, b, k - 0.053)]
            face(row if s < 0 else row[::-1], tone(color, 0.94 + 0.075 * ((3 * i) % 4)))
            face([row[0], row[1], at(w / 2, a, h - 0.064), at(-w / 2, a, h - 0.064)], tone(color, 0.68))
        beam(at(-w / 2, s * d / 2, y - 0.07), at(w / 2, s * d / 2, y - 0.07), 0.111, OAK)
        for t in SIGNS:
            beam(at(t * w / 2, s * d / 2, y - 0.061), at(t * w / 2, 0, y + rise), 0.094, BRASS)
    beam(at(-w * 0.51, 0, y), at(w * 0.51, 0, y), 0.039, OAK)
    beam(at(-w * 0.521, 0, y + rise), at(w * 0.521, 0, y + rise), 0.165, BRASS, METAL, 8, caps=True)


def spire(x, z, y, radius, rise, color, n):
    lathe(x, z, [(y - 0.25, radius * 0.94, DARK), (y, radius, BRASS, METAL),
                 (y + rise * 0.27, radius * 0.61, color), (y + rise * 0.283, radius * 0.65, BRASS),
                 (y + rise * 0.53, radius * 0.34, tone(color, 1.18)), (y + rise * 0.56, radius * 0.39, GOLD),
                 (y + rise, radius * 0.047, color)], n, pi / n, bottom=True)
    beam((x, z, y + rise - 0.21), (x, z, y + rise + 0.84), 0.056, GOLD, METAL, 6)
    gem(x, z, y + rise + 0.23, 0.187, GOLD, METAL)


def lancet(x, z, y, w, h, angle=0, glow=HONEY):
    at = frame(x, z, angle)
    for v, width, low, top, dye, mat in [(0, 0.5, 0, 1, DARK, EARTH), (0.035, 0.36, 0.09, 0.91,
                                            SUN if glow == HONEY else SEA_BLUE, glow)]:
        face([at(-w * width, v, y + low * h), at(-w * width, v, y + 0.71 * h),
              at(0, v, y + top * h), at(w * width, v, y + 0.71 * h),
              at(w * width, v, y + low * h)], dye, mat)
    block(x, z, y - 0.08, w * 1.24, 0.34, 0.16, LIME, angle=angle)
    beam(at(0, 0.049, y), at(0, 0.049, y + 0.92 * h), 0.042, OAK, n=4)
    beam(at(-w * 0.46, 0.055, y + 0.66 * h), at(w * 0.46, 0.055, y + 0.66 * h), 0.04, OAK, n=4)


def awning(shop, x, z, y, w, d, color, angle=0, count=7):
    at = frame(x, z, angle)
    with shop.mark("awning", "cloth"):
        for i in range(count):
            a, b = (i / count - 0.5) * w, ((i + 1) / count - 0.5) * w
            dye = CREAM if i % 2 else color
            face([at(a, 0, y + 0.75), at(b, 0, y + 0.75), at(b, d, y), at(a, d, y)], dye)
            face([at(a, d, y), at(b, d, y), at(b, d, y - 0.26), at((a + b) / 2, d, y - 0.44),
                  at(a, d, y - 0.26)], tone(dye, 0.82))
    for s in SIGNS:
        beam(at(w * s * 0.478, d * 0.95, y - 0.03), at(w * s * 0.478, 0, y - 1.1), 0.058, OAK)


def shopfront(shop, x, z, w, d, height, color, angle=0):
    y = sample(shop.region, x, z)
    at = frame(x, z, angle)
    # A stone cellar sits well below the highest sloping corner.
    with shop.mark("townhouse"):
        block(x, z, y - 2, w, d, 2.92, LIME, bevel=0.09, angle=angle)
    shop.occupy(x, z, *([d, w] if abs(sin(angle)) > 0.5 else [w, d]))
    top = y + height
    block(x, z, y + 0.78, w - 0.12, d - 0.12, height - 0.47, SHELL, angle=angle)
    block(x, z, y + 3.12, w + 0.21, d + 0.21, 0.24, OAK, angle=angle)
    for s in SIGNS:
        for t in SIGNS:
            a, b, _ = at(s * (0.5 * w - 0.08), t * (0.5 * d - 0.08), y)
            block(a, b, y + 0.67, 0.26, 0.26, height - 0.26, CREAM, angle=angle)
        for i in (-1, 0, 1):
            lancet(*at(i * w * 0.29, s * (d / 2 - 0.027), y + 3.68), 0.99, height - 3.87,
                   angle if s > 0 else angle + pi)
        lancet(*at(s * (w / 2 - 0.027), 0, y + 3.52), 1.11, 1.82, angle - s * pi / 2)
    block(*at(0, d / 2, y - 0.09), 1.55, 0.27, 2.87, OAK, angle=angle)
    for s in SIGNS:
        lancet(*at(s * w * 0.31, d / 2 - 0.026, y + 0.99), 1.19, 1.57, angle, EARTH)
    awning(shop, *at(0, d / 2 - 0.09, y + 2.59), w - 0.69, 1.46, color, angle)
    roof(x, z, top, w + 1.02, d + 1.02, 0.44 * d, CLAY, angle)
    block(*at(w * 0.26, -0.23 * d, top), 0.75, 0.71, d * 0.46, SAND, angle=angle)
