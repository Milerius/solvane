"""The drowned wardens cut their salt-eye sigil into floors and hung
counterweights from the broken battlements. Distinct from the tide clock."""

from math import cos, sin, tau

from guild_hall.mesh import ZERO, band, box, face, local, medallion, plate, rod, star
from .carving import BRIGHT, GILT, jewel, turn
from .layout import SIGNS

JADE = "72e6ce"


def salt_eye(theme, stage, radius):
    """Staggered chevrons, an almond iris and a rotated square of pale brass."""
    r = radius
    for side in SIGNS:
        with local(yaw=90 * (side - 1)):
            for k in range(10):
                arc = [tau * t / 20 for t in (k, k + 1)]
                for base, width, col in ((1.03, 0.061, theme.dark), (0.967, 0.025, theme.trim)):
                    shape = [
                        (u, a)
                        for u, a in [
                            (base - width, arc[0]),
                            (base, arc[0]),
                            (base, arc[1]),
                            (base - width, arc[1]),
                        ]
                    ]
                    face(
                        [(r * u * cos(a), r * u * 0.525 * sin(a) ** 1.56, 1) for u, a in shape],
                        col,
                        (0, 0, 1),
                    )
            for j in range(3):
                size = r * (1.12 - 0.082 * j)
                for k in SIGNS:
                    face(
                        [
                            (0, size, 6),
                            (0, size - 73, 6),
                            (k * size * 0.455, size * 0.49 - 73, 6),
                            (k * size * 0.455, size * 0.49, 6),
                        ],
                        theme.trim if j == 1 else theme.enamel,
                        (0, 0, 1),
                    )
            for j in range(4):
                with local(yaw=45 * j):
                    plate((0, r * 0.711, 12), 149, 149, theme.enamel, yaw=45)
    if stage == 0:
        medallion((0, 0, 8), r * 0.37, theme.dark, 16, (0, 0, 1))
    band((0, 0, 14), r * 0.432, 56, theme.trim, 16)
    star((0, 0, 16), r * 0.405, 4, (JADE, theme.enamel), (0, 0, 1), 0.31, 5)


def cypress(p, k, scale):
    """Salt bleached trunks and blue-black columnar crowns."""
    with local(p, k * 127, scale=scale):
        turn(ZERO, [(-681, 188), (2422, 49)], "928176", 4, caps=False)
        turn(
            (37, -42, 0),
            [(449, 282), (1411, 693), (2620, 467), (4670, 17)],
            ["1f2949", "2c505e", "408882"],
            6,
        )
        for s in SIGNS:
            jewel((s * 407, s * 327, 1900), 354, 358, 1717, "355561")


def scales(theme, x, y, z, seed):
    """Uneven chains and lantern weights still suspended above the sill."""
    with local((x, z, y)):
        for j in (-1, 0, 1):
            u = j * 740
            length = (1887 if j == 0 else 924) + 115 * ((seed + j) % 3)
            rod((u, 0, 411), (u, 0, -length), 34, theme.trim, 4, False)
            for k in range(3):
                jewel((u, 0, -length * (0.23 * k + 0.19)), 70, 69, 106, theme.enamel)
            jewel((u, 0, -length), 273, 235, 466, theme.dark)
            jewel((u, 48, -length), 146, 225, 323, JADE)
            jewel((u, 0, -length - 483), 94, 99, 172, GILT)


def sentinel(theme, p, yaw):
    """Forked stone reliquaries at the chasm, their old sash pins left in place."""
    with local(p, yaw):
        turn(
            ZERO,
            [(-1501, 1451), (715, 1260), (1217, 893), (4069, 603), (4532, 980)],
            [theme.stone[0], theme.stone[2], theme.stone[1], theme.trim],
            6,
        )
        for s in SIGNS:
            with local((s * 892, 0, 3450)):
                jewel((0, 0, 1941), 530, 715, 2491, theme.dark)
                jewel((0, 173, 2018), 224, 670, 1595, theme.trim)
        jewel((0, 0, 5404), 565, 596, 1057, theme.enamel)
        jewel((0, 233, 5414), 310, 447, 706, JADE)
        box((0, 84, 2553), (341, 1298, 1134), theme.dark)
        jewel((0, 754, 2711), 288, 155, 541, BRIGHT)
