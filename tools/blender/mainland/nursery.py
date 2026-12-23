"""Dress the rigid garden kit. The artist's root pivots, branches and atlas stay in place."""

from collections import defaultdict
from copy import deepcopy
from math import cos, sin, tau
from random import Random

import bpy
import numpy as np
from mathutils import Vector

from build_dawnbreak_cast import Pack
from guild_hall.pack import gltf, read
from . import limestone

CHART = ("POSITION", "NORMAL", "TANGENT", "TEXCOORD_0")
UP = Vector((0, 1, 0))
ORIGIN = Vector((0, 0, 0))
NAMES = (
    "SunOak",
    "Cypress",
    "AmberMaple",
    "FloweringShrub",
    "WildGrassTuft",
    "MossBoulder",
    "WaterLilyCluster",
    "ReedCluster",
)


def stream(doc, data, i):
    a = doc["accessors"][i]
    v = doc["bufferViews"][a["bufferView"]]
    dtype = {5123: "<u2", 5126: "<f4"}[a["componentType"]]
    raw = memoryview(data)[v["byteOffset"] :][: v["byteLength"]]
    return np.frombuffer(raw, dtype).reshape(a["count"], -1).tolist()


def vertex(p, n, uv):
    # Tangents depend on the complete group of incident triangles.
    return tuple(p), tuple(n.normalized()), None, uv


class Branch:
    """One indexed material. The planted fringe can be regenerated independently."""

    def __init__(self, doc, data, prim, replace):
        self.rows, self.faces = [], []
        self.cut = None
        if replace:
            return
        attrs = (stream(doc, data, prim["attributes"][name]) for name in CHART)
        self.rows = list(zip(*attrs))
        idx = [i for (i,) in stream(doc, data, prim["indices"])]
        self.faces = list(zip(idx[::3], idx[1::3], idx[2::3]))
        if cut := prim.get("extras", {}).get("skirtStart"):
            del self.rows[cut[0] :]
            del self.faces[cut[1] :]

    def patch(self, points, uv, normal=None):
        p, q, r = points[:3]
        n = normal if normal is not None else (q - p).cross(r - p)
        start = len(self.rows)
        self.rows.extend(vertex(v, n, st) for v, st in zip(points, uv))
        for i in range(2, len(points)):
            self.faces.append((start, start + i - 1, start + i))

    def frame(self):
        """Rebuild the tangent frames around the curved veins and cap seams."""
        xyz, directions, _, chart = zip(*self.rows)
        positions, normals, uv = (np.asarray(column, dtype=np.float64) for column in (xyz, directions, chart))
        assert np.allclose(np.linalg.norm(normals, axis=1), 1.0, atol=1e-5)
        triangles = np.asarray(self.faces)
        a, b, c = triangles.T
        v, w = positions[b] - positions[a], positions[c] - positions[a]
        s, t = uv[b] - uv[a], uv[c] - uv[a]
        handed = np.sign(s[:, 0] * t[:, 1] - s[:, 1] * t[:, 0])[:, None]
        du = (v * t[:, 1:] - w * s[:, 1:]) * handed
        dv = (w * s[:, :1] - v * t[:, :1]) * handed
        tangent, bitangent = np.zeros_like(positions), np.zeros_like(positions)
        for indices in triangles.T:
            np.add.at(tangent, indices, du)
            np.add.at(bitangent, indices, dv)
        tangent -= normals * (normals * tangent).sum(axis=1, keepdims=True)
        length = np.linalg.norm(tangent, axis=1)
        for i in np.flatnonzero(length < 1e-10):
            tangent[i] = Vector(normals[i]).orthogonal()
        tangent /= np.linalg.norm(tangent, axis=1, keepdims=True)
        assert np.isfinite(tangent).all() and np.max(np.abs((tangent * normals).sum(axis=1))) < 1e-4
        sign = np.where((np.cross(normals, tangent) * bitangent).sum(axis=1) < 0, -1, 1)
        self.rows = list(zip(positions, normals, np.column_stack((tangent, sign)), uv))

    def store(self, pack, material):
        assert self.rows and len(self.rows) < 65536
        attrs = {}
        for key, values in zip(CHART, zip(*self.rows)):
            attrs[key] = pack.accessor(values, "VEC" + str(len(values[0])), bounds=key == "POSITION")
        idx = pack.accessor([v for face in self.faces for v in face], "SCALAR", 5123)
        p = {"attributes": attrs, "indices": idx, "material": material}
        if self.cut:
            p["extras"] = {"skirtStart": self.cut}
        return p


def shoots(faces):
    """Split at the original UV seams so a leaf can inherit its nearest branch light."""
    edges = defaultdict(set)
    for i, j, k in faces:
        edges[i].update((j, k))
        edges[j].update((k, i))
        edges[k].update((i, j))
    seen = set()
    for start in edges:
        if start in seen:
            continue
        found = [start]
        seen.add(start)
        for i in found:
            for j in edges[i] - seen:
                seen.add(j)
                found.append(j)
        yield sorted(found)


def crown(branch, species):
    # The painted atlas uses the last strip for the leafy masses. The thin
    # terminal leaves occupy the next row above the two bark charts.
    reach = (2.92, 2.45, 2.69, 0.36)[species]
    center = UP * reach
    row = branch.rows
    groups = []
    for ids in shoots(branch.faces):
        u, v = row[ids[0]][3]
        if v < 0.798 and not (0.353 < v < 0.516 and u > 0.41):
            continue
        corners = ids[:4] if len(ids) == 5 else ids
        points = [Vector(row[i][0]) for i in corners]
        groups.append((ids, sum(points, ORIGIN) / len(points), v >= 0.798))
    cores = [q for ids, q, mass in groups if mass]
    ribs = {}
    for ids, q, mass in groups:
        bud = q if mass else min(cores, key=lambda a: (a - q).length_squared, default=center)
        for i in ids[:4] if len(ids) == 5 else ids:
            position, _, _, uv = row[i]
            p = Vector(position)
            local, outer = p - bud, p - center
            local.y *= 1.52 if species != 1 else 0.54
            outer.y *= 1.18 if species != 1 else 0.16
            n = (0.57 * outer.normalized() + 0.43 * local.normalized() + UP * 0.113).normalized()
            if mass:
                sky = min(1.0, max(0.0, 0.41 + 0.34 * n.y + 0.21 * (p.y / reach - 1)))
                uv = (uv[0], (0.987 - 0.172 * sky) if species != 1 else (0.983 - 0.16 * sky))
            row[i] = vertex(p, n, uv)
        if len(ids) == 4:
            for i in ids:
                ribs[i] = tuple(ids)
    if ribs:
        fold(branch, ribs)


def fold(branch, ribs):
    """Replace the two flat triangles of each terminal leaf with a convex folded fan."""
    edges = defaultdict(dict)
    keep = []
    for a, b, c in branch.faces:
        if a not in ribs:
            keep.append((a, b, c))
            continue
        rim = edges[ribs[a]]
        for i, j in ((a, b), (b, c), (c, a)):
            if (j, i) in rim:
                del rim[j, i]
            else:
                rim[i, j] = True
    for ids, rim in edges.items():
        assert len(rim) == 4
        points, normals, _, uv = zip(*(branch.rows[i] for i in ids))
        p = sum(map(Vector, points), ORIGIN) / 4
        d = sum(map(Vector, normals), ORIGIN).normalized()
        rib = p + d * (0.21 * max((Vector(a) - p).length for a in points))
        mid = tuple(sum(axis) / 4 for axis in zip(*uv))
        k = len(branch.rows)
        branch.rows.append(vertex(rib, d, mid))
        keep.extend((i, j, k) for i, j in rim)
    branch.faces = keep


def outcrop(batch, centre, radii, seed, pebble=False):
    """Map the atlas limestone swatch across individual cleaved stone faces."""
    for face in limestone.faces(seed, 6 if pebble else 9, pebble):
        points = [centre + Vector((x * radii[0], h * radii[1], -z * radii[2])) for (x, z, h), _ in face]
        a, b, c = points[:3]
        n = (b - a).cross(c - a).normalized()
        uv = []
        light = min(1.0, sum(sum(rgb) for p, rgb in face) / len(face))
        # Raking faces sample the stone band, cap facets the olive swatch.
        # Keep a complete two-dimensional chart on the near-horizontal lips.
        for (x, z, h), rgb in face:
            if abs(n.y) > max(abs(n.x), abs(n.z)):
                u = 0.611 + 0.101 * x
                lit = n.y > 0 and h > 0.51
                v = (0.582 if lit else 0.761 - 0.09 * light) + (0.063 if lit else 0.079) * z
            else:
                u = 0.602 + (0.091 * x if abs(n.x) < abs(n.z) else 0.091 * z)
                v = 0.761 - 0.157 * h + 0.012 * x + 0.012 * z
            uv.append((max(0.476, min(0.738, u)), max(0.535, min(0.787, v))))
        batch.patch(points, uv)


def sprig(batch, p, angle, size, flower=False):
    elevation = 0.66 + 0.19 * sin(13 * angle + 31 * size)
    axis = Vector((cos(angle), elevation, sin(angle)))
    span = Vector((-axis.z, 0, axis.x)) * size * 0.29
    middle = p + axis * size * 0.55 + UP * size * (0.19 + 0.083 * cos(angle * 4.12))
    tip = p + axis * size
    u, v = (0.161, 0.261) if flower else (0.462, 0.433)
    uv = [(u, v + 0.072), (u - 0.039, v), (u, v - 0.072), (u + 0.039, v)]
    # Each leaf has a distinct tilt, with the two edges folded above the vein.
    left, right = middle + span, middle - span
    n = (UP + axis * 0.48).normalized()
    batch.patch([p, left, tip], uv[:3], (n + span * 3).normalized())
    batch.patch([p, tip, right], [uv[0], uv[2], uv[3]], (n - span * 3).normalized())


def skirt(batch, radius, seed):
    rng = Random(seed)
    for i in range(12):
        a = i * 2.4 + rng.uniform(-0.28, 0.28) + seed * 0.726
        p = Vector((cos(a), 0, sin(a))) * radius * rng.uniform(0.72, 1.0)
        if i % 4 == 2:
            outcrop(batch, p, (0.103, 0.091, 0.064), i + seed, True)
        for j in range(7):
            sprig(batch, p, a + 2.4 * j, rng.uniform(0.122, 0.264))


def rock(parts):
    stone, leaf, flower = parts
    outcrop(stone, Vector((-0.14, 0, -0.096)), (0.60, 0.914, 0.51), 258)
    outcrop(stone, Vector((0.328, 0, 0.156)), (0.38, 0.447, 0.34), 519)
    outcrop(stone, Vector((-0.374, 0, 0.365)), (0.22, 0.207, 0.17), 310, True)
    skirt(stone, 0.63, 72)
    for i in range(6):
        a = 1.64 + i * 0.18
        p = Vector((cos(a), 0, sin(a))) * 0.49
        for j in range(4):
            sprig(leaf, p, a + 1.63 * j, 0.212 + 0.06 * sin(i))
        stem = p + UP * 0.19
        leaf.patch([p, p + Vector((0.018, 0, 0.002 * i)), stem], [(0.368, 0.34), (0.38, 0.34), (0.374, 0.193)])
        for j in range(5):
            sprig(flower, stem, j * tau / 5 + i, 0.044, True)


def export(source, output):
    """Preserve the embedded atlas, casts and eight species in runtime order."""
    doc, data = read(source)
    assert [n["name"] for n in doc["nodes"]] == ["Nat_" + n for n in NAMES]
    assert [v["bufferView"] for v in doc["images"]] == [0, 1, 2]
    pack = Pack()
    pack.doc = deepcopy(doc)
    pack.doc["asset"]["generator"] = "Solvane / Garden of the amber spring / Blender " + bpy.app.version_string
    for material, color in zip(pack.doc["materials"], [(0.62, 0.77, 0.87), (0.74, 0.82, 0.76)]):
        material["pbrMetallicRoughness"]["baseColorFactor"] = [*color, 1]
    pack.binary = bytearray(data[: doc["bufferViews"][3]["byteOffset"]])
    del pack.doc["bufferViews"][3:]
    pack.doc["accessors"] = []
    for i, mesh in enumerate(doc["meshes"]):
        assert [p["material"] for p in mesh["primitives"]] == [0, 1, 2]
        parts = [Branch(doc, data, p, i == 5) for p in mesh["primitives"]]
        if i < 4:
            for branch in parts[:2]:
                crown(branch, i)
            trunk = parts[0]
            trunk.cut = (len(trunk.rows), len(trunk.faces))
            skirt(trunk, (0.55, 0.28, 0.52, 0.43)[i], 391 + i)
        if i == 5:
            rock(parts)
        if i < 4 or i == 5:
            for part in parts:
                part.frame()
        pack.doc["meshes"][i]["primitives"] = [part.store(pack, j) for j, part in enumerate(parts)]
    result = gltf(pack.doc, pack.binary)
    output.write_bytes(result)
    print(output.name, len(result), "bytes, 8 rigid plants, 3 original embedded maps")
