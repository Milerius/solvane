"""Brass cage fixtures. Positions in the atlas point to glass, never to the foot."""

from .kit import BRASS, BRONZE, GOLD, HONEY, LANTERNS, METAL, SUN, batch, beam, lathe
from .relief import sample


def globe(shop, x, z, y, scale=1):
    shop.lights.append([round(x, 3), round(y, 3), round(z, 3)])
    with batch(LANTERNS[shop.region]):
        def course(rows, mat, cap):
            lathe(x, z, [(y + v * scale, r * scale, c, mat) for v, r, c in rows], 6, cap=cap)
        course([(-0.25, 0.18, BRONZE), (0.03, 0.24, SUN), (0.27, 0.19, "fff6c1")], HONEY, False)
        course([(-0.4, 0.09, BRONZE), (-0.29, 0.23, BRASS), (-0.22, 0.22, GOLD)], METAL, False)
        course([(0.23, 0.255, GOLD), (0.28, 0.28, BRASS), (0.46, 0.07, BRONZE)], METAL, True)
        for dx, dz in ((1, 0), (-0.5, 0.866), (-0.5, -0.866)):
            a, b = x + dx * 0.213 * scale, z + dz * 0.213 * scale
            beam((a, b, y - 0.268 * scale), (a, b, y + 0.26 * scale), 0.021 * scale, BRASS, METAL, 4)


def post(shop, x, z, y=None, height=2.28, hanging=0):
    if y is None:
        y = sample(shop.region, x, z)
    with batch(LANTERNS[shop.region]):
        with shop.mark("lamp", mat=METAL):
            top = y + height + (0.86 if hanging else -0.33)
            lathe(x, z, [(y - 0.19, 0.21, BRONZE, METAL), (y + 0.21, 0.19, BRASS, METAL),
                         (y + 0.31, 0.085, GOLD, METAL), (top - 0.14, 0.071, BRONZE, METAL),
                         (top, 0.125, GOLD, METAL)], 6)
        if hanging:
            tip = (x + hanging, z, top - 0.11)
            beam((x, z, top - 0.11), tip, 0.057, BRASS, METAL)
            beam(tip, (x + hanging, z, y + height + 0.39), 0.022, GOLD, METAL)
            beam((x, z, top - 0.61), (x + hanging * 0.76, z, top - 0.11), 0.039, BRONZE, METAL)
    globe(shop, x + hanging, z, y + height)


def street(shop):
    positions = [
        [(-78, 64), (-70, 64), (-78, 56), (-70, 56), (-77.8, 48), (-70.2, 48),
         (-65, 24), (-67, 13), (-21.7, 18), (-9.8, 23), (-15.9, 8.5), (-10.1, 8.5),
         (-2, 13), (12, 12), (21, 17.4), (21, 10.6), (3.4, -15.5), (10.6, -15.5),
         (-22.4, -24), (-29.6, -24), (8, 39), (-18, 38)],
        [(62, 10.8), (62, 17.2), (70, 17.5), (82, 17.5), (79, 8), (76, -2),
         (83, -11), (60, 26), (76, 43), (108, 8), (120, 8), (124, 18),
         (85.6, -47), (90.4, -47), (85.6, -39.5), (90.4, -39.5)],
        [(-22.8, -56), (-29.2, -56), (-26, -76), (-20, -76), (-29, -82), (-17, -82),
         (-29, -94), (-17, -94), (-49, -68), (-57, -84), (-60, -104), (-30, -111),
         (-9.6, -99), (-1, -101), (5, -98), (5, -92), (17.7, -97.48), (17.7, -92.52)],
    ]
    for x, z in positions[shop.region]:
        if shop.region == 1 and z < -38:
            post(shop, x, z, -0.1 if z == -47 else 0.95, hanging=-0.76 if x < 88 else 0.76)
        elif shop.region == 2 and x > 17:
            post(shop, x, z, 0.1)
        elif shop.region == 0 and z > 52:
            post(shop, x, z, 3.072)
        else:
            post(shop, x, z)
