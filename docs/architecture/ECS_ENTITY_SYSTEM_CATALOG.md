# Solvane ECS Architecture Catalog (Entities, Components, Systems & Event Bus)

> **Purpose:** Single architectural source of truth showing every **Entity Archetype**, **Component**, **Resource**, **Ordered `SystemSet`**, and **Event Bus Message** across `sim-core` (authoritative simulation), `server-zone` (network/DB adapter), and `client-web` (Bevy 0.20 WASM presentation).
> **Enforced by:** `ratchets.toml` + `tooling/xtask` (`ecs_schedule_and_bus_required = 1`, `max_ecs_struct_fields <= 14`, `zone_leak_matches_max = 0`, `max_rust_file_lines <= 500`).

---

## 1. Authoritative Simulation ECS (`crates/sim-core`)

### Entity Archetypes & Composable Components (`world/components.rs`, `world/bots.rs`, `lib.rs`)

| Entity Archetype | Attached Components | Excluded / Optional |
|---|---|---|
| **Human Hero** | `ActorIdentity`, `SpaceMembership`, `WorldTransform`, `Locomotion`, `HeroVisual`, `CombatLease` | `Without<BotBrain>` |
| **World Player Bot** | `ActorIdentity`, `SpaceMembership`, `WorldTransform`, `Locomotion`, `HeroVisual`, `CombatLease`, `BotBrain` | Driven by `plan_bots` in `SimSet::Ai` |
| **Tactical Combat Unit** | `CombatUnit` (HP, shield, AP, MP, LP, lock, dodge, team, cell, facing, statuses) | Lives inside `ActiveBattle` |
| **NPC Routine Actor** *(Stage 2)* | `ActorIdentity`, `SpaceMembership`, `WorldTransform`, `Locomotion`, `NpcRoutine` | `Without<CombatLease>`, `Without<BotBrain>` |

### Ordered Deterministic `Schedule` (`WorldTick` in `world/schedule.rs`)

| Order | `SimSet` | Systems | Reads / Writes | Emits on Bus |
|---:|---|---|---|---|
| 1 | `SimSet::Ingest` | `publish_commits`, `release_leases`, `ingest` | `FreeWorldClock`, `CombatRoom`, `Query<&mut Locomotion, Without<BotBrain>>` | `BattleStarted`, `BattleEnded` |
| 2 | `SimSet::Transport` | `transport` | `SkiffState`, `Query<(&mut WorldTransform, &mut Locomotion, &mut SpaceMembership)>` | `ZoneChanged` |
| 3 | `SimSet::Ai` | `plan_bots`, *(Stage 2: `step_npc_routines`)* | `Query<(&mut BotBrain, &mut Locomotion, &WorldTransform)>`, `EmoteLedger` | `EmoteTriggered` |
| 4 | `SimSet::Locomotion` | `locomotion` | `ZoneRegistry`, `Query<(&mut WorldTransform, &mut Locomotion, &mut SpaceMembership, &CombatLease)>` | `ZoneChanged` |
| 5 | `SimSet::Combat` | `combat` | `CombatRoom`, `FreeWorldClock` | `BattleStarted`, `BattleEnded` |
| 6 | `SimSet::Interest` | `interest` | `Peers`, `Query<(&ActorIdentity, &SpaceMembership, &WorldTransform, &HeroVisual, &Locomotion)>` | None (sorted by `CharId` for determinism) |
| 7 | `SimSet::BusFlush` | `release_leases`, `rotate` | `Messages<WorldEvent>`, `Query<&mut CombatLease>` | Rotates double-buffered `Messages<WorldEvent>` |

### Simulation Event Bus (`Messages<WorldEvent>` -> Consumed by `server-zone`)

| Event (`WorldEvent`) | Producer System | Consumer (`server-zone`) |
|---|---|---|
| `ZoneChanged { char_id, from, to }` | `transport`, `locomotion`, Dawn-Skiff travel | Updates spatial interest & records `dawnbreak_board_skiff` milestone in SQLite |
| `NodeHarvested { char_id, space, region, node_id }` | `harvest_node` | Dispatches async `DbReactor::record_harvest` (inventory + `harvest_total`) |
| `BattleStarted { battle_id, space }` | `CombatRoom` -> `publish_commits` | Locks party movement leases & switches viewers to battle snapshot |
| `BattleEnded { battle_id, space, victory }` | `CombatRoom` -> `publish_commits` | Releases leases & dispatches atomic `DbReactor::award_party` (XP, Sunmarks, loot) |
| `EmoteTriggered { char_id, emote }` | `plan_bots`, human emote intent | Replicates speech/emote bubble to nearby spatial peers |

---

## 2. Browser Client Presentation ECS (`crates/client-web`)

### Client Resources (Strict `<= 14` Fields Each in `world_state/resources.rs`)
- `LocalHeroState`: Local hero pose, satchel, progression, customization preview, studio state.
- `ActiveZoneState`: Current `SpaceId`, `RegionId`, attunement mask, skiff state, biome blend, harvest mask, nearest POI, ground surface.
- `NetworkSyncState`: Server tick, RTT, server tick us, total online, downlink bps, authoritative position.
- `PeerRenderStore`: Remote players, NPC guide poses, active emotes, co-op partner.
- `TacticalClientState`: Roaming patrol snapshots, tactical forecast & overlay state, active battle snapshot.
- `MovementState`: Smooth prediction correction, steer vector, click-walk waypoints, hover cell, run toggle.
- `HudState`: Locale, audio settings, toast, dirty flag, audio cues, FPS counter.
- `Camera`: Isometric yaw, pitch, zoom, follow target, combat auto-frame state.

### Client Living-World Entities *(ADR-0024 Stage 2 Pure ECS Expansion)*

Rather than coupling wildlife, NPCs, or foliage reactions to the local player's movement loop, every living thing in the active zone is a first-class client **Entity** composed from small reusable Components:

| Client Entity Archetype | Composable Components | Driven By System |
|---|---|---|
| **Autonomous Butterfly / Dragonfly** | `WorldPose`, `AmbientWander { anchor, radius, alt_range, speed }`, `WingFlap { hz, phase }`, `SpriteVisual` | `step_ambient_wildlife` (runs purely on `dt`, 100% independent of hero movement!) |
| **Circling Sky-Bird** | `WorldPose`, `OrbitFlight { center, radius, alt, angular_vel }`, `WingFlap`, `MeshVisual` | `step_ambient_wildlife` |
| **Translucent Brook Fish** | `WorldPose`, `SwimPath { brook_id, phase, depth }`, `TailSway`, `MeshVisual` | `step_ambient_wildlife` |
| **Living NPC (Elder, Miller, Smith, Innkeeper)** | `WorldPose`, `Breathing { hz, amp }`, `LookAtNearby { radius }`, `NpcWorkCycle { routine_id, phase }`, `GaitAnim`, `NatureBender { radius }` | `step_living_actors` + `step_gait_anim` |
| **Roaming Monster Patrol** | `WorldPose`, `Breathing`, `SpeciesGait { kind }`, `LookAtNearby`, `NatureBender` | `step_living_actors` + `step_gait_anim` |
| **Hero (Local or Peer)** | `WorldPose`, `Breathing`, `GaitAnim`, `NatureBender { radius: 1.4 }` | `predict_motion` + `step_gait_anim` + `step_nature_reactions` |

### Ordered Client `Schedule` (`world_state/schedule.rs`)

| Order | `ClientSet` | Systems | Emits / Consumes on `Messages<ClientEvent>` |
|---:|---|---|---|
| 1 | `ClientSet::Input` | `apply_input` | Queues local predicted intents & UI dismissals |
| 2 | `ClientSet::Network` | `reconcile_network` | Writes `AudioCue`, `HudDirty` |
| 3 | `ClientSet::Predict` | `predict_motion` | Advances local stride phase & emits foot-plant `AudioCue` / `VfxSpawn` |
| 4 | `ClientSet::ZoneTransition` | `zone_transition` | Writes `ZoneChanged { from, to }`, reloads `ZoneView` & resets zone wildlife entities |
| 5 | `ClientSet::Presentation` | `present_frame`, *(Stage 2: `step_ambient_wildlife`, `step_living_actors`, `step_nature_reactions`)* | Runs purely on world `dt` regardless of player input; writes `VfxSpawn`, `AudioCue` |
| 6 | `ClientSet::BusFlush` | `dispatch`, `rotate` | Bridges `ClientEvent`s cleanly to JS Event Bus (`audio/index.js`, `ui/atlas.js`, `ui/hud.js`) & rotates buffers |

---

## 3. Data-Driven Zone Isolation (`zone_registry.rs` + `zone_view.rs`)
- **Rule:** ZERO hardcoded `SpaceId::Dawnbreak` / `Exterior` / `ShrineInterior` conditionals outside `sim-core/src/zone_registry.rs` and `client-web/src/zone_view.rs` (`xtask` enforces `0` leaks!).
- Adding a new zone (Dawnbreak v2, Silent Crypt, Belfry Dungeon, or Act II regions) means registering **one `ZoneDescriptor`** (walk grid, spawn & yaw, local map, wildlife spawns, NPC routines, audio profile, cloud sea / lighting preset), and every ECS system reacts automatically via `ZoneChanged`!
