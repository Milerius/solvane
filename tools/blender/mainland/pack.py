"""Reuse the Dawnbreak packed vertex codec and the shipped Valdoria cast subtrees."""

from copy import deepcopy

import build_dawnbreak_v2 as foundry
from guild_hall.pack import gltf, read

from .layout import CHUNKS, OUT

LIVE = ("Env_Island", "Env_Bridge", "Anim_Lanterns", "Anim_Pond", "Anim_Waterfall",
        "Env_Archway", "Anim_Runes", "Env_Shrine", "Env_OakTrunk", "Anim_Canopy", "Env_FoliageStatic")


def copy_accessor(pack, source, blob, i):
    entry = deepcopy(source["accessors"][i])
    view = source["bufferViews"][entry["bufferView"]]
    size = view["byteLength"]
    start = view.get("byteOffset", 0)
    pack.binary.extend(bytes(-len(pack.binary) % 4))
    entry["bufferView"] = len(pack.data["bufferViews"])
    pack.data["bufferViews"].append(dict(buffer=0, byteLength=size, byteOffset=len(pack.binary)))
    pack.binary.extend(blob[start:start + size])
    pack.data["accessors"].append(entry)
    return len(pack.data["accessors"]) - 1


def keep_cast(pack, source, blob, pond):
    """Keep parked heroes, joint order and both fish. Only their pond moves."""
    assert tuple(n["name"] for n in source["nodes"][:11]) == LIVE
    for original in source["nodes"][11:]:
        node = deepcopy(original)
        if node["name"].startswith("Anim_Koi_"):
            sign = 1 if node["name"].endswith("0") else -1
            node["translation"] = [round(pond[0] + sign * 1.39, 3), pond[1] - 0.025, pond[2]]
        if "mesh" in node:
            mesh = deepcopy(source["meshes"][node["mesh"]])
            for p in mesh["primitives"]:
                p["attributes"] = {k: copy_accessor(pack, source, blob, v) for k, v in p["attributes"].items()}
                p["indices"] = copy_accessor(pack, source, blob, p["indices"])
            node["mesh"] = len(pack.data["meshes"])
            pack.data["meshes"].append(mesh)
        pack.data["nodes"].append(node)


def merge_trim(shop):
    """Static metal, glass and inlays all use mode zero. Keep moving parts separate."""
    if shop.region == 0:
        return
    groups = foundry.GEOMETRY
    target = "Bell_Tower" if shop.region == 1 else "Tower_Joinery"
    for key, parts in groups.items():
        if key == target or key.startswith("Anim_"):
            continue
        for mat in (1, 2, 3):
            if mat in parts:
                assert not shop.spans.get((key, mat)), key
                groups[target][mat].extend(parts.pop(mat))


def export(shop, folder):
    merge_trim(shop)
    name = CHUNKS[shop.region]
    pack = foundry.Sanctuary()
    doc = pack.data
    finishes, _ = read(OUT / "transit_and_interior.glb")
    doc["materials"] = finishes["materials"][:7]
    doc["asset"]["generator"] = "Solvane / Grand Mainland / Blender " + foundry.bpy.app.version_string
    groups = foundry.GEOMETRY
    order = LIVE if shop.region == 0 else list(groups)
    assert set(order) == set(groups), (set(order) ^ set(groups))
    for key in order:
        pivot = shop.pivots.get(key)
        if pivot:
            x, y, z = pivot
            foundry.relocate([key], (x, -z, y), (0, 0, 0), 1)
        pack.mesh(key, groups[key])
        if pivot:
            doc["nodes"][-1]["translation"] = list(pivot)
        for primitive in doc["meshes"][-1]["primitives"]:
            rows = shop.spans.get((key, primitive["material"]))
            if rows:
                primitive["extras"] = dict(spans=rows)
    if shop.region == 0:
        keep_cast(pack, *read(OUT / name), shop.pivots["Anim_Pond"])
        assert sum(len(m["primitives"]) for m in doc["meshes"]) == 66
    roots = list(range(len(doc["nodes"]))) if shop.region else [*range(12), 19, 28, 29]
    doc.update(scene=0, scenes=[dict(name="Grand Mainland", nodes=roots)])
    pack.binary.extend(bytes(-len(pack.binary) % 4))
    data = gltf(doc, pack.binary)
    print(name, len(data), "bytes", pack.count, "live triangles", len(pack.sizes), "batches", flush=True)
    print("Geometry KiB", {n: round(s / 1024) for n, s in pack.sizes.items()}, flush=True)
    (folder / name).write_bytes(data)
