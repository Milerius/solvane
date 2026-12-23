# ADR-0043 - Grand Mainland world expansion

Accepted on 2026-12-23 for Wave 38 Track 1. Extends the
[world material contract](ADR-0034-sun-ink-world-materials.md),
[Grand Guild Hall](ADR-0036-grand-guild-hall.md) and
[dungeon entrances](ADR-0038-continuous-multi-room-dungeons-and-occlusion-shaders.md).

```decision
status: accepted
```

## Decision

Use one 240 by 210 m exterior for the three provinces. Draw it in the three
existing scene slots. Derive the ride surface, encounters, lights and ferry
from the same Blender layout. The previous 48 by 42 m map offered 312 m² of
connected ground after a 7,432 m² starter island. The expanded map has
73,597 reachable half-metre cells. Each cell covers 0.25 m², giving
18,399.25 m², about 59 times the previous mainland and 2.48 times Dawnbreak.

[Inspect the four Cycles views](../../assets/runtime/textures/mainland_grand_preview.png)

| Region | Levels | Connected area | Route through the province |
| --- | --- | ---: | --- |
| 0 Valdoria | 15 to 25 | 7,676.50 m² | Leave the customs arcade, cross Kip's three arches below the twin falls and enter the market. The upper road climbs to the Belfry. The pasture loop returns past the ruined bell tower. |
| 1 Solmere | 25 to 35 | 5,336.50 m² | Cross the five-arch causeway to the abbey. The sea arch and coral steps lead to the upper cloister. Take the reed walk back to the ferry. |
| 2 Aethelwood | 35 to 45 | 5,386.25 m² | Follow the braided bridge into the glades, circle the apple orchard and climb past the spring to the watchtower. The east steps descend to the cove. |

## Coordinates and travel

[The atlas](../../assets/runtime/continent_meta.json) uses glTF metres.
X increases east, Y is up and Z increases south. The north-west grid edge is
(-98, -134) in XZ. The centre of column `i`, row `j` is
`(-97.75 + 0.5*i, -133.75 + 0.5*j)`. The three arrays have 201,600 entries
each, indexed by `j*480 + i`. Heights are signed millimetres. Surface 0 is
blocked and 4 is water. Grass, stone, bridge and timber use 1, 2, 3 and 5.

Level courts constrain a one-metre triangular height field. The terrain
generator adjusts free vertices until adjacent half-metre samples meet the
simulation's 260 mm limit, including diagonals. It samples built decks and
treads above the terrain and blocks the footprints of structures.

The [navigator](../../crates/sim-core/src/world/navigation.rs) multiplies
millimetre heights by two nonnegative weights. Their products sum to at most
500 × 500. Allowing another 125,000 for rounding, a signed 32-bit accumulator
can safely interpolate absolute heights through 8,589 mm. A first pass with
a 14.724 m landing overflowed on replay. The cove now sits below the western
ridge. The watchtower climbs 28 rises of 172 mm to 8.476 m. Its 33 treads
wind through three quarters of a turn, so each horizontal cell has just one
traversable elevation. The towers, crowns and waterfall headwaters can extend
above the walking limit.

| Stand or pivot | X | Y | Z |
| --- | ---: | ---: | ---: |
| Arrival pier | -73.75 | 3.072 | 62.25 |
| Guild Shrine exterior | -12.75 | 4 | 9.25 |
| Sunken Belfry stand | 7.25 | 8.25 | -20.75 |
| Sunken Belfry facade | 7.25 | 8.25 | -23.25 |
| Solmere boarding stand | 88.25 | -0.1 | -49.25 |
| Solmere skiff pivot | 88 | -0.35 | -52.25 |
| Aethelwood boarding stand | 18.75 | 0.1 | -94.75 |
| Aethelwood skiff pivot | 22 | -0.35 | -95 |

The `sunken_belfry_entrance` object records `stand`, `portal_pos` and
`yaw_deg` (0, facing +Z). The approach is 2.5 m in front of the door. Only
the Belfry root translation and JSON padding change in the entrance pack.
Restoring the old translation recovers the original file digest, including
every Silent Crypt mesh, material and transform. The 26 by 22 m
`interior_shrine` remains byte-identical in its own space. The old short
spans in the shared transit pack sit below the new ground.

The skiff follows six intermediate waypoints between the two water pivots.
The integer Catmull-Rom route measures 91.59 m. The checker sweeps a
3.3 by 4.68 m rectangle along both the spline and the straight segments.
This encloses the exported hull and sail through the client's roll, pitch
and heading tolerance. Every pose must have tidal water under it and clear
the mapped shore and the actual meshes.

## Consumer contract

- All 20 original landmark keys remain among 41 entries. The three
  `region_centers` and three `waystones` carry region numbers. The four
  `audio_anchors` follow the falls, surf, crystal spring and interior hearth.
- The three `lantern_positions` arrays contain 30, 36 and 32 world-space
  glass centres as XYZ triples. They include parapet and tower fixtures.
- Nine `districts` use string IDs, integer regions, names, inclusive level
  pairs and grounded centres. Each `patrol_anchors` record has an integer
  ID, a stable key, region, district ID, `pos`, `species_hint` and a numeric
  `pack_tier`. The first six retain IDs 0 through 5. Twelve additional packs
  use 19 through 30 to avoid the existing Dawnbreak and dungeon encounters.
  The two fields per district each reserve a level 13 m square
  measured between the outer cell centres. This covers a 13 by 13 fight
  and a clear 5 m radius.
- Each province has eight `harvest_sites`. The first 12 mainland IDs retain
  their order. New IDs start at 44 to leave Dawnbreak's 12 through 43 free.
  Each site includes region, district, resource key, `pos`, `stand` and
  `radius_m`. Species and resource keys use lower snake case.
- Track 2 owns terrain streaming, simulation lookups, map markers and runtime
  ecology. Its importer must use the expanded grid and exterior stand above.
  The previous table generator caps width at 256 cells. The old dungeon
  runtime checks admission at the Valdoria waystone, 8 m south of the new
  stand. The Rust scene test and Node dungeon replay pin the old facade.
  Integration also needs review of three entries in the formal snapshot.
  [The receipt](../tracker/t044-verification.txt) lists the exact paths.

## Rendering and verification

Preserve the animated node names, parked cast and seven material slots.
Each live primitive batches one mesh and material pair into float positions,
float normals, normalized linear RGBA bytes and 16-bit indices. Ground,
dressed stone, timber, foliage and building names select the existing
ADR-0034 palettes. All provinces request slots 0, 1, 2, 3 and 7 through 11.
The client can stream 4K cobbles and the 2K detail sheets without embedding
textures in the GLBs. Cycles uses twill for the tagged banners and awnings
within the same draw batches. The preview stays outside the published texture list.

```sh
blender -b --factory-startup --python-exit-code 1 -t 8 -P tools/blender/build_grand_mainland.py -- --render
python3 tools/blender/check_grand_mainland.py
python3 tools/blender/check_dungeon_spines.py
python3 tooling/check_coplanar.py assets/runtime
just pr-ready
```

Use Blender 5.3.1 with the checked-in assets. Rendering uses `dwebp` and
the local material sheets. The exporter stages and verifies the world before
publishing. `--out` selects a separate output directory. `--preview-only`
renders an existing export. `build_dungeon_spines.py -- --entrances-only`
rebuilds the paired portal pack without regenerating either dungeon.

The standard-library checker reads triangles from each GLB. Primitive
`extras.spans` identify floor, foundation and scenery ranges by first
triangle and count. The checker projects the highest surface at every
connected cell, tests foundation contact, checks mount clearance, then
scans all exterior batches together for overlapping faces. A second flood
tests a 4 m diameter ride from spawn to the combat fields and approaches.
Negative controls sever the causeway, insert a 400 mm step, exceed the
sampler's integer limit, add a shoal and lift a lamp clear of its footing.
