# Walkable dungeon rooms in Solvane

**Dofus 3 Unity and Wakfu | Gobball dungeon REA study | 2026-12-20 | Worker 25D**

**Defeat the pack to open the arch. Walk through it to advance.** On the last kill, give the player back the floor, leave the party where it fought and open the arch in view. The camera stays. A player can stop, look back, use a Tonic, read a wall or follow a friend. Only a deliberate step across the lit threshold loads the next chamber. After the boss, let the party open a real chest and choose when to go home.

## What the two installations establish

This study compares the standard Gobball route in each title. Numeric references below are lookup keys for an offline audit. REA validated containers. Supplementary in-memory readers measured typed rows, grid flags, directory coordinates and metadata associations. EN and FR lookups established identity and the meaning of rules. Only measurements and design principles carry over.

### Dofus 3 Unity | Five ordered fights, then a change of state

The dungeon table has 207 rows. Record **1** joins subarea **82**, one boss (**147**) and five ordered map IDs. All five English map labels agree with that order. The subarea has 13 maps. Counting all 13 as rooms would include alternate layouts and an exit. Minimum level **20**, recommended **30**, difficulty field **2**, one required key (**1568**), lobby and keyring flags enabled. Entrance and return both point to **120063489**. NPC 173 has nine dialogue references covering admission, key checks and victory. That supports a keeper role without locating a particular actor on a tile.

| Stage | Map | Walkable / 560 | Starts per side | Nearest opposing start, steps | Placed elements | Wind parameter records |
|---|---:|---:|---:|---:|---:|---:|
| 1 | 121373185 | 225 | 8 | 13 | 1,231 | 228 |
| 2 | 121374209 | 253 | 8 | 7 | 1,278 | 255 |
| 3 | 121375233 | 263 | 9 | 3 | 1,199 | 262 |
| 4 | 121373187 | 237 | 8 | 2 | 1,185 | 187 |
| 5, boss endpoint | 121374211 | 237 | 8 | 1 | 1,128 | 159 |
| Exit-labelled sibling | 121375235 | 237 | 8 | 1 | 1,128 | 159 |

**The measurable escalation is contact distance.** For cell index `i`, use row `r = i / 14` with integer division and doubled column `2 * (i % 14) + (r % 2)`. Breadth-first search the movement flag along the four diagonal unit offsets in these coordinates. All flagged cells connect on each map. Take the minimum from either deployment set to the other. Room 3 has the most open ground, yet opponents can start ten steps closer than in room 1. In room 5 every start on one side has an adjacent opposing option. The actual spawn choices remain unknown.

**Pack and HP evidence.** General dungeon help record 121 describes one group per room, a win to proceed and a four-monster minimum through four players, then one more per additional player up to eight. The extra deployment cell in room 3 allows more starting choices. Each row below spans five monster grades. No room-to-grade assignment was found.

| Roster IDs | Levels by grade | Base HP by grade |
|---|---|---|
| 134, 149 | 22, 24, 26, 28, 30 | 150, 170, 200, 220, 250 |
| 101, 148 | 22, 24, 26, 28, 30 | 170, 190, 220, 250, 280 |
| 4822 | 22, 24, 26, 28, 30 | 180, 210, 240, 270, 300 |
| 147, boss | 30 at every grade | 610, 690, 760, 830, 900 |

**The exit is the strongest small detail.** The fifth and exit maps have identical 560-cell records and the same multiset of 1,128 graphic references. Comparing position, rotation, scale, colour, graphic reference and display behaviour preserves 1,122 placements. Interactive map elements go from zero to one. This is strong evidence for revisiting familiar ground with a new affordance. The interaction type and live routing remain unknown.

All five ordered maps have zero static map-change cells, zero interactive map elements and zero staging sequences. They share music and ambience references, with an empty boss playlist field. The exterior has different music and ambience. There is no basis here for assigning a specific trigger, automatic transfer, boss music switch or lowering gate to this route. Parameter counts measure authored variation, not audible or visible effects.

### Wakfu | Separate the route labels from the physical layout

**Three named combat destinations.** Transition records in namespace 89 form four directed steps. Records 112, 113, 114 and 115 connect entry to room 1, room 1 to room 2, room 2 to the boss and the boss to exit. Record 139 also describes an exit. Nothing in that chain identifies a fourth fight or a dedicated reward room.

**Four separated terrain groups in each of two related worlds.** The unqualified name in namespace 77 resolves to installed map **1086** and a separately qualified variant to **1459**. Each has a 40-byte ambience index with one entry. Its numeric reference, **1623** or **2232**, resolves to the same respective identity in namespace 54 in both locales and recurs in all four terrain groups. This independently checks the map association. The transition records have no verified foreign key assigning a destination to each group.

| World | Topology chunks | Groups in low-Y left/right, then high-Y left/right order | Environment placements in that order | Distinct placement types |
|---|---:|---|---|---:|
| 1086 | 81 | 20, 22, 18, 21 | 3, 4, 3, 3 | 2 |
| 1459 | 98 | 24, 26, 23, 25 | 37, 43, 39, 40 | 5 |

Group signed chunk coordinates by four-neighbour adjacency. Topology, environment and light agree on the partitions. The graphics layer independently splits into four groups. Count the leading repeated 17-byte records after each environment chunk's coordinate header and count distinct type IDs. In 1086 one type occurs once everywhere, the other twice except **three times** in the 22-chunk group. The corresponding 26-chunk group in 1459 also has a third instance of a normally paired type. Each of these two exceptional groups has the same extra numeric marker linked to the point-of-interest file. This measurement counts environmental records only. A repeat with one changed accent is a useful staging pattern. Spatial order cannot establish play order.

General help **156.91, 92, 94, 95, 97, 98** describes clearing the room's monsters to unlock the following room, a stronger final keeper, room information and entrance difficulty selection with Stasis affecting difficulty and loot. A separate door hint links successive rooms. Route objectives **64.7056 to 7058** refer to Stasis 3, 4 and 5, and **63.4062** to an adjusted level 20 boss objective. Those numbers describe challenges. General competitive chest help **156.663 to 665** does not locate a physical chest here. The single ambience reference per world cannot prove a boss mix change.

**Evidence boundary for both titles.** Both clients describe sequential clears. The exact deployed enemy IDs, multiplicities and level/HP totals by room remain unresolved, as do Wakfu grade values and the live mapping of its three named destinations onto four clusters. There is no verified room-specific evidence of pack idle behaviour, preparation permissions, a physical difficulty machine, seal animation, golden pad, chime, plaques, banners, braziers, cracked floor, dais, puzzle totems, chest or exit guide. Treat physical walking as the requested Solvane rule. The following staging is original.

## Solvane | Six touches the player can notice

1. **Meet the keeper.** At the Valdoria hatch or Dawnbreak gate, the keeper points to a three-notch Resonance dial. Touch it to compare Story and unlocked tiers, personal key stock, pack preview and the actual reward terms. Each seat readies at the gate. Light one notch per cleared room on the inside face of each arch.
2. **The pack waits.** Start on the south stair landing facing the pack and a bronze arch with three bright horizontal bars. A Sentinel tests its shield every few seconds. The Echo answers from the other side. Hover or focus reveals level, scaled HP, resistances and the first hazard. Approach alone never pulls. Use Engage within 1.5 m of an enemy to invite the whole present roster into placement.
3. **The door answers the last hit.** On committed `RoomCleared`, drop the bars over 320 ms, sound one local two-note chime, then light a gold path from the near side of the arch to its sill by 600 ms. Replace the lock glyph with open chevrons and a destination label. The server opens immediately. Reduced motion snaps to the final pose. Mute still leaves a legible state change.
4. **Leave time for a detour.** Drop the combat grid. No countdown. Keep footsteps audible. Cracks in the flagstones catch the light from the newly lit north braziers. A side inscription teaches the next response. Check the satchel and fight results or drink a Tonic on a replay. No intermediate grant. Cross on foot, with a brief stair occlusion between disconnected meshes.
5. **Reveal the boss beneath the Sun-Oculus.** The Gallery weights go quiet at the Crown. Frame the Archon under the broken Sun-Oculus, let one bell answer the last footfall and show a pool of light shaped like a dais. On Engage fade the overhead ring, keep the bell targets visible and let the authoritative warning choose the lit device.
6. **Give victory its own room state.** Restore the oculus, settle the bells and bring in the guide. Unseal the Physical Gilded Boss Relic Chest on the same floor. Click or confirm from within 1.5 m after the fight. The lid lifts, a short gold burst rises and a personal banner lists the saved grant. The guide points to the exit. A separate walk home ends the visit.

### Belfry of the Bell-Archon

Use the [Belfry GLB](../../assets/runtime/dungeon_belfry.glb) and [metadata](../../assets/runtime/dungeon_belfry_meta.json). Its three roots sit 18 m apart horizontally and rise 2 m each. They are separate sets. Expose only the active root. All coordinates below are zero-based **(column,row)**. East is +X, south is +Z. One step is 1,000 mm. Add the cell offset to the listed northwest centre exactly once.

| SpaceId proposal | Origin in metres | Idle actors and solo Story HP | North sill | What changes |
|---|---|---|---|---|
| 3 `Navigators_Nave` | (-22,0,-4) | Bronze Sentinel (3,2) 72 + Hollow Echo (5,2) 48 = **120** | (4,0) | Between the banners, the bars cover the centre arch. The first pulse teaches the 18-damage lane. Both enemies must fall. |
| 4 `Pendulum_Gallery` | (-4,2,-4) | Tide Lurker (3,3) 82 + Thorn Stalker (5,3) 68 = **150** | (4,0) | The centre drum forces a detour. Alternate weight accents with the actual 22-damage warning. Both kills still gate the arch. Mount the threshold just in front of the centre window. |
| 5 `Spire_Crown` | (14,4,-4) | `Mob_BellArchon_Boss` (4,3) **360** | (6,0) | Leave the north bell clear. Chest (4,2), guide (7,1). The Belfry Exit Arch returns to the Valdoria Waystone landing. |

- **Walk mask.** Use the 9 by 9 laid floor minus the metadata sight blockers, respectively (2,3) and (6,3), (4,4), (2,4) and (6,4). Stage seats at (4,8), (3,8), (5,8), (4,7) facing north. The first seat's path to the nearest idle enemy contracts **7, 6, 5** steps. At (1,5), let the player trace a split pendulum on the Nave plaque and four bell positions on the Gallery plaque. Each room has four existing brazier lights. The two Gallery anchors (0,7) and (6,0) are decoration cues only for this encounter version.
- **Crown.** The `Shattered_Oculus` pivot is (18,10.43,-1.1) m. The boss stands at (18,4,-1) m. Bell centres in asset order are (2,4), (6,4), (4,-1), (4,9). Only two are on the floor. In the current fight below 65% HP, highlight the server-selected bell and its matching pad. A valid strike or adjacent move breaks the warning and exposes the boss for two rounds. Below 30% retire the shield cue. The chest stays dormant until victory commits.
- **Art bindings.** Use `Mob_BronzeSentinel` from `act1_cast_pack.glb`. Use the Hollow Echo silhouette from `Mob_HollowEcho` with the mobile `BelfryEcho` profile. Reserve the stationary 42 HP unit for the tutorial. The boss is in `dawnbreak_cast_pack.glb`. The hall has ten nodes including two pendulums, four bells and the oculus. The seals, chest, guide placement and plaque need new scene instances. Keep the existing three-root loader contract.

### Silent Crypt

Use the [Dawnbreak v2](../../assets/runtime/dawnbreak_v2_meta.json) entrance stand (60.25,2,-3.75) m and its room names. Keep the level 4 gate and leave mob 15 rehearsal separate. The island GLB provides the exterior gate and two wicks. Build the three private floors from board 3 with rotations 0, 1, 2 clockwise quarter turns and shared stone trim. Use local origin (-6,0,-6) m in each space. Coordinates below are already rotated. Spawn at (6,11), (5,11), (7,11), (8,11). Keep the reading stand at (1,5).

| SpaceId proposal | Idle actors and solo Story HP | North sill | Environmental lesson |
|---|---|---|---|
| 6 Silt Steps | Echo Wisp (6,5) **54** | (6,0) | A wet footprint fades across columns 4 and 8. The first 10-damage stripe only arms in combat. A wick relights on clear. |
| 7 Counterweight Hall | Cloister Sentinel (5,6) 105 + Chalk Beetle (7,6) 88 = **193** | (5,0) | Two scraped arcs around the posts hint at separating the pair. Both chains slacken on clear. The plaque shows an alternating vertical and horizontal cut. |
| 8 Slack Bell | Latchback (6,6) **190** | (6,0) | Use the rotated output of `crypt_stripes`. Odd rounds mark column 8, even rounds mark row 6. Avoid 24 damage to vent 12 into the shell. Let the water still, reveal chest (5,2) and guide (8,1), then walk back to the Dawnbreak gate. |

### Switching to combat

Idle actors have no collision or attack radius. Deploy through existing blue/red slots on Engage. Both dungeons use level 1 pack entries for ordering. For each enemy use `floor(floor(base_hp * (100 + 45 * extra_seats) / 100) * tier_pct / 100)` with tier percentages 100/120/145/175. A duo at tier 2 sees a 756 HP Archon. Show the server result in the preview.

**Geometry dependency.** Board 7 rotates 0/2/0. Asset (c,r) maps to tactical (c+2,r+2). Combat origins are (-24,0,-6), (-6,2,-6), (12,4,-6) m. Current bell pads are (4,7), (8,7), (6,2), (6,10) in tactical space. Today's masks have 127/128/127 walkable cells, **58 outside the sculpted square in each**. For combat, provide a fitted support surface for every exposed outer cell, mark interior pits and pillars and validate all sockets before release. Never let the walking mask inherit that extra rim. [ADR-0026](../adr/ADR-0026-tactical-arenas-group-fights-elemental-ways-and-12-spell-kits.md) specifies a future socket remap. Ship that layout and its rebaked surfaces together. The measured bindings here target the installed GLB and current combat code.

## Server contract

### Small ECS additions

Proposed sibling components in `sim-core` use `bevy_ecs::prelude::Component` and `kernel::SpaceId`. Assign the six proposed `SpaceId` discriminants in `kernel`, preserving 0 to 2. Keep one progress component per run, one trigger per chamber and one chest on the final floor. The run context owns dungeon ID, saved seat order, return anchors, stats, tier, revision, attempt and spent Tonic bits. Never use space alone as the instance key.

```rust
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
enum RoomState { Sealed = 0, Cleared = 1 }

#[repr(C)]
#[derive(Component)]
struct DungeonRoomProgress {
    room: u8,
    state: RoomState,
    crossed: u8,
}

#[repr(C)]
#[derive(Component)]
struct DoorTrigger {
    cell: u8,
    target: SpaceId,
}

#[repr(C)]
#[derive(Component)]
struct BossChest {
    cell: u8,
    opened: u8,
}
```

Fields **3 / 2 / 2**. With the existing byte-sized `SpaceId`, raw payload **3 / 2 / 2 bytes**, seven total in the boss room before ECS storage. Resolve `DoorTrigger.target` from the next table row or the saved return space. Encode `cell = row * 13 + column` in the room's own coordinates after bounds checks. Maximum 168. Off-floor bells never enter this encoding. `crossed` and `opened` are low-four-bit masks indexed by immutable saved seat, never initiative order after sorting. No fields added to the 14-field native `DungeonState`. During a fight its room number mirrors progress. Never deserialize these components from client requests.

### Transition rules and integration points

| Event | Authoritative action | What the party sees |
|---|---|---|
| Lobby accepted | Route Story challenges 14 and 16 through the same admission as `Descend`. Use `JoinDungeon` only before roster lock. Recheck every owner's realm, distinct account, gate distance, personal unlocks and key balance. At the last lobby Ready, use `start_dungeon` to freeze 1 to 4 eligible seats, charge each replay key once and persist room 1 Sealed. | Walkable stair landing, idle pack, blocked sill. No deployment countdown. |
| Engage | Require a live member at the pack, Sealed state, all seats present in this chamber and no live fight. Reserve one private battle. Stop gait, attach `CombatLease`, enter placement and require combat Ready separately. | One pack becomes the combatants. No second charge. |
| Nonfinal victory | Resolve deaths and reactions first. Party wipe takes priority. On a win in room 1 or 2 commit `Advance` with that same room Cleared, zero crossed bits and no active fight. Clear hazards and battle leases. Restore each legal final position or nearest free floor by distance, row, column. Exclude the sill and its approach. | Idle pack gone, chime once, walk and preparation restored. No next-room spawn, payout or exterior return. |
| Cross | Only after a new movement input following the clear, accept a server-simulated step from (c,1) north into the sill (c,0). Set the seat bit once. If `crossed != (1 << seat_count) - 1`, persist the mask before transferring that seat. Clear path, steering and prediction. | The walker appears on the next south landing. Others stay behind. Show who is waiting. The next pack waits too. |
| Last seat crosses | When the mask fills, persist one room increment, zero crossed bits and Sealed in one write. Reuse the already visible destination pack. | Everyone can now engage. No pull by a fast leader. |
| Boss victory | Only room 3 can issue `RunEvent::Victory`. Commit room 3 Cleared, personal grants, milestones, receipts and pending ceremony membership together. Release combat leases. | The same chamber becomes a safe victory room. Both the chest and home arch unlock. No fourth combat map. |
| Open and leave | Validate chamber, distance, owner and saved receipt. Atomically mark that owner's first reveal. Walking through the home sill consumes only that seat's pending visit. | First reveal gets burst and loot banner. Subsequent clicks show the receipt. Anyone may leave independently, even before inspecting it. |

**Movement and isolation.** Reuse sequenced `WorldClientIntent::MoveTo` and `Steer`. Server pathfinding, collision and client prediction use the same integer floor mask. Remove the sill while sealed. Sweep long moves through each crossed cell, reject side entry, flush outstanding movement on phase change and require a fresh approach after unlock. Blocked attempts give a short lock response and identify the remaining pack. A spell push, warp, stale path or guide click cannot cross. Add `EngagePack` and `OpenBossChest` to `WorldClientIntent`. Extend `UseTonic(code)` to rest. Derive target, owner and next room on the server.

**Split party.** If the current room is Cleared and seat i has crossed, its effective room is `room + 1` with a sealed door. Otherwise use `room`. Only rooms 1 and 2 use this rule. Scope the spatial index, patrols, interactions, snapshots and reconnects by realm, run and effective space before distance filtering. Exclude public mobs, ordinary challenges and travel actions. Keep `CombatLease.battle_id` empty during exploration so `schedule.rs::locomotion` runs. Run membership blocks other admissions. Disconnected seats keep their side of the door. Never auto-cross an absent player. Offer explicit party abandonment without a refund if the group cannot continue.

**Persistence.** Replace the victory branches in `combat/sanctuary.rs::advance_crypt` and `combat/belfry.rs::advance_belfry` with a clear result. Keep phase and bell updates. Call the next layout constructor only when staging its encounter. Split `server-zone/src/world_room/dungeon.rs::persist_descent` before its generic victory arm. Intercept managed clears before `CombatRoom::commit` can enqueue a normal terminal return. Write a versioned checkpoint with a walk or fight payload, including seat anchors, progress and an optional battle. Keep a decoder for legacy `ActiveBattle` saves in `roster.rs` and give restored runs the same seat order and terms. Resume walks at legal stands on the saved side, fights at the saved turn. A wipe restores this room with its idle pack, increments attempt and preserves costs.

**Transaction order.** Bind requests to the observed run, room and revision. Reject stale actions. Stage the transition, commit through the single writer and only then publish. On failure retain the previous state for retry. Deduplicate effects by (run, room, committed revision, effect). `server-db/src/dungeon.rs` currently deactivates seats on settlement. Persist a separate pending-visit flag per saved seat with the receipt so a reconnect after payout can reopen the ceremony without reactivating a paid run. Read by exact run and authenticated character. Never compute loot again from the latest chest or a client claim.

**Rest policy proposed here.** Today `reset_room` refills HP and `drink` requires a paid active turn. To make a break useful, preserve Story's free refill and let Resonance carry HP into the next fight with a half-max floor on clear, including fallen allies. Save those starting HP for retries. Before crossing, let an injured replay seat spend its one per-run Tonic for 36 or 60 capped healing without AP. Reuse the in-fight use bit and atomic `Drink` debit. Keep the 2 AP combat cost. Never charge at full HP, on rejected use or on a duplicate. Allow gear changes before admission, then inspection and spell-bar rearrangement only. Freeze combat stats for the run.

This proposal changes [ADR-0025](../adr/ADR-0025-act1-dungeons-professions-and-set-bonuses.md) rest timing and uses the current pack encounters and four-seat writer. The physical Story chest presents the existing one-time grant. Only a paid run reveals replay rewards. No balance change to saved rewards and no double settlement through the older Crypt path.

### Client and release checks

- Extend `proto/src/world.rs` from the observed world schema 12 at the next coordinated version. Leave `world.v8` and the starter protocol alone. Send a private room view on Welcome and committed changes. Reuse existing pose and space. In byte 0 use bits 0 to 1 for effective room, 2 for cleared, 3 for waiting, 4 for chest available and 5 for opened. Reserve 6 and 7. Byte 1 carries the party crossing mask. Send run/revision separately for reconciliation. Never send another player's receipt.
- `world_state.rs::belfry` and `render3d/scene/chambers.rs` currently depend on a battle. Select the room from the walk view as well. Bind idle actors without combat poses. Reuse scene slots 8 and 9, the existing cast, chest banner and gate UI. Keep table readers, reward policy and encounter construction off WASM. Load only relevant assets. Localize new prompts across EN/FR/ES/PT/JA.
- Replace the instant-next-placement expectation in `combat/tests/dungeon.rs`. Test both routes with one and four seats, a final enemy still alive, simultaneous wipe, two same-space runs, a stale move, two simultaneous crossings, a split reconnect, failed writer commit, double Tonic and disconnect after settlement before chest reveal. Expect exactly two intermediate clears, two deliberate crossings per seat, one grant per owner and zero forced exits.
- Implementation gates remain `just pr-ready`, `just check` and `just wasm-build`. Enforce 14 fields per ECS type and **786,432 raw optimized WASM bytes**. Component sizes cannot predict compiled size. `wc -c dist/client_web_bg.wasm` returned 767,156 bytes (19,276 spare, SHA-256 prefix `e735feb55b71`). No new binary was built for this study.

## Read-only verification receipt

- From `/Users/s/orca/projects/rea` 7.1.0, Bun stdin ran `observeUnityFsHeader` and `zipEndOfCentralDirectoryCandidates` with single-volume and extent checks. Under `~/Library/Application Support/Ankama/Games/`, Dofus `DofusContent/Content/{Data,Map/Data}` returned 212 and 564 complete version 8 headers, flags 579, matching file lengths. Wakfu `contents/maps/{tplg,env,light,gfx}` returned 983 archives per layer and 35,644 / 35,644 / 34,661 / 46,701 entries including directories. Also checked 114 binary archives, four language archives and the 1,498-entry sound archive.
- `python3 -B -` read ordinary compressed blocks and Unity v22 type trees, bounded objects, managed references, numeric locale indexes and ZIP metadata in memory. Dofus dungeon and world 463 bundle SHA-256 prefixes were `6c3e43f26580` and `89be1e238af5`. Wakfu topology 1086 and 1459 prefixes were `25b38e702886` and `c4241c3527e6`. No game execution, game script inspection, media decoding or live server observation.
- Local route probe matched GLB roots, translations, child order and four lights per room. Four-neighbour searches from all 24 proposed starts reached every open floor cell and every sealed-room approach and pack. Seat one's shortest open paths to the sills were **8 / 10 / 10** steps in the Belfry and **15 / 12 / 15** in the Crypt. Both final exits remained reachable with chest and guide cells excluded. These checks cover grid geometry. Mesh clearance, camera framing, audible timing and network play still require implementation testing.
- An independent Python model enumerated **617** pairs of crossing orders for one to four seats. After every step only the seats that crossed were in the next room. All traces ended in room 3 with an empty crossing mask. This checks the proposed rule only.
- Document scan with `python3 -B -` returned `forbidden dashes 0`, `DungeonRoomProgress 3`, `DoorTrigger 2`, `BossChest 2` and `document checks passed`. All five local links resolved.
