"""Local Z-up stone courses. The same cut is used for both instanced and baked rocks."""

from math import cos, sin, tau
from random import Random


def tint(a, b, t):
    return tuple(x + (y - x) * t for x, y in zip(a, b))


def patina(point, seam, shade, exposure):
    """Linear RGB. Occlude the recessed beds before growing moss on their upper lips."""
    x, y, z = point
    grain = sin(5.1 * x + 3.8 * y + 2 * z) + 0.53 * cos(13 * y - 7 * x)
    body = tint((0.228, 0.217, 0.204), (0.50, 0.424, 0.314), 0.58 + 0.24 * grain)
    moss = tint((0.035, 0.093, 0.058), (0.235, 0.291, 0.086), 0.43 + 0.24 * grain)
    cover = min(1, max(0, exposure * (0.47 + 0.49 * grain + 0.16 * z)))
    color = tint(body, moss, cover)
    return tuple(k * seam * shade for k in color)


def courses(seed, sides, small=False):
    """Several broad cleavages, an undercut fault and an off-centre cap. Units are radii."""
    rng = Random(seed)
    start = rng.uniform(0, tau)
    corners = []
    for j in range(sides):
        a = start + (j + rng.uniform(-0.15, 0.15)) * tau / sides
        r = rng.uniform(0.82, 1.08)
        corners.append((r * cos(a), r * sin(a), rng.uniform(-0.068, 0.068)))
    lean = rng.uniform(-0.21, 0.24)
    dip = rng.uniform(0.096, 0.25)
    # Height, radius, cavity visibility and moisture retention.
    beds = [
        (-0.57, 0.91, 0.24, 0),
        (0.13, 1, 0.62, 0),
        (0.42, 0.95, 1, 0.12),
        (0.477, 0.836, 0.39, 0.06),
        (0.524, 0.97, 0.74, 0.11),
        (0.769, 0.84, 0.94, 0.24),
        (0.892, 0.693, 1.06, 0.92),
    ]
    if small:
        beds = [beds[0], (0.24, 1, 0.71, 0.06), (0.79, 0.84, 0.94, 0.33), beds[-1]]
    for h, width, ao, growth in beds:
        ring = []
        for u, v, chip in corners:
            # A fault pinches out along the bed. The wet recess at its
            # open end is deeper and darker than the intact far shoulder.
            fault = 0.51 + 0.49 * sin(2.42 * u - 1.18 * v + start)
            w = width if 0.4 < h < 0.55 else width * rng.uniform(0.93, 1.084)
            occlusion = ao
            if h == 0.477:
                w = 0.95 - 0.136 * fault
                occlusion = 0.92 - 0.59 * fault
            if h == 0.524:
                w = 0.934 + 0.057 * fault
            z = h + u * dip - v * 0.085 + chip + (0.092 * fault if 0.4 < h < 0.55 else 0)
            point = (u * w + h * lean, v * w + h * 0.095, z)
            ring.append((point, patina(point, occlusion, 1, growth)))
        yield ring
    peak = (lean - 0.075, 0.04, 0.956)
    yield [(peak, patina(peak, 1, 1.03, 1.15))]


def faces(seed, sides=8, small=False):
    rings = iter(courses(seed, sides, small))
    prev = next(rings)
    for row in rings:
        for i in range(sides):
            edge = [prev[i - 1], prev[i]]
            edge += [row[i], row[i - 1]] if len(row) > 1 else row
            yield edge
        prev = row
