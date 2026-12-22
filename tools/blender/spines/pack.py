"""One indexed primitive per batch. Reuse the same two leaves at each hinge."""

from collections import Counter
import gzip

import bpy
from build_dawnbreak_cast import Pack
from guild_hall.mesh import GROUPS, ZERO
from guild_hall.pack import Hall, gltf
from .layout import GATES, EXIT, STELE, PORTALS, SIGNS

MATERIALS = [
    ("Sea Limestone", 0.78, 0.05, None),
    ("Salt Bronze", 0.39, 0.62, None),
    ("Embroidered Linen", 0.86, 0, None),
    ("Amber Flame", 0.32, 0.03, [1, 0.31, 0.038]),
    ("Luminous Inlay", 0.21, 0.22, [0.31, 1, 0.71]),
    ("Brine", 0.27, 0.08, None),
    ("Travertine", 0.68, 0.06, None),
    ("Sea Stack", 0.79, 0.04, None),
]


def material(name, rough, metal, emission):
    result = dict(
        name=name,
        doubleSided=True,
        pbrMetallicRoughness=dict(
            baseColorFactor=[1, 1, 1, 1], roughnessFactor=rough, metallicFactor=metal
        ),
    )
    if emission:
        result["emissiveFactor"] = emission
    return result


def surface(key):
    if key.endswith("_Fire") or key == "Sconce_Flames":
        return 3
    if key.endswith("_Flags") or key == "Spine_Pennants":
        return 2
    if key in ("Resonant_Bell", "Bronze_Leaf", "Iron_Leaf", "Zenith_Oculus", "Relic_Coffer"):
        return 1
    if key in ("Tidal_Horizon", "Tier_Ring"):
        return 5 if key == "Tidal_Horizon" else 4
    if key in ("Sea_Cliffs", "South_Foreground"):
        return 7
    if key == "Spine_Pavement":
        return 6
    return 0


def group_static(meta):
    """Keep authoring pivots and index ranges, bake their static surfaces once."""
    parts = {c["name"]: c["translation"] for c in meta["chambers"]}
    parts.update(
        Gallery_Rise=ZERO, Sanctum_Bridge=ZERO, South_Entry_Arch=meta["sockets"]["South_Entry_Arch"]
    )
    ranges = {}
    for name, pos in parts.items():
        dest = "Cloister_Masonry" if name == "South_Entry_Arch" else "Spine_Pavement"
        vertices = GROUPS[dest][0]
        corners = GROUPS.pop(name)[0]
        ranges[name] = dict(batch=dest, first_index=len(vertices), count=len(corners))
        for p, n, dye in corners:
            vertices.append((tuple(a + b for a, b in zip(p, pos)), n, dye))
    return ranges


class Spine(Pack):
    def __init__(self, title, meta=None):
        super().__init__()
        self.title = title
        self.roots = []
        self.counts = Counter()
        self.doc.update(
            materials=[material(*m) for m in MATERIALS],
            scene=0,
            scenes=[dict(name=title, nodes=self.roots)],
        )
        self.doc["asset"]["generator"] = "Solvane / Coast / Blender " + bpy.app.version_string
        self.ranges = group_static(meta) if meta else {}
        self.meshes = {}
        for name in GROUPS:
            assert list(GROUPS[name]) == [0]
            m = Hall.add_mesh(self, name, ZERO)
            self.meshes[name] = m
            self.doc["meshes"][m]["primitives"][0]["material"] = surface(name)

    def put(self, name, p=ZERO, key=None, parent=None, **extra):
        if name in self.ranges:
            node = self.node(name, parent, translation=p, extras=self.ranges[name])
        else:
            node = self.node(name, parent, mesh=self.meshes[key or name], translation=p, **extra)
        if parent is None:
            self.roots.append(node)
        return node

    def doors(self, name, pivot, width, base, exit_door=False):
        root = self.node(name, translation=pivot, extras={"duration_ms": 1100, "angle": 98})
        self.roots.append(root)
        for s, suffix in zip(SIGNS, ["_L", "_R"]):
            rot = [0, 0, 0, 1] if s < 0 else [0, 1, 0, 0]
            self.put(
                name + suffix,
                [s * width / 2, round(base - pivot[1], 3), 0],
                "Bronze_Leaf" if exit_door else "Iron_Leaf",
                root,
                rotation=rot,
                scale=[width / 3, 1, 1],
            )

    def dungeon(self, meta):
        for chamber in meta["chambers"]:
            self.put(chamber["name"], chamber["translation"])
        for name in [
            "Gallery_Rise",
            "Sanctum_Bridge",
            "Spine_Pavement",
            "Cloister_Masonry",
            "Spine_Pennants",
            "Sconce_Flames",
            "Sea_Cliffs",
            "Tidal_Horizon",
            "South_Foreground",
        ]:
            self.put(name, extras=dict(fx_mode=17) if name == "South_Foreground" else {})
        for name, pos in meta["sockets"].items():
            if name in (EXIT[0], "Stele_Resonance"):
                continue
            self.put(name, pos, "Resonant_Bell" if name.startswith("Resonant_Bell") else None)
        stele = self.put("Stele_Resonance", STELE)
        for i in range(4):
            self.put(f"Stele_Ring_{i + 1}", [0, (480 + 390 * i) / 1000, 0], "Tier_Ring", stele)
        for name, width, _, low, high, pivot in GATES:
            self.doors(name, pivot, width, low + (high - low) * 0.1 + 0.055)
        self.doors(*EXIT, 3.14, 3.019, True)

    def entrances(self):
        for name, p in PORTALS:
            root = self.put(name, p)
            for suffix in ("_Fire", "_Flags"):
                self.put(name + suffix, parent=root)

    def save(self, path):
        data = gltf(self.doc, self.binary)
        draws = [n["mesh"] for n in self.nodes if "mesh" in n]
        assert set(draws) == set(self.meshes.values())
        assert len(data) <= 1536 * 1024 and len(gzip.compress(data, 9)) <= 650_000
        # WebGL uses one colour pass. Cinema also has a depth prepass and
        # three cascades. Both share the instanced tactical sheet.
        batches = sum(i == 0 or mesh != draws[i - 1] for i, mesh in enumerate(draws))
        assert max(len(draws) + 2, batches * 2 + 4) <= 32
        print(self.title, self.counts)
        print(
            path.name,
            len(data),
            "bytes,",
            len(gzip.compress(data, 9)),
            "gzip,",
            len(draws),
            "draws,",
            sum(self.counts[self.doc["meshes"][i]["name"]] for i in draws),
            "triangles",
            flush=True,
        )
        path.write_bytes(data)
        GROUPS.clear()
