"""Wave-worn stone, emergent marsh plants and the two shallow-water gardens."""

from math import cos, hypot, sin, tau
from random import Random

from .flora import fruit, leaf, tussock
from .kit import LEAVES, band, batch, beam, face, rim, stone, tone
from .layout import POND, SEA, SPRING


def ledge(x, z, bed, top, radius, pigment, seed, n=6):
    """Fracture the exposed lip and darken the foot of a tilted shore stack."""
    layers = [(bed, 0.94, "1e4855"), (top - 0.39, 1, tone(pigment,.69)),
              (top - 0.17, 1.06, tone(pigment, 1.08)), (top, 0.73, "687740")]
    last = []
    for j, (h, width, color) in enumerate(layers):
        ring = []
        for i in range(n):
            angle = i * tau / n + seed
            k = radius * width * (1 + 0.133 * sin(i * 5 + seed + j * 0.19))
            slope = 0.135 * radius * cos(angle + seed)
            ring.append((x + k * cos(angle), z + 0.78 * k * sin(angle), h + slope))
        if last:
            band(last, ring, color, smooth=True)
        last = ring
    face(last, tone(color, 1.13), smooth=True)


def spillway_banks(shop):
    """Wet, uneven chutes around both drops. The exposed face holds the fern roots."""
    rng = Random(39104)
    roots = []
    with batch("Env_Island"):
        for centre in (-48.2, -41.8):
            for lip, level, half in [(-1.55, 11.57, 1.75), (1.64, 5.74, 2.38)]:
                for side in (-1, 1):
                    for j in range(4):
                        x = centre + side * (half + rng.uniform(0.14, 0.35))
                        z = lip - 0.29 - j * 0.97
                        y = level + rng.uniform(0.18, 0.58)
                        r = rng.uniform(0.67, 0.92)
                        ledge(x, z, level - 2.37, y, r, "948573", rng.random() * tau, 5)
                        if j == 0:
                            roots.append((x, z + 0.59 * r, y - 0.12))
    with batch(LEAVES[0]):
        for x, z, y in roots:
            for i in range(7):
                angle = 0.62 + 0.32 * i
                leaf(x, z, y, angle, rng.uniform(0.35, 0.76), 0.097, rng.uniform(-0.88, 0.53), "124c41", "85a949")


def whitewater(shop):
    rng = Random(788)
    spillway_banks(shop)
    ledges = []
    with batch("Env_Island"):
        for i, size in enumerate((0.71, 2.56, 1.36, 0.65, 1.44, 2.98, 1.34)):
            x, z = -52.8 + i * 2.52, -7.89 + 0.26 * cos(i)
            with shop.mark("karst"):
                ledge(x, z, 5, 12.41 + size, 1.85, "a08771", i * 4.82, 7)
        for side in (-1, 1):
            for i, h in enumerate((11, 9.7, 7.7, 5.34, 3.47, 1.51, 0.52)):
                x = -45 + side * rng.uniform(5.83, 7.6)
                z = i * 1.48 - 5.31
                with shop.mark("gorge"):
                    ledge(x, z, -2.54, h + 0.57 * side, rng.uniform(1.05, 2.07), "a88f73", i * 0.46)
                if side == 1:
                    ledges.append((x, z, h + 0.32))
            for i in range(13):
                z = rng.uniform(1.97, 13.88)
                x = -45 + side * (6.6 + 1.47 * cos(z * 0.31) + rng.uniform(-0.49, 0.41))
                k = rng.uniform(0.61, 1.22)
                stone(x, z, SEA + 0.17, (k, 0.71 * k, 0.91 * k), "6a7462", 5)
    with batch(LEAVES[0]):
        for j in range(11):
            a = tau * j / 11
            x, z = POND[0] + 3.61 * cos(a), POND[1] + 3.6 * sin(a)
            if j not in (2, 4):
                tussock(rng, x, z, 3.95, 0.6, 0, j % 3 == 0)
            stone(x, z, 3.91, (0.57, 0.36, 0.28), "6e9937", 5)
        # Maidenhair on the damp chalk, rooted just below the top ledge.
        for i in range(11):
            x, z = -52.5 + i * 1.5, -6.6 - 0.28 * cos(i)
            for k in range(8):
                a = k * 2.4 + x
                leaf(x, z, 12.09, a, rng.uniform(0.82, 1.93), 0.25, rng.uniform(1.17, 3.41), "1e623d", "9ab75c")
        for x, z, y in ledges:
            for k in range(9):
                leaf(
                    x, z, y, k * 2.4, rng.uniform(0.46, 1.45), 0.159, rng.uniform(0.73, 1.88), "1e623d", "9ab75c"
                )


def reed(rng, x, z, bottom):
    h = rng.uniform(0.42, 0.82)
    for i in range(8):
        a = i * 2.4 + z
        leaf(x, z, bottom, a, rng.uniform(0.27, 0.67), rng.uniform(0.07, 0.13),
             h - bottom + rng.uniform(-0.27, 0.28), "115447", "b3cd45" if i % 2 else "84cb72")
    leaf(x, z, bottom, z, 0.23, 0.039, h - bottom, "275334", "b3c23c")
    q, v = x + 0.23 * cos(z), z + 0.23 * sin(z)
    leaf(q, v, h - 0.02, z, 0.03, 0.091, 0.37, "942f34", "f7ae4c")


def vine(x, z, y, length, seed, dye):
    """Track a hanging stem from the stonework down to its last berry."""
    at = (x, z, y)
    for i in range(7):
        x += 0.096 * cos(seed + i)
        z += 0.078 * sin(seed + 0.79 * i)
        y -= length / 7
        beam(at, (x, z, y), 0.038 - i * 0.003, "387542", n=4)
        leaf(x, z, y, seed + i * 2.4, 0.63 - 0.037 * i, 0.169, -0.309, "115a46", dye)
        if i in (3, 6):
            fruit(x, z, y, 0.116, "ffa045")
        at = (x, z, y)


def marsh(shop):
    """Salt reeds and ochre outcrops rise from the same shelf as the drowned quoins."""
    rng = Random(6650)
    beds = []
    for (x, z, _), _ in shop.shores:
        if z < -36 or (abs(z - 14) < 6 or abs(z + 23) < 4.5 or abs(z - 44) < 4.2):
            continue
        if rng.random() < 0.048 and all(hypot(x - u, z - v) > 4.2 for u, v in beds):
            beds.append((x, z))
    beds.extend([(88.1, 0.2), (97.6, -8.1), (102, -12.1), (100.3, 5.4), (94, 31.7), (91.2, 26.81)])
    with batch("Reef"):
        for i, (x, z) in enumerate(beds):
            k = rng.uniform(0.74, 1.15)
            with shop.mark("salt_reef"):
                ledge(x, z, -2.71, SEA + 0.26, k, "ce895b", i * 0.63)
    with batch(LEAVES[1]):
        for i in range(12):
            x, z = (65, 6.83) if i < 7 else (107.5, 4.15)
            spacing, y = (3.5, 8.73) if i < 7 else (3.125, 12.21)
            vine(x + (i % 7) * spacing, z + 0.72, y, 0.81 + 2.08 * abs(sin(0.741 * i)), i, "80b84d")
        with shop.mark("reed_beds", "grass"):
            for i, (x, z) in enumerate(beds):
                for j in range(3):
                    a = 2.39 * j + i
                    reed(rng, x + 0.54 * cos(a), z + 0.54 * sin(a), SEA - 0.72)
    with batch("Anim_Solmere_Water"):
        pads = []
        for i in range(70):
            x = rng.uniform(89.8, 102.21)
            z = rng.choice((rng.uniform(24.6, 34.36), rng.uniform(-12.4, -2.76)))
            r = rng.uniform(0.12, 0.49)
            if any(hypot(x - u, z - v) < d + r + 0.13 for u, v, d in pads):
                continue
            if (z > 29 and x > 97.7) or (z < -4.5 and x > 96):
                continue
            pads.append((x, z, r))
            h = SEA + 0.086 + 0.013 * sin(i)
            center = rim(x, z, h, r, 7)
            face(center[1:], rng.choice(("459552", "87aa34", "b2cf68")))
            if i % 3 == 0:
                fruit(x, z, h + 0.11, 0.17, "ffa7b5")


def moss(shop):
    rng = Random(476)
    with batch("Forest_Floor"):
        for i in range(64):
            p, _ = rng.choice(shop.shores)
            x, z, y = p
            if (hypot(x - SPRING[0], z - SPRING[1]) < 8 or abs(z + 95) < 5
                    or (abs(x + 26) < 6 and z > -65) or x > 4):
                continue
            with shop.mark("mossy_stack"):
                k = rng.uniform(0.91, 2.02)
                ledge(x, z, -2.63, max(0.58, y - rng.uniform(0.51, 4.28)), k, "776347", i * 0.55)


def build(shop):
    (whitewater, marsh, moss)[shop.region](shop)
