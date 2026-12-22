# Combat UX, timeline, camera and arena study

Clean-room study from 2026-12-22, distilled for Wave 32. The decision is [ADR-0034](../adr/ADR-0034-living-tactical-combat-hud-animation-camera-and-procedural-arenas.md).

Reference values are layout metrics, counts, timing records and roles read from installed game files in memory. No asset, text, icon, shader or code was kept. A number from another game explains a proportion and is not a target to copy. The Solvane audit describes commit `5b0c6d1`, before Wave 32. Its line numbers refer to that commit.

## Clean-room reference inspection

This section adds to `docs/design/ANKAMA_COMBAT_MECHANICS_DEEP_DIVE.md` and `docs/design/ANKAMA_UI_UX_BENCHMARK_STUDY.md`. It does not repeat their rule tables, colour tokens or screen-budget measurements. All values are layout metrics, counts, timing records or roles. Numbers from another game explain a proportion and are not targets to copy.

### 1 Combat timeline

**Dofus 3 (Metadata, UI element trees)**

| Property | Measured | Principle for Solvane |
|---|---|---|
| Fighter tile | 80 x 80 units standard, 52 x 52 compact | Two density modes, one structure |
| Summon tile | 60 x 60 standard, 40 x 40 compact | Size alone separates a summon from a fighter |
| Companion tile | 60 standard, 34 compact | Same rule |
| Portrait art in the tile | 80 standard, 50 compact | Portrait fills the tile. Text is secondary |
| Current turn | Tile moves about 10 units out of the line, plus a frame 7 to 9 units outside it | Position change is readable without colour |
| Gauges | Life, shield and a threshold gauge on every tile | HP and shield are never only text |
| Time | A mask drains over the active portrait | The clock sits where the player already looks |
| Order | An optional order number per tile (16 px label, 6 px offset in compact) | "Who is next" is explicit |
| Extra states | Extra turn border and clock, summon marker, wave label, ping badge 20 / 15 | Each state has its own slot, so nothing overlaps |
| Team | Two team styles, separate hover and selected states | Team, hover and selection are three independent signals |
| Container | 96 wide, 68 compact. Horizontal and vertical variants, four flow directions, draggable, scroll area at least 160 vertical / 140 horizontal | The timeline is a movable tool, not fixed chrome |
| Round | Turn counter with a clock icon, current and next wave counters | Round number lives in the timeline |
| Options | Follow the playing entity, show or hide dead, show or hide summons, show order, orientation, minimum and maximum size | Six preferences are enough |

**Wakfu (Metadata, theme images and key bindings)**

| Property | Measured | Principle |
|---|---|---|
| Turn illustration | 150 x 96, one per playable breed (38) and companion (17) | A turn change earns a large, short identity card |
| Timeline separator | 58 x 13 | Round boundary is a visible object |
| Fighter backing gradient | 260 x 300 | The focused fighter gets contrast from a soft panel |
| Initiative gauge | 13 x 81, vertical | Order can be shown beside a portrait at low cost |
| Shield | Dedicated 20 x 240 icon strip | Shield has its own colour and shape, separate from HP |

### 2 Overhead information

**Dofus 3 fighter tooltip (Metadata)**

| Property | Measured | Principle |
|---|---|---|
| Gauge width | 200 | Wide relative to a character, so small changes are visible |
| Health height | 20, or 10 without numbers | Two densities |
| Shield height | 16, or 8 without numbers | Shield is a second bar, not a tint |
| Preview | Minimum and maximum preview gauges stacked on the live gauge | Damage forecast is drawn on the target |
| State icons | 32 x 32 with a gap of 4 | Fixed grid, one row |
| Turn counter | 25 x 25 badge, 9 px digits | Turns remaining are attached to the icon |
| Disabled state | Opacity 0.7 | Inactive states stay visible |
| Ping / status | 36 / 18 | Social marks use another size class |
| Options | Class, name, ping, states, gauges, percent, values. Persistent bars with hold, toggle and hide-when-full modes | Default is compact. Detail is a held key |

**Wakfu (Metadata)**: 1,370 state icons, of which 1,337 are 64 x 64. State type icons are 20 x 64 strips. Area icons are 64 x 64 (117 of 118). There are separate key actions for the HP bar overlay and for overhead resistances. The principle is a single icon size, an optional overlay, and resistances shown on request.

### 3 Focused fighter card

Dofus 3 has a dedicated card (120 element references). Its order is: identity and portrait, HP current / total / percent, shield, threshold, permanent damage, AP and MP, initiative, AP and MP dodge, tackle and evade, critical and push resistance, four elements plus neutral, then range and source resistances. It can be pinned, has a close control on the pin, and exists in horizontal and vertical layouts. Zero values are dimmed to 0.5. The buff window is 400 wide, 70 to 800 high, with sections for summary, spells by source, monster spells and information.

**Principle.** Hover gives a short strip. A click pins the full card. Zero values are dimmed, not removed, so rows never jump.

### 4 Placement phase

Dofus 3 has a placement panel with four roles: preview, move, validate or cancel, and reset. Wakfu uses one shared action for "end placement" and "end turn", on Space. That matches Solvane's current ADR-0026 rule for Space.

**Dofus 3 start cells (Metadata, 1,203 maps from 72 bundles, 358 maps with both teams).** Start cells are authored per map as two separate flags per cell.

| Metric | Min | 10% | Median | 90% | Max |
|---|---:|---:|---:|---:|---:|
| Red start cells | 1 | 4 | 10 | 12 | 33 |
| Blue start cells | 1 | 4 | 10 | 12 | 22 |
| Smallest red-blue cell distance | 1 | 1 | 4 | 10 | 26 |
| Distance between team centres | 0 | 1.2 | 8.1 | 13.2 | 31 |
| Separate groups per team (8-neighbour) | 1 | 1 | 4 | 10 | 12 |
| Largest distance inside red | 0 | 4 | 10 | 19 | 32 |

Both teams have the same number of cells on 88% of these maps. The usual pairs are 10 v 10 (137 maps), 12 v 12 (85) and 8 v 8 (55). There are 301 distinct patterns among the 358 maps.

Three lessons follow:

- **Placement variety is a pattern problem, not only a terrain problem.** The median team is split into 4 groups. Solvane always gives one loose column per side.
- **Equal counts are the norm.** Keep 6 v 6.
- **Very close starts are a deliberate style there** (75 of 358 maps have opposing cells one step apart). Solvane must not copy that. ADR-0026 requires at least 7 cells, and its opening-turn tests depend on it.

Waven stores typed grid spawn points in groups with a per-size match. Its spawn patterns are data, separate from terrain. The principle is to choose the constellation first, then grow terrain around it.

### 5 Camera

**Waven desktop camera record (Metadata).** This is the only one of the three with a complete readable set.

| Behaviour | Value | Principle |
|---|---|---|
| Orthographic size | 4 to 8, default 5, fight maximum 6 | Fight zoom range is narrower than exploration |
| Wheel step | 0.25 | Fine steps |
| Zoom, rotation and pan damping | 0.2 s each | All direct input uses one short time constant |
| Pan inertia | 0.285 | A small glide |
| Border overshoot | 1.5, returning over 0.2 s | A soft limit |
| **Follow-actor damping** | **0.75 s zoomed out to 2.0 s zoomed in** | Follow is much slower than input, and depends on zoom |
| Return after a manual pan | 1.0 s | A distinct, slower return |
| Screen margin that blocks a follow pan | 0.5 | Do not move if the actor is already comfortably visible |
| Edge pan while aiming a spell | Speed 3.5 | Aiming can reach off-screen cells |
| Fight intro | 1.2 s zoom to size 4 | The fight has an opening shot |
| Cinematic pan / zoom | 0.75 s / 1.0 s | |
| Focus on a character | In 0.433 s after 0.15 s, out 0.333 s after 0.083 s | Delay prevents flicker on fast events |
| Mobile | Default 3.53, follow 0.5 to 1.1 s, pan 0.1 s | A phone needs faster follow |

**Dofus 3** exposes user options for zoom in fight, automatic zoom, zoom on wheel, a tactical theme and a toggle to allow camera shake. **Wakfu** gives the fight camera reset its own key, and has separate keys for tactical view, fighter transparency, hiding occluders, HP bars and zoom.

**Principles.** Follow slowly, answer input quickly. Never move when the subject is already framed. Shake is optional. Reset is a dedicated key.

### 6 Animation and feedback

- **Reaction tiers.** Waven identifies light, medium and large damage reactions, plus kill, summon, victory and defeat reactions. Capability flags say whether an actor has hit, death and idle animations, with a fallback for each. Principle: every actor always reacts, and the size of the reaction carries information.
- **Low-life warning** starts at 25% of maximum HP in Waven. The brief asks Solvane for 30%. Use 30%.
- **Number roles.** Waven separates colours for default, physical, magical, collision, heal, action and movement values, and gives critical values their own type style.
- **Actor availability.** Base opacity is 1.0 when the actor can act, 0.6 after its action, 0.4 when it cannot play. Principle: availability is readable on the actor itself.
- **Turn start.** Dofus 3 has separate announcers for a new round and for the player's turn, with portrait, name and level. End-turn text changes colour at thresholds of 25 and 10. The unit (percent or seconds) could not be determined from metadata.
- **Animation events.** Dofus 3 timelines carry typed events for camera shake, effects and sound. Principle: the impact frame triggers all three together.

### 7 Arena structure

Dofus 3 stores 560 cells per map with separate flags for walkable, line of sight, altitude, movement zone and the two start teams. In the 358 fight maps the median is 188 walkable cells, 37 cells that block sight, and a much larger number of cells that block movement but not sight. The last group is mostly outside the playable shape, so it is not a pit count.

**Principle.** Walkability and sight are independent masks. Solvane already has this split (`walkable_mask`, `pillar_mask`, `pit_mask`).

### 8 What was not measured

No live fight, server formula, animation curve, frame rate, input latency or colour contrast was measured in the reference games. Class names in the Wakfu client are mostly obfuscated. Roles inferred from names are stated as roles only.

## Audit: why Solvane combat feels static, unreadable, locked and repetitive

### 1 Static motion

| # | Cause | Evidence |
|---|---|---|
| S1 | Combat monsters have no idle. Their matrix is position, yaw, hop and tilt, and all four are constant between actions | `render3d/hero/scenery.rs:98-137`, `gait: Default::default()` at 129 |
| S2 | The same species do move outside combat: `Rigid::patrol(...)` plus a trot beat | `scenery.rs:146-157` |
| S3 | Belfry monsters sway in walking rooms (`0.06` yaw, `0.018` pitch) but the battle branch has no such term | `render3d/scene/chambers.rs:60-73` against `74-85` |
| S4 | Four hero clips only. Combat idle is the exploration idle, with 12 mm of chest rise | `glb/rig.rs:198`, `glb/rig/locomotion.rs:76-90` |
| S5 | Every class casts with the Wave clip (0.30 to 0.75 s of it) | `glb/rig.rs:381-386` |
| S6 | No pose depends on HP, shield, status or whose turn it is. `Rig::cast` and `Rig::travelling` have no such input | `render3d/hero.rs:402-420` |
| S7 | Wind-up and flight share the same 0.22 s. The projectile leaves on the first frame of the cast, before the arm is raised | `choreography.rs:9`, `118-141` |
| S8 | An impact lasts 0 s, so there is no hit-stop and no reaction window before the next step | `choreography.rs:49` |
| S9 | `VisualUnit::impact` changes only HP and shield. There is no recoil | `choreography/pose.rs:67-83` |
| S10 | The only hit feedback on the body is a 0.25 s flash | `client-web/src/world_state/tactics.rs:215-232` |
| S11 | A defeated unit disappears when that flash ends, so it is gone within 0.25 s, still upright | `scenery.rs:108`, `hero.rs:397-401`, `scene.rs:447`, `chambers.rs:77` |
| S12 | Enemy casts are only synthesized when an ally takes damage. Enemy heals, shields and misses have no wind-up | `choreography.rs:292-310`, `world_state/tactics.rs:14-42` |
| S13 | Walking interpolates each tile with a linear `lerp` at 0.16 s per tile. It is smooth in position, but starts and stops at full speed | `choreography.rs:10`, `pose.rs:33-34` |
| S14 | Heroes get zero hop and zero tilt when walking (`None => (0., 0.)`), so all life comes from the leg clip | `pose.rs:55` |
| S15 | **A new snapshot cuts the current motion.** `present_battle` drains the queue and calls `reset_poses`, which rebuilds each `VisualUnit` from `default()`. A fast second action snaps the first one to its end | `tactics.rs:430-466`, `choreography.rs:147-157` |

S15 decides the design. Any recoil or fall timer stored in `VisualUnit` would be erased by the next snapshot. The blueprint therefore derives body language from burst ages, exactly as `flash()` already does.

### 2 Hard to read

| # | Cause | Evidence |
|---|---|---|
| R1 | No overhead plate exists. HP of a fighter is visible only in the top bar or by hovering | `static/js/ui/targets.js:42-67`, `fx.rs:316-323` |
| R2 | Timeline cards have a name, a 4 px gauge and 10 px text. No portrait, order number, AP, MP, countdown or "next" mark | `static/js/ui/formation.js:77-103`, `static/css/formation.css:1-10` |
| R3 | Shield is only the text `+n` | `formation.js:95` |
| R4 | Status chips are words, cut at 17 px height, so the second row is invisible | `formation.css:7` |
| R5 | Only Burned, Rooted and Poisoned show turns. Wet, Shocked, Weakened and Hasted have a derivable end but show none | `static/js/ui/widgets.js:49-65`, `combat/turns.rs:76`, `129`, `133-136` |
| R6 | Cards are plain `div` elements without click, hover, focus or keyboard use | `formation.js:81-86` |
| R7 | The inspector opens only when the pointer is over an enemy cell, and skips allies | `targets.js:42-47` |
| R8 | **Nothing can be inspected during enemy turns.** `ray()` returns nothing while `enemy_playback` or `pending` is true, so there is also no hover | `src/input/pointer.rs:128-137` |
| R9 | Clicks are refused while the camera is still settling | `pointer.rs:40`, `camera.rs:174-178` |
| R10 | The active fighter has no mark in the world. Every fighter has only a team and facing ring | `render3d/fx.rs:316-323` |
| R11 | Hover shows no ring around the hovered fighter | same |
| R12 | A cell without line of sight looks like a neutral cell while aiming (tile mode 14) | `render3d/fx.rs` tile modes |
| R13 | AP and MP spending has no popup | `targets.js:123-158` covers kinds 0 to 13 only |
| R14 | There is no turn clock. A connected seat has no deadline. The existing 20 s limit counts only while the active seat is offline | `combat/encounters.rs:44-48`, `66-80`, `leases.rs:102` |
| R15 | The preparation banner has a time and a hint, but no count of free pads, no swap and no auto-place | `static/js/templates/battle.js:20`, `formation.js:60-118` |
| R16 | Elemental weakness is visible only as text in the inspector or forecast pill | `targets.js:56-61`, `110` |

### 3 Locked camera

| # | Cause | Evidence |
|---|---|---|
| C1 | The follow target is the constant cell (6,6) | `world_state/animation.rs:98-99` |
| C2 | At 40 m with a 34 degree lens the view is 24.5 m high for a 13 m board. A 1.7 m fighter is about 63 px high on a 900 px screen | `camera.rs:13`, `camera.rs:339` |
| C3 | There is no pan. Steering keys are cleared in battle | `input.rs:386-391` |
| C4 | Right-drag orbit is disabled in battle. Only the middle button works, which many laptops lack | `pointer.rs:24-26` |
| C5 | No recenter key. `camera.reset()` is reachable only from the small on-screen control | `input.rs:165`, `343-374` |
| C6 | A cast never changes the shot, although the queue knows caster and target | `choreography.rs:21-27` |
| C7 | The shadow frustum follows `camera.target` with an 11 m radius. Tracking without a fix would clip shadows at the far edge of the board | `render3d/shadow.rs:49-72` |
| C8 | `Camera` already has 14 fields, the ratchet limit. New state must live in its nested `Cinematic` struct | `camera.rs:57-73`, `ratchets.toml` |

### 4 Repeated maps and placements

| # | Cause | Evidence |
|---|---|---|
| P1 | Seven compiled templates | `combat/templates.rs:5-111` |
| P2 | The board is a function of patrol ID: `0..=5` use boards 4 to 6, `14/15` use 3, `16` uses 7, `18` uses 2, all others use 1 | `combat/packs.rs:116-122` |
| P3 | Rotation is always 0 in `from_pack`, so three quarters of the possible orientations are never used | `combat/mod.rs:171` |
| P4 | Pads are sorted by distance to (2,6) and red leader is swapped to (9,6). The player and the enemy leader therefore start on the same two cells on **every** board | `templates.rs:192-206`, asserted by `tests/boards.rs:25-26` |
| P5 | Enemies take `layout.red[i]` in roster order. The same roster always has the same formation | `packs.rs:158-175` |
| P6 | No fight-specific value reaches board selection. The battle ID is assigned after the board is built | `sim-core/src/world/combat/admission.rs:47-58` then `77`, `patrol.rs:249-254` |

P4 matters most. Even adding many new templates would still place the player on the same cell each time.

### 5 Constraints that shape every fix

- **Crash recovery compares with templates.** `encounters/recovery.rs:108-119` requires the arena, board ID, blue pads and red pads to equal `Layout::new(...)`.
- **The wire rejects unknown boards.** `proto/src/world/validation.rs:49` accepts board IDs 1 to 7 only.
- **Only the outer checkpoint structs reject unknown fields** (`deny_unknown_fields` on `DescentProgress` and `EncounterCheckpoint`, `sim-core/src/world/combat/encounters/recovery.rs:13` and `179`). `Arena` and `ActiveBattle` do not. A new field inside `Arena` with `#[serde(default)]` is therefore ignored by an old binary, which then fails on the unknown board ID instead. Renaming or adding a field on the two outer structs breaks old and new saves directly. Section 7.5 gives the rollout order.
- **Bus and schedule are ratcheted.** `ecs_schedule_and_bus_required = 1` means the client Bevy schedule cannot be replaced to save bytes.
- **Large files are close to 500 lines**: `game_api.rs` 494, `tactics.rs` 490, `actors.rs` 487, `walking.rs` 483, `fx.rs` 482, `choreography.rs` 477, `hero.rs` 466, `hud.rs` 466, `camera.rs` 452. New logic belongs in new files.

## Limits

- No live fight, server formula or animation curve was measured in the reference games.
- The start-cell sample has 1,203 maps from 72 of 564 bundles, taken from the smaller half of the files. It shows a pattern. It is not a census.
- Readability, comfort and visual quality remain design judgements until a browser review.
