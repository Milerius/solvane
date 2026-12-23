"""Generate mainland landmarks, packs and gathering sites from the export.

Terrain samples are not generated into Rust. `bake_terrain.py` writes them as
SOLT streams and calls this module, so one `just bake-terrain` updates both.
"""
import json
import re
from math import isqrt
from pathlib import Path
from subprocess import run

ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / "crates/sim-core/src/continent_map.rs"
NAMES = ROOT / "crates/i18n/locales/en.ftl"
WALKABLE = (1, 2, 3, 5)
REGIONS = ("Valdoria", "Solmere", "Aethelwood")
AUDIO = {
    "valdoria_waterfall": "ValdoriaWaterfall",
    "solmere_ocean_surf": "SolmereSurf",
    "aethelwood_crystal_spring": "AethelwoodSpring",
    "interior_hearth": "ShrineHearth",
}
# Satchel material by exported resource. An unknown resource stops the bake.
MATERIALS = {
    "ley_herb": "LeyHerb", "sunwheat": "LeyHerb", "windwood": "LeyHerb",
    "tide_pearl": "TidePearl", "skyfin": "TidePearl", "salt_reed": "TidePearl",
    "driftwood": "TidePearl", "amber_shard": "AmberShard", "amber_sap": "AmberShard",
    "heartwood_timber": "AmberShard", "tally_ore": "AmberShard",
    "dawn_ore": "AmberShard", "limestone": "AmberShard",
}
# Positions of maps that predate these points of interest.
TALLY_ALTAR = {"x": -4.25, "y": 0, "z": -2.75}
# Where each mainland story step happens: a landmark, meters east, meters south, region.
STORY = {
    "KEEPER": ("valdoria_guild_shrine_door", 0, 0, 0),
    "RAIL": ("valdoria_waystone_arch", -1, 1.43, 0),
    "ARCH": ("valdoria_waystone_arch", 0, 0, 0),
    "FERRY": ("solmere_ferry_quay", 0, 0, 1),
    "ABBEY": ("solmere_abbey_terrace", 0, 0, 1),
    "STAIR": ("solmere_abbey_terrace", 1.5, -5, 1),
    "SPAN_SOUTH": ("Bridge_Valdoria_Aethelwood", 0, 4, 0),
    "SPAN_NORTH": ("Bridge_Valdoria_Aethelwood", 0, -4, 2),
    "ARCHIVIST": ("aethelwood_cove_pier", -2, -2.5, 2),
    "RUBBING": ("aethelwood_watchtower_terrace", 0, 0, 2),
    "GROVE": ("aethelwood_ritual_circle", 0, 0, 2),
}
# The Bellkeeper, Ferrymaster and Grove Archivist in region order. Each walks from their stand.
GUIDES = ("KEEPER", "FERRY", "ARCHIVIST")
# Resting places of the simulated adventurers of each region, within 30 m of its hub.
CROWD = (30, 15, 15)
CROWD_CELLS = 60
MAX_STEP_MM = 260  # world/navigation.rs
MM_PER_TICK = 140  # world/npcs.rs


def mm(value):
    return round(value * 1000)


def pos(point, prefix=""):
    if isinstance(point, dict):
        point = [point[prefix + axis] for axis in "xyz"]
    x, y, z = map(mm, point)
    return f"at({x}, {y}, {z})"


def standing(data, key, point, region=None):
    """Stop the bake when an interaction would be unreachable or misplaced."""
    x, z = (int((point[a] - data["origin_" + a]) // data["cell_size"]) for a in "xz")
    if not (0 <= x < data["grid_width"] and 0 <= z < data["grid_depth"]):
        raise ValueError(f"{key} is outside the grid")
    i = z * data["grid_width"] + x
    if data["surfaces"][i] not in WALKABLE:
        raise ValueError(f"{key} does not stand on walkable ground")
    if region is not None and data["regions"][i] != region:
        raise ValueError(f"{key} is in region {data['regions'][i]}, not {region}")
    return point


def nearby(data, key, x, z, region):
    """The place itself, or the closest open cell within two meters of it."""
    cell = data["cell_size"]
    spots = [(x, z)] + sorted(
        (((x // cell + i + 0.5) * cell, (z // cell + j + 0.5) * cell)
         for i in range(-4, 5) for j in range(-4, 5)),
        key=lambda at: (at[0] - x) ** 2 + (at[1] - z) ** 2)
    for spot in spots:
        try:
            return standing(data, key, dict(zip("xz", spot)), region)
        except ValueError:
            continue
    raise ValueError(f"{key} has no open ground within two meters")


def length(a, b):
    return isqrt((a[0] - b[0]) ** 2 + (a[1] - b[1]) ** 2)


class Ground:
    """The step rules of world/navigation.rs on the exported cells."""

    def __init__(self, data):
        self.data, self.width, self.side = data, data["grid_width"], mm(data["cell_size"])
        self.origin = mm(data["origin_x"]), mm(data["origin_z"])

    def cell(self, x, z):
        return (x - self.origin[0]) // self.side, (z - self.origin[1]) // self.side

    def center(self, cell):
        return tuple(o + c * self.side + self.side // 2 for o, c in zip(self.origin, cell))

    def region(self, cell):
        return self.data["regions"][cell[1] * self.width + cell[0]]

    def height(self, cell):
        x, z = cell
        if 0 <= x < self.width and 0 <= z < self.data["grid_depth"]:
            i = z * self.width + x
            if self.data["surfaces"][i] in WALKABLE:
                return self.data["heights_mm"][i]
        return None

    def step(self, a, b):
        h = self.height(a)
        sides = {b, (a[0], b[1]), (b[0], a[1])} - {a}
        return h is not None and all(
            (other := self.height(c)) is not None and abs(other - h) <= MAX_STEP_MM for c in sides)

    def open(self, cell, region):
        """Level ground of one region on all eight sides."""
        x, z = cell
        return all(self.step(cell, (x + i, z + j)) and self.region((x + i, z + j)) == region
                   for i in (-1, 0, 1) for j in (-1, 0, 1))

    def clear(self, a, b, region):
        """Whether a guide can walk straight from a to b, at the ticks that `npc_pose` draws."""
        ticks = max(1, -(-length(a, b) // MM_PER_TICK))
        cells = [self.cell(*(p + int((q - p) * t / ticks) for p, q in zip(a, b))) for t in range(ticks + 1)]
        return all(self.step(c, n) and self.region(n) == region for c, n in zip(cells, cells[1:]))


def guides(data, ground):
    """The widest triangle of up to 8 m a side that starts at each guide's stand."""
    for region, name in enumerate(GUIDES):
        stand = story_stand(data, name)
        x, z = ground.cell(*stand)
        spots = [ground.center((x + i, z + j)) for i in range(-16, 17, 2) for j in range(-16, 17, 2)
                 if ground.open((x + i, z + j), region)]
        spots = [p for p in spots if 1000 <= length(stand, p) <= 8000
                 and ground.clear(stand, p, region) and ground.clear(p, stand, region)]
        pairs = [(p, q) for i, p in enumerate(spots) for q in spots[i + 1:]]
        pairs.sort(key=lambda pq: -length(stand, pq[0]) - length(*pq) - length(pq[1], stand))
        loop = next((pq for pq in pairs if ground.clear(*pq, region)), None)
        if loop is None:
            raise ValueError(f"the guide at {name} has no room to walk")
        yield [stand, *loop]


def stops(data, ground):
    """Spread the crowd over the open ground around each hub, nearest first."""
    # Newcomers arrive among people. Elsewhere the crowd gathers at the waystone.
    hubs = [data["spawn"], *data["waystones"][1:]]
    for region, (count, hub) in enumerate(zip(CROWD, hubs)):
        hub = ground.cell(*(mm(hub[a]) for a in "xz"))
        walk = {hub: 0}
        for cell in (queue := [hub]):
            x, z = cell
            for i, j in ((1, 0), (0, 1), (-1, 0), (0, -1)):
                near = x + i, z + j
                if (near not in walk and max(abs(near[0] - hub[0]), abs(near[1] - hub[1])) <= CROWD_CELLS
                        and ground.step(cell, near) and ground.region(near) == region):
                    walk[near] = walk[cell] + 1
                    queue.append(near)
        # Every other cell is plenty. Each pick is the spot farthest from all earlier ones.
        gap = {c: length(c, hub) for c in queue if c[0] % 2 == c[1] % 2 == 0 and ground.open(c, region)}
        picks = []
        for _ in range(count):
            pick = max(gap, key=gap.get, default=hub)
            if not gap.get(pick):
                raise ValueError(f"{REGIONS[region]} has no room for {count} travelers around its hub")
            picks.append(pick)
            gap = {c: min(d, length(c, pick)) for c, d in gap.items()}
        yield sorted(picks, key=walk.get)


def walkers(data):
    ground = Ground(data)
    yield "/// Closed walks of the guides in region order, from their stands."
    yield "#[rustfmt::skip]\npub(crate) const GUIDE_LOOPS: [[(i32, i32); 3]; 3] = ["
    yield from (f"    {loop}," for loop in guides(data, ground))
    yield "];"
    yield "/// Cells where simulated adventurers rest, nearest to the regional hub first."
    yield "#[rustfmt::skip]\npub(crate) const CROWD_STOPS: [&[(u16, u16)]; 3] = ["
    yield from (f"    &{cells}," for cells in stops(data, ground))
    yield "];"


def story_stand(data, name):
    landmark, east, south, region = STORY[name]
    at = data["points_of_interest"][landmark]
    spot = nearby(data, name, at["x"] + east, at["z"] + south, region)
    return mm(spot["x"]), mm(spot["z"])


def story(data):
    yield "/// Story stands as east and south mm, each placed from a landmark."
    yield "pub mod story {"
    for name, (landmark, *_) in STORY.items():
        yield f"/// From `{landmark}`.\npub const {name}: (i32, i32) = {story_stand(data, name)};"
    yield "}"


def size(data, prefix):
    yield f"/// Grid width in cells.\npub const {prefix}GRID_WIDTH: u16 = {data['grid_width']};"
    yield f"/// Grid depth in cells.\npub const {prefix}GRID_DEPTH: u16 = {data['grid_depth']};"
    yield f"/// West edge.\npub const {prefix}ORIGIN_X_MM: i32 = {mm(data['origin_x'])};"
    yield f"/// North edge.\npub const {prefix}ORIGIN_Z_MM: i32 = {mm(data['origin_z'])};"


def landmarks(data):
    route = data["skiff_route"]
    shrine = data["interior_shrine"]
    poi = data["points_of_interest"]
    points = {
        "SPAWN_POS": standing(data, "spawn", data["spawn"]),
        "SHRINE_SPAWN_POS": standing(shrine, "shrine spawn", shrine["spawn"]),
        "SHRINE_ENTRANCE_POS": standing(data, "shrine door", poi["valdoria_guild_shrine_door"]),
        "SHRINE_EXIT_POS": shrine["exit_door"],
        "SHRINE_MAP_POS": shrine["map_table_pos"],
        "WATERFALL_POS": poi["waterfall"],
        "POND_CENTER": poi["pond_center"],
        "WAYSTONE_ARCH_POS": poi["waystone_arch"],
        "SHRINE_DOOR_POS": poi["shrine_door"],
        "CANOPY_PIVOT_MM": poi["canopy_pivot"],
        "TALLY_ALTAR_POS": standing(data, "tally altar", poi.get("valdoria_tally_altar", TALLY_ALTAR), 0),
        # Older maps keep the hatch at the arch.
        "BELFRY_GATE_POS": standing(
            data, "belfry gate", data.get("sunken_belfry_entrance", {}).get("stand", data["waystones"][0]), 0),
    }
    for key, point in points.items():
        yield f"/// {key.lower().replace('_', ' ').capitalize()}.\npub const {key}: WorldPos = {pos(point)};"
    for region in REGIONS[1:]:
        dock = route[region.lower() + "_dock"]
        name = "SKIFF_" + region.upper()
        yield f"/// {region} landing.\npub const {name}_DOCK: WorldPos = {pos(dock)};"
        yield f"/// {region} hull pivot.\npub const {name}_WATER: WorldPos = {pos(dock, 'water_')};"
        yield f"/// {region} dock facing.\npub const {name}_YAW: i16 = {dock['yaw_mrad']};"
    way = route["waypoints"]
    yield f"/// Intermediate control points from quay to cove.\npub const SKIFF_WAYPOINTS: [WorldPos; {len(way)}] = ["
    yield from (pos(p) + "," for p in way)
    yield "];"
    for key in ["waystones", "region_centers"]:
        yield f"/// {key.replace('_', ' ').capitalize()} in region order.\npub const {key.upper()}: [(RegionId, WorldPos); 3] = ["
        for i, point in enumerate(data[key]):
            assert point["region"] == i
            if key == "waystones":
                standing(data, f"waystone {i}", point, i)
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


def packs(data):
    rows = data.get("patrol_anchors", [])
    # sim-core's PACK_SLOTS. A crowded plaza stays under 15 kB/s with 23 packs.
    if rows and not 6 <= len(rows) <= 23:
        raise ValueError(f"{len(rows)} patrol anchors, expected none or 6 to 23")
    names = {line.partition("=")[0].strip() for line in NAMES.read_text("utf-8").splitlines()}
    yield "/// Exported packs. Empty keeps the founding six in place."
    yield "#[rustfmt::skip]"
    yield "pub(crate) const PATROL_ANCHORS: &[Anchor] = &["
    for i, row in enumerate(rows):
        region, species, at = row["region"], row["species_hint"], row["pos"]
        # A row number, or the wire ID behind the island's block (6 to 18).
        if row["id"] not in (i, i if i < 6 else 13 + i) or not 1 <= row["pack_tier"] <= 3:
            raise ValueError(f"patrol anchor {i} has a wrong id or tier")
        # The pack walks a one-meter square from its anchor.
        for x, z in ((0, 0), (1, 0), (1, 1), (0, 1)):
            standing(data, row["key"], {"x": at["x"] + x, "z": at["z"] + z}, region)
        # A pack without its own title is named after its species.
        key = next(k for k in ("mob_" + row["key"], "mob_" + species) if k in names)
        kind = species.title().replace("_", "")
        yield (f'    Anchor {{ key: "{key}", region: RegionId::{REGIONS[region]}, leader: MobKind::{kind}, '
               f'tier: {row["pack_tier"]}, start: ({mm(at["x"])}, {mm(at["z"])}) }},')
    yield "];"


def sites(data):
    rows = data.get("harvest_sites", [])
    ids = [row["id"] for row in rows]
    if len(set(ids)) != len(ids) or any(not (0 <= i < 12 or 44 <= i < 64) for i in ids):
        raise ValueError("harvest site IDs must be unique in 0..=11 or 44..=63")
    yield "/// Exported gathering sites. Empty keeps the founding twelve."
    yield "#[rustfmt::skip]"
    yield "pub(crate) const HARVEST_SITES: &[HarvestNodeSpec] = &["
    for row in rows:
        point = standing(data, f"harvest site {row['id']}", row["pos"], row["region"])
        yield (f'    HarvestNodeSpec {{ id: {row["id"]}, kind: HarvestKind::{MATERIALS[row["resource"]]}, '
               f'region: RegionId::{REGIONS[row["region"]]}, pos: {pos(point)} }},')
    yield "];"


# One position or row per line, so any map fits the file length limit.
AT = "const fn at(x_mm: i32, y_mm: i32, z_mm: i32) -> WorldPos { WorldPos { x_mm, y_mm, z_mm } }"


def source(data):
    shrine = data["interior_shrine"]
    used = ["Anchor", "HarvestNodeSpec"]
    used += ["HarvestKind"] * bool(data.get("harvest_sites"))
    used += ["MobKind"] * bool(data.get("patrol_anchors"))
    body = [
        "//! Generated by `just bake-terrain` from the exported continent. All positions are in mm.",
        f"use crate::{{{', '.join(sorted(used))}}};",
        "use kernel::{PoiKind, RegionId, WorldPos};",
        AT,
        f"/// Spacing of every grid.\npub const CELL_SIZE_MM: i32 = {mm(data['cell_size'])};",
        *size(data, ""), *size(shrine, "SHRINE_"), "",
        *landmarks(data), *story(data), *walkers(data), *packs(data), *sites(data), "",
    ]
    # Rust style separates the thousands of numbers with six digits or more.
    return re.sub(r"\d{6,}", lambda digits: f"{int(digits[0]):_}", "\n".join(body))


def write(rust, out=OUT):
    out.write_text(rust, encoding="utf-8")
    run(["rustfmt", "--edition", "2024", str(out)], check=True)


if __name__ == "__main__":
    write(source(json.loads((ROOT / "assets/runtime/continent_meta.json").read_text("utf-8"))))
