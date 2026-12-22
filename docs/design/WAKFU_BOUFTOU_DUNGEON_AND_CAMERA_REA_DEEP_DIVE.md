# Wakfu Bouftou Dungeon & Tactical Fight Camera Clean-Room REA Deep Dive

**Target:** Solvane (`/Users/s/orca/projects/Gaming`) Wave 35 Architecture & Polish Blueprint  
**Method:** Read-only clean-room reverse-engineering of Wakfu (`/Users/s/Library/Application Support/Ankama/Games/wakfu`) via REA (`/Users/s/orca/projects/rea/src/domain/zipEndOfCentralDirectory.ts`), OpenJDK 21 `javap` bytecode analysis of `wakfu-client.jar`, and bit-exact binary decoders on `contents/maps/{tplg,env,light,gfx}/{1086,1459}.jar`, `contents/maps/data.jar`, and `contents/bdata/{72,118,119,151}.jar`.  
**Clean-Room Boundary:** Zero proprietary code, shaders, textures, sprites, models, localized text, or lore from Wakfu may enter Solvane. This document extracts ONLY abstract architectural invariants, mathematical formulas, spatial proportions, lighting/atmosphere ratios, occlusion mechanics, and UX state machines, translated into 100% original Solvane architecture, shaders, Blender geometry, and lore.

---

## Executive Summary

Player feedback and live visual comparisons between Wakfu's Gobball / Bouftou Dungeon (`world 1086` standard and `world 1459` revamped lighting variant) and Solvane's current Sunken Belfry / Silent Crypt pinpoint two systemic gaps that are now mathematically proven from Wakfu's real binaries and Solvane's Rust/GLSL source:

1. **Dungeon World Cohesion & Scale (`Part A`):**
   - Wakfu's Bouftou dungeon rooms are NOT cramped `9x9` (`81`-cell) sterile boxes floating in empty void. Exact binary decoding of `tplg/1086.jar` and `tplg/1459.jar` proves 4 chamfered organic courtyards measuring **248 cells (`20x17`) -> 254 cells (`19x18`) -> [256 legacy `19x19`] -> 330 cells (`19x22`, +33% Boss Room with stepped dais `z=0..4`)**, each containing built-in internal tactical cover pillars/blocks.
   - Around each walkable courtyard, Wakfu wraps a massive scenic perimeter shell: uncompressed `gfx` data is **19.4x to 21.6x larger** than `tplg` (`285.6 KB` / `374.9 KB` vs `14.7 KB` / `17.4 KB`), and in revamped `1459`, baked warm-amber lighting covers **10,750 cells** (nearly **10x** the `1,088` walkable cells) alongside **159 ambient particle emitters** (`37-43` flames/embers/motes per room).
   - Solvane's Sunken Belfry (`assets/runtime/dungeon_belfry_meta.json`, `crates/client-web/src/render3d/scene/chambers.rs:133`) isolates three tiny `9x9` (`81`-cell) floating boxes separated by `18 m` with hard visibility culling (`(v.flags & 3) == o.room`), abrupt teleport-on-sill room snaps (`crates/client-web/src/world_state/rooms.rs:82-88`), identical 4-brazier light layouts, and zero sculpted overworld entrance facade or in-dungeon Resonance Stele.
2. **Tactical Fight Camera Responsiveness, Framing & Occlusion (`Part B`):**
   - Wakfu's fight camera (`dbO`, `dbQ`, `afq`, `afs`, `afm`, `afN`, `afO`, `afi`, `aIW`, `ZM`, `bwH`, `aJp`) runs a **4-state FSM** (`PLACEMENT`, `INTELLIGENT`, `CENTER_ON_ACTIVE_CHARACTER`, `DRAGGING`) driven by a **live weighted multi-fighter centroid** (allies weight `12`, monsters weight `10`, active/moving actor weight `max(w, w * N)` = ~50% focus share, ZERO dwell timer), resolution-adaptive zoom (`max(1.0, min(W/1024, H/768)) * zoom`), exact fight-map screen AABB bounds padded by `40 px`, direct mouse pan after a `14.14 px` drag threshold (`dx^2 + dy^2 >= 200`) that stays locked in `DRAGGING` until explicit Reset, **1000 ms smooth occluder fade** (`0.4` alpha + `0.3x` darkened RGB tint), **500 ms neutral exterior dimming** (`#7F7F7F7F`), radial silhouette X-ray masking, and a **3-mode Tactical View** (`DESACTIVATED` / `SEMI` / `FULL`).
   - Solvane's current `crates/client-web/src/camera/fight.rs` anchors to a fixed geometric `tile(6, 6)` arena center with weak pull (`gain = 0.333` at default `ARENA_DISTANCE = 30.0`), imposes a `1.2 m` dead zone plus a `0.45 s` dwell lock plus double smoothing (`step()` + `follow()`), **disables right-drag during combat** (`crates/client-web/src/input/pointer.rs:25`) with no direct mouse-pan handler, applies an **instantaneous cold-blue exterior tint** (`vec3(0.39, 0.49, 0.59)`) and a **hard binary `discard` cutaway** (`crates/client-web/src/render3d/light.frag:497-505`), and lacks both resolution-adaptive bubble framing and Semi-Tactical mode.

`Part C` turns these verified findings into an execution-ready **Wave 35 Blueprint** split cleanly between **Codex (`gpt-6.3-astra`)** (continuous 3D dungeon Blender/PBR architecture + WebGPU/WebGL2 smooth occlusion/dimming/tactical shaders) and **Claude Opus 5.6** (Wakfu-grade Rust Fight Camera FSM, continuous multi-room walk/gate flow, living pack staging, Resonance Stele, compact victory UX, and formal verification).

---

## Part A: Wakfu Dungeon Architecture & Bouftou (`1086` / `1459`) Binary Analysis

### A.1 Binary Map Decoding: Exact Room Geometry, Scale & Elevation

Wakfu stores maps across four parallel chunk archives (`18x18 = 324` cells per chunk, little-endian `aoM` streams):
- **Topology (`tplg/%d.jar`):** 6 chunk codecs dispatched by `VI.ag(header & 15)` (`0=VP` uniform, `1=VQ` flat, `2=VR` 32-bit palette, `3=VT` full height, `4=VU` 64-bit palette, `5=VV` multi-layer with `bNF` packed `(lx, ly, paletteIdx)`). Walkability combines an MSB-first `41`-byte bitmask (`ayG.i`) with movement cost (`cost != -1`) and `mov & 1 == 0`.
- **Lighting (`light/%d.jar`):** `abN` palette of `(dayShadow: bool, baseRGB, nightRGB, sunRGB)` mapped to `(x, y, layer)` cells.
- **Environment (`env/%d.jar`):** `acn` records cell particle emitters (`acI`), spatial sound anchors (`acM`), ambiance zone IDs, and interactive element spawns (`acw`).
- **Graphics (`gfx/%d.jar`):** screen-space visual sprite/layer chunks extending far outside the walkable footprint.

Decoding `1086` (classic server, `crit='not IsNeoServer()'`) and `1459` (revamped Neo lighting/particle variant, `crit='IsNeoServer()'`) reveals identical `1,088`-cell walkable topology across 4 quadrant-isolated courtyards with drastically richer atmosphere in `1459`:

| Room / Component | Walkable Cells | Tile BBox (`w x h`) | Altitude `z` Range (Wakfu units) | World `1086` Center `(x, y)` | World `1459` Center `(x, y)` | `1459` Baked Base RGB (Luma) | `1459` Particle Emitters | Tactical Role |
|---|---:|---|---|---|---:|---|---|---|
| **Room 1 (Entry)** (`Comp #3`) | **248** | `20 x 17` | `0..7` (1 rim step `z=7`) | `(-0.3, -18.1)` | `(35.7, -0.1)` | `(0.59, 0.42, 0.30)` (`0.45`) | **39** (WS) | Warm opener courtyard; 4-mob pack; south entrance gate + central fence cover |
| **Room 2 (Mid)** (`Comp #2`) | **254** | `19 x 18` | `0..7` (side steps `z=4, 7`) | `(148.5, -16.2)` | `(166.5, 1.8)` | `(0.73, 0.51, 0.34)` (`0.54`) | **40** (ES) | Brightest sun/torch contrast; 5-mob pack; west L-trough cover + narrow north arch |
| **Legacy Room 3** (`Comp #1`) | **256** | `19 x 19` | `0` (flat) | `(2.4, -161.3)` | `(38.4, -125.3)` | `(0.65, 0.46, 0.31)` (`0.49`) | **37** (WN) | Retained 3rd-room template (bypassed in modern 3-room Stasis routing) |
| **Boss Room** (`Comp #0`) | **330** (+33%) | `19 x 22` | `0..4` (stepped dais `z=2,3,4`) | `(147.4, -157.2)` | `(165.4, -121.2)` | `(0.61, 0.44, 0.30)` (`0.46`) | **43** (EN) | Largest grand sanctum; 6-mob Boss pack; central `2x2` cover block + flanking pillars + torch-flanked Exit Door + Stele/Chest IE |

#### Exact Decoded Floorplan Silhouettes (World `1086`, `.` = walkable `z=0`, `2..7` = raised step, `#` = wall/cover obstacle)

```text
ROOM 1 (Comp #3, 248 cells, 20x17)        ROOM 2 (Comp #2, 254 cells, 19x18)
y=-27 | ##########7.###..###              y=-26 | ###########.#######   <- North exit arch
y=-26 | #########........###              y=-25 | ########.......####
y=-25 | #######...........##              y=-24 | #######........####
y=-24 | #######............#              y=-23 | ######..........###
y=-23 | ########............              y=-22 | #####............##
y=-22 | ###.###.............              y=-21 | ######.............
y=-21 | ##....#..........##.              y=-20 | #####..............
y=-20 | #...................              y=-19 | ..47##...........#.   <- Raised rim steps
y=-19 | #...................              y=-18 | ...................
y=-18 | #............#......              y=-17 | ...................
y=-17 | ......##............  <- Cover    y=-16 | ...................
y=-16 | #....###............              y=-15 | ....#.............#   <- L-trough cover
y=-15 | #...................              y=-14 | #..###............#
y=-14 | ##..................              y=-13 | ....#..............
y=-13 | ##..................              y=-12 | ...................
y=-12 | ##.................#  <- Spawn    y=-11 | ..................#
y=-11 | ##.....#######.....#              y=-10 | ....#............##   <- Spawn (152,-10)
                                          y= -9 | #..##............##

BOSS ROOM (Comp #0, 330 cells, 19x22, +33% floor area)
y=-168 | #######..###..4####   <- Torch-flanked North Exit Door + flank portals
y=-167 | #####...#...#...###
y=-166 | #####............##
y=-165 | #####2.............   <- West stepped dais (z=2..4)
y=-164 | #####..............
y=-163 | #3##2..............
y=-162 | ...................
y=-161 | ........##.........   <- Central 2x2 tactical cover block
y=-160 | ........##.........
y=-159 | ..................#
y=-158 | #..###............#   <- West cover cluster
y=-157 | ....#..............
y=-156 | ...................
y=-155 | ...........#.......   <- East skirmish pillar
y=-154 | ..................#
y=-153 | #..##.............#
y=-152 | ....#..............
y=-151 | ...................
y=-150 | ..................#
y=-149 | ....#............##   <- South entrance spawn (151,-149)
y=-148 | #..##............##
y=-147 | ##########..#######   <- 2-tile wide South archway
```

**Four Key Architectural Revelations from the Binary Data:**
1. **Generous Breathing Room (3x to 4x Solvane's Area):** Every room is `248-330` walkable tiles (`~19x18` to `19x22`), allowing a `12x12` to `15x16` tactical combat bubble to materialize **directly inside the room** while leaving a visible 2-to-4 tile architectural margin of grass, dirt, stone trim, props, and walls around the fight border.
2. **Chamfered Organic Courtyard Silhouettes + Internal Cover:** None of the four rooms is a sterile square. Cutaway NW/NE corners create space for tiled eaves, timber gables, rock ledges, and banners; internal 1-to-4 cell cover clusters break line-of-sight cleanly without creating claustrophobic chokepoints.
3. **Massive Scenic Perimeter Shell (No Void Edges Ever):** In `1086`, `gfx` uncompressed payload (`285,614 B` across 66 chunks) is **19.4x** `tplg` (`14,727 B`); in `1459`, `gfx` (`374,945 B` across 78 chunks) is **21.6x** `tplg` (`17,395 B`), with `10,750` lit cells vs `1,088` walkable cells (`9.9x`). Roughly `15-25` tiles of non-walkable cliffs, grass mounds, stone parapets, water pools, and foreground silhouette foliage surround every courtyard so camera pan/zoom NEVER reveals a black cut edge.
4. **Revamped Warm-Amber Atmosphere (`1086` -> `1459`):** Moving from `1086` to `1459` shifts flat neutral lighting `RGB(0.50, 0.50, 0.50)` (`1,004` cells, `13` particles) to rich warm golden-amber torch/sun lighting `RGB(0.59-0.73, 0.42-0.51, 0.30-0.34)` (`10,750` cells, `159` flame/ember/dust emitters, peaking at `43` emitters in the Boss Room).

### A.2 Room-to-Room Flow, Doors, Teleporters & Stasis Stele (`bdata` Verified)

Decoding Wakfu's encrypted binary data tables (`apC` + `apL` rolling seed cipher `seed = (seed + tableId * pos + version) & 0xFF`) exposes the exact progression plumbing:

- **`TELEPORTER` (`bdata/72.jar`, 3,394 groups):** Exact Bouftou progression chain (dual-routed by `IsNeoServer()` to `1086` or `1459`):
  - **Overworld Entrance -> Room 1 (`TP 2267`, `viz=324`):** Lands at `(4, -12)` (`1086`) / `(40, 6)` (`1459`), facing `dir=7` (North-West directly toward the room's staged pack and North arch).
  - **Room 1 North Gate -> Room 2 (`TP 2269`, `IE 26845 / 35279`, `type=51`, `param=796`):** Lands at `(152, -10)` / `(170, 8)` facing `dir=7` (return `TP 2272` lands at `(0, -26)` / `(36, -8)` facing `dir=3` SE).
  - **Room 2 North Gate -> Boss Room (`TP 2273`, `IE 26850 / 35281`, `type=51`, `param=796`):** Lands at `(151, -149)` / `(169, -113)` facing `dir=7` (return `TP 2274` lands at `(150, -25)` / `(168, -7)` facing `dir=3` SE).
  - **Boss Room Exit & Stele/Chest (`IE 26844 / 35283` North Exit Door + `IE 36029 / 35412`, `type=39`, `param=2620`, `sh=13`):** Exits back to the overworld plaza outside the sculpted entrance facade.
- **`DUNGEON` (`bdata/119.jar`, 153 records):** Level-12 Gobball entries (`id=90` and `id=207`, `minLvl=12`, `sh=3` rooms, `flags=(stasisEnabled=true, ...)`, monster breed roster `arr2=[1, 2, 3, 39, 41, 44/5791]`, Stasis tooltip key `stasis.dungeon.tooltip.bonus.type.3.rarity.1.2.3`).
- **`DOOR_IE_PARAM` (`bdata/118.jar`):** Predicate-gated doors (`consumeKey`, `keyItem`, `kama`, `criterion` such as `HasState(2042)`), visually transitioning from locked/sealed state to open passable state once the room's encounter clears.
- **`STELE` (`bdata/151.jar`, 40 records, schema `aNP`):** Interactive in-dungeon difficulty/challenge obelisks storing `active` flag, `criterion`, activation cost arrays (`evB`/`evC`), selectable difficulty modifiers (`evD`: `(id, tier, effectId)`), and unlocked loot reward tables (`evE`: `(id, itemId, qty, bound, minTier)`).
- **3D Engine Advantage for Solvane:** Wakfu separates its 4 rooms by `103-187` tiles solely because its 2D isometric tilemap cannot stack neighboring rooms cleanly in perspective without parallax bleed. In Solvane's true 3D WebGPU/WebGL2 renderer, we keep Wakfu's **spacious chamfered room proportions + full scenic shell**, AND upgrade the room-to-room seam from a fade-teleport into **physically joined continuous chambers linked by 4.5 m recessed arched corridors with animated physical gates** so the player sees the next room's warm torchlight through the bars and walks seamlessly through with zero teleport snap!

### A.3 The Five Player-Verified Dungeon Experience Pillars

Cross-referencing Wakfu's binaries with live gameplay screenshots establishes five non-negotiable experiential pillars for Solvane Wave 35 (all 100% original Solvane lore and art):

1. **Iconic Sculpted Overworld Dungeon Entrance:** An unmistakable landmark stone/bronze facade embedded into Valdoria/Solmere terrain with fluttering banners, carved double doors, flanking braziers, roaming thematic packs outside, and a crisp floating contextual door tooltip + tower badge (`Enter Dungeon · Req Lv. X`).
2. **Cohesive Architectural DNA Across All Rooms:** One unified world palette and sky/cliff/sea horizon shared across every chamber (weathered masonry, tiled eaves, flickering torches/braziers, timber/iron gates, mossy stone/dirt/grass floor patches, crates/water basins, foreground depth-framing silhouette eaves/foliage). Chambers escalate clearly in footprint, vertical drama, props, and lighting from Room 1 -> Room 2 -> Boss Sanctum, culminating in a torch-flanked physical Exit Door.
3. **Living Pack Staging Before Combat:** Each chamber's pack escalates naturally (`4 -> 5 -> 6` creatures, culminating in the crowned Boss + retainers) idling, breathing, shifting weight, or napping (`Zzz` subtle ambient particle cue) directly on the real chamber floor. Hovering displays a crisp compact pack tooltip (total level, member list with levels, gold Boss crown, trait icons); clicking opens a clean 2-option contextual radial wheel (`Engage` / `Inspect Bestiary`).
4. **Seamless In-World Combat Bubble & Steady Isometric Framing:** Engaging transitions directly onto the **real chamber floor** with ZERO dark void-room cut. Soft translucent diamond tactical tiles + glowing azure/crimson placement cells project onto the real stone/grass floor while surrounding walls, roofs, flickering braziers, and horizon remain visible (gently dimmed to 50% neutral luminance over `500 ms`). The camera frames the **entire combat bubble, all placement tiles, and every fighter comfortably in view at once**, backed by crisp overhead HP bars, floating `!` ready markers, right-side vertical Initiative Timeline, compact top-right Resonance/Stasis tower badge, and bottom-right Ready + Orientation/Camera buttons.
5. **Compact Non-Blocking Victory Banner:** Defeating a room's pack opens a compact floating card over the live room showing turn count, elapsed duration, completed challenges, Resonance tier badge, XP + loot icons, and defeated pack list. Dismissing returns immediately to the exact live chamber floor so players can inspect drops, recover, see the physical gate swing open with lit threshold beckoning, and walk straight into the next chamber (or through the Boss Exit Door).

### A.4 Solvane Dungeon Gap Matrix (Verified Against Current Source)

| Dimension | Wakfu Bouftou (`1086` / `1459`, Verified) | Solvane Current Implementation (Verified Source) | Concrete Gap to Close in Wave 35 |
|---|---|---|---|
| **Room Floor Area** | `248 -> 254 -> 330` walkable tiles (`19x18` to `19x22`), chamfered organic outlines | Sunken Belfry: 3 fixed `9x9` (`81`-cell) squares (`assets/runtime/dungeon_belfry_meta.json`, `sim-core/src/world/combat/belfry.rs`); Silent Crypt: single reused `BoardId(3)` rotated (`sanctuary.rs`) | Expand Belfry & Crypt chambers to `13x13` (`~145` cells) -> `13x15` (`~170` cells) -> `15x17` (`~225` cells, +55% Boss Sanctum) with chamfered corners and built-in cover pillars |
| **Multi-Room Continuity** | Physical North exit gate (`IE type 51`) -> South landing (`dir=7` NW); unified architecture | `chambers.rs:133` hard-hides other rooms (`(v.flags & 3) == o.room`); 3 disconnected roots at `(-18,0,0)`, `(0,2,0)`, `(+18,4,0)` m; `rooms.rs:82-88` snaps hero + camera on sill step | Align all 3 chambers along one rising north-bound 3D spine joined by `4.5 m` lit arched corridors + animated physical gates; render neighboring room silhouettes through open/barred arches; walk continuously with zero snap |
| **Scenic Perimeter Shell** | `gfx` is `19.4x-21.6x` larger than `tplg`; `15-25` tiles of cliffs, eaves, grass, water, foreground trees surround every room | Bare `9x9` floating masonry box surrounded by empty dark fog; `scene.rs:230` hides everything when `!s.walking_tower()` | Wrap entire 3-chamber spine in one continuous `35 m` exterior cliff/sea/cloister horizon shell + foreground framing eaves/foliage so zero void edges ever appear |
| **Lighting & Atmosphere Progression** | `1459`: `10,750` warm golden-amber lit cells (`RGB 0.59-0.73, 0.42-0.51, 0.30-0.34`) + `159` flame/ember/dust emitters (`39 -> 40 -> 43` in Boss) | Identical 4-brazier corner layout across all 3 Belfry rooms (`dungeon_belfry_meta.json`), zero atmospheric escalation | Author distinct 3-stage lighting progression: Cool Dawn Nave (warm torch entry + blue sea mist) -> Amber Clockwork Gallery (rich brazier pools + swinging pendulum shadow) -> Golden-Ember Spire Crown (dramatic volumetric skylight + resonance ring glow) |
| **Overworld Entrance & Exit** | Iconic sculpted facade + banners + double doors + floating door tooltip (`Enter dungeon · Req Lv`); torch-flanked Boss Exit Door | Generic overworld trigger marker; chest/portal exit in Belfry room 2 | Build sculpted Sunken Belfry & Silent Crypt exterior landmark facades in Valdoria/Solmere with floating contextual tooltip + tower icon, plus grand torch-flanked Boss Exit Door |
| **Living Pack Staging** | Escalating `4 -> 5 -> 6` packs with crowned Boss idling/napping (`Zzz`) on real floor; compact hover tooltip + radial Engage/Inspect wheel | `chambers.rs:60-73` renders static/sine-swaying single-kind proxy meshes (`sin(t*1.9)`); no napping/idle variety, no pack hover card, no radial Engage/Inspect menu | Stage full multi-unit packs (`3 -> 4 -> 5` or `4 -> 5 -> 6`) with varied idle/nap/patrol loops, boss crown halo, crisp hover pack card, and 2-option radial wheel |
| **Resonance / Stasis Stele** | Interactive in-dungeon `STELE` (`bdata/151`) with tier dial, challenge effects, and loot unlocks | Difficulty `resonance_tier` (`0..=3`) only picked in exterior portal dialog (`descend(mob, tier)`) | Place physical interactive **Resonance Stele** in Entry Vestibule (with live glowing crystal tier rings, risk/reward preview, and top-right HUD tower badge) |
| **Victory Flow** | Compact floating Victory Banner over live room; dismiss returns directly to live floor | Full-overlay result modal + abrupt transition | Ship compact non-blocking Victory Banner over the live chamber; closing unlocks & animates the physical North Gate in real time |

---

## Part B: Wakfu Tactical Fight Camera Bytecode Analysis & Solvane Audit

### B.1 Wakfu Fight Camera Architecture (100% Bytecode-Verified)

Disassembly of `wakfu-client.jar` (`afc`, `afi`, `adZ`, `afm`, `afN`, `afO`, `afQ`, `afY`, `afq`, `afs`, `afv`, `aHC`, `dbO`, `dbQ`, `dbP`, `dgK`, `aJa`, `aIW`, `aVs`, `aVm`, `aVb`, `aUV`, `bwH`, `ZM`, `HideFightOccluders`, `AlphaMaskCommand`, `aJp`, `aJu`, `aJk`, `aJl`, `aJm`) yields the exact mechanics behind Wakfu's butter-smooth tactical camera:

#### 1. Projection, Resolution-Adaptive Scaling & Zoom Bounds (`afc`, `afi`, `adZ`, `afm`, `aIW`)
- **2:1 Isometric Geometry (`afc`):** `CELL_WIDTH = 86.0f`, `CELL_HEIGHT = 43.0f` (effective isometric pitch `arcsin(43/86) = 30.0 deg`), `ELEVATION_UNIT = 10.0f` screen px per altitude unit.
- **Resolution-Adaptive Scale (`afi.bC(viewportW, viewportH)`):**
  ```text
  resScale      = max(1.0, min(viewportW / 1024.0, viewportH / 768.0))
  effectiveZoom = resScale * zoomFactor
  ```
  On a 1920x1080 or 2560x1440 monitor, the camera automatically scales up proportionally with screen height so tactical cells remain crisp and consistently sized rather than shrinking into tiny specks.
- **Zoom Range & Wheel Increment (`adZ`, `afm`, `aHC`):**
  - Bounds: `minZoom = 1.0f`, `maxZoom = 2.2f`, default `1.2f`.
  - Scroll wheel (`aHC`) and `ZoomIn/OutCommand` step `desiredZoom` by `+-0.1f`.
  - **Save/Restore on Fight Lifecycle (`aIW.i` / `aIW.j`):** Entering combat saves exploration zoom (`aJa.civ().ep(cam.getZoomFactor())`), snaps target onto the fight setup (`cam.byp()`), and locks upper-floor altitude culling (`Zl.bF(true)` -> `Zm.Prepare` -> `Zm.Locked`). Exiting combat restores saved exploration zoom (`Zr.cy(aJa.civ().cix())`), returns target to local hero, and unlocks altitude culling (`Zl.bF(false)`).

#### 2. Smoother Curves & Dual Deadzone Profiles (`afN`, `afO`, `afQ`, `afY`, `afm.ck`)
- **Zoom Smoother (`afN`):** Quarter-sine ease-out over `~476 ms` (`speed = 2.1f`):
  ```text
  t = clamp(elapsed_ms * 2.1 / 1000.0, 0.0, 1.0)
  z = start + (target - start) * sin(t * PI / 2.0)   // snaps when |target - z| < 0.01
  ```
- **Position Smoother (`afO`):** Uses `afQ.SMOOTH_LINEAR` (`GY.a` continuous frame-rate-independent interpolation) controlled by two distinct follow profiles via user preference `bZq.lIr` (`FIXED_CAMERA_ACTIVATED_KEY`):
  - **Tight / Locked Follow (`crB = true`):** `speed = 10.0f` (`~100 ms` response), deadzone `afY(1, 1)` (`1 px`, virtually zero lag).
  - **Soft-Box Follow (`crB = false`):** `speed = 2.1f` (`~476 ms` glide), screen-space box deadzone `afY(100, 50)` divided by `zoomFactor` (prevents micro-jitter on tiny steps while following decisively once an actor moves outside the comfortable central window).

#### 3. Four-State Fight Camera FSM & Weighted Multi-Fighter Centroid (`dbO`, `dbQ`, `afq`, `afs`, `dgK`)
- **FSM States (`dbQ`):**
  1. `PLACEMENT (0)`: Entered on `dbO.a(bwC)` when combat starts; locks camera within fight-map screen AABB bounds (`afs`: exact union of walkable combat cell bounds + `40.0 px` screen padding) framing the entire starting battle footprint.
  2. `INTELLIGENT (1)`: Default active-combat mode; tracks a **live weighted multi-fighter centroid (`afq`)** rebuilt dynamically on round start (`aVs` -> `dbO.bho()`), turn start (`aVb` -> `dbO.bZ(fighter)`), and **immediately on every fighter move** (`aVm` -> `dbO.ca(mover)` -> `dbO.bZ(mover)`).
  3. `CENTER_ON_ACTIVE_CHARACTER (2)`: Optional single-actor lock toggled via hotkey/pref.
  4. `DRAGGING (3)`: Entered when the player manually pans the camera; **turn switches and enemy moves NEVER steal camera control from `DRAGGING`**. Displays a crisp HUD "Reset Camera" button (`dbZ.ffO()`); clicking Reset (or `ResetFightCameraCommand` -> `dgK.reset()`) glides back to `INTELLIGENT` and hides the cue.
- **Weighted Live Centroid Formula (`dbO.ffh()` + `afq`):**
  For every living fighter `f` (`!f.dqt()`) standing inside the fight map (`QN.aJ(x, y)`), letting `N` be the total living fighter count:
  ```text
  baseWeight(f) = 12   if f is Player / Ally
                = 10   if f is Monster (blb)
  weight(f)     = max(baseWeight(f), baseWeight(f) * N)   if f == activeOrMovingFighter (ovr)
                = baseWeight(f)                           otherwise
  targetWorld   = sum(weight(f) * liveActorWorldPos(f)) / sum(weight(f))
  ```
  **Why this feels so good:**
  - The active/moving fighter holds **~50% of total weight** (`w * N` against `~w * (N - 1)` for everyone else), while the remaining living fighters hold **~50%**.
  - Because `afq` reads each actor's **live interpolated world position every frame** with **zero dwell timer**, the camera starts gliding on the **very first frame** a unit moves, keeps both the active mover AND the living enemy cluster framed together, naturally ignores empty corners where dead units used to stand, and NEVER drifts off-board thanks to the padded `afs` fight-map AABB clamp!
- **Manual Mouse Pan (`aHC.f` + `dgK` + `afv`):**
  - Activates cleanly once pointer drag exceeds `dx^2 + dy^2 >= 200` (**`14.14 px` drag deadzone**, preventing accidental pans during tile clicks!).
  - Converts screen delta 1:1 into world pan scaled by `1 / zoomFactor`, clamped to `[-500, +500]` per drag gesture and clamped overall inside `afs` fight bounds.

#### 4. Smooth Occlusion Fade, Combat Bubble Dimming, Radial X-Ray & 3-Mode Tactical View
- **3-State Occluder Hiding (`HideFightOccluders` + `ZM`):**
  - State `0`: Opaque (`1.0` alpha, fast `50 ms` restore).
  - State `1`: Translucent darkened foreground (`0.4` alpha, premultiplied RGB darkened by `0.3 * alpha`, smooth **`1000 ms` fade**).
  - State `2`: Fully hidden (`0.0` alpha, smooth **`1000 ms` fade**).
  - **Surgical Selection Rule (`ZM`):** Only fades elements in camera-facing foreground (`x >= minX && y >= minY && altitude > minZ`): non-ground overhangs inside the fight (`altitude > maxZ && !isGround`) and walls/pillars/props outside the fight (`altitude > lowestFloorAtCell`), plus foreground interactive/animated props. Never creates jagged holes in the walkable floor.
  - Fighter-overlap transparency (`aIW.eo`): fades overlapping occluders smoothly to `0.3f` alpha.
- **500 ms Neutral Combat-Bubble Exterior Dimming (`bwH` extending `afZ`):**
  - Smoothly interpolates exterior world luminance over **`500 ms`** from `1.0` to `eGv.pfW` (`#7F7F7F7F` = **`0.50` neutral gray multiplier**). Border cells (`QN.O`) dim subtly (`[0.5, 0.5, 0.5] * 0.9` or `* 0.5`), while interior fight tiles stay at full `1.0` warmth and contrast.
- **Radial Silhouette X-Ray (`AlphaMaskCommand` + `alphaMaskFragment.glsl`):**
  - Computes a smooth circular screen-space alpha cutout centered on actors behind walls (`alpha *= clamp(2.0 * dot(v, v) - 1.0, 0.0, 1.0)`), keeping fighters readable even when occluder hiding is off.
- **3-Mode Tactical View (`aJp` + `aJu` + `bZq.lIA..lIE`):**
  - `DESACTIVATED`: Real room terrain + translucent diamond tactical tile overlay.
  - `SEMI`: Real terrain + crisp tactical cell outlines + high-contrast obstacle silhouettes + user-toggleable external cells (`lIC`) and parallax (`lIB`).
  - `FULL`: Clean elevation-shaded checkerboard (`tint = 0.3 * normalizedElevation`) with vertical side risers (`aJk`/`aJl`) and dotted height-step indicators (`aJm`).

### B.2 Line-by-Line Audit of Solvane's Current Fight Camera & Shaders

Inspecting Solvane's current Rust and GLSL source exposes **8 concrete root causes** explaining every player complaint:

| # | Concrete Flaw in Solvane | Exact Verified Location | Player-Visible Symptom | Wakfu Counterpart Fix |
|---|---|---|---|---|
| **1** | **Weak Gain Anchored to Static Empty Center** | `crates/client-web/src/camera/fight.rs:88-93` (`goal = center + focus * gain`, `gain = ((40 - target_distance)/30).clamp(0, 0.8)` = `0.333` at default `30 m`; `center = tile(6, 6)`) | Moving a unit 6 tiles shifts the camera only 2 tiles; in 9x9 Belfry rooms `tile(6,6)` is off-center; empty arena edges waste screen space while fighters crowd one corner | Live weighted centroid over **all living fighters** (`12/10`, active `max(w, w * N)` = ~50% pull), clamped to tight fight-bubble AABB |
| **2** | **Triple Lag Stack (Deadzone + Dwell + Double Smoothing)** | `crates/client-web/src/camera/fight.rs:76-82` (`DEAD_ZONE = 1.2 m`, `DWELL = 0.45 s`) + `fight.rs:135-139` (`step()` at `FOLLOW = 6.0` THEN calls `self.follow(self.target, dt)` at `1 - exp(-8*dt)`) | Camera completely ignores first `1.2 m` of movement, refuses to retarget for `450 ms` on same-actor steps, then doubly-filters the response (~0.8-1.1 s total lag) | Zero dwell timer on actor moves; single-stage critically damped spring (`omega = 10.0` tight / `4.5` soft) with screen-space deadzone scaled by zoom |
| **3** | **No Direct Mouse Pan in Combat** | `crates/client-web/src/input/pointer.rs:25` (`e.buttons() & 2 != 0 && battle.is_none()` disables right-drag in combat; no mouse pan handler anywhere; `camera.pan()` only wired via `discovery.rs:289` JS bridge) | Players trying to right-drag or middle-drag to inspect distant enemies get zero pan response; even programmatic pan auto-drains back after `HOLD = 3.0 s` (`fight.rs:103`) | Direct right-drag (and middle-drag/Shift-drag) pan with `14 px` drag deadzone (`dx^2 + dy^2 >= 196`), entering sticky `ManualDrag` state with visible HUD **Reset Camera** cue (never stolen by enemy turns) |
| **4** | **Fixed Distance Regardless of Viewport or Bubble Spread** | `crates/client-web/src/camera.rs` (`ARENA_DISTANCE = 30.0`, `FOV = 34 deg`, `ARENA_PITCH = 0.78 rad`) | Neither adapts to viewport aspect/DPI nor fits the actual combat bubble footprint cleanly; 2-unit skirmish feels tiny while spread-out Boss placement clips screen edges | Compute exact placement-bubble bounding sphere/box fit on combat enter (guarantees **100% of playable + placement cells fit inside safe HUD viewport margins**) + save/restore exploration zoom |
| **5** | **Input Lockout While Framing Settles** | `crates/client-web/src/input/pointer.rs:44` (`reframing()` blocks tile clicks during transitions) | Clicking a placement or move tile right as a turn changes feels dropped/unresponsive | Never block tile raycasts during normal turn-follow glides; only gate clicks during an active drag (`drag_dist_sq >= 196`) |
| **6** | **Harsh Binary `discard` Architecture Cutaway** | `crates/client-web/src/render3d/light.frag:497-505` (`if (u_fx_mode == 17 && ... (box > 6.4 || pos.y > arena.y + 2.25)) discard;`) | Slices jagged binary holes out of chamber walls/arches; lacks depth or polish | Smooth `1000 ms` occluder opacity fade (`0.4` alpha + `0.3x` dark tint, 3-state cycle `Opaque / Ghost / Hidden`) via interleaved gradient noise dither or alpha-blend pass + radial silhouette cutout around occluded fighters |
| **7** | **Instantaneous Cold-Blue Exterior Tint Pop** | `crates/client-web/src/render3d/light.frag:19-22` (`if (arena.w == 0. || insideBoard) return rgb; return rgb * vec3(.39, .49, .59);`) | Jarring 1-frame snap to cold blue-slate on fight start, clashing with warm torchlit stone chambers | Smooth `500 ms` interpolated neutral-warm dimming (`mix(vec3(1.0), vec3(0.50, 0.50, 0.52), u_fight_dim)`) preserving chamber torch warmth while making the active combat bubble pop |
| **8** | **Binary Terrain/Tactical Toggle Only** | `crates/client-web/src/world_state/tactics.rs` (only `Terrain` vs `Tactical`) | Players must choose between full visual detail (harder obstacle/grid reading) or stripped tactical board | Upgrade to 3-mode cycle (`Scenic`, `Semi-Tactical`, `Full-Tactical`) matching Wakfu's `aJu` enum: `Semi-Tactical` keeps real lit terrain/walls while drawing crisp cell outlines and high-contrast obstacle borders |

---

## Part C: Authoritative Solvane Wave 35 Redesign Blueprint

Wave 35 is cleanly partitioned into two parallel, interface-locked tracks (**Codex `gpt-6.3-astra`** and **Claude Opus 5.6**) connected by a single frozen schema contract (`dungeon_spine_meta.json` + `FrameUniforms` ABI + `CameraMode` / `OcclusionMode` state flags).

### Shared Cross-Worker Contract (Freeze Before Parallel Execution)

1. **Unified Dungeon Spine Metadata (`assets/runtime/dungeon_belfry_meta.json` & `dungeon_crypt_meta.json`):**
   - Single continuous world-space coordinate system for all 3 chambers (no `18 m` disconnected offsets; chambers share one continuous rising north-bound spine along `-Z`):
     - **Chamber 0 (Entry Nave / Vestibule):** `13 x 13` chamfered courtyard (`~145` walkable cells), floor `y = 0.0 m`, center `(0, 0, 0)`. Contains **Resonance Stele** socket at `(-4, +4)` and South Entry Archway at `(0, +6)`.
     - **Corridor 0->1:** `3 m` wide x `5 m` long arched stone gallery rising `0.0 m -> 1.0 m` (`z = -6.5 .. -11.5 m`) with **Physical Gate 0** (`Gate_Nave_North`) centered at `(0, 0.5, -7.2 m)` and warm flickering wall sconces visible from Chamber 0.
     - **Chamber 1 (Pendulum Gallery / Cloister):** `13 x 15` chamfered courtyard (`~170` walkable cells), floor `y = 1.0 m`, center `(0, 1.0, -19.0)`. Contains asymmetric cover pillars, central landmark hazard/prop, and North Archway.
     - **Corridor 1->2:** `3.5 m` wide x `5 m` long grand vaulted stair bridge rising `1.0 m -> 2.4 m` (`z = -26.5 .. -31.5 m`) with **Physical Gate 1** (`Gate_Gallery_North`) centered at `(0, 1.7, -27.2 m)`.
     - **Chamber 2 (Spire Crown / Warden's Vault - Boss Sanctum):** `15 x 17` chamfered grand sanctum (`~225` walkable cells, **+55% larger than Entry**), floor `y = 2.4 m`, raised north Boss Dais (`+0.6 m` stepped platform, `y = 3.0 m`), central `2x2` cover plinth + 4 resonant pillars, center `(0, 2.4, -40.0)`. Culminates in a **Torch-Flanked Physical Exit Door** (`Door_Sanctum_Exit`) at `(0, 3.0, -48.5 m)` + victory Relic Coffer alcove.
2. **Shader Uniform Extensions (`crates/client-web/src/render3d/webgpu/uniforms.rs` & WebGL2 `light.frag`):**
   - Pack three new normalized floats into existing spare `.w` lanes (zero struct-size bloat beyond 16-byte alignment, OR clean single 16-byte `combat_fx: [f32; 4]` lane bumping `FrameUniforms` from `464 B` to `480 B` with `const` size assertion updated in tandem):
     - `combat_fx.x`: `fight_dim` (`0.0..1.0`, `500 ms` eased ramp for neutral exterior dimming).
     - `combat_fx.y`: `occluder_alpha` (`1.0` Opaque -> `0.4` Ghost -> `0.0` Hidden, `1000 ms` eased fade / `50 ms` restore).
     - `combat_fx.z`: `tactical_mode` (`0.0` Scenic, `1.0` Semi-Tactical, `2.0` Full-Tactical).
     - `combat_fx.w`: `xray_radius` (`0.0` disabled, `1.15 m` screen-projected radial silhouette radius around active/occluded fighters).

---

### Track 1: Codex (`gpt-6.3-astra`) - 3D Dungeon Architecture, Blender/PBR Pipeline & WebGPU/WebGL2 Shaders

#### 1.1 Continuous Multi-Room 3D Dungeon Pack (Sunken Belfry + Silent Crypt)
- **Files Owned:** Blender generators under `tools/blender/` (belfry + crypt + overworld entrance facades), exported runtime `.glb` assets under `assets/runtime/`, `assets/runtime/dungeon_belfry_meta.json`, `assets/runtime/dungeon_crypt_meta.json`, `crates/client-web/src/render3d/scene/chambers.rs`, `crates/client-web/src/render3d/scene/draw.rs`.
- **Architectural Requirements:**
  1. **Sculpted Overworld Entrance Facades:** Add dedicated landmark entrance meshes anchored into Valdoria/Solmere terrain (`Entrance_SunkenBelfry`, `Entrance_SilentCrypt`): carved weathered stone archways, bronze/iron double doors, fluttering faction banners, dual flanking braziers, stepped flagstone threshold, and stone forecourt so the entrance reads unmistakably from 30 m away.
  2. **Unified Continuous 3-Chamber Spine + Exterior Scenic Shell:**
     - Replace the 3 isolated `9x9` boxes in Sunken Belfry AND build the bespoke 3-chamber Silent Crypt mesh pack (replacing the rotated `BoardId(3)` fallback).
     - Author a **continuous 35 m exterior scenic shell** wrapping the entire spine: coastal sea-cliffs, broken aqueduct arches, tiled stone eaves, creeping ivy/moss patches, distant horizon water/mist planes, and subtle **foreground depth-framing eaves/silhouettes** along the south rim (tagged `fx_mode = 17` occluder so they smoothly fade when blocking combat tiles).
     - **Never cull adjacent rooms to black void (`chambers.rs`):** Keep the unified shell + all 3 chambers + both connecting corridors rendered together (frustum-culled naturally by GPU/bounding sphere), so looking north through **Physical Gate 0** shows Chamber 1's flickering braziers, masonry arches, and silhouetted patrol pack!
  3. **Named Interactive Node Hierarchy (Required by Claude's Runtime Track):**
     - `Gate_Nave_North`, `Gate_Gallery_North` (dual-leaf hinged iron/timber gate pivots ready for `0 deg -> 98 deg` open swing or vertical portcullis raise).
     - `Stele_Resonance` (carved basalt obelisk in Chamber 0 with 4 emissive tier-ring nodes `Stele_Ring_1..4`).
     - `Door_Sanctum_Exit` (grand torch-flanked boss exit double door at North of Chamber 2).
     - `Resonant_Bell_0..3` (intact tactical pillars inside Chamber 2; never cut away by occluder fade).
  4. **Three-Stage Lighting & Material Progression:**
     - Chamber 0 (Entry): Cool sea-mist fill (`#6E8FA8`, luma `0.48`) + warm amber entry braziers (`#FF9B3D`), weathered moss-flecked limestone floor with dirt wear paths.
     - Chamber 1 (Mid Gallery): Richer amber/ochre torch bounce (`#FFB259`, luma `0.54`, matching `1459` Room 2's warm peak), oxidized bronze trim, cracked flagstones, water drainage channel.
     - Chamber 2 (Boss Sanctum): Dramatic high-contrast sanctuary (`#D98236` deep torchlight + golden zenith oculus shaft onto the raised `+0.6 m` Boss Dais, luma `0.46` perimeter / `0.78` focal dais, maximum particle/ember density).
  5. **Strict Asset & Performance Budgets:**
     - Sunken Belfry unified `.glb` <= `650 KB` compressed (Draco/quantized + shared tiled PBR atlas); Silent Crypt unified `.glb` <= `650 KB`.
     - Total dungeon draw calls <= `32` per frame (instanced torches/pillars/banners); maintain >= `60 FPS` at `1080p` on integrated WebGL2 and WebGPU.

#### 1.2 WebGPU & WebGL2 Smooth Occlusion, Combat-Bubble Dimming & Semi-Tactical Shaders
- **Files Owned:** `crates/client-web/src/render3d/light.frag`, `crates/client-web/src/render3d/visibility.glsl`, `crates/client-web/src/render3d/fx.frag`, `crates/client-web/src/render3d/webgpu/uniforms.rs`, `crates/client-web/src/render3d/webgpu/packet.rs`, and matching WGSL shader modules.
- **Exact Shader Specifications (100% WebGL2 + WebGPU Parity):**
  1. **Replace Harsh Binary `discard` Cutaway (`light.frag:497-505`):**
     - Identify foreground occluder geometry (`u_fx_mode == 17`, `pos.y > arena.y + 0.55`, camera-facing side of combat bubble or projecting over playable cell mask `inMask(projected, 0)`, excluding `Resonant_Bell_*` pillars `u_fx_mode == 18 || 19`).
     - Instead of binary `discard`, apply **Wakfu-grade darkened translucent fade** driven by `u_combat_fx.y` (`occluder_alpha` smoothly animated `1.0 -> 0.4` over `1000 ms` in Ghost mode, or `1.0 -> 0.0` in Hidden mode, and `-> 1.0` over `50 ms` on restore):
       - Tint darkened premultiplied RGB: `lit *= mix(0.30, 1.0, occluder_alpha);` (gives crisp readable dark-glass silhouettes matching `ZM`'s `0.3 * alpha` darkening without blinding white washout).
       - Apply screen-stable **Interleaved Gradient Noise (IGN) stochastic alpha dither** (or dedicated sorted alpha-blend pass on WebGPU/WebGL2) so shadows and depth-ordering stay glitch-free with zero z-fighting.
  2. **Radial Fighter Silhouette X-Ray (`alphaMask` Equivalent):**
     - Pass up to 4 foreground/active fighter screen-space centers (or project `u_focus.xyz` hero + active unit through `u_vp`).
     - For foreground geometry closer to the camera than the fighter (`frag_depth < fighter_depth - 0.02`), compute normalized radial offset `v = (frag_screen - fighter_screen) / xray_radius` and smoothly attenuate occluder opacity by `smoothstep(0.45, 1.0, dot(v, v))` so obscured fighters stay 100% readable even when Occluder Hide is set to `Opaque`.
  3. **500 ms Neutral Combat-Bubble Exterior Dimming (`light.frag:19-22`):**
     - Replace instant `vec3(0.39, 0.49, 0.59)` with smooth neutral-warm focus dimming driven by `u_combat_fx.x` (`fight_dim`, `500 ms` cubic ease):
       ```glsl
       vec3 exteriorTint(vec3 rgb, bool insideBoard) {
           if (u_combat_fx.x <= 0.001 || insideBoard) return rgb;
           vec3 dim = mix(vec3(1.0), vec3(0.50, 0.50, 0.52), u_combat_fx.x);
           return rgb * dim;
       }
       ```
     - Subtle combat border rim (`0.68` luminance transition on the 1-tile perimeter) so the real chamber floor transitions organically into the glowing combat bubble.
  4. **In-World Translucent Diamond Grid & 3-Mode Tactical Rendering (`fx.frag` + `light.frag`):**
     - **Scenic (`tactical_mode == 0`):** Soft translucent beveled diamond tile outlines (`alpha = 0.22`) projected onto real stone/grass normals + luminous azure (`#39B8FF`) and crimson (`#FF4A5A`) placement tiles with soft breathing edge glow.
     - **Semi-Tactical (`tactical_mode == 1`):** Keeps real lit chamber environment and exterior dimming, intensifies tactical diamond grid (`alpha = 0.58`), adds crisp `2 px` high-contrast perimeter strokes around walkable obstacles/pillars, and dims decorative floor clutter by 25%.
     - **Full-Tactical (`tactical_mode == 2`):** Replaces interior floor texture with clean elevation-shaded stone checkerboard (`luma = 0.42 + 0.28 * norm_elev`, alternating `+-0.05` checker contrast) + crisp vertical step risers (`0.65` contrast edge) for zero visual ambiguity on high-tier Resonance fights.

---

### Track 2: Claude Opus 5.6 - Wakfu-Grade Fight Camera, Continuous Dungeon Flow, Living Packs, Stele & Formal Verification

#### 2.1 Wakfu-Grade Fight Camera Controller (Rust)
- **Files Owned:** `crates/client-web/src/camera.rs`, `crates/client-web/src/camera/fight.rs`, `crates/client-web/src/camera/fight/tests.rs`, `crates/client-web/src/input.rs`, `crates/client-web/src/input/pointer.rs`, `crates/client-web/src/discovery.rs`, `crates/client-web/src/world_state/tactics/life.rs`.
- **Exact State Machine & Mathematical Specification:**
  1. **4-State Fight Camera FSM (`FightCameraMode`):**
     ```rust
     pub enum FightCameraMode {
         Placement,     // Fits entire combat bubble + all blue/red slots inside safe HUD margins
         Intelligent,   // Live weighted multi-fighter centroid (default active combat)
         CenterActive,  // Tight focus lock on active turn fighter (user toggle)
         ManualDrag,    // User panned manually; NEVER stolen by turns/enemy moves until Reset
     }
     ```
  2. **Weighted Living-Cluster Centroid (Zero Dwell, Live Actor Positions):**
     - Delete `DEAD_ZONE = 1.2` m, delete `DWELL = 0.45` s, and delete the double-smoothing `self.follow(self.target, dt)` call inside `fight.rs:139`!
     - Each frame in `Intelligent` mode, gather all living fighters (`u.hp > 0`) from live interpolated `tactics.visual[id].pos`:
       ```rust
       let n = living_count.max(1) as f32;
       for u in living_units {
           let base = if u.ally { 12.0 } else { 10.0 };
           let w = if Some(u.id) == focused_unit { base * n } else { base };
           sum_pos += live_pos(u.id) * w;
           sum_w += w;
       }
       let raw_target = sum_pos / sum_w;
       ```
     - Trigger `focused_unit` updates immediately on: (a) turn start, (b) any unit starting a walk path (`aVm` parity), (c) spell cast targeting midpoint (`0.6 * caster + 0.4 * target_cell` for `650 ms` impact beat, then returns to active unit).
     - Clamp `raw_target` smoothly inside the fight's walkable tile AABB padded by `1.25 m` (equivalent to Wakfu's `afs` `40 px` bound).
  3. **Single-Stage Critically Damped Spring + Dual Follow Profile:**
     - **Tight Follow (`follow_tight = true`, default in combat):** Critically damped spring on `target_pos` with `omega = 10.0 rad/s` (reaches 95% in `~0.28 s`, zero overshoot, immediate first-frame response!) and `0.05 m` screen-scaled epsilon.
     - **Soft-Box Follow (`follow_tight = false`, comfort toggle):** `omega = 4.5 rad/s` with screen-space deadzone box `(+/- 80 CSS px X, +/- 45 CSS px Y)` projected to world ground via inverse zoom.
     - **Zoom Smoother:** Quarter-sine ease-out (`475 ms`, `speed = 2.1`) or critically damped `omega = 8.5 rad/s` between `[MIN_FIGHT_DIST = 14.0 m, MAX_FIGHT_DIST = 36.0 m]`.
  4. **Resolution-Adaptive Bubble-Fit Framing (`Placement` & Fight Entry):**
     - On fight start, save current exploration `(distance, yaw, pitch)` into `saved_explore_lens`; restore smoothly on fight end!
     - Compute exact bounding corners of the combat bubble (all playable cells + placement slots) projected into camera space at steady isometric pitch `0.78 rad` (`~44.7 deg`, crisp readable diamond perspective) and `FOV = 34 deg`.
     - Solve exact fit distance with safe HUD margins (reserve `88 px` right for Initiative Timeline, `110 px` bottom for Action Bar, `56 px` top for Turn/Resonance header):
       ```rust
       let res_scale = (viewport_w / 1280.0).min(viewport_h / 720.0).clamp(0.85, 1.35);
       let fit_dist = compute_bubble_fit_distance(bubble_bounds, fov, aspect, hud_margins);
       let target_dist = (fit_dist / res_scale.sqrt()).clamp(18.0, 34.0);
       ```
     - Result: **Every single placement tile and fighter fits cleanly inside the live viewport on frame 1** with comfortable room walls/torches framing the edges, zero cramped clipping!
  5. **Direct Mouse Pan + Sticky Manual Override + HUD Reset Cue (`pointer.rs`):**
     - Enable **Right-Drag** (and **Middle-Drag**) to pan the combat camera across the arena plane in `pointer.rs` (remove the `battle.is_none()` blocker on right-drag; keep `Q`/`E` or `Alt+Drag` for orbit rotation).
     - Apply Wakfu's exact **`14 px` drag threshold** (`dx * dx + dy * dy >= 196`): clicks below `14 px` pass cleanly to tile/unit interaction; drags >= `14 px` transition `FightCameraMode::ManualDrag`, pan 1:1 in ground-plane space scaled by current camera distance, and clamp inside padded fight AABB.
     - Remove `HOLD = 3.0 s` auto-drain! While in `ManualDrag`, expose a reactive HUD pill **"Recenter Camera (Space / C)"** (matching Wakfu's `dbZ.ffO()`); clicking it or pressing `C` glides smoothly back to `Intelligent`.
     - Never block tile selection during smooth `Intelligent` glides (only suppress click-release if that pointer gesture crossed the `14 px` drag threshold).
  6. **3-State Occluder Toggle + 3-Mode Tactical View + Uniform Driver:**
     - Add hotkeys & compact bottom-right combat controls:
       - `T`: cycle Tactical View (`Scenic` -> `Semi-Tactical` -> `Full-Tactical`).
       - `O` (or Transparency icon): cycle Occluder Fade (`Ghost 0.4` [default in combat] -> `Hidden 0.0` -> `Opaque 1.0`).
       - `C` / Reset button: recenter fight camera.
       - Drive `fight_dim` (`500 ms` ramp in/out), `occluder_alpha` (`1000 ms` fade out / `50 ms` restore), `tactical_mode`, and `xray_radius` cleanly into `FrameUniforms` every frame (`reduced_motion` snaps instantaneously without strobe).

#### 2.2 Continuous Multi-Room Dungeon Flow, Living Packs, Stele & Compact Victory UX
- **Files Owned:** `crates/sim-core/src/world/combat/belfry.rs`, `crates/sim-core/src/world/combat/sanctuary.rs`, `crates/sim-core/src/world/combat/walking.rs`, `crates/client-web/src/world_state/rooms.rs`, `crates/client-web/src/world_state/animation.rs`, `crates/client-web/src/dungeon.rs`, and HUD components under `web/` / `crates/client-web/src/hud/`.
- **Exact Functional Requirements:**
  1. **Zero-Snap Continuous Multi-Room Walking (`walking.rs` & `rooms.rs`):**
     - Replace room-index teleport-on-sill (`rooms.rs:82-88`) with one unified walkable heightfield/cell graph covering `Chamber 0 + Corridor 0->1 + Chamber 1 + Corridor 1->2 + Chamber 2`.
     - Gate cells (`Gate_Nave_North`, `Gate_Gallery_North`) act as authoritative collision blockers while `room_cleared[i] == false`, and unlock automatically on victory, triggering a `1.1 s` physical gate swing animation + warm lantern flare + stone grind SFX cue.
     - Walking through an opened corridor smoothly updates `active_room` based on player `z` coordinate, blending ambient lighting/audio zones continuously with ZERO camera jump or black fade.
  2. **Iconic Overworld Entrance Tooltip & Tower Badge:**
     - Hovering or approaching the sculpted Sunken Belfry / Silent Crypt entrance facade renders a crisp floating world-anchored card with tower icon, dungeon name, recommended level, party readiness, and single-click `Enter Dungeon` action.
  3. **Living Pack Staging, Hover Card & Contextual Radial Wheel:**
     - Upgrade staged dungeon packs from single proxy idle loops to full multi-creature packs (`4 -> 5 -> 6` monsters across Chambers 0, 1, 2; Chamber 2 centers the crowned Boss flanked by retainers on/before the raised dais).
     - Give staged mobs per-unit seeded behavior cycles (calm idle breathing, slow head glance, occasional sit/nap state with gentle floating `Zzz` particle glyph until hero approaches within `4.5 m`).
     - Hovering any staged pack displays a compact floating **Pack Card** (Total Level, member list with individual levels, Gold Crown icon on Boss, elemental/archetype trait pips).
     - Clicking a staged pack opens a clean 2-button **Radial Wheel** right at cursor (`Engage` sword icon / `Inspect Bestiary` codex icon), with instant right-click or click-away dismiss.
  4. **In-Vestibule Resonance Stele (Stasis Equivalent):**
     - Place interactive `Stele_Resonance` in Chamber 0's entrance vestibule. Clicking opens a compact Resonance Dial (`Tier I Standard` through `Tier IV Mythic`, matching `bdata/151` tier/modifier/reward preview structure), visibly lighting `Stele_Ring_1..N` on the 3D obelisk and pinning a compact **Resonance Tower Badge** in the top-right combat HUD.
  5. **Compact Non-Blocking Victory Banner:**
     - On encounter victory, open a compact floating Victory Card centered gently over the live chamber (no opaque full-screen backdrop hiding the world!): turn count, elapsed time, challenge badges, Resonance multiplier badge, XP bar + item drops, and defeated pack list.
     - Clicking `Continue` (or pressing `Space`/`Esc`) dismisses the card immediately onto the exact live chamber floor where the player stands, triggering the North Gate unlock animation (or lighting the torch-flanked Boss Exit Door + Relic Coffer in Chamber 2).

#### 2.3 Formal Verification, Automated Tests & CI Acceptance Gates
- **Unit & Property Tests (`crates/client-web/src/camera/fight/tests.rs`):**
  - `weighted_centroid_active_holds_half_share`: verify active actor gets `max(w, w * N)` weight across `N = 1..12` mixed ally/enemy counts.
  - `manual_drag_sticky_across_turn_changes`: verify `FightCameraMode::ManualDrag` is NEVER overridden by `on_turn_start` or `on_unit_move`, and only clears on explicit `recenter()`.
  - `drag_threshold_14px_preserves_clicks`: verify `< 14 px` drags do not enter `ManualDrag`, while `>= 14 px` drags pan smoothly inside padded arena AABB.
  - `bubble_fit_contains_all_placement_tiles`: property test over `16:9`, `21:9`, `4:3`, and `1280x720..3840x2160` viewports verifying all projected combat cells fall inside HUD-safe NDC bounds.
  - `zoom_save_restore_roundtrip` and `finite_no_nan_under_dt_spikes` (`dt in 0.0..0.5`).
  - `continuous_spine_gate_walkability`: verify `sim-core` blocks corridor traversal while room pack is alive, opens immediately upon pack defeat, and never teleports coordinates across chamber transitions.
- **Formal Model & Kani Proof Additions:**
  - Extend Solvane's Stateright model (`crates/sim-core`) with `DungeonGateRoomFsm` invariant: *player can never enter Chamber `k+1` while Chamber `k` pack is undefeated; Boss Exit Door unlocks iff Chamber 2 Boss pack is defeated; Resonance tier locks once Chamber 0 combat begins*.
  - Add Kani harness proving `FightCamera::step` never produces `NaN`/`Inf`, strictly preserves `zoom in [MIN_FIGHT_DIST, MAX_FIGHT_DIST]`, and strictly bounds `target` within padded arena AABB for arbitrary finite inputs.
- **Browser Visual QA Gates (Playwright / Headless WebGL2 + WebGPU):**
  - Capture and inspect 6 mandatory proof frames: (1) Sculpted Overworld Entrance + floating door tooltip; (2) Chamber 0 continuous view showing Resonance Stele, staged napping pack, and Chamber 1 glowing through the North Gate; (3) Pack Hover Card + Radial Wheel; (4) In-world Placement phase showing entire combat bubble comfortably framed with translucent diamonds + glowing blue/red tiles + 50% neutral exterior dimming; (5) Mid-combat movement & occluder `0.4` Ghost fade + Semi-Tactical view; (6) Compact floating Victory Banner over live room + open gate walk-through into Boss Sanctum.

---

## Verification Receipt (Clean-Room REA & Binary Provenance)

All Wakfu inspections were performed strictly read-only on the locally installed macOS client (`/Users/s/Library/Application Support/Ankama/Games/wakfu`) with zero modifications to game files and zero asset extraction.

| Archive / Artifact (Read-Only) | Size (Bytes) | SHA-256 Prefix (16 hex) | Verified Contents / Findings |
|---|---:|---|---|
| `lib/wakfu-client.jar` | `33,647,016` | `999638da20415e94` | 19,454 classes; verified `dbO`, `dbQ`, `afq`, `afs`, `afm`, `afN`, `afO`, `afi`, `aHC`, `aIW`, `aJa`, `bwH`, `ZM`, `HideFightOccluders`, `aJp`, `aJu`, `VH..VV`, `abN`, `acn`, `apC/apJ/apL` |
| `contents/maps/tplg/1086.jar` | `13,891` | `25b38e702886b769` | 81 topology chunks (formats `0:11, 4:55, 5:15`); `1,088` walkable cells across 4 rooms (`248 / 254 / 256 / 330`) |
| `contents/maps/env/1086.jar` | `9,690` | `4d87ad1098b16ead` | 13 particle emitters, 7 IEs (`6x type 51` gates/doors + `1x type 39` boss stele/reward) |
| `contents/maps/light/1086.jar` | `15,709` | `66dff9dc0f3b3309` | `1,004` baked lit cells (flat neutral `RGB 0.50, 0.50, 0.50`) |
| `contents/maps/gfx/1086.jar` | `36,543` | `d15396c09f506d20` | 66 visual chunks (`285,614 B` uncompressed = `19.4x` `tplg`) |
| `contents/maps/tplg/1459.jar` | `17,280` | `c4241c3527e6ef35` | 98 topology chunks (formats `0:25, 4:50, 5:23`); identical `1,088` walkable cells across 4 rooms |
| `contents/maps/env/1459.jar` | `12,499` | `5aa28d8788d19dd8` | **159** particle emitters (`39 / 40 / 37 / 43` per room), 7 IEs (`6x type 51` + `1x type 39`) |
| `contents/maps/light/1459.jar` | `68,410` | `685c111fe427ff9e` | **10,750** warm golden-amber baked lit cells (`RGB 0.59-0.73, 0.42-0.51, 0.30-0.34`) |
| `contents/maps/gfx/1459.jar` | `68,472` | `d156e75737625eb2` | 78 visual chunks (`374,945 B` uncompressed = `21.6x` `tplg`) |
| `contents/maps/data.jar` | `626,886` | `9b1c734e8f363c2c` | Verified `poi/1086/map.poi` (`117 B`), `poi/1459/map.poi` (`73 B`), `worlds.lib`, `elements.lib` |
| `contents/bdata/72.jar` (`TELEPORTER`) | `158,121` | `ad9d4285a8fa78b9` | Verified exact Bouftou progression chain (3,394 groups; `TP 2267 -> 2269 -> 2273`, dual-routed `1086` / `1459` via `IsNeoServer()`, `dir=7` NW landings) |
| `contents/bdata/118.jar` (`DOOR_IE_PARAM`) | `283` | `8d0b691b1b365cdb` | Verified predicate/key door schema (`aLg`, 3 records) |
| `contents/bdata/119.jar` (`DUNGEON`) | `8,848` | `506331be5a999d24` | Verified Gobball/Bouftou dungeon records (153 rows; `id=90, 207`, `minLvl=12`, 3-room Stasis enabled) |
| `contents/bdata/151.jar` (`STELE`) | `15,100` | `baf6d09c0a5f03d2` | Verified Stasis/Challenge stele tier modifiers (`evD`) & tiered loot unlocks (`evE`, 40 rows) |
| `themes/theme_Ymoka_Nightflow/theme/colors/colors.xml` | `12,111` | `01738a21aeeff240` | Verified `fightExternalCellsLightModifier = #7F7F7F7F` (50% neutral exterior luminance) |
