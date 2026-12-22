"""Small indexed meshes for the colored scene loader. Points use (east, south, up) in mm."""

import itertools
from collections import defaultdict
from contextlib import contextmanager
from functools import lru_cache
from math import cos, radians, sin, tau

from mathutils import Matrix, Vector

# Each entry shares one PBR draw per part. Values are sRGB here, linear in the BIN.
INK, SHALE, BLUE, SEA, TEAL, MINT = "182032", "324353", "285980", "095364", "12847d", "83e5c4"
PLUM, WINE, RED, POPPY, PUMPKIN = "452339", "82233b", "b8323c", "ea5543", "e79039"
WALNUT, ROSEWOOD, OAK, CEDAR, HONEY = "3b2026", "5a2c28", "804025", "a3572c", "c8763a"
UMBER, CLAY, SAND, STONE, IVORY, PAPER = "694735", "9e7155", "c59b72", "dfc299", "ffe3af", "fff0cf"
GILT, BRASS, BRONZE, GLEAM, STEEL = "me8a143", "mb46727", "m854129", "mffdb83", "m9bbeca"
FIRE, FLAME, ICE, AMBER, RUBY, LAPIS = "fffb748", "sff7626", "a50feef", "pffd985", "re94c47", "b3da3fd"
FINISHES = {
    "": 0,
    "m": 1,
    "f": 2,
    "a": 3,
    # Additional leaded glass colours, independent of the exterior's water materials.
    "s": 7,
    "p": 8,
    "r": 9,
    "b": 10,
}
GLASS = [
    ("Embers", [1.0, 0.084, 0.008]),
    ("Amber", [1.0, 0.57, 0.15]),
    ("Garnet", [0.64, 0.04, 0.025]),
    ("Lapis", [0.025, 0.24, 0.69]),
]
GROUPS = defaultdict(lambda: defaultdict(list))
MODEL = Matrix.Identity(4)
PART = "Interior_Shrine"
ZERO = (0, 0, 0)


@contextmanager
def local(at=ZERO, yaw=0, part=None, scale=1, rotation=None):
    """Build about a fixture origin or batch several fixtures for one draw."""
    global MODEL, PART
    saved = MODEL, PART
    turn = rotation if rotation is not None else Matrix.Rotation(radians(yaw), 4, "Z")
    MODEL = MODEL @ Matrix.Translation(Vector(at)) @ turn @ Matrix.Scale(scale, 4)
    if part:
        PART = part
    try:
        yield
    finally:
        MODEL, PART = saved


@lru_cache(None)
def pigment(code):
    finish = FINISHES[code[:-6]]
    rgb = tuple((c / 255.0) ** 2.2 * 255 for c in bytes.fromhex(code[-6:]))
    return finish, rgb


def basis(p):
    return p.x, p.z, p.y


def face(points, color, outward=None, normals=None):
    """Triangulate a convex facet, correcting the winding for glTF's Y-up frame."""
    pts = [MODEL @ Vector(p) for p in points]
    normal = (pts[1] - pts[0]).cross(pts[2] - pts[0]).normalized()
    assert normal.length_squared > 0.9, (PART, points)
    rot = MODEL.to_3x3()
    flip = outward is not None and normal.dot(rot @ Vector(outward)) < 0
    if flip:
        normal.negate()
    mat, rgb = pigment(color)
    verts = []
    for i, p in enumerate(pts):
        n = normal if normals is None else (rot @ Vector(normals[i])).normalized()
        # A little baked bounce under the ledges and hand-painted variation.
        value = 0.93 + 0.07 * n.z + 0.032 * sin(0.0019 * p.z + 0.0021 * p.x + 0.0036 * p.y)
        dye = tuple(min(255, round(c * value)) for c in rgb)
        verts.append((tuple(v * 0.001 for v in basis(p)), tuple(round(v, 5) for v in basis(n)), dye))
    out = GROUPS[PART][mat]
    for i in range(1, len(pts) - 1):
        out.extend((verts[0], verts[i], verts[i + 1]) if flip else (verts[0], verts[i + 1], verts[i]))


def rect(w, d, cut=0):
    a, b = w / 2, d / 2
    if not cut:
        return [(-a, -b), (a, -b), (a, b), (-a, b)]
    return [
        (-a + cut, -b),
        (a - cut, -b),
        (a, -b + cut),
        (a, b - cut),
        (a - cut, b),
        (-a + cut, b),
        (-a, b - cut),
        (-a, -b + cut),
    ]


def plate(p, w, d, color, cut=0, yaw=0):
    with local(p, yaw):
        face([(x, z, 0) for x, z in rect(w, d, cut)], color)


def loft(rows, color, caps=True):
    """Join CCW horizontal profiles from bottom to top."""
    if caps:
        face(rows[0][::-1], color[0] if isinstance(color, list) else color)
    for k, (bottom, top) in enumerate(itertools.pairwise(rows)):
        for i in range(len(bottom)):
            mat = color[k] if isinstance(color, list) else color
            face([bottom[i - 1], bottom[i], top[i], top[i - 1]], mat)
    if caps:
        face(rows[-1], color[-1] if isinstance(color, list) else color)


def box(p, size, color, cut=0, yaw=0, caps=True):
    w, d, h = size
    assert min(size) > 0 and min(w, d) > 2 * cut
    with local(p, yaw):
        loft([[(x, z, y) for x, z in rect(w, d, cut)] for y in (-h / 2, h / 2)], color, caps)


def post(p, profile, color, sides=8, phase=0.5, caps=True):
    with local(p):
        ring = [(cos(tau * (i + phase) / sides), sin(tau * (i + phase) / sides)) for i in range(sides)]
        rows = [[(x * r, z * r, y) for x, z in ring] for y, r in profile]
        loft(rows, color, caps)


def align(axis):
    return Vector((0, 0, 1)).rotation_difference(Vector(axis)).to_matrix().to_4x4()


def beam(a, b, w, d, color, caps=True):
    v = Vector(b) - Vector(a)
    with local(Vector(a) + v * 0.5, rotation=align(v)):
        box(ZERO, (w, d, v.length), color, caps=caps)


def rod(a, b, radius, color, sides=6, caps=True):
    v = Vector(b) - Vector(a)
    with local(a, rotation=align(v)):
        post(ZERO, [(0, radius), (v.length, radius)], color, sides, caps=caps)


def medallion(p, r, color, sides=16, axis=(0, 1, 0)):
    with local(p, rotation=align(axis)):
        face([(r * cos(i * tau / sides), r * sin(i * tau / sides), 0) for i in range(sides)], color)


def band(p, r, width, color, n=24, axis=(0, 0, 1), arc=tau):
    with local(p, rotation=align(axis)):
        for i in range(n):
            a, b = arc * i / n, arc * (i + 1) / n
            face([(t * cos(u), t * sin(u), 0) for t, u in [(r - width, a), (r, a), (r, b), (r - width, b)]], color)


def jewel(p, w, d, h, color):
    with local(p):
        ring = [(w, 0, 0), (0, d, 0), (-w, 0, 0), (0, -d, 0)]
        for i in range(4):
            face([ring[i - 1], ring[i], (0, 0, h)], color)
            face([ring[i], ring[i - 1], (0, 0, -h)], color)


def plaque(x, z, h, points, color):
    """Thin metal and cloth surface on the south face of a wall."""
    face([(x + a, z, h + b) for a, b in points], color, (0, 1, 0))


def star(p, radius, petals, colors, axis=(0, 1, 0), inner=0.38, relief=10):
    with local(p, rotation=align(axis)):
        for i in range(2 * petals):
            a, b = tau * i / (2 * petals), tau * (i + 1) / (2 * petals)
            lo, hi = (inner, 1) if i % 2 else (1, inner)
            face(
                [
                    (0, 0, relief),
                    (radius * lo * cos(a), radius * lo * sin(a), 0),
                    (radius * hi * cos(b), radius * hi * sin(b), 0),
                ],
                colors[i % len(colors)],
            )


def instance(p, yaw=0, scale=1):
    """Convert a local horizontal fixture placement to a glTF transform."""
    a = radians(yaw) / 2
    x, z, y = p
    node = {"translation": [x * 0.001, y * 0.001, z * 0.001]}
    if yaw:
        node["rotation"] = [0, -sin(a), 0, cos(a)]
    if scale != 1:
        node["scale"] = [scale] * 3
    return node
