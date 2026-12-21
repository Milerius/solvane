# ADR-0022: True Bevy 0.20 ECS, Typed Event Bus, ZoneDescriptor Separation, and Architectural Ratchets

- **Status:** Accepted
- **Date:** 2026-12-19
- **Trigger:** Direct architecture audit revealed that while `bevy_ecs` is linked in `sim-core`, `server-zone`, and `client-web`, the codebase had `0` `Schedule`s, `0` `SystemSet`s, `0` typed Event/Message Buses, god-structs (`FreePlayer`, `WorldState`), scattered `SpaceId` conditionals (causing Valdoria's World Atlas to appear while on Dawnbreak Isle), and a `5,054`-line monolithic `crates/client-web/index.html`.

## 1. Architectural Decision

Before expanding Dawnbreak Isle v2, realistic nature/VFX, music/soundscape, and Act I Chapters 1-3, we refactor Solvane onto **idiomatic Bevy 0.20 ECS + EnTT-style typed Event/Message Bus + Data-Driven `ZoneDescriptor` separation**, and lock those patterns permanently into `ratchets.toml` and `tooling/xtask` so no future human or agent commit can regress into monoliths or bypass the ECS.

## 2. Core Design Pillars

### 2.1 Composable Components & Deterministic `Schedule` (`crates/sim-core`)
- Decompose `FreePlayer` into cohesive, cache-friendly Components:
  - `ActorIdentity` (`char_id`, `account_id`, `class_id`, `name`)
  - `SpaceMembership` (`SpaceId`, `RegionId`)
  - `WorldTransform` (`x_mm`, `z_mm`, `y_mm`, `facing_deg`)
  - `Locomotion` (`vel_x`, `vel_z`, `running`, `route: RoutePath`)
  - `HeroVisual` (`appearance`, `equipment`, `pose`, `emote`)
  - `CombatLease` (`Option<MatchId>`)
  - `BotBrain` (attached ONLY to bots, never polluting human player entities!)
- Run every simulation tick via a real deterministic **`bevy_ecs::Schedule`** with explicit ordered `SystemSet`s:
  1. `SimSet::Ingest` (consume queued player/network commands)
  2. `SimSet::Transport` (skiffs, waystones, Dawn-Skiff transitions)
  3. `SimSet::Ai` (bots, patrols, NPC schedules)
  4. `SimSet::Locomotion` (movement, collision sliding, terrain elevation via `ZoneRegistry`)
  5. `SimSet::Combat` (tactical turns, statuses, triggers)
  6. `SimSet::Interest` (spatial bucket updates & snapshot prep)
  7. `SimSet::BusFlush` (swap/drain typed bus messages for external consumers)

### 2.2 Typed Event / Message Bus (EnTT `dispatcher` Equivalent)
- Register explicit typed Bevy 0.20 message channels (`Messages<T>` / `MessageWriter<T>` / `MessageReader<T>`) for decoupled cross-system communication:
  - **Simulation Bus (`sim-core`):** `ZoneChangedEvent`, `NodeHarvestedEvent`, `BattleStartedEvent`, `BattleEndedEvent`, `EmoteTriggeredEvent`, `InteractionTriggeredEvent`.
  - **Client Bus (`client-web`):** `RenderSyncEvent`, `CameraCommandEvent`, `AudioCueEvent`, `VfxSpawnEvent`, `HudStateEvent`.
- Systems communicate through the bus rather than directly mutating sibling subsystem structs. `server-zone` reads `sim-core` bus events to dispatch durable `DbReactor` commands cleanly (harvests, combat rewards, milestones).

### 2.3 Data-Driven `ZoneDescriptor` & `ZoneRegistry` (Zero Zone Leakage)
- Every world space (`SpaceId::Dawnbreak`, `SpaceId::Exterior`, `SpaceId::ShrineInterior`, and future dungeons) is registered once in a canonical **`ZoneRegistry`** via a declarative **`ZoneDescriptor`**:
  - Analytical walk & elevation sampler
  - Spawn coordinate & default camera yaw (cleanly framing Dawnbreak's Elder Bellkeeper & vista arch with zero foreground tree clipping)
  - Visual preset (GLB asset keys, sky/horizon palette, water/fog parameters)
  - Audio preset (exploration music stem, combat music stem, spatial ambience emitters)
  - Map & Atlas metadata (local zone radar + local zone full-map view + whether World Atlas toggle is shown)
- On `ZoneChangedEvent { from, to }`, **Renderer**, **Camera**, **Audio**, and **Map/Atlas UI** react exclusively from the active `ZoneDescriptor`. Standing on Dawnbreak Isle always opens Dawnbreak's detailed local map first, with an explicit tab/button to inspect the wider World Atlas!

### 2.4 Modular Frontend (`crates/client-web/`)
- Replace the monolithic `WorldState` god-Resource with a clean Bevy 0.20 client `World` + `Schedule` + typed Client Bus (with user-approved `<= 768 KiB` raw WASM ceiling, currently optimized at `369,833 B`!).
- Split `crates/client-web/index.html` (`5,054` lines) into clean, zero-WASM-cost ES modules and stylesheets served from `dist/`:
  - `index.html` (thin semantic shell + bootstrapper)
  - `css/theme.css`, `css/hud.css`, `css/modals.css`
  - `js/state.js` (reactive frontend store + client event bus)
  - `js/api.js` (HTTP & WebSocket transport)
  - `js/ui/auth.js` (Title, Realms, Character Carousel, 3D Studio)
  - `js/ui/hud.js` (Bottom Console, Chronicles, Radar, Chat)
  - `js/ui/inventory.js` (Paperdoll, Owned Gear Grid, Characteristics, Charms)
  - `js/ui/combat.js` (Pre-Vis pills, Target Inspector, Victory Card, Level-Up Toast)
  - `js/ui/dialogue.js` (Act I NPC Story Modal & Quest Tracker)
  - `js/ui/atlas.js` (Zone-aware Local Map + World Atlas)

## 3. Permanent `tooling/xtask` + `ratchets.toml` Guardrails

Add mechanical, one-way enforcement directly inside `ratchets.toml` and `tooling/xtask/src/main.rs` (checked on EVERY `just pr-ready`):

| Ratchet / Law | Target Ceiling | What It Prevents Forever |
|---|---:|---|
| `max_rust_file_lines` | `500` (ratcheted down from current) | God-files like 949-line `world_state.rs` or 916-line `lib.rs` |
| `max_frontend_file_lines` | `450` (ratcheted down after split) | 5,054-line monolithic `index.html` |
| `max_ecs_struct_fields` | `14` on `#[derive(Component)]` / `#[derive(Resource)]` | OOP god-objects disguised as ECS components/resources |
| `ecs_schedule_and_bus_law` | Required in `sim-core` & `client-web` | Imperative bypasses of Bevy `Schedule`, `SystemSet`, and typed `Messages<T>` bus |
| `zone_leak_matches_max` | `0` outside `zone_registry` modules | Hardcoded `SpaceId::Dawnbreak` / `Exterior` hacks leaking across UI/render/camera |
| `forbidden_dashes_max` | `0` across `crates/`, `docs/`, `tools/` | Prose & comment hygiene regressions |
| `wasm_raw_bytes_max` | `786,432 B` (`768 KiB`, user-approved; current baseline `369,833 B`) | Browser bundle bloat while giving real headroom for client Bevy ECS, Event Bus, shaders, and VFX |

## 4. Rollout Sequence
1. **Fleet 18A (`sim-core` + `server-zone` + `tooling/xtask`):** Implement fine-grained Components, deterministic `Schedule` + `SystemSet`s, typed `Messages<T>` Simulation Bus, `ZoneRegistry` / `ZoneDescriptor`, and wire the new `xtask` guardrails + `ratchets.toml` ceilings.
2. **Fleet 18B (`client-web` Rust ECS + Modular Frontend Split):** Migrate `client-web` onto Bevy client `Schedule` + typed Client Bus + `ZoneDescriptor`, split `index.html` into clean ES modules + CSS files, fix Dawnbreak Local Map vs. World Atlas separation, and tighten `ratchets.toml` to final strict ceilings!
3. **Fleet 19 (Dawnbreak Isle v2 - Grand Sky Sanctuary, Realistic Nature, VFX & Music/Soundscape):** Build cleanly on top of this rock-solid ECS + Event Bus + `ZoneDescriptor` architecture!
