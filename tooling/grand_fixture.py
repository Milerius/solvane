"""The first 96x84 mainland, frozen, and a synthetic 480x420 one made from it.

Both stay the same whatever export is live. The large one is five times the
first in each axis and carries every optional table of the expanded schema: 18
patrol anchors, 24 harvest sites and 9 districts. The baker tests use it in
memory. For a full rehearsal, write it over the export of a scratch checkout
and bake there:

    python tooling/grand_fixture.py scratch/assets/runtime/continent_meta.json
"""
import copy
import json
import sys
from pathlib import Path

import bake_terrain as bake

FROZEN = Path(__file__).parent / "fixtures/founding_continent"
SCALE = 5
KEYS = (
    "plaza_patrol", "waterfall_prowler", "abbey_watch", "quay_wardens", "glade_spirits",
    "monolith_guard", "customs_green", "west_span", "sunwheat_lee", "bronze_ridge", "reed_walk",
    "coral_steps", "lavender_bank", "salt_reef", "moss_gate", "amber_grove", "orchard_rise",
    "root_crown",
)
SPECIES = ("bell_hound", "tide_sentinel", "thorn_wisp")
RESOURCES = (("ley_herb", "sunwheat", "tally_ore"), ("tide_pearl", "driftwood", "salt_reed"),
             ("amber_sap", "heartwood_timber"))
REGIONS = ("valdoria", "solmere", "aethelwood")


def founding():
    """The export of the first mainland. The Guild Hall is the live one."""
    meta = json.loads(FROZEN.with_suffix(".json").read_text("utf-8"))
    _, (surfaces, regions, heights) = bake.decode(FROZEN.with_suffix(".terrain").read_bytes())
    shrine = bake.exports()[1]["shrine"]
    return {**meta, "surfaces": surfaces, "regions": regions, "heights_mm": heights, "interior_shrine": shrine}


def widen(point):
    """Move positions. Heights and headings stay."""
    if isinstance(point, list):
        if point and isinstance(point[0], (int, float)):
            return [point[0] * SCALE, *point[1:-1], point[-1] * SCALE]
        return [widen(p) for p in point]
    return {k: widen(v) if isinstance(v, (dict, list)) else
            v * SCALE if k in ("x", "z", "water_x", "water_z") else v for k, v in point.items()}


def stands(small, region, count):
    """Evenly spaced cells of one region with solid ground on every side."""
    w = small["grid_width"]
    cells = [
        i for i in range(w, len(small["surfaces"]) - w)
        if 0 < i % w < w - 1 and all(
            small["surfaces"][i + d] in (1, 2, 5) and small["regions"][i + d] == region
            for d in (-w, -1, 0, 1, w))
    ]
    for n in range(count):
        i = cells[(2 * n + 1) * len(cells) // (2 * count)]
        yield {
            "x": (small["origin_x"] + (i % w + 0.5) * small["cell_size"]) * SCALE,
            "y": small["heights_mm"][i] / 1000,
            "z": (small["origin_z"] + (i // w + 0.5) * small["cell_size"]) * SCALE,
        }


def grand(small):
    w, d = small["grid_width"], small["grid_depth"]
    big = copy.deepcopy(small)
    big.update(grid_width=w * SCALE, grid_depth=d * SCALE,
               origin_x=small["origin_x"] * SCALE, origin_z=small["origin_z"] * SCALE)
    for key in ("surfaces", "heights_mm", "regions"):
        rows = [small[key][z * w:z * w + w] for z in range(d)]
        big[key] = [v for row in rows for _ in range(SCALE) for v in row for _ in range(SCALE)]
    for key in ("spawn", "skiff_route", "region_centers", "waystones", "lantern_positions", "audio_anchors"):
        big[key] = widen(small[key])
    big["points_of_interest"] = {
        # The canopy pivot is a pair of plan coordinates, not a position.
        key: [v * SCALE for v in value] if key == "canopy_pivot" else widen(value)
        for key, value in small["points_of_interest"].items()
    }
    big["points_of_interest"]["valdoria_tally_altar"] = next(stands(small, 0, 1))
    places = [list(stands(small, region, 6 + 8 + 3)) for region in range(3)]
    # The founding six come first, two per region.
    packs = [r for r in range(3) for _ in range(2)] + [r for r in range(3) for _ in range(4)]
    big["patrol_anchors"] = [
        {"id": i, "key": KEYS[i], "region": r, "district": f"{REGIONS[r]}_{i % 3}",
         "pos": places[r].pop(0), "species_hint": SPECIES[r], "pack_tier": 1 + i % 3}
        for i, r in enumerate(packs)
    ]
    big["harvest_sites"] = [
        {"id": i if i < 12 else 32 + i, "region": i % 3, "district": f"{REGIONS[i % 3]}_{i % 3}",
         "pos": places[i % 3].pop(0), "resource": RESOURCES[i % 3][i // 3 % len(RESOURCES[i % 3])]}
        for i in range(24)
    ]
    big["districts"] = [
        {"id": f"{REGIONS[r]}_{n}", "region": r, "name": f"{REGIONS[r].title()} Ward {n + 1}",
         "level_range": [15 + 10 * r + 3 * n, 18 + 10 * r + 3 * n], "center": places[r].pop(0)}
        for r in range(3) for n in range(3)
    ]
    big["walkable_cell_count"] = sum(s in (1, 2, 3, 5) for s in big["surfaces"])
    return big


if __name__ == "__main__":
    Path(sys.argv[1]).write_text(json.dumps(grand(founding())), "utf-8")
