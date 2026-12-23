"""Read-only checks on the shipped atlas. No import from the Blender generator."""

from collections import Counter, deque
from functools import lru_cache
from hashlib import sha256
import json
from math import cos, dist, hypot, isfinite, radians, sin

from .layout import DEPTH, NORTH, PLACES, SEA, WALK, WATER, WEST, WIDTH, index, point

SHRINE = "2146c2c9a86b958d22a46fe62073c0ad7fa0f5cd453a5d1ed5ece960271b74d8"
RESOURCES = {"ley_herb", "sunwheat", "tally_ore", "driftwood", "tide_pearl", "salt_reed",
             "amber_sap", "heartwood_timber"}
AUDIO = {"valdoria_waterfall", "solmere_ocean_surf", "aethelwood_crystal_spring", "interior_hearth"}
HALF_BEAM, HALF_LENGTH = 1.65, 2.34
LEGACY = {
    "waterfall", "pond_center", "waystone_arch", "shrine_door", "lantern_positions", "canopy_pivot",
    "valdoria_bridge", "valdoria_waystone_arch", "valdoria_guild_shrine_door", "Bridge_Valdoria_Solmere",
    "solmere_abbey_terrace", "solmere_sea_arch_bridge", "solmere_waystone_arch", "solmere_ferry_quay",
    "Bridge_Valdoria_Aethelwood", "aethelwood_ritual_circle", "aethelwood_watchtower_terrace",
    "aethelwood_waystone_arch", "aethelwood_cove_pier", "solmere_upper_cloister",
}


def xyz(obj, prefix=""):
    p = tuple(obj[prefix + axis] for axis in "xyz")
    assert all(map(isfinite, p)), p
    return p


def read_atlas(path):
    raw = path.read_text()
    m = json.loads(raw)
    hall = json.dumps(m["interior_shrine"], separators=(",", ":"))
    assert hall in raw and sha256(hall.encode()).hexdigest() == SHRINE, "Grand Guild Hall changed"
    assert (m["grid_width"], m["grid_depth"], m["cell_size"]) == (480, 420, 0.5)
    assert (m["origin_x"], m["origin_z"]) == (WEST, NORTH)
    for name, lo, hi in (("surfaces", 0, 5), ("regions", 0, 2), ("heights_mm", -32768, 32767)):
        values = m[name]
        assert len(values) == WIDTH * DEPTH and all(type(v) is int and lo <= v <= hi for v in values), name
    assert set(m["surfaces"]) == set(range(6))
    poi = m["points_of_interest"]
    assert LEGACY | set(PLACES) <= poi.keys()
    assert poi["waystone_arch"] == poi["valdoria_waystone_arch"]
    assert poi["shrine_door"] == poi["valdoria_guild_shrine_door"]
    assert poi["waterfall"] == poi["valdoria_waterfall"]
    assert len(poi["canopy_pivot"]) == 3 and poi["lantern_positions"] == m["lantern_positions"][0]
    assert set(m["audio_anchors"]) == AUDIO
    for name, anchor in m["audio_anchors"].items():
        if name == "interior_hearth":
            assert anchor == m["interior_shrine"]["hearth_pos"]
        else:
            assert anchor == poi[name] and m["surfaces"][index(anchor["x"], anchor["z"])] == WATER
    return m


def grade(m):
    """Check all four undirected offsets, including diagonals even across a blocked corner."""
    surface, heights = m["surfaces"], m["heights_mm"]
    peak = 0
    for i, code in enumerate(surface):
        if code not in WALK:
            continue
        assert 0 < i % WIDTH < WIDTH - 1 and 0 < i // WIDTH < DEPTH - 1, "Grid edge open"
        for j in (i + 1, i + WIDTH, i + WIDTH - 1, i + WIDTH + 1):
            if surface[j] in WALK:
                step = abs(heights[i] - heights[j])
                if step > 260:
                    raise ValueError(f"Step {step} mm at {point(i)} to {point(j)}")
                peak = max(peak, step)
    return peak


def interpolation_bound(m):
    """Bound every partial sum, including the final round-to-nearest correction."""
    # FreeWorldMap::sample_height_mm uses i32 with nonnegative axis weights.
    # Each axis sums to 500. Omitting non-walkable neighbours only lowers the bound.
    scale = round(m["cell_size"] * 1000) ** 2
    peak = max(abs(h) for h, s in zip(m["heights_mm"], m["surfaces"]) if s in WALK)
    if peak * scale + scale // 2 >= 2**31:
        raise ValueError(f"Height interpolation overflow at {peak} mm")
    return peak


def flood(m):
    x, _, z = xyz(m["spawn"])
    seed = index(x, z)
    surface = m["surfaces"]
    assert surface[seed] in WALK
    queue = deque([seed])
    reached = {seed}
    while queue:
        i = queue.popleft()
        for j in (i - 1, i + 1, i - WIDTH, i + WIDTH):
            if j not in reached and surface[j] in WALK:
                reached.add(j)
                queue.append(j)
    return reached


def ground(m, reached, name, pos, region=None):
    x, y, z = xyz(pos)
    i = index(x, z)
    if i not in reached:
        raise ValueError(f"Unreachable {name} at {(x, z)}")
    assert point(i) == (x, z) and m["heights_mm"][i] == round(y * 1000), (name, pos)
    if region is not None:
        assert m["regions"][i] == region, (name, region, m["regions"][i])
    return i


def network(m, reached):
    poi = m["points_of_interest"]
    ground(m, reached, "spawn", m["spawn"], 0)
    for name in ("waystones", "region_centers"):
        assert [p["region"] for p in m[name]] == [0, 1, 2]
        for j, p in enumerate(m[name]):
            ground(m, reached, f"{name}[{j}]", p, j)
    for label in PLACES:
        ground(m, reached, label, poi[label])
    for key, place, region in [("solmere_dock", "solmere_ferry_quay", 1),
                               ("aethelwood_dock", "aethelwood_cove_pier", 2)]:
        dock = m["skiff_route"][key]
        ground(m, reached, key, dock, region)
        assert xyz(dock) == xyz(poi[place])
        assert 1.5 < dist(xyz(dock), xyz(dock, "water_")) < 4
    belfry = m["sunken_belfry_entrance"]
    assert belfry["stand"] == poi["valdoria_sunken_belfry_terrace"]
    ground(m, reached, "Sunken Belfry", belfry["stand"], 0)
    x, y, z = xyz(belfry["portal_pos"])
    yaw = radians(belfry["yaw_deg"])
    expected = (x + 2.5 * sin(yaw), y, z + 2.5 * cos(yaw))
    assert dist(xyz(belfry["stand"]), expected) < 0.001, ("Belfry approach", belfry["stand"], expected)
    assert len(reached) == m["walkable_cell_count"] == sum(s in WALK for s in m["surfaces"])
    assert 16000 <= len(reached) / 4 <= 22000


def riding_lanes(m):
    """Keep the middle eight half-metre cells unobstructed at every station."""
    for name, x, z, dx, dz, length in [
        ("Kip", -58, 18, 1, 0, 26), ("causeway", 26, 14, 1, 0, 30),
        ("sea arch", 85, 14, 1, 0, 22), ("roots", -26, -54, 0, 1, 22),
        ("ferry", 88, -50, 0, 1, 15), ("cove", 8, -95, 1, 0, 11.5),
        ("coral", 95, 44, 1, 0, 14), ("boardwalk", 94, -23, 1, 0, 14),
        ("harbour", -74, 49, 0, 1, 18),
    ]:
        for i in range(round(2 * length)):
            for j in range(-4, 4):
                a, b = x + (i*dx + j*dz)/2, z + (i*dz + j*dx)/2
                assert m["surfaces"][index(a, b)] in WALK, (name, "riding width", a, b)


def mounted(m):
    """Flood the safe centres for a 4 m diameter disc, including its whole swept width."""
    # At lattice corners the disc covers eight cells across, excluding the four
    # far corners. Each cardinal advance consumes one row of the next footprint.
    offsets = [x + z * WIDTH for z in range(-4, 4) for x in range(-4, 4)
               if x not in (-4, 3) or z not in (-4, 3)]
    s = m["surfaces"]
    safe = [0] * len(s)
    for i, v in enumerate(s):
        if v in WALK and 4 <= i % WIDTH <= WIDTH - 4 and 4 <= i // WIDTH <= DEPTH - 4:
            if all(s[i + d] in WALK for d in offsets):
                safe[i] = v
    centers = flood(dict(m, surfaces=safe))
    for patrol in m["patrol_anchors"]:
        x, _, z = xyz(patrol["pos"])
        assert index(x, z) in centers, ("Narrow riding approach", patrol["id"])
    stops = [*m["waystones"], *m["region_centers"], m["sunken_belfry_entrance"]["stand"]]
    stops += [m["points_of_interest"][k] for k in (
        "valdoria_guild_shrine_door", "valdoria_bellwrights_yard", "solmere_upper_cloister",
        "solmere_ferry_quay", "aethelwood_cove_pier", "aethelwood_ritual_circle")]
    approach = [a + b * WIDTH for a in range(-3, 5) for b in range(-3, 5)
                if hypot(0.5 * a - 0.25, 0.5 * b - 0.25) <= 2]
    for dest in stops:
        x, _, z = xyz(dest)
        i = index(x, z)
        assert any(i + d in centers for d in approach), ("Narrow approach", dest)
    print("4 m riding route from the arrival pier to all 18 patrols, plazas, docks and waystones")


def exploration(m, reached):
    districts = {d["id"]: d for d in m["districts"]}
    for group, n in [("districts", 3), ("patrol_anchors", 6), ("harvest_sites", 8)]:
        rows = m[group]
        assert Counter(d["region"] for d in rows) == {0: n, 1: n, 2: n}
        assert len({d["id"] for d in rows}) == 3 * n
    for d in districts.values():
        r = d["region"]
        lo, hi = d["level_range"]
        assert d["name"] and 15 + r * 10 <= lo < hi <= 25 + r * 10
        ground(m, reached, d["name"], d["center"], r)
    patrols, sites = m["patrol_anchors"], m["harvest_sites"]
    assert {d["id"] for d in patrols} == set(range(6)) | set(range(19, 31)), "Patrol IDs"
    assert len({d["key"] for d in patrols}) == 18, "Ambiguous patrol key"
    assert {d["resource"] for d in sites} == RESOURCES
    assert {d["id"] for d in sites} == set(range(12)) | set(range(44, 56)), "Harvest IDs"
    assert Counter(d["district"] for d in patrols) == {key: 2 for key in districts}
    for site in sites:
        assert site["stand"] == site["pos"] and site["key"] == site["resource"]
    occupied, fields = set(), set()
    for entry in patrols + sites:
        r = entry["region"]
        assert districts[entry["district"]]["region"] == r
        i = ground(m, reached, entry["id"], entry["pos"], r)
        assert i not in occupied
        occupied.add(i)
    for d in patrols:
        assert d["species_hint"] and d["pack_tier"] in (1, 2, 3)
        x, _, z = xyz(d["pos"])
        i = index(x, z)
        cells = {i + dx + WIDTH * dz for dx in range(-13, 14) for dz in range(-13, 14)}
        assert fields.isdisjoint(cells), d["id"]
        for j in cells:
            assert j in reached and m["heights_mm"][j] == m["heights_mm"][i], ("Combat field", d["id"], point(j))
            assert m["regions"][j] == d["region"]
        fields.update(cells)
    assert all(index(p["pos"]["x"], p["pos"]["z"]) not in fields for p in sites)
    return fields


def spline(values, i, t):
    """Match the Rust integer Catmull-Rom, including truncation toward zero."""
    b, c = values[i:i + 2]
    a = values[i - 1] if i else 2 * b - c
    d = values[i + 2] if i < 6 else 2 * c - b
    u, v, w = c - a, 2 * a - 5 * b + 4 * c - d, d - a + 3 * (b - c)

    def scale(n):
        return int(t * n / 1000)

    return (b + int(scale(u + scale(v + scale(w))) / 2)) / 1000, u + scale(2 * v + scale(3 * w))


def track(route, curved):
    points = [xyz(route["solmere_dock"], "water_"), *map(xyz, route["waypoints"]),
              xyz(route["aethelwood_dock"], "water_")]
    assert len(points) == 8 and all(y == SEA for _, y, _ in points)
    xs, _, zs = zip(*(tuple(round(1000 * p) for p in row) for row in points))
    for tick in range(7001):
        i = min(6, tick // 1000)
        t = tick - i * 1000
        if curved:
            (x, dx), (z, dz) = spline(xs, i, t), spline(zs, i, t)
        else:
            dx, dz = xs[i + 1] - xs[i], zs[i + 1] - zs[i]
            x, z = (xs[i] + dx * t / 1000) / 1000, (zs[i] + dz * t / 1000) / 1000
        length = hypot(dx, dz)
        yield x, z, dx / length, dz / length


def voyage(m, navigable=None):
    """Test the hull in both directions against every nearby non-water cell square."""
    beam, reach = HALF_BEAM, HALF_LENGTH
    @lru_cache(None)
    def obstacles(i):
        assert 8 <= i % WIDTH < WIDTH - 8 and 8 <= i // WIDTH < DEPTH - 8
        cells = (i + a + b * WIDTH for a in range(-7, 8) for b in range(-7, 8))
        return [point(j) for j in cells if m["surfaces"][j] != WATER or m["heights_mm"][j] != -350
                or (navigable is not None and j not in navigable)]

    route = m["skiff_route"]
    for curved in (False, True):
        previous, distance = None, 0
        for tick, (x, z, u, v) in enumerate(track(route, curved)):
            if tick in (0, 7000):
                dock = route["solmere_dock" if tick == 0 else "aethelwood_dock"]
                yaw = dock["yaw_mrad"] / 1000
                assert hypot(u - sin(yaw), v - cos(yaw)) < 0.001, "Skiff heading at berth"
            distance += dist(previous, (x, z)) if previous else 0
            previous = (x, z)
            # Four separating axes for an oriented hull and an axis-aligned tile.
            radius = (abs(u) + abs(v)) * 0.25
            for a, b in obstacles(index(x, z)):
                dx, dz = a - x, b - z
                if (abs(dx * v - dz * u) <= beam + radius and abs(dx * u + dz * v) <= reach + radius
                        and abs(dx) <= abs(u) * reach + abs(v) * beam + 0.25
                        and abs(dz) <= abs(v) * reach + abs(u) * beam + 0.25):
                    raise ValueError(f"Skiff hull crosses land at {(a, b)}")
        assert 86 < distance < 96, distance
    return distance


def controls(m):
    def reject(check, bad, reason):
        try:
            check(bad)
        except ValueError as exc:
            assert str(exc).startswith(reason), exc
            return
        raise AssertionError(f"Negative control accepted {reason}")

    blocked = m["surfaces"].copy()
    for z in range(8, 21):
        for half in (0, 0.5):
            blocked[index(41, z + half)] = 0
    reject(lambda data: network(data, flood(data)), dict(m, surfaces=blocked), "Unreachable waystones[1]")
    cliff = m["heights_mm"].copy()
    i = index(m["spawn"]["x"], m["spawn"]["z"])
    cliff[i] = cliff[i + 1] + 400
    reject(grade, dict(m, heights_mm=cliff), "Step 400 mm")
    cliff[i] = 8590
    reject(interpolation_bound, dict(m, heights_mm=cliff), "Height interpolation overflow")
    shoal = m["surfaces"].copy()
    x, z, *_ = list(track(m["skiff_route"], True))[3450]
    shoal[index(x, z)] = 2
    reject(voyage, dict(m, surfaces=shoal), "Skiff hull crosses")
