# ADR-0042 - Streamed terrain, a mainland of any size, fight bubbles and peer regalia

Accepted on 2026-12-23 for Wave 38 Track 2 (T-043). Builds on the RLE and plane
coding of `bake_isle.py`, the success ladder and ornaments of
[ADR-0040](ADR-0040-success-chest-ornaments-and-zero-dead-end-encyclopedia.md)
and the group fights of
[ADR-0026](ADR-0026-tactical-arenas-group-fights-elemental-ways-and-12-spell-kits.md).
Track 1 owns the new mainland itself (ADR-0043, T-044): its meshes and
`continent_meta.json`. This record covers everything that reads them.

```decision
status: accepted
```

## Context

The raw WASM bundle was 785,735 bytes at the start of this track, 697 under the
786,432-byte ceiling. A mainland had to fit in `w <= 256` cells and 10 KiB of
generated Rust. Track 1 replaces the 48 x 42 m mainland (96 x 84 cells) with one
of 240 x 210 m (480 x 420 cells).

The request assumed about 45 KiB of terrain inside the bundle. Measuring it
showed otherwise. Dawnbreak's grid was already fetched as a file, and only the
continent and shrine tables were embedded, 7,134 bytes in all. Removing them is
what lets a map grow without limit, but it could not reach the 755,000-byte
target alone. The rest came from the binary itself, see "Bundle size".

Reading the code for map assumptions also showed that the old mainland was
written into many more places than its grid: the lantern flames, the chart
frame, every story step, the Belfry hatch, the travel links of the quest guide,
the walks of the three guides, the stops of the simulated crowd, the height that
a click can reach, the title view, hand-planted trees and one library page.

Track 1's finished export and meshes then served as a rehearsal in a scratch copy
of this branch. 71 tests failed there at first. Some had found real faults, the rest
had the old map written into them. The smoke test of the published binary found two
more. All are repaired, and the same tests now pass on either map.

## Decision

1. A map is one versioned binary stream. The server embeds it and serves it. The
   browser embeds only a 4-byte checksum of each map and downloads the bytes.
2. Everything the mainland export can say is read from the export. Positions that
   the export does not name are derived from landmarks that it does name.
3. A fight that still takes allies shows a bubble above it. The room keeps the
   only say on who may join.
4. A player's ornament and title travel in the existing peer record as two small
   catalog positions.

## Stream format, SOLT version 1

Little endian. The header has 24 bytes.

| Offset | Field | Type | Notes |
|---:|---|---|---|
| 0 | magic | 4 bytes | `SOLT` |
| 4 | version | u8 | 1 |
| 5 | flags | u8 | bit 0 `has_regions`, all others must be 0 |
| 6 | width | u16 | 1 to 1024 |
| 8 | depth | u16 | 1 to 1024 |
| 10 | origin_x_mm | i32 | west edge |
| 14 | origin_z_mm | i32 | north edge |
| 18 | cell_size_mm | u16 | not 0, and the game accepts only 500 |
| 20 | checksum | u32 | FNV-1a of every byte except these four |

Three layers follow, in row-major order:

- Surfaces as runs. Each run is a LEB128 varint of `(cells - 1) << 3 | surface`,
  with surface 0 to 5.
- Regions as runs, only with `has_regions`. Each is `(cells - 1) << 2 | region`,
  with region 0 to 3 (Valdoria, Solmere, Aethelwood, Frontier).
- Heights in millimetres as a bit stream, lowest bit first. Each cell stores its
  distance from the plane through its west, north and north-west neighbours:
  `00` for none, `01` and a sign for one, `10` and 8 bits, `11 0` and 8 bits for a
  flat run of up to 256 cells, `11 1` and 16 bits for an absolute height.

A decoder must consume every byte and find zero padding, so a stream cannot carry
extra data. The Python baker and the Rust encoder write the same canonical form,
and a test compares them byte for byte. The decoder also reads other spellings of
a grid, for example a run split in two. The checksum detects damage
and names a build. It does not authenticate anything. It does not need to: the
stream comes from the same origin as the page, and the server never reads a map
from a client.

`kernel::RegionId` has three regions today. The stream keeps region 3, and the
game reads it as Valdoria until a Frontier region exists.

| Map | Cells | Stream |
|---|---|---:|
| Dawnbreak | 320 x 268 | 37,018 bytes |
| Continent today | 96 x 84 | 4,010 bytes |
| Guild Hall | 52 x 44 | 558 bytes |
| Track 1's continent, rehearsed | 480 x 420 | 67,647 bytes |

## Who decodes it

- The codec is `sim-math/src/terrain.rs`: no dependencies, no allocation, both
  directions. `sim-core/src/terrain_codec.rs` adds the storage. A header is
  checked before anything is allocated, so a stream can ask for at most
  1024 x 1024 cells, 3 MiB.
- `zone_registry.rs` embeds the three streams in native builds and decodes each on
  first use. There is no runtime file access, so a server cannot start with a
  missing or different map.
- In WASM the same constants are folded down to three checksums at compile time.
  A grid is `EMPTY`, solid everywhere, until `Game::load_terrain(space, bytes)`
  installs it. That call refuses damaged bytes and bytes of another build. A
  repeated download is harmless.
- `GET /api/zone-terrain/{dawnbreak|continent|shrine}` serves the streams with a
  strong `ETag` (SHA-256). With `?v=<checksum>` of the current build it also
  sends `Cache-Control: public, max-age=31536000, immutable`. Without it, or with
  the checksum of another build, the browser must revalidate. Otherwise a page
  opened during a deployment could keep the wrong map for a year.
- `static/js/terrain.js` fetches the mainland before the first frame, because the
  login backdrop stands on it, and the other two maps in the background. A frame
  callback asks `missing_terrain()` after each zone change and retries every two
  seconds. A lost request therefore delays movement prediction and never blocks
  the world, which the server moves on its own.

## Baking

`just bake-terrain` writes the three streams and the generated
`continent_map.rs`, then decodes each stream and compares every cell with the
export. All three maps take about one second of CPU time, Track 1's included.
The width and size caps are gone. `continent_map/terrain.rs` is deleted, and
`continent_map.rs` now holds only named positions, packs, gathering sites, guide
walks and crowd stops. It stays a source file that a person can review: 199 lines
today, 311 for Track 1's map.

The bake stops with a message on: a grid over 1024 cells, arrays of the wrong
length, an unknown surface, region, resource, species or tier, a height that
does not fit 16 bits, a duplicate ID, a pack whose square leaves open ground, and
any stand that is outside the grid, blocked, or in another province. A guide or a
crowd without enough open ground around it stops the bake too.

## Reading a mainland of any size

Every field below is optional. Without it the game behaves as it did.

- **Lamps.** The mainland had an empty lamp list. Its flames then fell back to the
  first twelve lanterns, which are all in Valdoria, so Solmere and Aethelwood had
  light on the ground and no flame in the glass. The list now holds all three
  provinces (12, 6 and 10 today, 30, 36 and 32 in Track 1's map). The twelve
  flames follow the lanterns nearest to the view.
- **Chart.** `GET /api/zone-meta/continent` serves the export with `ETag` and
  `304`. The atlas fits any grid into the same frame, in Rust
  (`zone_view::fit`) and in `cartography.js` alike. On the first export it keeps
  the hand-drawn coast. On any other it paints the land from the surface grid.
  It lists districts, landmarks, Waystones, packs and gathering sites, and each
  attuned Waystone travels on click through the existing warp intent, which
  works from anywhere on the mainland. The room still checks attunement.
- **Packs.** `patrol_anchors` may hold 6 to 23 rows. The first six move the
  founding packs, which keep their names, rosters and rewards. Later rows become
  new packs with wire IDs from 19, since the island owns 6 to 18. An `id` may be
  the row number or that wire ID. Track 1 exports wire IDs.
- **Gathering.** `harvest_sites` may use IDs 0 to 11 and 44 to 63. The island owns
  12 to 43. The mask was already 64 bits wide.
- **Story stands.** Eleven stands of the main quests were literal coordinates. On
  Track 1's map Kip would have stood in open water, and Quests 1 to 3 could not
  have been finished. The baker now places each from a landmark plus an offset
  and moves it to the closest open cell within two metres. On today's map the
  results equal the old literals exactly.
- **Belfry hatch.** `sunken_belfry_entrance.stand` places it. Without that field it
  stays at the Valdoria arch. Track 1's hatch is 8 m from that arch.
- **Guides.** The Bellkeeper, the Ferrymaster and the Grove Archivist walked fixed
  loops. The baker now gives each the widest triangle that starts at the guide's
  stand, has its other corners 1 to 8 m from there and keeps every corner and every
  leg on open ground. They stop briefly at each corner. Their walks therefore changed
  on today's map as well.
- **Simulated crowd.** The bots of a load test stood on fixed cells. The baker now
  spreads 30 stops in Valdoria and 15 in each of the other provinces within 30 m of
  a hub. The hub is the Waystone in Solmere and Aethelwood, and the arrival point
  in Valdoria: on Track 1's map the two are about 110 m apart, and the crowd test
  is about the place where people arrive.
- **Ground height.** The blend of four cell heights overflowed 32 bits above
  8,589 mm. Track 1's highest walkable ground is 8,500 mm, 89 mm below that. The
  blend now uses 64 bits, and a test walks on the highest plateau the format can
  store.
- **Clicks on high ground.** A click searched for ground up to a fixed height, 2.6 m
  on the mainland, 10 m on the isle and 3.5 m in the hall. Nobody could have
  clicked the hills of a larger map. The search now spans the lowest and the highest
  walkable cell of the loaded map.
- **Title view.** The camera behind the login turned around fixed coordinates. It
  now looks at the falls and starts with the plaza to the left of the title,
  wherever the export puts them. On today's map the opening angle moves from 22.5 to
  about 38 degrees.
- **Camera over long distances.** The camera eases towards whatever it follows. The
  studio hero stands at the arrival point, 69 m from Track 1's falls, and a
  returning player may be saved more than 200 m from it. Opening the studio or logging in
  would have flown the view across the whole map. Beyond the 24 m interest radius it
  now cuts. Nearer moves ease as before.
- **Skiff.** Its docks, its route and its heading come from the export. A crossing
  keeps taking 12 seconds on any map, so on Track 1's the boat moves at about 7.5 m
  a second.
- **Quest guide data.** The catalog sends `stands`: the bridge, the shrine door, the
  cove and every Ley Herb patch. `navigation.js` no longer holds a mainland
  coordinate.
- **Timber bridge.** The oak planks used a literal Z. They now start a quarter of
  the way from Valdoria's centre to Aethelwood's, which selects the same bridge
  cells on both maps (85 today, 412 in Track 1's).
- **Trees.** 74 plants were placed by hand for the 96-cell map. Any other map gets
  none of them, because its chunks bring their own flora.

### Why 23 packs

The room tracked packs by array position in several places. They now go through
one slot table. Each pack adds state to every snapshot, and
`valdoria_plaza_200_clients_10hz_under_15kbps` allows 15,000 bytes a second for
one client in a crowd of 200. 24 packs reach 15,000 exactly. 23 reach 14,900. The
limit was lowered and the budget left alone. The largest movement datagram grows
from 670 to 740 bytes with the seven additional packs, which still fits one
unfragmented packet.

### Rewards of the new packs

A new pack pays 45 XP and 25 Sunmarks, plus 10 of each per province step and per
tier, its province's seal and the regional gear rotation. Materials that only
patrols drop stay with the founding six. Levels rise by province and tier.

## Fight bubbles

`Game::fight_bubbles()` returns five numbers for each public fight in placement
that would still accept this hero: pack, screen X, screen Y, seats taken, ticks
left. The page adds a crossed-swords mark, `1/4`, the pack's name and level, the
countdown and **Join Fight**.

- The bubble sits 1.6 m above the pack. Only its button takes the pointer, so a
  person, door or pack behind the rest of it stays clickable.
- The button sends the existing `JoinBattle` intent. Out of reach, the hero walks
  up first and joins on arrival. Steering cancels, and so does a walk of over
  20 seconds. If the fight fills up or starts on the way, the walk ends. Without
  that rule the same click would have opened a private fight.
- It leaves the page as soon as the pack leaves placement or the last seat goes,
  and whenever the hero is in a fight, a fitting room or an arrival scene.
- The reach panel offered the same join at the same moment. It now leaves the
  join to the bubble and hides if it has nothing else to offer.

## Peer regalia

`kernel::regalia::Regalia` is two bytes, `ornament` and `title`, each a position in
the server's catalog counted from 1, with 0 for nothing. It is the last field of
`WorldPeerState`, so every peer costs two bytes more. `WORLD_PROTOCOL_VERSION`
goes from 15 to 16 and the subprotocol name `world.v8` stays. A client of version
15 is refused at the handshake like any older one, and a test holds that.

- The room reads both when a hero joins, together with the mount. A change through
  `/api/prestige/equip` or `/api/character/title` sends `RefreshRegalia`, and the
  room reads the row again. The message carries no regalia of its own, so nothing
  a client says can dress a hero.
- On the datagram path a change of regalia sends one identity patch, the same way a
  new outfit does. Nothing is repeated afterwards.
- Refreshing is its own event. Reusing the inventory refresh could have raced
  with pending harvest counts.
- The lore pack gains `title_ids` and `ornament_ids` in catalog order, so art and
  words need no table in WASM.
- A plate shows for the 12 nearest dressed players within 26 m, 0.55 m higher for
  a rider. It ignores the pointer, and it is off during fights, placement,
  fitting and arrival. An undressed player keeps the plain name.

A Wave 37 defect came to light here. The ornament plate and the combat health
plate shared the class `nameplate`. The combat rule hid the worn title above
every hero, and the ornament's layout moved the combat plates. The ornament plate
is now `worn-plate`.

## Bundle size

| Step | Raw bytes | Change |
|---|---:|---:|
| Start of this track | 785,735 | |
| Continent and shrine tables removed | 778,601 | -7,134 |
| Runtime panic entry points trap at once | 764,426 | -14,175 |
| Unread Bevy diagnostics trap at once | 750,540 | -13,886 |
| Import names shortened, custom sections dropped | 739,801 | -10,739 |
| Everything else in this track | 748,016 | +8,215 |

The result is 37,719 bytes smaller than the start, 6,984 under the target of 755,000
and 38,416 under the ceiling. A larger map does not add its grid to the bundle, only
its named positions.

The panic step is sound for one reason: the page installs no panic hook and no
log listener. Rust would format a message, throw it away and trap. Now it traps
at the entry point, and Binaryen removes the texts. `xtask` refuses to build if
a hook, a logger or a tracing subscriber is ever linked, and if a listed function
is missing. A crash in the browser shows the same `unreachable` trap as before.

Tried and left out: `--ignore-implicit-traps` is unsound for a program that relies
on traps. GC, tail calls, extended constants and SIMD either did not shrink the
bundle or would drop browsers that the page supports today.

## Proof and tests

- Four Kani harnesses on the codec. Any header is refused or bounds the
  allocation. Any payload of up to 5 bytes on a 2 x 2 grid decodes to valid cells
  or fails, without a panic, overflow or access out of bounds. Any run survives a
  round trip. Any height survives from any bit position. The last two compose into
  the round trip of a whole grid. Longer payloads and whole grids are beyond a
  symbolic run, so host tests cover them.
- Host tests round-trip Dawnbreak, both continents and the Guild Hall cell by cell,
  and cut, extend and flip streams.
- `tooling/grand_fixture.py` builds the synthetic 480 x 420 mainland with 18 packs,
  24 gathering sites and 9 districts. The baker tests and the Rust codec tests use
  it, and so does the atlas test in Node.
- The three guides, the crowd, every story stand and every landmark are checked
  against the walkable ground of both maps when they are baked.
- The smoke test searches the published binary for every 24-byte window of every
  stream and finds none.
- Tests and models that need a place now ask the map for it instead of naming
  coordinates. The free world model looks for the first corner of its shape and still
  explores 742 states. The recorded fights and spine packets keep the fixed map they were recorded on.
- The room's rules for admission, seats, turns and rewards did not change, so the
  Stateright models did not either. Regalia is presentation and never reaches a
  fight.

## Merging Track 1

`git merge-tree` of this branch with commit `58482d7` reports no conflict. Both change
only `ROADMAP.md`, `docs/tracker/tasks.tsv` and `docs/tracker/decision-log.tsv`, and
each adds its own rows. The row of T-043 stands above T-042 in the two tables, so that
the two additions do not touch. After the merge:

1. Run `just bake-terrain`. It rewrites `continent.terrain` and `continent_map.rs`.
   Until then the committed-stream test fails, which is its purpose.
2. Run `WRITE_QUEST_CATALOG=1 cargo test -p server-zone the_node_audit`. It rewrites
   the quest catalog that the Node tests read.
3. Run `just wasm-build`, because the binary holds the checksum of the new stream.
4. Refresh the formal manifest. Track 1 changed three files that it covers:
   `dungeon_entrances.glb`, `build_dungeon_spines.py` and `check_dungeon_spines.py`.

These steps were rehearsed in a scratch copy, except the fourth. No code or test had to
change there afterwards.

## Limits

- The server sends no HTTP compression. Track 1's `continent_meta.json` is 1.85 MB
  and is fetched when the atlas first opens, then revalidated by `ETag`. The game
  itself needs only the 67 KB stream.
- `encode_bounded` keeps a snapshot within 4,096 bytes by leaving out the farthest
  peers. 49 dressed riders and 6 packs fit. With 23 packs that number is lower and
  was not measured.
- Another player's fight is not marked on the wire, so a plate also shows over a
  player who is fighting elsewhere. It hides only during the viewer's own fight.
- Dungeon and lesson fights are not public and get no bubble.
- The atlas paints a mainland of another size from its grid. The hand-drawn coast
  exists only for the first one.
- All layouts were checked in Node and in the published binary. Nobody has looked
  at them in a browser on this branch. Antigravity owns that review.
