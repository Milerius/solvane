"""Measure geometry in the exported scene, independently of the terrain functions."""

from collections import Counter, defaultdict
from math import atan2, ceil, dist, floor, hypot, pi

from .layout import CHUNKS, DEPTH, GRASS, NORTH, OUT, SEA, WALK, WATER, WEST, WIDTH, index, point
from .routes import HALF_BEAM, HALF_LENGTH, voyage, xyz
from .runtime import Scene


def tiles(triangle):
    x, _, z = zip(*triangle)
    for row in range(floor(min(z)), floor(max(z)) + 1):
        for col in range(floor(min(x)), floor(max(x)) + 1):
            yield col, row


def cells(triangle, pad=0):
    """All grid centres inside the horizontal bounding box, including boundary ties."""
    x, _, z = zip(*triangle)
    left = max(0, ceil(2 * (min(x) - pad - WEST) - 0.50001))
    right = min(WIDTH, floor(2 * (max(x) + pad - WEST) + 0.50001))
    start = max(0, ceil(2 * (min(z) - pad - NORTH) - 0.50001))
    end = min(DEPTH, floor(2 * (max(z) + pad - NORTH) + 0.50001))
    for j in range(start, end):
        for i in range(left, right):
            yield j * WIDTH + i


def cross(ax, az, bx, bz):
    return ax * bz - az * bx


class Plane:
    """Floor triangle as an affine function, plus an inclusive XZ footprint."""

    def __init__(self, tri):
        (x, y, z), (b, h, c), (p, k, q) = tri
        det = cross(b - x, c - z, p - x, q - z)
        self.x, self.y, self.z = x, y, z
        self.dx, self.dz = (h - y), (k - y)
        self.a, self.b = (q - z) / det, (x - p) / det
        self.c, self.d = (z - c) / det, (b - x) / det

    def height(self, x, z, clip=True):
        u = self.a * (x - self.x) + self.b * (z - self.z)
        v = self.c * (x - self.x) + self.d * (z - self.z)
        if clip and min(u, v, 1 - u - v) < -1e-5:
            return None
        return self.y + self.dx * u + self.dz * v

    def hits(self, edge):
        (x, y, z), (a, b, c) = edge
        start = y - self.height(x, z, False)
        end = b - self.height(a, c, False)
        if abs(start) < 0.001 and self.height(x, z) is not None:
            return True
        if start * end > 0 or start == end:
            return False
        t = start / (start - end)
        return self.height(x + t * (a - x), z + t * (c - z)) is not None


class Survey:
    def __init__(self, atlas):
        self.map = atlas
        self.floors = defaultdict(list)
        self.bases = []
        self.tops = {}
        self.water = {}
        self.obstacles = {}
        self.reefs = set()
        self.light_count = 0

    def floor(self, k, label, tri):
        p = Plane(tri)
        if k != WATER:
            for tile in tiles(tri):
                self.floors[tile].append(p)
        if k == "bed":
            return
        table = self.water if k == WATER else self.tops
        for i in cells(tri):
            y = p.height(*point(i))
            if y is not None and (i not in table or y > table[i][0]):
                table[i] = (y, k, label)

    def collision(self, tri, name):
        # Hardware below a rider's feet and above the mount's head is harmless.
        lo, hi = min(v[1] for v in tri), max(v[1] for v in tri)
        if hi <= 0:
            return
        for i in cells(tri):
            if self.map["surfaces"][i] in WALK:
                y = self.map["heights_mm"][i] / 1000
                if lo < y + 3 and hi > y + 0.281:
                    self.obstacles[i] = name

    def include(self, p):
        tags = {}
        for role, name, first, size in p.spans:
            assert 0 <= first < first + size <= len(p.faces)
            if role == "base":
                self.bases.append((name, list(p.triangles(first, size))))
            for i in range(first, first + size):
                assert i not in tags
                tags[i] = (role, name)
        for i, t in enumerate(p.triangles()):
            role, name = tags.get(i, (None, p.name))
            # Include protruding rock, timber, foliage and railings in the bay.
            # The hull rides 0.32 m below datum and the mast reaches 4.41 m above.
            if (role != WATER and min(a[2] for a in t) < -47 and max(a[0] for a in t) > 17
                    and min(a[1] for a in t) < SEA + 4.55 and max(a[1] for a in t) > SEA - 0.46):
                self.reefs.update(cells(t, pad=0.25))
            if role in WALK or role in (WATER, "bed"):
                self.floor(role, name, t)
            elif role in (None, "base", "cloth"):
                self.collision(t, name)
            else:
                assert role in ("grass", "riser", "cliff")

    def attached(self, rows):
        for tri in rows:
            edges = tuple(zip(tri, tri[1:] + tri[:1]))
            for tile in tiles(tri):
                for plane in self.floors.get(tile, ()):
                    if any(plane.hits(edge) for edge in edges):
                        return True
        return False

    def supports(self):
        missing = [(name, tuple(round(v, 2) for v in rows[0][0]))
                   for name, rows in self.bases if not self.attached(rows)]
        assert not missing, ("Floating bases", len(missing), missing[:14])
        counts = Counter(name for name, _ in self.bases)
        required = {"river", "causeway", "living_root", "watchtower", "townhouse", "tree",
                    "guild_hall", "abbey", "belfry_hill", "ferry", "coral", "cove", "SunkenBelfry"}
        assert required <= counts.keys() and counts["waystone"] == 6 and counts["lamp"] >= 50
        lamp = next(rows for label, rows in self.bases if label == "lamp")
        lifted = [tuple((x, y + 20, z) for x, y, z in tri) for tri in lamp]
        assert not self.attached(lifted), "Floating lamp negative control"
        print(len(self.bases), "grounded foundations, including the portal and all waystone piers")

    def check_cells(self, reached):
        missing = reached - self.tops.keys()
        assert not missing, ("No geometry", len(missing), [point(i) for i in sorted(missing)[:5]])
        errors = []
        decks = Counter()
        for i in sorted(reached):
            height, k, label = self.tops[i]
            target = self.map["heights_mm"][i]
            surface = self.map["surfaces"][i]
            if abs(height * 1000 - target) > 1 or (k != GRASS and surface != k):
                errors.append((point(i), label, round(height, 4), target, k, surface))
            if k != GRASS:
                decks[label] += 1
        assert not errors, ("Floor mismatch", len(errors), errors[:10])
        assert not self.obstacles, ("Clearance", Counter(self.obstacles.values()),
                                    [(point(i), self.obstacles[i]) for i in list(self.obstacles)[:6]])
        assert {"river", "causeway", "sea_arch", "living_root", "quay", "cove", "spiral",
                "coral", "ferry", "reed_walk"} == decks.keys()
        print(len(reached), "mesh heights match within 1 mm, rider headroom clear on all decks and roads")

    def lights(self, r, batches):
        key = ("Anim_Lanterns", "Anim_Solmere_Lanterns", "Anim_Aethel_Lanterns")[r]
        glass = set(next(p.vertices for p in batches if p.name == key and p.material == 2))
        lamps = self.map["lantern_positions"][r]
        assert len(lamps) == len(set(map(tuple, lamps))) and len(glass) == 18 * len(lamps)
        for pos in lamps:
            near = [p for p in glass if dist(pos, p) < 0.55]
            assert len(near) == 18, (key, pos, len(near))
            x, y, z = zip(*near)
            assert abs(sum(x)/18 - pos[0]) < 0.001 and abs(sum(z)/18 - pos[2]) < 0.001
            assert min(y) < pos[1] < max(y)
        self.light_count += len(lamps)

    def landmarks(self, scene, r, batches):
        poi = self.map["points_of_interest"]
        shifts = {n["name"]: n["translation"] for n in scene.roots if "translation" in n}
        if r == 0:
            assert shifts["Anim_Canopy"] == poi["canopy_pivot"]
            x, y, z = xyz(poi["pond_center"])
            assert dist(shifts["Anim_Pond"], (x, y + 0.025, z)) < 0.001
            for i, dx in enumerate((1.39, -1.39)):
                assert dist(shifts[f"Anim_Koi_{i}"], (x + dx, y, z)) < 0.001
            x, y, z = xyz(poi["valdoria_waterfall"])
            assert shifts["Anim_Waterfall"] == [x, y, z]
            curtain = next(p for p in batches if p.name == "Anim_Waterfall" and p.material == 5)
            for side in (-1, 1):
                heights = [h for u, h, _ in curtain.vertices if (u - x) * side > 0]
                assert min(heights) <= SEA and max(heights) >= 11.5
        if r == 2:
            x, y, z = xyz(poi["aethelwood_crystal_spring"])
            assert shifts["Anim_Aethel_Spring"] == [x, y, z]
            for i in range(2):
                key = "Anim_Aethel_Monolith_" + str(i)
                assert shifts[key][::2] == [x, z]
                occupied = set()
                for p in batches:
                    if p.name != key:
                        continue
                    for a, b, c in p.vertices:
                        # The two trios sway by up to 0.27 radians and bob by 115 mm.
                        # Bound every vertex within its own 60 degree sector at all times.
                        delta = atan2(c - z, a - x) - 0.14
                        slot = round(delta * 3 / pi)
                        assert abs(delta - slot * pi / 3) + 0.27 < pi / 6
                        assert 3.2 < hypot(a - x, c - z) < 5 and b - 0.115 > y + 1
                        occupied.add(slot % 6)
                assert occupied == {i, i + 2, i + 4}

    def entrance(self, root):
        doors = Scene(root / "dungeon_entrances.glb")
        portal = self.map["sunken_belfry_entrance"]
        node = next(n for n in doors.roots if n["name"] == "Entrance_SunkenBelfry")
        assert tuple(node["translation"]) == xyz(portal["portal_pos"])
        assert portal["yaw_deg"] == 0 and not node.get("rotation")
        shell, *_ = doors.primitives(lambda name: name == node["name"])
        self.bases.append(("SunkenBelfry", list(shell.triangles())))
        self.include(shell)

    def transit(self):
        # A player visits the preserved Guild Hall in a separate space. Its
        # exterior pack still contains the short original spans, now below ground.
        transit = Scene(OUT / "transit_and_interior.glb")
        for p in transit.primitives(lambda name: name not in ("Interior_Shrine", "Suntide_Bay")):
            if p.name == "Anim_Skiff":
                for x, y, z in p.vertices:
                    # Bound the entire animation in scene.rs, then allow 6 mrad for
                    # integer yaw rounding. Both signs of pitch and roll are possible.
                    side = abs(x) + 0.038 * abs(y)
                    up = abs(y) + 0.038 * abs(x)
                    length = abs(z) + 0.026 * up
                    assert side + 0.006 * length < HALF_BEAM and length + 0.006 * side < HALF_LENGTH
                    dy = 0.038 * abs(x) + 0.026 * abs(z) + 0.002 * abs(y)
                    assert -0.46 < y - dy and y + dy < 4.55
                continue
            for x, y, z in p.vertices:
                assert self.tops[index(x, z)][0] >= y + 1, (p.name, x, y, z)
        for x in range(38, 58):
            for z in range(-13, 21):
                assert self.tops[index(x/2, z/2)][0] > 0, "Exposed cutout in old bay"


def check(root, atlas, reached):
    survey = Survey(atlas)
    assert len(atlas["lantern_positions"]) == 3
    for r, chunk in enumerate(CHUNKS):
        scene = Scene(root / chunk)
        batches = scene.verify(r)
        for p in batches:
            survey.include(p)
        survey.landmarks(scene, r, batches)
        survey.lights(r, batches)
    print("Matching canopy, pond and falls, six distinct hovering monoliths throughout their swing")
    survey.entrance(root)
    survey.supports()
    survey.check_cells(reached)
    survey.transit()
    assert survey.light_count >= 60
    print(survey.light_count, "lanterns matched to glass, original transit spans below grade")
    wet = {i for i, (y, _, name) in survey.water.items() if name == "tidal" and abs(y - SEA) < 0.001}
    return voyage(atlas, wet - survey.reefs)
