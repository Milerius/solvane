"""Steps, drainage, chart inlay and weathered chamber floors. All heights
are sampled in the same integer millimetres as the authoritative grid."""

from random import Random

from guild_hall.mesh import ZERO, band, face, local, plate, star
from .vault import salt_eye
from .layout import ROOMS, SIGNS, GATES, span, dais
from .carving import GILT, BRONZE, MOSS, tint


def tread_strip(x, z, y, w, d, h, top, front, sides):
    """Open underside. Separate the vertical risers from the common mortar bed."""
    a, b = w / 2, d / 2
    with local((x, z, y)):
        plate(ZERO, w, d, top)
        for k in SIGNS:
            face([(-a, k * b, 0), (a, k * b, 0), (a, k * b, -h), (-a, k * b, -h)], front, (0, k, 0))
            face([(k * a, -b, 0), (k * a, b, 0), (k * a, b, -h), (k * a, -b, -h)], sides, (k, 0, 0))


def fossil(rng, x, z, h, edge):
    with local((x, z, h + 6), rng.choice((90, 180, 270, 0))):
        if edge:
            for k in range(3):
                r = rng.randint(55, 199)
                a, b = rng.randint(-326, 311), rng.randint(159, 381)
                face(
                    [
                        (a - r, b, 6 * k),
                        (a + 28, b - r, 6 * k),
                        (a + r, b + 17, 6 * k),
                        (a, b + r * 0.34, 6 * k),
                    ],
                    rng.choice(MOSS),
                )
        else:
            points = [(-494, 112), (-211, -58), (-72, 81), (57, -120)]
            for k, ((a, b), (u, v)) in enumerate(zip(points, points[1:])):
                face(
                    [(a, b, k * 5), (u, v, k * 5), (u, v + 9, k * 5), (a, b + 31 - 8 * k, k * 5)],
                    "5c4c49",
                )


def courtyard(theme, i):
    z0, _, _, h = ROOMS[i]
    rng = Random(441 + 31 * i + int(theme.bell))
    with local(part=theme.chambers[i]):
        for dz in range(-h, h + 1):
            a, b = span(i, dz)
            z = dz * 1000
            y = dais(z0 + dz)
            # At row boundaries there is only one exposed south face,
            # even where a dais step meets a chamfer.
            plate(((a + b) * 500, z, y - 24), (b - a + 1) * 1000, 1000, theme.stone[0])
            for s, x in [(-1, a * 1000 - 500), (1, b * 1000 + 500)]:
                face(
                    [
                        (x, z - 500, y - 24),
                        (x, z + 500, y - 24),
                        (x, z + 500, -1230),
                        (x, z - 500, -1230),
                    ],
                    theme.stone[1],
                    (s, 0, 0),
                )
            for s in SIGNS:
                nz = dz + s
                left, right = span(i, nz) if abs(nz) <= h else (b + 1, a - 1)
                for x in range(a, b + 1):
                    bottom = dais(z0 + nz) - 24 if left <= x <= right else -1230
                    if bottom < y - 24:
                        face(
                            [
                                (x * 1000 + u, z + s * 500, v)
                                for u, v in [(-500, y - 24), (500, y - 24), (500, bottom), (-500, bottom)]
                            ],
                            theme.stone[2],
                            (0, s, 0),
                        )
            for x in range(a, b + 1):
                edge = x in (a, b) or abs(dz) == h
                wear = 0.83 if edge else 1.07 if abs(x) <= 1 else 1.0
                color = tint(theme.paving[i], wear * rng.uniform(0.91, 1.06))
                if i == 1 and x == (4 if theme.bell else -4) and abs(dz) < 6:
                    drain(theme, x * 1000, z)
                    continue
                with local((x * 1000, z, y)):
                    # Chipped south-east corner and an ochre highlight on the lip.
                    chip = rng.randint(44, 178)
                    face(
                        [
                            (a, b, 0)
                            for a, b in [
                                (-484, -482),
                                (482, -482),
                                (482, 481 - chip),
                                (482 - chip, 481),
                                (-484, 481),
                            ]
                        ],
                        color,
                    )
                    face(
                        [(-484, 481, 0), (482 - chip, 481, 0), (482 - chip, 497, -21), (-484, 497, -21)],
                        tint(color, 0.75),
                        (0, 1, 1),
                    )
                    if edge and x % 2:
                        plate((0, 0, 9), 187, 187, theme.enamel, yaw=45)
                        plate((0, 0, 16), 87, 87, theme.trim, yaw=45)
                    elif rng.random() < (0.53 if edge else 0.13):
                        fossil(rng, 0, 0, 0, edge)
            if y:
                plate(((a + b) * 500, z + 409, y + 23), (b - a + 1) * 1000 - 103, 51, theme.trim)
        if i == 1:
            for x in SIGNS:
                plate((x * 1720, 0, 29), 58, 11200, theme.trim)
                plate((x * 1813, 0, 29), 102, 11200, theme.enamel)
        chart(theme, i)


def drain(theme, x, z):
    with local((x, z, 0)):
        plate((0, 0, -17), 991, 999, "1b686c")
        for s in SIGNS:
            plate((s * 343, 0, 0), 294, 986, theme.stone[1])
            plate((s * 211, 0, 9), 46, 995, GILT)
        for k in range(3):
            plate((0, (k - 1) * 321, 17), 413, 81, theme.enamel)


def chart(theme, i):
    # Three distinct brass floor seals. The vault inlay frames the plinth.
    x, z, r = ((0, 1200, 2120), (0, 0, 2410), (-500, -500, 3060))[i]
    with local((x, z, 41)):
        if not theme.bell:
            salt_eye(theme, i, r)
            return
        band(ZERO, r, 92, theme.enamel, 32)
        band(ZERO, r - 119, 41, theme.trim, 32)
        band(ZERO, r - 382, 30, BRONZE, 32)
        for j in range(12):
            with local(yaw=30 * j):
                if not j % 3:
                    star((0, r - 45, 16), 257, 4, (theme.trim, GILT), (0, 0, 1), 0.32, 7)
                else:
                    plate((0, r - 262, 0), 108, 108, theme.trim, yaw=45)
        if i == 0:
            star(ZERO, 1294, 8, (GILT, theme.trim), (0, 0, 1), 0.29, 13)
            band((0, 0, 20), 506, 69, theme.enamel, 16)


def passage(theme, i):
    _, width, z, low, high, _ = GATES[i]
    width *= 1000
    z *= 1000
    rise = round((high - low) * 200)
    with local(part=("Gallery_Rise", "Sanctum_Bridge")[i]):
        for j in range(5):
            y = round(low * 1000 + rise * (0.5 + j))
            t = z - 500 - j * 1000
            # One solid top and two side cheeks. Only expose the south riser.
            plate((0, t, y), width, 1000, theme.stone[2])
            for s in SIGNS:
                x = s * width * 0.5
                face(
                    [(x, t - 500, y), (x, t + 500, y), (x, t + 500, -1580), (x, t - 500, -1580)],
                    theme.stone[1],
                    (s, 0, 0),
                )
            face(
                [
                    (x, t + 500, h)
                    for x, h in [
                        (-width / 2, y),
                        (width / 2, y),
                        (width / 2, y - (rise if j else rise * 0.5)),
                        (-width / 2, y - (rise if j else rise * 0.5)),
                    ]
                ],
                theme.stone[0],
                (0, 1, 0),
            )
            for side in SIGNS:
                plate((side * width * 0.41, t, y + 8), 68, 987, theme.enamel)
                plate((side * width * 0.444, t, y + 8), 25, 986, theme.trim)
            plate((0, t + 448, y + 17), width - 34, 57, theme.trim)
            plate((0, t - 10, y + 11), 193, 193, BRONZE, yaw=45)
            plate((0, t - 10, y + 21), 127, 127, theme.trim, yaw=45)
            for x in (-490, 490):
                plate((x, t, y + 6), 15, 875, theme.stone[0])
