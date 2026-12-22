"""Generate row-indexed terrain and landmarks from the imported continent."""
import json
from itertools import groupby
from pathlib import Path
from subprocess import run

ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / "crates/sim-core/src/continent_map.rs"
TERRAIN = OUT.with_suffix("") / "terrain.rs"
REGIONS = ("Valdoria", "Solmere", "Aethelwood")
AUDIO = {
    "valdoria_waterfall": "ValdoriaWaterfall",
    "solmere_ocean_surf": "SolmereSurf",
    "aethelwood_crystal_spring": "AethelwoodSpring",
    "interior_hearth": "ShrineHearth",
}


def mm(value):
    return round(value * 1000)


def pos(point, prefix=""):
    if isinstance(point, dict):
        point = [point[prefix + axis] for axis in "xyz"]
    x, y, z = map(mm, point)
    return f"WorldPos {{ x_mm: {x}, y_mm: {y}, z_mm: {z} }}"


def table(name, ty, entries, columns):
    lines = [f"#[rustfmt::skip]\npub(crate) static {name}: [{ty}; {len(entries)}] = ["]
    for i in range(0, len(entries), columns):
        lines.append("    " + ", ".join(map(str, entries[i:i + columns])) + ",")
    return "\n".join([*lines, "];"])


def grid(data, prefix, expected):
    w, h = data["grid_width"], data["grid_depth"]
    cells = list(zip(data["surfaces"], data["regions"], data["heights_mm"], strict=True))
    assert len(cells) == w * h and w <= 256 and data["cell_size"] == 0.5
    rows, runs, heights = [0], [], []
    # Level floors and paired flights share identical sample spans. Reuse
    # their offsets without changing the general terrain reader or movement.
    samples = [y for surface, _, y in cells if surface not in (0, 4)]
    assert len(samples) == expected
    shared = {}
    for z in range(h):
        x = 0
        row = cells[z * w:(z + 1) * w]
        for (surface, region), group in groupby(row, key=lambda cell: cell[:2]):
            segment = list(group)
            assert 0 <= surface <= 5 and 0 <= region < len(REGIONS)
            offset = len(heights)
            if surface not in (0, 4):
                span = tuple(cell[2] for cell in segment)
                if prefix and span in shared:
                    offset = shared[span]
                else:
                    if prefix:
                        shared[span] = offset
                    heights.extend(span)
            runs.append((x, surface << 2 | region, offset))
            x += len(segment)
        rows.append(len(runs))
    # Round-trip every cell using the offsets emitted into Rust.
    for z in range(h):
        for i in range(rows[z], rows[z + 1]):
            start, code, base = runs[i]
            end = runs[i + 1][0] if i + 1 < rows[z + 1] else w
            for x in range(start, end):
                surface, region, height = cells[z * w + x]
                assert (code >> 2, code & 3) == (surface, region)
                if surface not in (0, 4):
                    assert heights[base + x - start] == height
    size = 2 * len(rows) + 4 * len(runs) + 2 * len(heights)
    print(f"{prefix or 'EXTERIOR'} {w}x{h}, {len(samples)} walkable, {size} bytes")
    dimensions = "\n".join([
        f"/// Grid width in cells.\npub const {prefix}GRID_WIDTH: u16 = {w};",
        f"/// Grid depth in cells.\npub const {prefix}GRID_DEPTH: u16 = {h};",
        f"/// West edge.\npub const {prefix}ORIGIN_X_MM: i32 = {mm(data['origin_x'])};",
        f"/// North edge.\npub const {prefix}ORIGIN_Z_MM: i32 = {mm(data['origin_z'])};",
    ])
    tables = [
        table(prefix + "ROWS", "u16", rows, 16),
        table(prefix + "RUNS", "(u8, u8, u16)", runs, 6),
    ]
    if prefix:
        tables.append(table(prefix + "LEVELS", "i16", heights, 16))
        tables.append("#[cfg(test)]")
    tables.append(table(prefix + "HEIGHTS", "i16", samples, 16))
    return dimensions, "\n".join(tables), size


def landmarks(data):
    route = data["skiff_route"]
    shrine = data["interior_shrine"]
    points = {
        "SPAWN_POS": data["spawn"],
        "SHRINE_SPAWN_POS": shrine["spawn"],
        "SHRINE_ENTRANCE_POS": data["points_of_interest"]["valdoria_guild_shrine_door"],
        "SHRINE_EXIT_POS": shrine["exit_door"],
        "SHRINE_MAP_POS": shrine["map_table_pos"],
    }
    for key, point in points.items():
        yield f"/// {key.lower().replace('_', ' ').capitalize()}.\npub const {key}: WorldPos = {pos(point)};"
    for region in REGIONS[1:]:
        dock = route[region.lower() + "_dock"]
        name = "SKIFF_" + region.upper()
        yield f"/// {region} landing.\npub const {name}_DOCK: WorldPos = {pos(dock)};"
        yield f"/// {region} hull pivot.\npub const {name}_WATER: WorldPos = {pos(dock, 'water_')};"
        yield f"/// {region} dock facing.\npub const {name}_YAW: i16 = {dock['yaw_mrad']};"
    yield "/// Intermediate control points from quay to cove.\npub const SKIFF_WAYPOINTS: [WorldPos; 6] = ["
    yield from (pos(p) + "," for p in route["waypoints"])
    yield "];"
    for key in ["waystones", "region_centers"]:
        yield f"/// {key.replace('_', ' ').capitalize()} in region order.\npub const {key.upper()}: [(RegionId, WorldPos); 3] = ["
        for i, point in enumerate(data[key]):
            assert point["region"] == i
            yield f"(RegionId::{REGIONS[i]}, {pos(point)}),"
        yield "];"
    yield "/// Positional ambience sources.\npub const AUDIO_ANCHORS: [(PoiKind, WorldPos); 4] = ["
    for key, kind in AUDIO.items():
        yield f"(PoiKind::{kind}, {pos(data['audio_anchors'][key])}),"
    yield "];"
    yield "/// Valdoria, Solmere, Aethelwood and the shrine, respectively.\npub const LANTERN_POSITIONS: [&[WorldPos]; 4] = ["
    for group in [*data["lantern_positions"], shrine["lantern_positions"]]:
        yield "&[" + ",".join(map(pos, group)) + "],"
    yield "];"


def main():
    data = json.loads((ROOT / "assets/runtime/continent_meta.json").read_text())
    dimensions, exterior, outside = grid(data, "", 1248)
    hall, interior, inside = grid(data["interior_shrine"], "SHRINE_", 982)
    anchors = "\n".join(landmarks(data))
    # Budget 16 bytes per position (including optional tag), four 64-bit
    # slices, and 64 bytes for the remaining scalar constants.
    budget = outside + inside + anchors.count("WorldPos {") * 16 + 128
    assert budget < 10 * 1024
    print(f"Static data upper bound including landmarks: {budget} bytes")
    OUT.write_text("\n".join([
        "//! Generated by `python3 tooling/generate_continent_map.py`. All positions are in mm.",
        "//! Each row indexes runs of (first X, surface << 2 | region, first walkable height index).",
        "use kernel::{PoiKind, RegionId, WorldPos};",
        f"/// Spacing of both grids.\npub const CELL_SIZE_MM: i32 = {mm(data['cell_size'])};",
        dimensions, "mod terrain;",
        "pub(crate) use terrain::{HEIGHTS, ROWS, RUNS, SHRINE_LEVELS, SHRINE_ROWS, SHRINE_RUNS};",
        "#[cfg(test)]\npub(crate) use terrain::SHRINE_HEIGHTS;",
        "pub use terrain::{SHRINE_GRID_DEPTH, SHRINE_GRID_WIDTH, SHRINE_ORIGIN_X_MM, SHRINE_ORIGIN_Z_MM};",
        "", anchors,
    ]))
    TERRAIN.write_text("\n".join([
        "//! Generated terrain samples for the continent and shrine.",
        "", exterior, hall, interior, "",
    ]))
    run(["rustfmt", "--edition", "2024", str(OUT)], check=True)


if __name__ == "__main__":
    main()
