"""Guild floor plan in glTF millimetres. North is -Z, height is Y."""

import json
from pathlib import Path

RUNTIME = Path(__file__).resolve().parents[3] / "assets/runtime"
CELL = 500
WEST, NORTH, EAST, SOUTH = -13000, -12000, 13000, 10000
WING = 6500
WING_NORTH, WING_SOUTH = -6500, 8500
PORTAL = 1500
SPAWN, EXIT = (250, 0, 8750), (0, 0, 9750)
TABLE = (0, 1077, 0)
HEARTH = (0, 970, -6230)
STAIR_X, FOOT, LANDING = 5000, -250, -7250
RISE, STEPS = 3360, 21
SIDES = (-1, 1)
BLOCKED, STONE, WOOD = 0, 2, 5

# Wick centres, also used to build the lamp meshes and light the Cycles shot.
CROWNS = [(0, 4880, 3450), (-9640, 3960, -950), (9640, 3960, -950)]
LAMPS = [(0, RISE + 1310, -10530)]
for side in SIDES:
    LAMPS.extend(
        (side * x, y, z)
        for x, y, z in [
            (2200, 2370, 9400),
            (3700, 1490, 5500),
            (5870, 2360, 3500),
            (3500, 1510, FOOT),
            (6440, 3400, -3750),
            (3500, RISE + 1510, LANDING),
            (11960, 1980, -4560),
            (7070, 2120, -500),
            (11960, 1980, 3170),
            (7460, 1980, 7250),
        ]
    )


def wing(x, z):
    """Leave a half-cell or more of clearance around the furniture."""
    a = abs(x)
    if a >= 11500 or not -5000 <= z < 8000:
        return BLOCKED
    if a < 7500 and (z < 0 or 3000 <= z < 4000):
        return BLOCKED  # Door piers
    if a < 8000 and z >= 6500:
        return BLOCKED  # Standing lantern
    if 9000 <= a < 11500 and 3500 <= z < 6500:
        return BLOCKED  # Celestial globe or Archon's bell
    if x < 0 and 7500 <= a < 11000 and -4500 <= z < -1500:
        return BLOCKED  # Reading desk and chair
    if x > 0 and (a < 9000 or a >= 10000) and z < -2500:
        return BLOCKED  # Two suits of plate
    return STONE


def sample(x, z):
    a = abs(x)
    if a >= 6000:
        if 500 <= z < 2500 and a < 7000:
            return STONE, 0
        return (wing(x, z) if a >= 7000 else BLOCKED), 0
    if z < -8000:
        if z < -11000 or (a < 2000 and z < -9500):
            return BLOCKED, 0  # Back wall and writing desk
        return WOOD, RISE
    if z < 500 and a >= 3000:
        if a < 4000:
            return BLOCKED, 0  # Stair stringer and newels
        rise = min(RISE, max(0, (FOOT - z) * RISE // (FOOT - LANDING)))
        return WOOD, rise
    if z < -5000 or (a < 1500 and abs(z) < 1000):
        return BLOCKED, 0  # Hearth and map table
    if 2000 <= a < 5500 and 3500 <= z < 7500:
        return BLOCKED, 0  # Both council tables with their benches
    if (a >= 1500 and z >= 9000) or (a >= 5500 and 2500 <= z < 4000):
        return BLOCKED, 0  # Entrance and side pier lamps
    return STONE, 0


def centres():
    for z in range(NORTH + CELL // 2, SOUTH, CELL):
        for x in range(WEST + CELL // 2, EAST, CELL):
            yield x, z, *sample(x, z)


def pos(p):
    return dict(zip("xyz", (v / 1000 for v in p), strict=True))


def export():
    path = RUNTIME / "continent_meta.json"
    data = json.loads(path.read_bytes())
    cells = list(centres())
    data["interior_shrine"] = {
        "grid_width": (EAST - WEST) // CELL,
        "grid_depth": (SOUTH - NORTH) // CELL,
        "origin_x": WEST / 1000,
        "origin_z": NORTH / 1000,
        "cell_size": CELL / 1000,
        "surfaces": [s for _, _, s, _ in cells],
        "heights_mm": [y for _, _, _, y in cells],
        "regions": [0] * len(cells),
        "spawn": pos(SPAWN),
        "exit_door": pos(EXIT),
        "hearth_pos": pos(HEARTH),
        "map_table_pos": pos(TABLE),
        "lantern_positions": [[v / 1000 for v in p] for p in LAMPS + CROWNS],
    }
    data["audio_anchors"]["interior_hearth"] = pos(HEARTH)
    path.write_text(json.dumps(data, separators=(",", ":"), ensure_ascii=False) + "\n")


if __name__ == "__main__":
    export()
