"""Periodic material fields for the Sun-Ink world. All distances use one tile."""

from math import pi, tau

import numpy as np

import build_realistic_botanicals as nursery
from build_4k_pbr_materials import Recipe, Surface, ease, footprint_filter, mix, ramp, rgb, sat


def ridge(distance, width):
    return np.exp(-np.square(distance / width))


def repeat(x):
    return x - np.floor(x + .5)


def layer(palette, value, accent, weight, h, rough, auxiliary=0.):
    return Surface(ramp(palette, value), np.broadcast_to(rgb(accent), (*value.shape, 3)),
                   sat(weight), sat(h), np.clip(rough, .16, .95), auxiliary)


def cells(f, u, v, cols, rows):
    """Distances to the first seed and closest bisector of a wrapped jittered lattice."""
    offsets = f.rng.uniform(.19, .81, (rows, cols, 2)).astype("f")
    x, y = u * cols, v * rows
    i, j = np.floor(x).astype("i"), np.floor(y).astype("i")
    near, far = 10., 10.
    for a in range(-1, 2):
        for b in range(-1, 2):
            seed = offsets[(j+b) % rows, (i+a) % cols]
            d = (x - (i+a).astype("f") - seed[:, :, 0])**2 + (y - (j+b).astype("f") - seed[:, :, 1])**2
            far = np.minimum(far, np.maximum(near, d))
            near = np.minimum(near, d)
    return np.sqrt(near), np.sqrt(far) - np.sqrt(near)


def embroidery(f):
    """Couched gold thread around an eight-pointed sun, with a second thread at the hem."""
    x = repeat(f.x*2)
    y = repeat(f.y*2)
    r = np.hypot(x, y)
    angle = np.arctan2(y, x)
    ray = .135 + .118*np.cos(4*angle)**8 + .048*np.cos(4*angle)
    sun = np.minimum(abs(r-ray), abs(r-.066))
    line = np.minimum(abs(abs(x)+abs(y)-.46)*.707, abs(abs(y)-.475))
    stitch = .81 + .19*np.sin(tau*(f.x*114 + f.y*86))
    return np.maximum(ridge(sun, .010), ridge(line, .007)) * stitch


def twill(f):
    # A two-over, two-under diagonal. Individual tows have three finer filaments.
    u = f.x*112 + f.wave(0, 16, 5)*.094
    v = f.y*112 + f.wave(1, 5, 16)*.104
    over = ease(-.43, .43, np.cos((u-v)*pi*.5))
    weft = .5+.5*np.cos(tau*v)
    warp = .5+.5*np.cos(tau*u)
    yarn = mix(weft, warp, over)
    threads = mix(np.cos(tau*v*3), np.cos(tau*u*3), over)
    slub = f.wave(2, 55, 8)*.04 + f.wave(3, 10, 64)*.03
    cord = embroidery(f)
    h = .18 + .32*yarn + .043*threads + .035*over + slub + .41*cord
    dye = .33 + .23*yarn + .10*over + slub + .034*threads
    rough = .7 - yarn*.19 - .06*over - cord*.24
    return layer("665666 a99e96 f1e8cf", dye, "ffd887", cord, h, rough, cord)


def leather(f):
    wobble = f.wave(0, 3, 10)
    warp = f.rocks(1, 5)
    u = f.x+.004*wobble
    v = f.y+.002*warp
    d = abs(repeat(2*u))
    # Recessed lockstitch holes, rounded waxed thread and a rolled edge.
    stitch = repeat(v*43+.085*wobble)
    dist = np.hypot((d-.059+.015*stitch)*58, stitch*1.95)
    hole = ridge((d-.059), .022)*ridge(abs(stitch)-.45, .16)
    cord = 1-ease(.53, .93, dist)
    edge = ridge(d, .017)
    welt = ridge(d-.105, .021)
    pores, lines = cells(f, u+.0017*warp, v, 93, 73)
    grain = ease(0, .23, lines) - .59*ridge(pores, .11)
    pebble = f.wave(5, 184, 127)
    h = .41 + .17*grain + .034*pebble + .065*warp - .31*edge - .23*hole + .29*cord + .13*welt
    hue = .41+.18*grain+.064*warp+.035*pebble-.34*edge-.22*hole+.14*welt
    rough = .66-.18*grain-.15*welt+.095*edge+.052*warp+.028*pebble
    # B is an independent pore field for exposed skin and hide. No seams or thread.
    hide = sat(.52+.128*f.wave(6, 62)+.135*f.wave(7, 250)-.35*ridge(pores, .17))
    return layer("361e24 9f5931 e8ab62", hue, "ffe0a2", cord*.92, h, rough, hide)


def metal(f):
    drift = f.wave(0, 7, 3)
    hit, edge = cells(f, f.x+.002*drift, f.y, 24, 21)
    # Hammer cups overlap a brushed surface. Oxide collects in the deeper marks.
    cup = ridge(hit, .39)
    lip = ridge(edge, .115)
    brush = f.wave(1, 9, 432) + .43*f.wave(2, 38, 610)
    pits = ease(1.13, 2.71, f.rocks(3, 82)+.35*drift)
    tarnish = ease(.82, 2.26, f.rocks(8, 11) + .47*cup + .78*pits)
    # Two intersecting chisel cuts and a bead border catch light on gilded edges.
    fret = abs(repeat(4*f.y+.142*np.cos(tau*8*f.x)))
    cut = ridge(fret, .014) + .71*ridge(fret-.066, .009)
    bead = ridge(np.hypot(repeat(f.x*40), repeat(4*f.y-.5)*8), .244)
    h = .68-.39*cup+.04*lip+.032*brush-.27*pits+.041*drift-.32*cut+.18*bead
    value = .58+.065*brush-.18*cup+.09*lip-.17*pits+.07*drift-.29*cut+.25*bead
    rough = .27+.04*brush+.12*cup+.18*pits+.28*tarnish+.13*cut-.08*bead
    return layer("542e26 ba7536 fff0ab", value, "40877a", tarnish*.85, h, rough, 1-.86*tarnish)


def ashlar(f):
    chip = f.rocks(1, 69)
    grit = f.wave(5, 290)
    patina = f.rocks(6, 7)
    # Stagger the joints, then cut each arris with a hand-chipped bevel.
    y = 8*f.y+.015*f.wave(11, 12, 4)+.003*chip
    row = np.floor(y).astype("i")
    x = 4*f.x + .5*(row % 2).astype("f") + .006*f.wave(12, 6, 19)+.002*chip
    grain = f.rng.uniform(-1, 1, (8, 4)).astype("f")[row % 8, np.floor(x).astype("i") % 4]
    dx = (.5-abs(repeat(x-.5)))*2
    dy = .5-abs(repeat(y-.5))
    d = np.minimum(dx, dy)-.008*ease(.7, 2., chip)
    joint = ease(.02, .087, d)
    stone = ease(.019, .042, d)
    bruise = ease(1.05, 2.55, chip)*(1-ease(.05, .18, d))
    stria = f.wave(14, 14, 81)
    marks = f.wave(15, 137, 32)
    face = .63+.07*grain+.019*chip+.009*grit+.015*marks+.021*stria-.13*bruise
    h = .095+.022*chip+face*joint
    hue = .49+.102*grain+.051*patina+.044*chip+.031*stria+.024*marks+.018*grit
    hue = mix(.13+.055*chip, hue+.15*stone*(1-joint), stone)
    moss = ease(.72, 2.3, -patina+.29*chip+.78*(1-joint))*(.13+.70*(1-joint)+.28*bruise)
    rough = .86-.22*joint+.051*chip+.042*grain+.16*moss
    return layer("644839 dbbd92 fff7dc", hue, "5d692d", moss, h, rough)


def stucco(f):
    dust = f.rocks(1, 9)
    grit = f.wave(6, 265)
    warp = f.rocks(7, 17)
    _, edge = cells(f, f.x+.004*warp, f.y+.003*dust+.001*grit, 8, 6)
    crack = ridge(edge, .011)*ease(.31, 1.65, dust+.16*warp)
    trowel = np.zeros_like(f.x)
    # Partial swept arcs with different blade pressures.
    for _ in range(32):
        u, v, angle, radius = f.rng.random(4)
        x, y = repeat(f.x-u), repeat(f.y-v)
        a = np.cos(tau*angle)*x + np.sin(tau*angle)*y
        b = -np.sin(tau*angle)*x + np.cos(tau*angle)*y
        line = b+(a**2)*(1+radius*3)+.0015*warp
        trowel += (ridge(line, .012)-.59*ridge(line-.013, .018))*ridge(a, .101)
    grain = f.rocks(11, 82)
    h = .52+.08*dust+.131*trowel+.065*grain+.041*grit-.36*crack
    value = .55+.075*dust+.051*grain+.031*grit+.052*trowel-.48*crack
    rough = .76+.048*dust-.08*trowel+.042*grit+.12*crack
    return layer("9a553b edbc83 fff3cd", value, "b56b4a", ease(1, 2.2, warp)*.24, h, rough)


def tiles(f):
    grit = f.rocks(1, 67)
    y = f.y*8+.012*f.wave(5, 19, 6)
    row = np.floor(y).astype("i")
    x = 9*f.x+.013*f.wave(6, 9, 19)+.023*np.cos(tau*row/8).astype("f")
    a, b = repeat(x-.5), repeat(y-.5)+.5
    hue = f.rng.uniform(-1, 1, (8, 9)).astype("f")[row % 8, np.floor(x).astype("i") % 9]
    # Convex pan and narrow roll. The lower edge overlaps the next course.
    barrel = np.sqrt(sat(1-4*a*a))
    groove = ridge(abs(a)-.44, .042)
    roll = ridge(abs(a)-.5, .052)
    apron = ease(.012, .13, b)*(1-ease(.95, 1., b))
    lip = ridge(b-.924, .034)
    scale = .43*barrel+.54*roll-.13*groove+.17*b+.065*lip+.044*hue
    h = .13 + apron*(.16+scale)+.016*grit
    value = .49+.134*hue+.075*barrel-.2*groove+.068*lip-.27*(1-apron)+.048*grit
    rough = .66-.17*barrel+.105*(1-apron)+.057*grit+.025*hue
    limescale = ease(.83, 2.12, f.rocks(7, 14)+.49*grit)*(.08+.45*groove+.23*lip)
    return layer("50212b c45b32 f6ba75", value, "f4d396", limescale, h, rough)


def bark(f):
    bend = f.wave(0, 11, 6)
    knot = f.wave(1, 34, 15)
    u = f.x+.013*bend+.003*knot+.0009*f.wave(2, 100, 57)
    v = f.y+.012*f.rocks(3, 9)
    _, big = cells(f, u, v, 21, 4)
    _, small = cells(f, u, v, 58, 12)
    groove = ridge(big, .143)
    crack = ridge(small, .094)
    fibre = f.wave(7, 135, 14) + .44*f.wave(8, 267, 34)
    grit = f.rocks(9, 92)
    h = .68-.48*groove-.135*crack+.043*fibre+.046*knot+.024*grit
    lichen = ease(.90, 1.48, f.rocks(14, 13)+.52*grit+.42*crack)
    moss = ease(.25, 1.68, f.wave(19, 8)+.39*grit)*groove
    value = .52-.30*groove-.10*crack+.093*fibre+.06*knot+.045*grit
    rough = .75+.075*groove-.052*fibre+.052*grit+.135*lichen
    base = layer("311926 8e4c31 e5aa68", value, "b2b65b", lichen*.79, h+.072*lichen, rough)
    base.accent = mix(base.accent, rgb("435526"), moss[..., None])
    base.coverage = np.maximum(base.coverage, moss)
    return base


def sprigs():
    # Re-evaluate the exact curves of the eight shipped cutout cells at native
    # 2K, before the nursery downsamples the coverage for its 1K color sheet.
    nursery.rng.seed(5901)
    sheet = np.empty((2048, 2048, 4), "f")
    brushes = (nursery.blossom, nursery.oak, nursery.needles, nursery.field,
               nursery.fern, nursery.grain, nursery.marsh, nursery.tendril)
    for i, brush in enumerate(brushes):
        stamp = nursery.Sprig()
        brush(stamp)
        x, y = 512*(i % 4), 1024*(i//4)
        sheet[y:y+1024, x:x+512] = stamp.sheet[::-1]
    return sheet


def leaf(f):
    sheet = sprigs()
    mask = sheet[:, :, 3]
    pigment = sheet[:, :, :3]/255
    red, green, blue = np.moveaxis(pigment, 2, 0)
    petal = ease(.04, .39, red-green)
    luma = (red+2*green+blue)*.25
    ribs = luma - footprint_filter(luma, (2, 4, 7))
    grain = f.wave(1, 207)
    rib = ease(.013, .163, ribs+.025*grain)
    dome = footprint_filter(mask, (2, 4, 8))
    h = .27 + mask*(.12+.32*dome+.15*rib+.034*grain+.08*luma)
    rough = .64 + mask*(.12*petal-.19*dome-.072*rib+.043*grain)
    transmission = mask*sat(.89-.49*sat(rib+.25*dome)+.15*petal+.03*grain)
    return layer("405023 9ec543 f1e076", .37+mask*(.28*rib+.12*luma), "ffb89f",
                 mask*petal, h, rough, transmission)


# The auxiliary B lane is either a metal fraction, hide roughness or transmission.
RECIPES = (
    (Recipe("couture_twill", "Silk twill and gilded embroidery", .38, 1.15, 0, 3151), twill, "metal"),
    (Recipe("stitched_leather", "Saddle leather and skin pores", .28, 1.35, 0, 3152), leather, "hide"),
    (Recipe("hammered_metal", "Brushed bronze and steel", .24, 1.12, 0, 3153), metal, "metal"),
    (Recipe("limestone_ashlar", "Carved abbey limestone", 2.88, 42, 0, 3154), ashlar, "metal"),
    (Recipe("sunlit_plaster_stucco", "Trowelled lime plaster", 2.16, 6.4, 0, 3155), stucco, "metal"),
    (Recipe("terracotta_slate_roof", "Barrel tiles and slate", 2.52, 69, 0, 3156), tiles, "metal"),
    (Recipe("furrowed_bark", "Oak, cypress and cherry bark", 1.65, 26, 0, 3157), bark, "metal"),
    (Recipe("veined_leaf_blossom", "Veined foliage and petals", 1.5, 4.7, 0, 3158), leaf, "transmission"),
)
