"""Generate one lossless terrain stream and typed interaction tables in OUT_DIR."""

import json
import sys
from itertools import groupby
from pathlib import Path


def encode(data, width):
    # Three surface bits, five run length bits. Runs may span rows.
    output = bytearray()
    for surface, run in groupby(data["surfaces"]):
        assert 0 <= surface <= 5
        length = len(list(run))
        while length:
            count = min(32, length)
            output.append((count - 1) << 3 | surface)
            length -= count

    # Predict from west + north - northwest. Flat planes and ramps have
    # zero residual. The common singletons take two or three bits each.
    bits = 0
    size = 0

    def put(value, count):
        nonlocal bits, size
        assert 0 <= value < 1 << count
        bits |= value << size
        size += count
        while size >= 8:
            output.append(bits & 255)
            bits >>= 8
            size -= 8

    heights = data["heights_mm"]
    residuals = []
    for i, h in enumerate(heights):
        west = heights[i - 1] if i % width else 0
        north = heights[i - width] if i >= width else 0
        nw = heights[i - width - 1] if i >= width and i % width else 0
        residuals.append(h - west - north + nw)

    i = 0
    while i < len(heights):
        delta = residuals[i]
        if delta == 0:
            end = i + 1
            while end < min(i + 256, len(heights)) and residuals[end] == 0:
                end += 1
            if end - i > 5:
                put(3, 3)
                put(end - i - 1, 8)
                i = end
                continue
            put(0, 2)
        elif abs(delta) == 1:
            put(1, 2)
            put(int(delta < 0), 1)
        elif -128 <= delta < 128:
            put(2, 2)
            put(delta & 255, 8)
        else:
            put(7, 3)
            put(heights[i] + 512, 14)
        i += 1
    put(0, 7)
    return output


def mm(value):
    return round(value * 1000)


def position(point):
    fields = ", ".join(f"{axis}_mm: {mm(point[axis])}" for axis in "xyz")
    return "WorldPos { " + fields + " }"


def declarations(data):
    width, depth = data["grid_width"], data["grid_depth"]
    assert data["version"] == 2 and mm(data["cell_size"]) == 500
    assert len(data["surfaces"]) == len(data["heights_mm"]) == width * depth
    assert data["tactical_board"]["stride_cells"] == 2
    yield f"/// Exported columns.\npub const GRID_WIDTH: u16 = {width};"
    yield f"/// Exported rows.\npub const GRID_DEPTH: u16 = {depth};"
    origin = mm(data["origin_x"]), mm(data["origin_z"])
    yield f"/// Northwest corner in millimeters.\npub const ORIGIN: (i32,i32) = {origin};"
    for name, point in [
        ("SPAWN_POS", data["spawn"]),
        ("JETTY", data["dawn_skiff_pier"]["stand"]),
        ("CRYPT_GATE", data["silent_crypt"]["entrance"]["stand"]),
        ("RING_ORIGIN", data["tactical_board"]["northwest"]),
    ]:
        yield f"/// Exported {name.lower().replace('_', ' ')} position.\npub const {name}: WorldPos = {position(point)};"

    for group in ("npcs", "workshops", "monster_patrol_anchors", "fixtures", "harvest_sites"):
        rows = data[group]
        yield f"/// Exported {group.replace('_', ' ')} in ID order."
        yield f"pub const {group.upper()}: [Stand; {len(rows)}] = ["
        for index, row in enumerate(rows):
            assert row["id"] == index
            key = row["key"]
            assert key.isidentifier() and key.isascii()
            x, z = row["stand_cell"]
            i = z * width + x
            assert data["surfaces"][i] in (1, 2, 3, 5)
            assert [mm(row["stand"][a]) for a in "xyz"] == [
                origin[0] + x * 500 + 250, data["heights_mm"][i], origin[1] + z * 500 + 250
            ]
            yield (f'Stand {{ key: "{key}", pos: {position(row["stand"])}, '
                   f'radius_mm: {mm(row["radius_m"])}, district: \'{row["district"]}\' }},')
        yield "];"

    materials = {
        "ley_herb": "LeyHerb", "sunwheat": "LeyHerb", "windwood": "LeyHerb",
        "tide_pearl": "TidePearl", "skyfin": "TidePearl",
        "amber_shard": "AmberShard", "dawn_ore": "AmberShard", "limestone": "AmberShard",
    }
    yield "pub(crate) const MATERIALS: [crate::HarvestKind; 32] = ["
    for i, row in enumerate(data["harvest_sites"]):
        assert bool(row["protected_sample"]) == (i < 3)
        if i < 3:
            assert row["legacy_bit"] == 12 + i
        yield f'crate::HarvestKind::{materials[row["resource"]]},'
    yield "];"
    yield "/// Resource names in island site order, before satchel conversion."
    yield "pub const RESOURCES: [&str; 32] = ["
    for row in data["harvest_sites"]:
        yield f'"{row["resource"]}",'
    yield "];"
    yield "pub(crate) const SPECIES: [crate::MobKind; 9] = ["
    for row in data["monster_patrol_anchors"]:
        kind = row["key"].title().replace("_", "")
        yield f"crate::MobKind::{kind},"
    yield "];"


if __name__ == "__main__":
    source, out = map(Path, sys.argv[1:])
    export = json.loads(source.read_text(encoding="utf-8"))
    (out / "isle.rs").write_text("\n".join(declarations(export)), encoding="utf-8")
    (out / "isle.bin").write_bytes(encode(export, export["grid_width"]))
