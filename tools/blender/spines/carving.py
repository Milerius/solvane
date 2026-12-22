"""Original stone, bronze and timber profiles. Local coordinates in millimetres."""

from math import cos, sin, tau, pi, hypot
from random import Random

from guild_hall.mesh import (
    ZERO,
    band,
    beam,
    box,
    face,
    local,
    medallion,
    plaque,
    star,
)
from .layout import SIGNS

IRON, BRONZE, GILT, BRIGHT = "22273b", "9b562e", "dc923c", "ffdc88"
MOSS = ("46664a", "62814d", "739749", "96aa4e")
WOOD, REDWOOD = "4c2832", "854036"


def tint(hexcode, k):
    return "".join(f"{min(255, round(v * k)):02x}" for v in bytes.fromhex(hexcode))


def jewel(p, w, d, h, color):
    """Polished cabochons and flame tips. Six shared corners."""
    with local(p):
        ring = [(w, 0, 0), (0, d, 0), (-w, 0, 0), (0, -d, 0)]
        for i in range(4):
            for side in SIGNS:
                v = [ring[i - 1], ring[i], (0, 0, side * h)]
                face(v, color, (0, 0, side), v)


def turn(p, profile, col, n=8, phase=0.5, caps=True):
    """Turned spindles with shared radial normals and hard profile breaks."""
    with local(p):
        ring = [(cos(tau * (i + phase) / n), sin(tau * (i + phase) / n)) for i in range(n)]
        rows = [[(x * r, z * r, y) for x, z in ring] for y, r in profile]
        colors = col if isinstance(col, (list, tuple)) else [col] * (len(rows) - 1)
        if caps:
            face(rows[0][::-1], colors[0])
            face(rows[-1], colors[-1])
        for (lo, hi), a, b, color in zip(zip(profile, profile[1:]), rows, rows[1:], colors):
            dy, dr = hi[0] - lo[0], hi[1] - lo[1]
            d = hypot(dy, dr)
            normals = [(x * dy / d, z * dy / d, -dr / d) for x, z in ring]
            for i in range(n):
                pair = [normals[i - 1], normals[i]]
                face([a[i - 1], a[i], b[i], b[i - 1]], color, normals=pair + pair[::-1])


def pier(theme, x, z, y, h, r=420, crown=True):
    a, b, c, d = theme.stone
    if theme.bell:
        turn(
            (x, z, y),
            [
                (-95, r),
                (230, r),
                (355, r * 0.73),
                (h - 410, r * 0.6),
                (h - 335, r * 0.67),
                (h - 162, r),
                (h, r),
            ],
            [a, c, b, BRONZE, c, d],
            6,
        )
    else:
        turn(
            (x, z, y),
            [
                (-124, r * 1.17),
                (160, r * 1.17),
                (246, r * 0.96),
                (h - 360, r * 0.79),
                (h - 128, r * 1.19),
                (h, r * 1.19),
            ],
            [b, d, b, a, c],
            4,
        )
        jewel((x, z + r * 0.626, y + h * 0.64), r * 0.35, 83, h * 0.183, theme.enamel)
    if crown:
        turn(
            (x, z, y + h),
            [(-40, r * 0.71), (92, r * 0.66), (267, r * 0.38), (509, 18)],
            [theme.trim, theme.dark, theme.enamel],
            6,
        )


def arch(theme, origin, r, w, depth, count=11, height=1, broken=False):
    """Segmental vaults in the Belfry, steep lancets in the Crypt."""
    with local(origin):
        for i in range(count):
            if broken and i in (3, 4, 5):
                continue
            key = i == count // 2
            start, end = pi * (i + 0.024) / count, pi * (i + 0.976) / count
            inset = 1.15 if key else 1 + 0.035 * sin(i * 31.7)

            def corner(rad, a, side):
                lift = 1 if theme.bell else 1.16 + 0.2 * max(0, 1 - abs(cos(a)) * 2)
                return (rad * cos(a), depth * side * inset * 0.5, height * lift * rad * sin(a))

            u = r - (w * 0.17 if key else 0)
            outline = [(u, start), (r + w * inset, start), (r + w * inset, end), (u, end)]
            front, back = [[corner(v, a, s) for v, a in outline] for s in (1, -1)]
            col = theme.trim if key else theme.stone[1 if i % 4 == 0 else 2 + (i % 3 == 0)]
            face(front[::-1], col)
            face(back, col)
            # Shared interior joints are buried in the adjacent voussoir.
            for k in (0, 2, *([1] if i == 0 or key else []), *([3] if i == count - 1 or key else [])):
                face([back[k - 1], front[k - 1], front[k], back[k]], theme.stone[1 if k != 2 else 2])


def bell(theme, p, size):
    with local(p, scale=size):
        if theme.bell:
            turn(
                ZERO,
                [(-396, 513), (-322, 501), (-225, 399), (225, 297), (325, 173), (351, 74)],
                [BRIGHT, BRONZE, GILT, BRONZE, theme.trim],
                10,
            )
            turn((0, 0, -436), [(-91, 56), (0, 115), (100, 50)], IRON, 6)
            turn(ZERO, [(12, 360), (84, 346)], theme.enamel, 10, caps=False)
        else:
            turn(
                ZERO,
                [(-438, 246), (-250, 417), (141, 325), (379, 106), (404, 69)],
                [theme.trim, theme.dark, theme.enamel, BRIGHT],
                6,
            )
            jewel((0, 345, -54), 136, 88, 244, "95fbdc")


def seal(theme, p, r):
    with local(p):
        medallion(ZERO, r, IRON, 12)
        band((0, 10, 0), r * 0.92, r * 0.12, theme.trim, 12, (0, 1, 0))
        star((0, 20, 0), r * 0.68, 6 if theme.bell else 4, (GILT, BRIGHT), inner=0.48)
        jewel((0, 48, 0), r * 0.22, 43, r * 0.32, theme.enamel)


def flag(theme, p, length, width, yaw=0):
    """Folded pennants, with a split tail and a six-point compass or a salt eye."""
    with local(p, yaw):
        beam((-width * 0.64, 0, 43), (width * 0.64, 0, 43), 72, 81, theme.trim)
        pts = [(-0.5, -1), (-0.5, 0), (0.5, 0), (0.5, -1), (0, -0.77)]
        for a, b in zip(pts, pts[1:] + pts[:1]):
            face(
                [(x * width, -95 * x * x, y * length) for x, y in (a, b, (0, -0.44))],
                theme.banner,
                (0, 1, 0),
            )
        for s in SIGNS:
            plaque(
                s * width * 0.416,
                2,
                0,
                [(-18, 0), (18, 0), (18, -0.91 * length), (-18, -0.91 * length)],
                theme.trim,
            )
        star((0, 17, -length * 0.4), width * 0.315, 6 if theme.bell else 4, (BRIGHT, GILT))


def gate_leaf(theme, solid=False):
    """A left-hand leaf, instanced with a half-turn for its opposite pivot."""
    height = 3540 if solid else 2450
    count = 7 if solid else 6
    step = 1470 / count
    for i in range(count):
        x = (i + 0.5) * step
        h = height - (1 - x / 1500) ** 2 * (780 if solid else 325)
        if solid:
            box((x, 0, h / 2 + 17), (step - 13, 126, h), WOOD if i % 2 else REDWOOD)
        else:
            box((x, 0, h / 2 - 36), (69, 78, h), IRON)
            jewel((x, 0, h), 85, 60, 113, theme.trim)
    for y in (225, height - 668):
        box((750, 0, y), (1469, 201, 140), BRONZE if theme.bell else theme.enamel)
        box((750, 0, y + 26), (1460, 220, 22), theme.trim)
    box((55, 0, height * 0.409), (139, 165, height * 0.82), IRON)
    if not solid:
        box((747, 0, 435), (1460, 97, 257), REDWOOD if theme.bell else theme.dark)
    for s in SIGNS:
        with local((1234, s * 112, height * 0.48), 90 * (1 - s)):
            seal(theme, ZERO, 211 if solid else 146)


def double_door(theme, origin, scale=1):
    with local(origin, scale=scale):
        for s in SIGNS:
            with local((s * 1500, 0, 0), 90 * (s + 1)):
                gate_leaf(theme, True)


def wick(theme, p, fire, scale=1):
    """A cup, ribbed cradle and split flame, origin at the luminous core."""
    with local(p, scale=scale):
        turn(
            ZERO,
            [
                (-1640, 337),
                (-1270, 294),
                (-1129, 184),
                (-501, 156),
                (-350, 387),
                (-289, 422),
                (-215, 403),
            ],
            [theme.stone[0], theme.trim, theme.dark, BRONZE, GILT, IRON],
            6,
        )
        for i in range(3):
            a = tau * i / 3
            jewel((358 * cos(a), 358 * sin(a), -173), 78, 78, 234, theme.trim)
        with local(part=fire):
            turn(
                ZERO, [(-235, 131), (-73, 272), (238, 140), (618, 12)], ["ff642a", "ffb33f", "fff19e"], 5
            )
            jewel((173, 68, 34), 111, 130, 286, "ffdb70")


def ivy(p, seed, length=1700, width=450, yaw=0):
    rng = Random(seed)
    with local(p, yaw):
        for j in range(3):
            x = (j - 1) * width * 0.61
            stop = rng.uniform(0.47, 1.1) * length
            for k in range(5):
                dx, y, z = x + rng.uniform(-72, 72), -stop * k * 0.2, 137 * j + 42 * k + rng.randrange(26)
                r = width * (0.37 - k * 0.047)
                face(
                    [
                        (dx, z, y + r * 0.55),
                        (dx - r, z + 18, y),
                        (dx, z + 119 + k * 8, y - r * 1.57),
                        (dx + r, z + 17, y - 13),
                    ],
                    rng.choice(MOSS),
                    (0, 1, 0.6),
                )
