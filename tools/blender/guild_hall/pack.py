"""Preserve the transit subtrees byte for byte. Replace only the interior."""

import json
import struct
from collections import Counter

import bpy
from build_dawnbreak_cast import Pack

from .layout import HEARTH, RUNTIME
from .mesh import GLASS, GROUPS

OUTPUT = RUNTIME / "transit_and_interior.glb"
ROOT = "Interior_Shrine"
FIRE = "Anim_Interior_Fire"
TABLE = "Continent_Map_Table"


def read(path):
    data = path.read_bytes()
    end = 20 + struct.unpack_from("<I", data, 12)[0]
    return json.loads(data[20:end]), data[end + 8 :]


def gltf(doc, binary):
    doc["buffers"] = [{"byteLength": len(binary)}]
    tree = json.dumps(doc, separators=(",", ":")).encode()
    tree += b" " * (-len(tree) % 4)
    size = 28 + len(tree) + len(binary)
    return (
        struct.pack("<4sIII4s", b"glTF", 2, size, len(tree), b"JSON")
        + tree
        + struct.pack("<I4s", len(binary), b"BIN\0")
        + binary
    )


class Hall(Pack):
    """The shipped pack ends with the hall and its direct children."""

    def __init__(self):
        doc, blob = read(OUTPUT)
        self.doc, self.nodes = doc, doc["nodes"]
        self.roots = doc["scenes"][doc["scene"]]["nodes"]
        i = self.roots.pop()
        assert self.nodes[i]["name"] == ROOT
        assert set(self.nodes[i]["children"]) == set(range(i + 1, len(self.nodes)))
        first_mesh = self.nodes[i]["mesh"]
        assert all(n["mesh"] < first_mesh for n in self.nodes[:i])
        del self.nodes[i:]
        del doc["meshes"][first_mesh:]
        kept = [p for mesh in doc["meshes"] for p in mesh["primitives"]]
        last = max(max(p["indices"], *p["attributes"].values()) for p in kept)
        del doc["accessors"][last + 1 :]
        view = 1 + max(a["bufferView"] for a in doc["accessors"])
        self.binary = bytearray(blob[: doc["bufferViews"][view]["byteOffset"]])
        del doc["bufferViews"][view:]
        finishes = ["Earth", "Enamel", "Honey", "Aether", "Brook", "Cascade", "Foam"]
        assert [m["name"] for m in doc["materials"][: len(finishes)]] == finishes
        del doc["materials"][len(finishes) :]
        for name, glow in GLASS:
            finish = {"metallicFactor": 0.15, "roughnessFactor": 0.24, "baseColorFactor": [1, 1, 1, 1]}
            doc["materials"].append(
                {"name": name, "pbrMetallicRoughness": finish, "doubleSided": True, "emissiveFactor": glow}
            )
        doc["asset"]["generator"] = "Solvane / Guild Hall v2 / Blender " + bpy.app.version_string
        self.hall = self.node(ROOT)
        self.roots.append(self.hall)
        self.counts = Counter()

    def add_mesh(self, name, pivot):
        primitives = []
        for mat, corners in sorted(GROUPS[name].items()):
            # Share the corner only across faces with the same crease and dye.
            unique = {}
            indices = [unique.setdefault(v, len(unique)) for v in corners]
            assert len(unique) < 65536
            positions = [[v - t for v, t in zip(p, pivot)] for p, _, _ in unique]
            attr = {
                "POSITION": self.accessor(positions, "VEC3", bounds=True),
                "NORMAL": self.accessor([n for _, n, _ in unique], "VEC3"),
                "COLOR_0": self.accessor([(*c, 255) for _, _, c in unique], "VEC4", 5121, True),
            }
            primitives.append(
                {"attributes": attr, "material": mat, "indices": self.accessor(indices, "SCALAR", 5123)}
            )
            self.counts[name] += len(indices) // 3
        i = len(self.doc["meshes"])
        self.doc["meshes"].append({"name": name, "primitives": primitives})
        return i

    def assemble(self, instances):
        assert GROUPS[ROOT] and GROUPS[FIRE] and GROUPS[TABLE]
        for name in GROUPS:
            pivot = (0, 0.35, HEARTH[2] / 1000) if name == FIRE else (0, 0, 0)
            mesh = self.add_mesh(name, pivot)
            if name == ROOT:
                self.nodes[self.hall]["mesh"] = mesh
            elif name in instances:
                for i, transform in enumerate(instances[name]):
                    self.node(f"{name}_{i + 1:02}", self.hall, mesh=mesh, **transform)
                self.counts[name] *= len(instances[name])
            else:
                self.node(name, self.hall, translation=pivot, mesh=mesh)
        binary = gltf(self.doc, self.binary)
        print("Guild triangles", dict(self.counts))
        print("Guild total", self.counts.total(), "triangles", len(self.nodes) - self.hall, "nodes")
        print("Transit + hall", len(binary), "bytes")
        return binary
