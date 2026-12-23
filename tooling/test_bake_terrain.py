"""Terrain bake cases. Run with python3 -B -m unittest discover -s tooling -p 'test_bake*.py'."""

import copy
import json
import struct
import tempfile
import time
import unittest
from pathlib import Path

import bake_terrain as bake
import generate_continent_map as landmarks
from grand_fixture import founding, grand

LIVE, MAPS = bake.exports()
CONTINENT = founding()
GRAND = grand(CONTINENT)


class BakeTests(unittest.TestCase):
    def test_committed_streams_and_landmarks_match_their_exports(self):
        for name, meta in MAPS.items():
            stream = (bake.OUT / f"{name}.terrain").read_bytes()
            self.assertEqual(stream, bake.encode(meta), name)
            self.assertEqual(bake.decode(stream), bake.grid(meta), name)
        with tempfile.TemporaryDirectory() as folder:
            out = Path(folder) / "continent_map.rs"
            landmarks.write(landmarks.source(LIVE), out)
            self.assertEqual(out.read_text("utf-8"), landmarks.OUT.read_text("utf-8"))

    def test_grand_mainland_bakes_losslessly_within_seconds(self):
        start = time.perf_counter()
        stream = bake.encode(GRAND)
        head, layers = bake.decode(stream)
        rust = landmarks.source(GRAND)
        self.assertLess(time.perf_counter() - start, 10)
        self.assertEqual(head, (480, 420, -70_000, -155_000, 500))
        self.assertEqual(layers, [GRAND["surfaces"], GRAND["regions"], GRAND["heights_mm"]])
        self.assertEqual(set(GRAND["regions"]), {0, 1, 2})
        # 201,600 cells of 26 bits each would need 655 kB unpacked.
        self.assertLess(len(stream), 64 * 1024)
        self.assertEqual(rust.count("Anchor {"), 18)
        self.assertEqual(rust.count("HarvestNodeSpec {"), 24)
        self.assertIn("pub const GRID_WIDTH: u16 = 480;", rust)
        # Clippy refuses six digits without a separator.
        self.assertIn("pub const ORIGIN_Z_MM: i32 = -155_000;", rust)
        self.assertNotRegex(rust, r"\d{6}")

    def test_a_frontier_region_and_the_largest_grid_are_accepted(self):
        side = 1024
        cells = side * side
        meta = {"grid_width": side, "grid_depth": side, "origin_x": -256, "origin_z": -256,
                "cell_size": 0.5, "surfaces": [1] * cells, "regions": [i * 4 // cells for i in range(cells)],
                "heights_mm": [(i % side) * 3 for i in range(cells)]}
        head, layers = bake.decode(bake.encode(meta))
        self.assertEqual(head[:2], (side, side))
        self.assertEqual(layers, [meta["surfaces"], meta["regions"], meta["heights_mm"]])

    def test_every_malformed_export_is_refused(self):
        edits = [("grid_width", 0), ("grid_width", 1025), ("grid_depth", 83), ("surfaces", [6] * 8064),
                 ("regions", [4] * 8064), ("heights_mm", [40_000] * 8064), ("heights_mm", [0])]
        for key, value in edits:
            with self.assertRaises(ValueError, msg=key):
                bake.encode({**CONTINENT, key: value})

    def test_damaged_streams_never_decode(self):
        stream = bake.encode(MAPS["shrine"])
        for i in range(0, len(stream), 7):
            broken = bytearray(stream)
            broken[i] ^= 4
            with self.assertRaises((ValueError, IndexError, struct.error)):
                bake.decode(bytes(broken))


class LandmarkTests(unittest.TestCase):
    def refuse(self, edit):
        meta = copy.deepcopy(GRAND)
        edit(meta)
        with self.assertRaises((ValueError, KeyError, StopIteration, RuntimeError)):
            landmarks.source(meta)

    def test_unreachable_misplaced_or_unknown_rows_stop_the_bake(self):
        sea = {"x": GRAND["origin_x"] + 1, "y": 0, "z": GRAND["origin_z"] + 1}
        away = {"x": 9000, "y": 0, "z": 0}
        for table in ("patrol_anchors", "harvest_sites", "waystones"):
            for place in (sea, away):
                self.refuse(lambda m, t=table, p=place: m[t][1].update(p if t == "waystones" else {"pos": p}))
        self.refuse(lambda m: m["spawn"].update(sea))
        self.refuse(lambda m: m["patrol_anchors"][0].update(region=2))
        self.refuse(lambda m: m["patrol_anchors"].pop(3))
        self.refuse(lambda m: m["patrol_anchors"][9].update(pack_tier=4))
        self.refuse(lambda m: m["patrol_anchors"][9].update(key="nobody", species_hint="nobody"))
        self.refuse(lambda m: m["harvest_sites"][4].update(id=5))
        self.refuse(lambda m: m["harvest_sites"][4].update(id=12))
        self.refuse(lambda m: m["harvest_sites"][4].update(resource="gold"))

    def test_packs_are_numbered_by_row_or_by_wire_id_up_to_the_room_limit(self):
        wired = copy.deepcopy(GRAND)
        for i, row in enumerate(wired["patrol_anchors"]):
            row["id"] = i if i < 6 else 13 + i
        self.assertEqual(landmarks.source(wired), landmarks.source(GRAND))
        self.refuse(lambda m: m["patrol_anchors"][9].update(id=21))
        spare = GRAND["patrol_anchors"][-1]
        grow = lambda m, n: m["patrol_anchors"].extend({**spare, "id": i} for i in range(18, n))
        full = copy.deepcopy(GRAND)
        grow(full, 23)
        self.assertEqual(landmarks.source(full).count("Anchor {"), 23)
        self.refuse(lambda m: grow(m, 24))

    def test_the_fullest_map_stays_a_reviewable_source_file(self):
        full = copy.deepcopy(GRAND)
        spare = full["patrol_anchors"][-1]
        full["patrol_anchors"] += [{**spare, "id": i} for i in range(18, 23)]
        full["lantern_positions"] = [group * 7 for group in full["lantern_positions"]]
        self.assertGreater(sum(map(len, full["lantern_positions"])), 98)
        with tempfile.TemporaryDirectory() as folder:
            out = Path(folder) / "continent_map.rs"
            landmarks.write(landmarks.source(full), out)
            # The ratchet of tooling/xtask, which also counts generated files.
            self.assertLess(len(out.read_text("utf-8").splitlines()), 500)

    def test_story_places_follow_their_landmarks_onto_open_ground(self):
        today = {"KEEPER": (5250, -250), "RAIL": (-2750, -3250), "ARCH": (-1750, -4680),
                 "FERRY": (20250, -5750), "ABBEY": (18250, 1750), "STAIR": (19750, -3250),
                 "SPAN_SOUTH": (-1750, -6250), "SPAN_NORTH": (-1750, -14250), "ARCHIVIST": (2750, -21250),
                 "RUBBING": (-3250, -24750), "GROVE": (-5750, -18750)}
        rust = landmarks.source(CONTINENT)
        for name, place in today.items():
            self.assertIn(f"pub const {name}: (i32, i32) = {place};", rust)
        # Without an entrance of its own, the Belfry hatch lies at the arch.
        self.assertIn("BELFRY_GATE_POS: WorldPos = at(-1750, 0, -4680);", rust)
        moved = copy.deepcopy(GRAND)
        gate = moved["patrol_anchors"][0]["pos"]
        moved["sunken_belfry_entrance"] = {"stand": gate}
        self.assertIn(f"BELFRY_GATE_POS: WorldPos = {landmarks.pos(gate)};", landmarks.source(moved))
        # The offset ends in a wall: the stand moves to the closest open cell.
        quay = moved["points_of_interest"]["aethelwood_cove_pier"]
        x, z = (int((quay[a] + d - moved["origin_" + a]) // 0.5) for a, d in (("x", -2), ("z", -2.5)))
        moved["surfaces"][z * 480 + x] = 0
        want = (landmarks.mm(quay["x"] - 2), landmarks.mm(quay["z"] - 2.5))
        rust = landmarks.source(moved)
        self.assertNotIn(f"pub const ARCHIVIST: (i32, i32) = {want};", rust)
        at = next(line for line in rust.splitlines() if "ARCHIVIST" in line).split("= ")[1].strip("(;)")
        self.assertLessEqual(max(abs(a - b) for a, b in zip(map(int, at.split(", ")), want)), 750)
        self.refuse(lambda m: m["points_of_interest"].pop("aethelwood_ritual_circle"))
        sea = {"x": GRAND["origin_x"] + 5, "y": 0, "z": GRAND["origin_z"] + 5}
        self.refuse(lambda m: m["points_of_interest"].update(aethelwood_ritual_circle=sea))

    def test_guides_and_travelers_stay_on_open_ground_of_any_map(self):
        for data in (CONTINENT, GRAND):
            ground = landmarks.Ground(data)
            for region, (key, loop) in enumerate(zip(landmarks.GUIDES, landmarks.guides(data, ground))):
                self.assertIn(f"pub const {key}: (i32, i32) = {loop[0]};", landmarks.source(data).replace("_", ""))
                self.assertEqual(len(loop), 3)
                # No guide turns around with their nose against a wall or a tree.
                self.assertTrue(all(ground.open(ground.cell(*at), region) for at in loop[1:]), key)
                for a, b in zip(loop, loop[1:] + loop[:1]):
                    self.assertTrue(ground.clear(a, b, region), key)
                    self.assertGreaterEqual(landmarks.length(a, b), 1000)
                    self.assertLessEqual(landmarks.length(a, b), 16_000)
            stops = landmarks.stops(data, ground)
            self.assertEqual([len(cells) for cells in stops], [30, 15, 15])
            for region, cells in enumerate(stops):
                self.assertEqual(len(set(cells)), len(cells))
                hub = ground.cell(*(landmarks.mm([data["spawn"], *data["waystones"][1:]][region][a]) for a in "xz"))
                self.assertNotIn(hub, cells)
                for cell in cells:
                    self.assertEqual(ground.region(cell), region)
                    self.assertTrue(ground.open(cell, region))
                    # The crowd stays together, whatever the size of the region.
                    self.assertLessEqual(max(abs(a - b) for a, b in zip(cell, hub)), 60)
        # Newcomers meet the crowd where they arrive, far from the waystone or not.
        away = copy.deepcopy(GRAND)
        arch = away["waystones"][0]
        gap = lambda p: max(abs(p[a] - arch[a]) for a in "xz")
        away["spawn"] = max((row["pos"] for row in away["harvest_sites"] if row["region"] == 0), key=gap)
        self.assertGreater(gap(away["spawn"]), 30)
        ground = landmarks.Ground(away)
        x, z = ground.cell(*(landmarks.mm(away["spawn"][a]) for a in "xz"))
        for cell in next(landmarks.stops(away, ground)):
            self.assertLessEqual(max(abs(cell[0] - x), abs(cell[1] - z)), 60)
        walled = copy.deepcopy(GRAND)
        x, z = landmarks.Ground(walled).cell(*landmarks.story_stand(walled, "KEEPER"))
        for i in range(-2, 3):
            for j in range(-2, 3):
                if i or j:
                    walled["surfaces"][(z + j) * 480 + x + i] = 0
        with self.assertRaises(ValueError):
            landmarks.source(walled)

    def test_a_map_without_the_optional_tables_keeps_the_founding_ones(self):
        rust = landmarks.source(CONTINENT)
        self.assertIn("PATROL_ANCHORS: &[Anchor] = &[\n];", rust)
        self.assertIn("HARVEST_SITES: &[HarvestNodeSpec] = &[\n];", rust)


if __name__ == "__main__":
    unittest.main()
