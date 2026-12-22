# ADR-0038 - Continuous multi-room dungeons and occlusion shaders

Accepted on 2026-12-22 for Wave 35 Track 1. Builds on the shared terrain
checks in [ADR-0036](ADR-0036-grand-guild-hall.md).

```decision
status: accepted
```

## Decision

Sunken Belfry and Silent Crypt each occupy one northbound scene. An actor
keeps the same signed metre cell when crossing a room boundary. The room
number selects the encounter and the party members who can see one another.
The renderer keeps the complete building, both galleries and the 35 m coastal
shell in the scene. The next pack can be seen through a locked gate.

| Space | Centre or span in Z (m) | Height (m) | Walkable cells |
|---|---:|---:|---:|
| Nave | 0 | 0 | 145 |
| Nave gallery | -6.5 to -11.5 | 0 to 1 | 15 |
| Cloister | -19 | 1 | 170 |
| Stair bridge | -26.5 to -31.5 | 1 to 2.4 | 15 |
| Sanctum | -40 | 2.4 to 3 | 225 |

`spine::kind` describes the chamfers, drainage, cover, bells and coffer in a
15 by 55 envelope. The simulation samples the two flights at the centres of
five treads, with a half rise on each landing. The last three steps to the
dais are 200 mm each. Both renderers use the same positions as the room
actor. The [Belfry](../../assets/runtime/dungeon_belfry_meta.json) and
[Crypt](../../assets/runtime/dungeon_crypt_meta.json) exports are checked
against these rules cell by cell. Each GLB contains the corresponding named
roots and shared meshes for the hinges, rings and resonators.

## Movement, ownership and recovery

The client sends a destination or steering intent. The server routes cardinal
steps across the whole spine and validates each step against the current seals.
The first two seals cover all three lanes at Z = -7 and -27. A party member
can wait beyond a landing or walk back. The next encounter becomes available
once everyone has crossed. The north exit accepts a final step from (0, -47)
after the third clear. Each seat can leave independently.

A change to the crossing mask or the party's room goes through the durable
run writer before publication. The motion journal records other steps against
the last committed revision. Walking back after the boss dies must preserve
the paid revision. A chest reveal reads that seat's saved receipt. The
database remains the authority for payment, reveal and departure.

World protocol 15 carries signed cells, the number of unlocked seals and the
admitted tier. Upgrade server and WASM together. A 13 by 13 selection window
follows the viewer. Combat uses a fixed 13 by 13 window centred on the
current chamber, with reserved board IDs 14 and 15. Public generated boards
remain in 8 through 13. The old 9 by 9 checkpoint reader validates the
original masks, seats and origins before translating a saved run. It retains
the battle timeline and moves obstructed actors to free cells.

## Frame contract

`FrameUniforms` is 480 bytes. Its last 16 bytes carry exterior dim, cover
opacity, tactical mode and projected radius. The three unused floats after
each set of 13 mask rows hold the hero and active fighter screen centres
and their linear eye distances. This distance also works with reversed depth.

The 500 ms dim retains the outgoing arena mask while the exterior returns
to daylight. A one-cell rim softens the transition. Foreground masonry
uses stable interleaved gradient noise and a dark tint. Ghost and Hidden
take one second, Opaque takes 50 ms. A closer surface opens a soft 1.15 m
aperture around the fighters even in Opaque. Resonant pillars keep their
silhouettes. Cinema uses the same visibility test in its depth prepass.

The shared effects pass draws the dungeon grid in one instanced submission.
Scenic and Semi-Tactical retain the stone and lighting. Semi-Tactical
reduces the brightness of inlay by a quarter. Full-Tactical uses alternating
tiles with elevation shading and keeps the physical risers. The existing
tactical control and T cycle the three styles. O cycles cover opacity.

`BoardView` in `world_state/tactics/board_view.rs` owns the two choices, both
ramps and the retained mask for every renderer. The page reads and cycles them
through `Game.board_view`. [ADR-0037](ADR-0037-wakfu-fight-camera-and-dungeon-ux.md)
describes the controls. Props that stand on the tiles of an island board leave
with the exterior dim. Dungeon pillars stay, because they are rules of the room.

## Rebuild and verification

```sh
blender -b --factory-startup --python-exit-code 1 -P tools/blender/build_dungeon_spines.py -- --check --render
just check-assets
just wgsl-check
just verify-formal
just wasm-check
just wasm-build
cargo build -p server-zone
LIVE_ZONE=1 node --test --test-concurrency=1 crates/client-web/test/{wasm_smoke,live_contracts,pbr_live}.mjs
```

Blender 5.3.1 reimports both packed scenes, opens the gates and checks feet
and body clearance. The [Cycles preview](../../assets/runtime/textures/dungeon_belfry_spine_preview.png)
stays out of the web bundle. The asset gate also checks twelve positions
per door pair and each exterior against its host terrain. The renderer
replay counts submissions for the building, shell, doors, shadow and depth
passes and tactical grid. Actors, UI and unrelated effects have separate
budgets. The replay exercises commands and uniforms. Live frame rate and
screen appearance require Antigravity's GPU pass.

See the [verification record](../tracker/t038-verification.txt) and the
[record of both tracks together](../tracker/wave35-merge-verification.txt).
