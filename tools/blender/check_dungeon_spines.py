"""Audit runtime batches, reachability, hinges and coplanarity without Blender."""

import gzip
from hashlib import sha256
import json
from math import cos, radians, sin
from pathlib import Path
import struct
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "tooling"))
from check_coplanar import parse_glb_triangles, scan_triangles
from mainland.layout import PORTAL, YAW
from spines.layout import BELFRY, CRYPT, EXIT, GATES, OUT, PORTALS, metadata


def gltf(path):
    raw = path.read_bytes()
    size = len(gzip.compress(raw, 9))
    assert len(raw) <= 1536 * 1024 and size <= 650_000, (path, len(raw), size)
    (n,) = struct.unpack_from("<I", raw, 12)
    model = json.loads(raw[20 : 20 + n])
    nodes = model["nodes"]
    batches = [m["mesh"] for m in nodes if "mesh" in m]
    calls = sum(len(model["meshes"][m]["primitives"]) for m in batches)
    runs = sum(i == 0 or m != batches[i - 1] for i, m in enumerate(batches))
    assert max(calls + 2, runs * 2 + 4) <= 32, (path, calls, runs)
    for node in nodes:
        ranges = node.get("extras", {})
        if "batch" in ranges:
            mesh = next(m for m in model["meshes"] if m["name"] == ranges["batch"])
            size_indices = model["accessors"][mesh["primitives"][0]["indices"]]["count"]
            assert 0 < ranges["count"] <= size_indices - ranges["first_index"]
    print(
        f"{path.name} {len(raw)} bytes, {size} gzip, {calls} color draws, {len(set(batches))} unique meshes"
    )
    return nodes


def cross_check(tris, scene, label):
    # Only neighbouring geometry can share a plane with the transformed part.
    # Retain ALL surfaces within that box, including triangles straddling a seam.
    bounds = [(min(axis) - 0.01, max(axis) + 0.01) for axis in zip(*(p for t in tris for p in t[1:]))]
    nearby = [
        t for t in scene if all(min(b) <= hi and max(b) >= lo for b, (lo, hi) in zip(zip(*t[1:]), bounds))
    ]
    moving = {t[0] for t in tris}
    for pair, collisions in scan_triangles(tris + nearby).items():
        if moving.intersection(pair):
            raise ValueError(f"{label} {pair} {len(collisions)} coplanar overlaps {collisions[:2]}")


def swing(tris, name, center, width, degrees):
    """Match the world-space rotation and lifting cam in scene/chambers.rs."""
    c = cos(radians(degrees))
    # Each leaf lifts clear of a riser before swinging across it. Sample the
    # actual cam position at each tested yaw, including both ends of travel.
    travel = 0.125 + 0.875 * degrees / 98 if degrees else 0
    lift = (0.215 if width == 3 else 0.305) * (min(1, 8 * travel) + min(1, 2.15 * travel))
    if not name.startswith("Gate_"):
        lift = 0
    z = center[2]

    def turn(p, x, s):
        dx, dz = p[0] - x, p[2] - z
        return (x + c * dx + s * dz, p[1] + lift, z + c * dz - s * dx)

    rotated = []
    for key, *points in tris:
        side = -1 if key.endswith("_L") else 1
        x = center[0] + side * width / 2
        s = -side * sin(radians(degrees))
        rotated.append((key, *(turn(p, x, s) for p in points)))
    return rotated


def check_routes(doc):
    """Flood the exported masks after each clear, independent of the Rust router."""
    heights = {}
    for room in doc["chambers"]:
        x, _, z = room["tile_origin"]
        rows = zip(room["walk_mask"], room["height_mm"], strict=True)
        for j, (mask, y) in enumerate(rows):
            for i in range(room["columns"]):
                if mask & (1 << i):
                    heights[x + i, z + j] = y
    for gallery in doc["corridors"]:
        start = int(gallery["z"][0] - 0.5)
        for x in gallery["lanes"]:
            for landing in (start + 1, start - 5):
                assert (x, landing) in heights, ("missing landing", x, landing)
            for i, y in enumerate(gallery["treads_mm"]):
                heights[x, start - i] = y
            levels = [heights[x, start + 1 - i] for i in range(7)]
            assert all(a < b for a, b in zip(levels, levels[1:])), (x, levels)

    entry, exit_cell = (0, 6), (0, -48)
    for cleared, (north, count) in enumerate([(-6, 145), (-26, 330), (-48, 569), (-48, 570)]):
        floor = {p for p in heights if p[1] >= north}
        if cleared < 3:
            floor.discard(exit_cell)
        assert entry in floor and len(floor) == count, (cleared, len(floor))
        visited, pending = {entry}, [entry]
        while pending:
            x, z = pending.pop()
            for q in ((x - 1, z), (x + 1, z), (x, z - 1), (x, z + 1)):
                if q not in floor or (q == exit_cell and (x, z) != (0, -47)):
                    continue
                assert abs(heights[x, z] - heights[q]) <= 280, ((x, z), q)
                if q not in visited:
                    visited.add(q)
                    if q != exit_cell:
                        pending.append(q)
        assert visited == floor, ("unreachable cells", cleared, floor - visited)


def check_spine(root, theme):
    path = root / f"dungeon_{theme.name}.glb"
    doc = json.loads(path.with_name(path.stem + "_meta.json").read_text())
    assert doc == json.loads(json.dumps(metadata(theme))), "stale dungeon metadata"
    check_routes(doc)
    nodes = gltf(path)
    by_name = {n["name"]: n for n in nodes}
    assert len(by_name) == len(nodes)
    for name, point in doc["sockets"].items():
        assert by_name[name]["translation"] == point, name
    assert by_name["South_Foreground"]["extras"]["fx_mode"] == 17
    rings = by_name["Stele_Resonance"]["children"]
    assert [nodes[i]["name"] for i in rings] == [f"Stele_Ring_{i + 1}" for i in range(4)]
    assert len({nodes[i]["mesh"] for i in rings}) == 1
    assert len({by_name[f"Resonant_Bell_{i}"]["mesh"] for i in range(4)}) == 1
    tris = parse_glb_triangles(path)
    doors = [(name, p, w) for name, w, _, _, _, p in GATES] + [(*EXIT, 3.14)]
    for name, point, width in doors:
        pair = by_name[name]
        assert pair["translation"] == list(point) and len(pair["children"]) == 2
        left, right = [nodes[i] for i in pair["children"]]
        assert left["mesh"] == right["mesh"]
        assert left["translation"][0] == -width / 2 and right["translation"][0] == width / 2
        leaves = [t for t in tris if t[0].startswith(name)]
        surrounding = [t for t in tris if not t[0].startswith(name)]
        assert leaves
        for degrees in (0, 7, 15, 24.5, 35, 44, 49, 60, 73.5, 82, 90, 98):
            opened = swing(leaves, name, point, width, degrees)
            cross_check(opened, surrounding, f"{theme.name} {name} {degrees}")
    print(theme.name, "3 door pairs x 12 angles, 0 overlaps", flush=True)


def check_crypt_bytes(path):
    """Undo just the placement token and GLB padding, then check every original byte."""
    raw = path.read_bytes()
    end = 20 + struct.unpack_from("<I", raw, 12)[0]

    def position_token(pos):
        return b'"translation":' + json.dumps(pos, separators=(",", ":")).encode()

    current = position_token(PORTAL)
    assert raw[20:end].count(current) == 1
    original = raw[20:end].replace(current, position_token(PORTALS[0][1])).ljust(end - 20, b" ")
    digest = sha256(raw[:20] + original + raw[end:]).hexdigest()
    assert digest == "51b30a8ec0b22edb2e186a9e171d8d73e775bfdf4a3130048eab107adb5a5b68", digest
    print("Entrance_SilentCrypt byte-exact, only the Belfry translation changed")


def main(root):
    for theme in (BELFRY, CRYPT):
        check_spine(root, theme)
    path = root / "dungeon_entrances.glb"
    doors = gltf(path)
    tris = parse_glb_triangles(path)
    check_crypt_bytes(path)
    meta = root / "continent_meta.json"
    entrance = json.loads((meta if meta.exists() else OUT / meta.name).read_text())["sunken_belfry_entrance"]
    assert tuple(entrance["portal_pos"][axis] for axis in "xyz") == PORTAL
    angle = radians(entrance["yaw_deg"]) / 2
    assert entrance["yaw_deg"] == YAW and doors[0].get("rotation", [0, 0, 0, 1]) == [0, sin(angle), 0, cos(angle)]
    placements = [(PORTALS[0][0], PORTAL), PORTALS[1]]
    for (name, pos), world in zip(placements, ("valdoria_runtime", "world_dawnbreak_v2")):
        assert any(n["name"] == name and n["translation"] == list(pos) for n in doors)
        approach = [t for t in tris if t[0].startswith(name)]
        assert approach
        surface = root / (world + ".glb")
        cross_check(approach, parse_glb_triangles(surface if surface.exists() else OUT / surface.name), name)
        print(name, "on", world, "0 overlaps", flush=True)


if __name__ == "__main__":
    main(Path(sys.argv[1]) if len(sys.argv) > 1 else OUT)
