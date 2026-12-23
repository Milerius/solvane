"""Small glTF reader for the packed, unskinned exterior primitives used by the game."""

from dataclasses import dataclass
import json
from math import isfinite
import struct

from .layout import CHUNKS

PIGMENTS = ["Earth", "Enamel", "Honey", "Aether", "Brook", "Cascade", "Foam"]
ANIMATED = [
    {"Anim_Canopy", "Anim_Pond", "Anim_Waterfall", "Anim_Koi_0", "Anim_Koi_1", "Anim_Runes", "Anim_Lanterns"},
    {"Anim_Solmere_Water", "Anim_Solmere_Foliage", "Anim_Solmere_Lanterns", "Anim_Solmere_Runes"},
    {"Anim_Aethel_Canopy", "Anim_Aethel_Spring", "Anim_Aethel_Monolith_0", "Anim_Aethel_Monolith_1",
     "Anim_Aethel_Runes", "Anim_Aethel_Lanterns"},
]
# These names select the existing scene modes and material families, including
# the split between dressed stone, ordinary rock, cedar, bark and foliage.
SURFACES = [
    {"Env_Island", "Env_Bridge", "Env_Archway", "Env_Shrine", "Env_OakTrunk", "Env_FoliageStatic"},
    {"Bridge_Valdoria_Solmere", "Reef", "Ferry_Quay", "Bell_Tower", "Abbey_Masonry", "Whispering_Grove",
     "Abbey_Terrace", "Sea_Arch_Bridge", "Solmere_Waystone_Arch", "Drowned_Colonnade", "Cove_Mooring",
     "Stone_Parapets"},
    {"Forest_Floor", "Redwood", "Tower_Joinery", "Bridge_Valdoria_Aethelwood", "Eastern_Cove_Timber_Pier",
     "Watchtower_Terrace", "Root_Arch", "Suspension_Roots", "Ritual_Circle", "Spring_Basin", "Cove_Mooring",
     "Aethelwood_Waystone_Arch", "Env_FoliageStatic"},
]


@dataclass
class Primitive:
    name: str
    material: int
    vertices: list
    normals: list
    colors: list
    faces: list
    spans: list

    def triangles(self, start=0, size=None):
        rows = self.faces if size is None else self.faces[start:start + size]
        for a, b, c in rows:
            yield self.vertices[a], self.vertices[b], self.vertices[c]


class Scene:
    def __init__(self, path):
        raw = path.read_bytes()
        self.size = len(raw)
        magic, version, length, n, tag = struct.unpack_from("<4sIII4s", raw)
        assert (magic, version, length, tag) == (b"glTF", 2, self.size, b"JSON")
        self.doc = json.loads(raw[20:20 + n])
        size, tag = struct.unpack_from("<I4s", raw, 20 + n)
        self.blob = memoryview(raw)[28 + n:]
        assert tag == b"BIN\0" and size == len(self.blob) == self.doc["buffers"][0]["byteLength"]
        self.nodes = self.doc["nodes"]
        self.roots = [self.nodes[i] for i in self.doc["scenes"][self.doc["scene"]]["nodes"]]

    def stream(self, i, code, kind, fmt):
        accessor = self.doc["accessors"][i]
        view = self.doc["bufferViews"][accessor["bufferView"]]
        start = view.get("byteOffset", 0)
        n = struct.calcsize(fmt) * accessor["count"]
        assert view["buffer"] == 0 and view["byteLength"] == n and start + n <= len(self.blob)
        assert "byteStride" not in view and accessor.get("byteOffset", 0) == 0 and start % 4 == 0
        assert (accessor["componentType"], accessor["type"]) == (code, kind)
        assert accessor.get("normalized", False) == (code == 5121)
        return list(struct.iter_unpack(fmt, self.blob[start:start + n]))

    def decode(self, name, p, offset):
        a = p["attributes"]
        assert p.get("mode", 4) == 4 and a.keys() == {"POSITION", "NORMAL", "COLOR_0"}
        vertices = self.stream(a["POSITION"], 5126, "VEC3", "<3f")
        normals = self.stream(a["NORMAL"], 5126, "VEC3", "<3f")
        colors = self.stream(a["COLOR_0"], 5121, "VEC4", "<4B")
        ids = [i for i, in self.stream(p["indices"], 5123, "SCALAR", "<H")]
        assert 0 < len(vertices) == len(colors) == len(normals) < 65536
        assert len(ids) % 3 == 0 and max(ids) < len(vertices)
        assert all(isfinite(x + y + z) for x, y, z in vertices)
        assert all(0.998 <= x*x + y*y + z*z <= 1.002 for x, y, z in normals)
        dx, dy, dz = offset
        world = [(x + dx, y + dy, z + dz) for x, y, z in vertices]
        faces = list(zip(ids[::3], ids[1::3], ids[2::3]))
        return Primitive(name, p["material"], world, normals, colors, faces, p.get("extras", {}).get("spans", []))

    def primitives(self, include=lambda name: True):
        def walk(node, parent):
            assert not set(node).intersection(("matrix", "scale", "rotation")), node["name"]
            offset = tuple(a + b for a, b in zip(parent, node.get("translation", [0, 0, 0])))
            if "mesh" in node:
                mesh = self.doc["meshes"][node["mesh"]]
                if not node["name"].startswith("Entrance_"):
                    assert mesh["name"] == node["name"], (node["name"], mesh["name"])
                for p in mesh["primitives"]:
                    yield self.decode(node["name"], p, offset)
            for i in node.get("children", []):
                yield from walk(self.nodes[i], offset)
        for node in self.roots:
            if not node["name"].startswith("Hero_") and include(node["name"]):
                yield from walk(node, (0, 0, 0))

    def verify(self, r):
        assert self.size <= 3_500_000, (CHUNKS[r], self.size)
        mats = self.doc["materials"]
        assert [m["name"] for m in mats] == PIGMENTS
        assert [i for i, m in enumerate(mats) if m["alphaMode"] == "BLEND"] == [4, 5]
        assert "images" not in self.doc
        labels = [n["name"] for n in self.roots if not n["name"].startswith("Hero_")]
        assert len(set(labels)) == len(labels) and set(labels) == ANIMATED[r] | SURFACES[r]
        if r == 0:
            assert len(self.nodes) == 30 and len(self.doc["meshes"]) == 28
            assert sum(len(m["primitives"]) for m in self.doc["meshes"]) == 66
        batches = list(self.primitives())
        assert len(batches) <= 32 and len({(p.name, p.material) for p in batches}) == len(batches)
        for p in batches:
            assert 0 <= p.material <= 6 and all(c[3] == 255 for c in p.colors), p.name
            if p.name in SURFACES[r]:
                assert any(q.name == p.name and q.material == 0 for q in batches), p.name
        count = sum(len(p.faces) for p in batches)
        print(f"{CHUNKS[r]} {self.size} bytes, {len(batches)} live primitives, {count} triangles")
        return batches
