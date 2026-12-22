"""Portal landmarks anchored at the two existing interaction pads."""

from guild_hall.mesh import ZERO, box, local, plate
from .abbey import lintel, roof
from .carving import bell, double_door, flag, ivy, pier, seal, turn, wick
from .layout import SIGNS, PORTALS


def threshold(theme, size):
    # The low lips recede north, leaving the interaction point level.
    for i, (z, top, depth) in enumerate([(1981, 33, 953), (1025, 48, 912), (59, 77, 919)]):
        for j in range(7):
            x = (j - 3) * (970 - i * 59)
            box((x, z, top - 115), (936 - i * 59, depth, 230), theme.stone[1 + (j + i) % 2], 64)
            if j in (0, 6):
                plate((x, z, top + 8), 366, 366, theme.trim, yaw=45)
    for s in SIGNS:
        box((s * size, 1320, 73), (1379, 1384, 491), theme.stone[0], 208)
        box((s * size, 1313, 384), (1280, 1273, 167), theme.stone[2], 161)


def build(theme):
    i = 0 if theme.bell else 1
    name, _ = PORTALS[i]
    size = 3337 + 390 * i
    with local(part=name):
        threshold(theme, size)
        z = -803 if theme.bell else 207
        with local((0, z, 63), scale=1 if theme.bell else 1.24):
            double_door(theme, ZERO, 1.067)
            lintel(theme, (0, -103, -116), 1590, 2753, 13, 0.86)
            for s in SIGNS:
                box((s * 2749, -490, 1812), (1563, 1885, 3911), theme.stone[0], 217)
                box((s * 2754, -489, 3598), (1784, 2063, 208), theme.stone[2], 189)
                pier(theme, s * 3076, 74, 2223, 2646, 508)
                ivy((s * 3452, 520, 3600), 89 + s, 2281, 578)
                with local(part=name + "_Flags"):
                    flag(theme, (s * 2454, 616, 3867), 2449, 1112, -11 * s)
            if theme.bell:
                roof(theme, (0, -468, 4763), 7397, 2948, 1774, 133)
                for s in SIGNS:
                    pier(theme, s * 644, -536, 6210, 1460, 248, False)
                bell(theme, (0, -537, 6988), 1.01)
                turn(
                    (0, -533, 7543),
                    [(-116, 1214), (121, 1271), (790, 491), (1531, 58)],
                    [theme.trim, theme.roof[2], theme.roof[1]],
                    8,
                )
            else:
                for s in SIGNS:
                    turn(
                        (s * 1133, -493, 4461),
                        [(-201, 714), (439, 661), (2336, 26)],
                        [theme.trim, theme.dark],
                        4,
                    )
                seal(theme, (0, 173, 5844), 507)
                bell(theme, (0, 18, 6604), 0.93)
        for s in SIGNS:
            wick(theme, (s * size, 1358, 2297), name + "_Fire", 1.19)
