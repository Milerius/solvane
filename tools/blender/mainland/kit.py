"""Small drafting kit shared by the three chunks. Input order is X, Z, height."""

from collections import defaultdict
from contextlib import contextmanager
from math import cos, sin, tau

import build_dawnbreak_v2 as foundry
from build_dawnbreak_v2 import blend as blend, tone as tone


EARTH, METAL, HONEY, LEY, BROOK, CASCADE, FOAM = range(7)
LIME, CREAM, CLAY, SAND, SHALE = "eed5ab", "fff0ce", "c84928", "ce9167", "595069"
JADE, SEA_BLUE, GOLD, BRASS, BRONZE = "117578", "12415b", "ffca51", "cd8938", "875135"
CEDAR, OAK, DARK, AZURE, SUN = "bc7040", "84402c", "382833", "58fff1", "ffb642"
SIGNS = (-1, 1)
LANTERNS = ("Anim_Lanterns", "Anim_Solmere_Lanterns", "Anim_Aethel_Lanterns")
RUNES = ("Anim_Runes", "Anim_Solmere_Runes", "Anim_Aethel_Runes")
BARK = ("Env_OakTrunk", "Whispering_Grove", "Redwood")
LEAVES = ("Env_FoliageStatic", "Anim_Solmere_Foliage", "Env_FoliageStatic")


class Workshop:
    """The range labels let a separate reader measure actual floors and footing contacts."""

    def __init__(self, region):
        self.region = region
        self.lights = []
        self.spans = defaultdict(list)
        self.pivots = {}
        self.blocks = []
        self.trees = []
        self.beds = []
        self.shores = []
        self.setbacks = defaultdict(list)
        foundry.GEOMETRY.clear()
        foundry.RNG.seed(3800 + region)

    def occupy(self, x, z, w, d):
        self.blocks.append((x, z, w / 2, d / 2))

    @contextmanager
    def mark(self, label, kind="base", mat=EARTH):
        layer = foundry.layer
        tris = foundry.GEOMETRY[layer][mat]
        start = len(tris)
        yield
        assert len(tris) > start, (layer, kind, label)
        self.spans[layer, mat].append([kind, label, start, len(tris) - start])

    def stakes(self, label, x, z, w, d, floor, top, color, angle=0):
        """A plinth is solid inside, even when its centre ray misses every side face."""
        self.occupy(x, z, w, d)
        with self.mark(label):
            block(x, z, floor, w, d, top - floor, color, bevel=0.11, angle=angle)


@contextmanager
def batch(name):
    old = foundry.layer
    foundry.group(name)
    yield
    foundry.group(old)


def local(p):
    return p[0], -p[1], p[2]


def face(row, color, mat=EARTH, smooth=False, normals=None):
    # Reflect Z into Blender north. Keep the 0-2 diagonal on quads.
    points = [local(p) for p in row]
    points[1:] = points[:0:-1]
    if isinstance(color, list):
        color = color[:1] + color[:0:-1]
    if normals is not None:
        normals = [local(n) for n in normals[:1]+normals[:0:-1]]
    foundry.face(points, color, mat, smooth=smooth, normals=normals)


def band(a, b, color, mat=EARTH, smooth=False, closed=True):
    for i in range(len(a) if closed else len(a) - 1):
        j = (i + 1) % len(a)
        c = color(i) if callable(color) else color
        face([a[i], a[j], b[j], b[i]], c, mat, smooth)


def rim(x, z, h, r, n=10, angle=0):
    return [(x + r * cos(angle + tau * i / n), z + r * sin(angle + tau * i / n), h)
            for i in range(n)]


def lathe(x, z, rows, n=8, angle=0, cap=True, bottom=False):
    last = old = prev = None
    for i, (h, r, c, *finish) in enumerate(rows):
        mat = finish[0] if finish else EARTH
        ring = foundry.circle(x, -z, h, r, n, -angle)
        if i:
            edge = old if prev == mat else c
            foundry.link(last, ring, [edge, edge, c, c], mat, True)
        elif bottom:
            foundry.face(ring[::-1], c, mat)
        last, old, prev = ring, c, mat
    if cap:
        foundry.face(last, old, prev)


def block(x, z, h, w, d, rise, color, mat=EARTH, bevel=0, angle=0, bottom=False):
    if not bevel and min(w, d) < 0.36:
        # Narrow mullions have a continuous rounded edge, with the hard
        # cut on the end grain. Share that edge across the four sides.
        foot = foundry.rect(x, -z, h, w, d, 0, -angle)
        head = foundry.rect(x, -z, h + rise, w, d, 0, -angle)
        low = tone(color, 0.72)
        foundry.link(foot, head, [low, low, color, color], mat, smooth=True)
        foundry.face(head, color, mat)
        if bottom:
            foundry.face(foot[::-1], low, mat)
        return
    foundry.block(x, -z, h, w, d, rise, color, mat, bevel, -angle, bottom)


def beam(a, b, width, color, mat=EARTH, n=5, tip=None, caps=False):
    foundry.rod(local(a), local(b), width, color, mat, n, tip, caps)


def hoop(x, z, h, r, thickness, color, angle=0, mat=METAL, n=14):
    foundry.loop(x, -z, h, r, thickness, color, -angle, mat, n)


def stone(x, z, h, radii, color, n=6, mat=EARTH):
    foundry.boulder(x, -z, h, radii, color, n, mat)


def gem(x, z, h, size, color, mat=LEY, n=5):
    foundry.gem(x, -z, h, size, color, mat, n)


def bell(x, z, h, s):
    foundry.bell(x, -z, h, s)


def stripe(x, z, h, inner, outer, color, mat=EARTH, n=32):
    band(rim(x, z, h, outer, n), rim(x, z, h, inner, n), color, mat)


def frame(x, z, angle):
    u, v = cos(angle), sin(angle)

    def at(a, b, h):
        return x + a * u - b * v, z + a * v + b * u, h

    return at
