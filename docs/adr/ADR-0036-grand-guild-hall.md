# ADR-0036 - A shared floor plan for the Grand Guild Hall

Accepted on 2026-12-22 for Wave 34. Extends [ADR-0035](ADR-0035-story-reach-crowd-playback-and-derived-ecology.md).

```decision
status: accepted
```

## Decision

The Guild Hall stays in `ShrineInterior`. Its Blender layout defines the floor,
fixtures, solid furniture, stair runs and landings in millimetres. North is
negative Z. The plan spans 26 by 22 m, with a 13 m wide nave and two 6.5 by
15 m wings. The library and armory open onto the map chamber.

Each horizontal position has one walkable height. A solid hearth and the two
flights occupy the space below the 13 by 4.75 m gallery. This lets the existing
planner, steering, interpolation and client prediction use the same grid.
The balustrade and stair stringers close off shortcuts between levels.

Each 2.96 m wide flight has 21 risers of 160 mm. The 2 m clear route climbs
3360 mm over 7000 mm, from Z = -250 to Z = -7250. The terrain samples rise
240 mm per half-metre cell, within the 260 mm step limit. The wooden treads
straddle the smooth slope. Repeated height runs share storage in the generated
Rust table. Tests compare it with the uncompressed samples.

## Compatibility

The table remains at (0, 0). Its 3 by 2 m collider leaves 20 adjacent side
cells and four diagonal corners within the 3 m story radius. Walk There still
targets (250, 1750) mm. The south spawn and exit are (250, 8750) and
(0, 9750) mm. The exterior door and return point in Valdoria stay in place.

The camera faces north from the entry. At either end, looking into the nave
shifts the frame to show the table while keeping the orbit centred on the
hero. The hall uses a fixed shadow projection and the six nearest lights.
Both renderers lower tall foreground walls across the frame and cut a small
opening through low obstacles in front of the hero. An 11 cm margin above
the walking surface protects the stair nosings. Cinema applies the same
rule in its depth prepass. The local map and compass share the floor plan
and the same north-up projection.

## Rebuild and verification

```sh
blender -b --factory-startup --python-exit-code 1 -P tools/blender/build_guild_hall.py
python3 tooling/generate_continent_map.py
python3 tooling/check_coplanar.py assets/runtime
```

The Blender job preserves the transit meshes, reimports the packed hall and
checks floor contact, body clearance and camera sightlines before publishing.
Append `-- --mesh` to skip the Cycles render. The full job writes
[`guild_hall_preview.png`](../../assets/runtime/textures/guild_hall_preview.png)
and a local editable scene under `assets/blender/guild_hall/`. The preview
stays out of the client bundle. See [the gate results](../tracker/t036-verification.txt).
