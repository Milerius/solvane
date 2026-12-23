"""Sample actual deck triangles. Reserve body space before flooding the shore."""

from collections import Counter
import json
from math import ceil, floor

from .ground import BOUNDS
from .kit import foundry
from .layout import (
    BLOCKED, CENTRES, CLEARINGS, DEPTH, DISTRICTS, DOCKS, FALL, GATHER, GRASS, NORTH,
    OAK, OUT, PLACES, POND, PORTAL, SAIL, SEA, SPAWN, SPRING, SPRING_WATER,
    STAND, STONE, WALK, WATER,
    WAYSTONES, WEST, WIDTH, YAW, index, point,
)
from .relief import coast, path, sample

COUNT = WIDTH * DEPTH
MOVES = (1, -1, WIDTH, -WIDTH)


def box(x0, x1, z0, z1):
    for j in range(max(0, floor((z0 - NORTH) * 2)), min(DEPTH, ceil((z1 - NORTH) * 2))):
        for i in range(max(0, floor((x0 - WEST) * 2)), min(WIDTH, ceil((x1 - WEST) * 2))):
            yield i + WIDTH * j


def unpack(triangle):
    return [(x, -z, y) for (x, z, y), _ in triangle[0]]


def under(tri):
    x, z, _ = zip(*tri)
    (a, b, h), (u, v, j), (p, q, k) = tri
    det = (v - q) * (a - p) + (p - u) * (b - q)
    if abs(det) < 1e-8:
        return
    for i in box(min(x), max(x), min(z), max(z)):
        dx, dz = point(i)
        s = ((v - q) * (dx - p) + (p - u) * (dz - q)) / det
        t = ((q - b) * (dx - p) + (a - p) * (dz - q)) / det
        if min(s, t, 1 - s - t) >= -1e-6:
            yield i, round(1000 * (h * s + j * t + k * (1 - s - t)))


def province(x, z):
    if z < -43 and x < 42:
        return 2
    return int(x >= 41)


def pos(x, y, z):
    return dict(x=x, y=y, z=z)


class Atlas:
    def __init__(self):
        self.floor = [WATER] * COUNT
        self.height = [round(SEA * 1000)] * COUNT
        self.region = [province(*point(i)) for i in range(COUNT)]
        self.lights = []
        self.solid = {}
        self.decks = {}

    def terrain(self, r):
        for i in box(*BOUNDS[r]):
            x, z = point(i)
            d = sample(r, x, z, coast)
            if d <= 0:
                continue
            assert i not in self.decks, ("deck cut into province", x, z)
            self.region[i] = r
            self.height[i] = round(sample(r, x, z) * 1000)
            self.floor[i] = STONE if sample(r, x, z, path) <= 0 else GRASS
            # The cove stairs meet the rock edge head on, with a 90 mm overlap.
            landing = r == 2 and 7 < x < 8 and abs(z + 95) < 2.25
            if d < 0.62 and not landing:
                self.floor[i] = BLOCKED

    def deck(self, part, start, count, kind, key):
        for triangle in part[start:start + count]:
            for i, h in under(unpack(triangle)):
                if key == "tidal" or (kind == WATER and self.floor[i] != WATER):
                    continue
                if kind != WATER:
                    self.decks[i] = key
                self.height[i] = h
                self.floor[i] = kind
                self.region[i] = province(*point(i))

    def obstruction(self, key, tri, riser):
        x, z, y = zip(*tri)
        # Include the rail, foliage and load-bearing walls. Low inlays are safe.
        low, high = min(y) - 3.05, max(y) - (0.28 if riser else 0.12)
        if high < -0.18:
            return
        for i in box(min(x) - 0.08, max(x) + 0.08, min(z) - 0.08, max(z) + 0.08):
            if self.floor[i] in WALK and low <= self.height[i] / 1000 <= high:
                self.solid[i] = key

    def add(self, shop):
        self.lights.append(shop.lights)
        self.terrain(shop.region)
        omit, risers = {}, set()
        for (key, mat), rows in shop.spans.items():
            batch = foundry.GEOMETRY[key][mat]
            skipped = omit[key, mat] = set()
            for kind, label, start, count in rows:
                if isinstance(kind, int) and kind != GRASS:
                    self.deck(batch, start, count, kind, label)
                if label in ("coral", "stair") and kind == "base":
                    risers.update((key, mat, i) for i in range(start, start + count))
                if kind not in ("base", "cloth"):
                    skipped.update(range(start, start + count))
        for key, parts in foundry.GEOMETRY.items():
            for mat, batch in parts.items():
                skipped = omit.get((key, mat), ())
                for j, tri in enumerate(batch):
                    if j not in skipped:
                        self.obstruction(key, unpack(tri), (key, mat, j) in risers)
        for x, z, w, d in shop.blocks:
            for i in box(x - w, x + w, z - d, z + d):
                if self.floor[i] in WALK:
                    self.solid[i] = "footprint"

    def finish(self):
        for i in self.solid:
            self.floor[i] = BLOCKED
        # The cliff ledge is scenery if it is too narrow to join a ride surface.
        start = index(*SPAWN)
        reached, pending = {start}, [start]
        while pending:
            i = pending.pop()
            for step in MOVES:
                j = i + step
                if self.floor[j] in WALK and j not in reached:
                    reached.add(j)
                    pending.append(j)
        for i in range(COUNT):
            if self.floor[i] in WALK and i not in reached:
                self.floor[i] = BLOCKED
        print("Walkable cells by region", Counter(self.region[i] for i in reached), len(reached),
              "total,", len(reached) / 4, "square metres", flush=True)

    def stand(self, x, z):
        i = index(x, z)
        if self.floor[i] not in WALK:
            raise ValueError(f"Unreachable {(x, z)} on {self.floor[i]} near {self.solid.get(i)}")
        a, b = point(i)
        return pos(a, self.height[i] / 1000, b)

    def route(self):
        route = dict(waypoints=[pos(x, SEA, z) for x, z in SAIL[1:-1]])
        for (key, stand, yaw), (x, z) in zip(DOCKS, (SAIL[0], SAIL[-1])):
            route[key + "_dock"] = dict(**self.stand(*stand), water_x=x, water_y=SEA, water_z=z,
                                         yaw_mrad=yaw)
        return route

    def landmarks(self):
        points = {k: self.stand(*p) for k, p in PLACES.items()}
        waterfall = pos(FALL[0], 4.86, FALL[1])
        spring = pos(SPRING[0], SPRING_WATER, SPRING[1])
        surf = pos(98, SEA, 35)
        points.update(waterfall=waterfall, pond_center=dict(x=POND[0], y=3.745, z=POND[1], rx=3.3, rz=3.3),
                      waystone_arch=points["valdoria_waystone_arch"], shrine_door=points["valdoria_guild_shrine_door"],
                      lantern_positions=self.lights[0], canopy_pivot=[OAK[0], 10.4, OAK[1]],
                      valdoria_waterfall=waterfall, aethelwood_crystal_spring=spring, solmere_ocean_surf=surf)
        return points

    def exploration(self):
        districts, patrols, sites = [], [], []
        for i, (key, title, levels, center) in enumerate(DISTRICTS):
            districts.append(dict(id=key, region=i // 3, name=title, level_range=levels, center=self.stand(*center)))
        for i, (d, key, species, tier, x, z, _) in enumerate(CLEARINGS):
            # Keep the six founding packs. IDs 6 through 18 are island and dungeon encounters.
            patrols.append(dict(id=i if i < 6 else i + 13, key=key, region=d // 3,
                                district=DISTRICTS[d][0], pos=self.stand(x, z),
                                species_hint=species, pack_tier=tier))
        for i, (d, resource, x, z) in enumerate(GATHER):
            sites.append(dict(id=i if i < 12 else i + 32, region=d // 3, district=DISTRICTS[d][0],
                              pos=self.stand(x, z), resource=resource, key=resource, stand=self.stand(x, z),
                              radius_m=1.5))
        return dict(districts=districts, patrol_anchors=patrols, harvest_sites=sites,
                    sunken_belfry_entrance=dict(stand=self.stand(*STAND), portal_pos=pos(*PORTAL), yaw_deg=YAW))

    def export(self, folder):
        old = json.loads((OUT / "continent_meta.json").read_text())
        points = self.landmarks()
        marked = lambda row: [dict(region=i, **self.stand(*p)) for i, p in enumerate(row)]
        audio = {k: points[k] for k in ("valdoria_waterfall", "solmere_ocean_surf", "aethelwood_crystal_spring")}
        audio["interior_hearth"] = old["interior_shrine"]["hearth_pos"]
        data = dict(grid_width=WIDTH, grid_depth=DEPTH, cell_size=0.5, origin_x=WEST, origin_z=NORTH,
                    surfaces=self.floor, heights_mm=self.height, regions=self.region, spawn=self.stand(*SPAWN),
                    skiff_route=self.route(), interior_shrine=old["interior_shrine"], points_of_interest=points,
                    region_centers=marked(CENTRES), waystones=marked(WAYSTONES), lantern_positions=self.lights,
                    audio_anchors=audio, walkable_cell_count=sum(k in WALK for k in self.floor), **self.exploration())
        (folder / "continent_meta.json").write_text(json.dumps(data, separators=(",", ":"), allow_nan=False) + "\n")
