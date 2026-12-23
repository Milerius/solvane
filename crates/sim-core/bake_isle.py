"""Generate the typed island interaction tables in OUT_DIR."""

import json
import sys
from pathlib import Path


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
