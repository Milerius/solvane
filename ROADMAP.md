# ROADMAP.md - Solvane Tactical MMORPG (Rust + Bevy 0.20 WASM + IT Hare Architecture)

> **Orchestrator:** Antigravity | **Coding, UI/UX, Formal Verification & 3D Asset Worker:** Codex (`gpt-6.3-astra`, `xhigh` / `persistent` + `priority` fast mode)
> **Tracking:** `ROADMAP.md` (milestones) | `docs/tracker/tasks.tsv` (tasks) | `docs/tracker/decision-log.tsv` (receipts) | `testing/formal-manifest.toml` (formal proofs) | `docs/adr/` (`ADR-0001`..`ADR-0031`)
> **Last Updated:** 2026-12-21
> **Open-Source Repo & CI:** `https://github.com/Milerius/solvane` (`<= 5m` Push/PR CI + `<= 30m` Nightly Formal CI)

---

## Live Architecture, Verification & Guardrail Snapshot (2026-12-21)

| Metric | Current Verified Value | Ceiling / Target |
|---|---:|---:|
| Raw WASM bundle (`dist/client_web_bg.wasm`) | `774,518 B` (`756.37 KiB`, `11,914 B` headroom, Wave 28.5 `?v=32`) | `<= 768 KiB` (user-approved) |
| Workspace test suite (`cargo test --workspace`) | `834 passed, 0 failed` (`168/168` client Rust, `171/171` Node JS, `9/9` xtask) | `0` failures |
| GitHub Actions CI (`Solvane CI` + `Nightly`) | Push/PR `4m20s` warm (`4/4` PASS); Nightly Stateright + Lean 4 + Kani + Mutants | `<= 5m` PR / `<= 30m` Nightly |
| Tier-3 Stateright Models (`just statechart-all`) | `252,671` unique states (`5` models, `0` violations) + `24/24` real-code replays | `0` violations |
| Kani Bounded Proofs (`just kani`) | `24/24` harnesses PASS (`cargo-kani 0.67.0`, `0` failures) | `100%` PASS |
| Lean 4 Machine-Checked Proofs (`just lean-check`) | `36` theorems (`0` `sorry`, `0` custom axioms) + `just anneal` scaffold | `0` `sorry` |
| Mutation Testing (`cargo mutants -p sim-math`) | `322/331` viable caught (`97.28%` raw, `100%` non-equivalent, `0` timeouts) | `100%` non-equivalent |
| Architectural & ECS Guardrails (`just pr-ready`) | Rust `<= 496/500`, Frontend `<= 450/450`, ECS fields `<= 14/14`, `0` zone leaks, `0` forbidden dashes | Strict one-way ratchets |
| Server Hot-Path Benchmarks (Wave 28.5 release) | AOI 200p `856.72 us` (`2.17x` med), turn+AI `6.59 us` (`2.80x`), BFS `1.37 us` (`3.19x`), room p99 `93.91 us` (`1.65x`), DB read `30.24 us` (`1.27x`) | `<= 16 ms` tick |
| Client Shader & Frame Opts (Wave 28.5) | `0` GLSL `pow()`, `12 sin/frame`, uniforms `70,296->37,524`, culling `12.9->3.6 us`, idle DOM ops `0` | `>= 60 FPS` |
| Live World Telemetry (`http://127.0.0.1:4200/`) | `60-120 FPS` (`63 FPS` under Night+Rain), `2-5 ms` RTT, `0.1 ms` server tick, `5.27 KB/s` @ 200 QUIC | `<= 16 ms` tick |
| 3D Asset, Icon & Voice Libraries | `25` runtime GLBs (`0` overlaps), `44/44` item icons, `22/22` monster portraits, `72/72` Cycles spell medallions, `57` Opus streams, `53` NPC voices (`7,083` visemes) | `0` overlaps |
| i18n Locales (`EN`, `FR`, `ES`, `PT`, `JA`) | `420` keys x `5` locales (`2,100` translations in external `locales.tsv`, `0` missing) | `0` missing keys |

---

## Milestone M0: Foundation, Guardrails, Formal Proofs & Playable Hello-WASM [DONE]

- [x] Workspace layout (`kernel`, `sim-math`, `sim-core`, `proto`, `i18n`, `auth`, `server-db`, `server-zone`, `client-web`, `testing/protocol-models`, `testing/lean-spec`, `tooling/xtask`)
- [x] One-way `ratchets.toml` + `tooling/xtask` (`just pr-ready`, `bare_allow = 0`, `prod_unwrap = 0`, `unsafe_code = "forbid"`, `too_many_lines <= 85`, `forbidden_dashes_max = 0`)
- [x] Permanent local guardrail skill (`.agents/skills/solvane-formal-guardrails/SKILL.md`) & `AGENTS.md` operating law (`3,026 / 4,096 B`) enforcing formal proofs, fault-isolated browser loops, offline-dismissible modals, and HTTP-to-JS schema contracts
- [x] Pure deterministic `sim-math` + `sim-core` (isometric tactical grid, LoS, AP/MP/LP turn loop, golden replay)
- [x] Shared `postcard` wire protocol (`v13`, `world.v8`) and headless Bevy 0.20.1 ECS Room Actor (`p99 = 30.58 us`)

---

## Milestone M1: Identity, Realms, Character Carousel & 3D Creation Studio [DONE]

Players authenticate, select a realm, manage a multi-hero roster, and customize heroes on a live 3D studio dais.

- [x] Adopted Sun-Ink Couture 3D art direction with 6 playable Orders (`[0, 1, 2, 3, 4, 6]`: Aegiswarden, Riftweaver, Hearthdruid, Golemsmith, Briarhex, Galeblade) ([ADR-0003](docs/adr/ADR-0003-free-world-3d-poc.md), [ADR-0008](docs/adr/ADR-0008-sun-ink-couture-per-class-rigs.md))
- [x] Real-game Auth & 3-Realm Directory (`Orelia`, `Vespera`, `Kaelis`): PBKDF2-HMAC-SHA256 (`100,000` iterations), v2 `session_epoch` revocation across HTTP + `/ws/world`, `POST /api/auth/register`, `/login`, `/logout`, in-place Guest upgrade, live 3D Valdoria backdrop, and `ESC` System Menu ([ADR-0014](docs/adr/ADR-0014-real-game-auth-realms-and-frontend-cleanup.md))
- [x] Up to `5` characters per realm (`MAX_CHARACTERS_PER_REALM = 5`), Character Select Carousel, safe typed-name deletion, and full-screen 3D Creation Studio with rotating Studio Dais, silhouettes, poses, 224 dyes, and live Order spell previews ([ADR-0015](docs/adr/ADR-0015-character-select-carousel-and-3d-creation-studio.md))
- [x] Authored [ADR-0028: Idiomatic Bevy ECS Purity & Ankama-Launcher + Privy Social/Wallet Auth](docs/adr/ADR-0028-idiomatic-ecs-purity-and-privy-social-wallet-auth.md) (`Facebook/Google/Steam/Apple/Twitch/Discord` launcher strip + Privy `ES256` JWKS + embedded wallet drawer)
- [x] **Wave 27B (LIVE & VERIFIED):** Implemented `ADR-0028` Ankama-Launcher social auth + Privy `ES256` JWKS verification + SQLite `account_identities` + `Ed25519` production signing keys (zero dev-key fallback in prod)

---

## Milestone M2: Living Free World, Dawnbreak Isle v2, Midnight-Teal UI/UX & Bestiary [IN PROGRESS]

Players explore a continuous 3D world with real-game MMORPG UI/UX, living NPC/bot crowds, a 7-district sunlit starter island, and full Encyclopedia/Success discovery.

- [x] Continuous 3-region continent (`Valdoria`, `Solmere`, `Aethelwood`) connected by bridges, Waystone Arches, Suntide Skiff, and Guild Shrine interior ([ADR-0004](docs/adr/ADR-0004-continuous-continent-and-transport.md))
- [x] Wave 9 Living World: `0..=60` authoritative moving player bots, patrolling regional NPCs, `74` Blender 3D nature foliage instances, canopy/caustics shaders, butterflies, frustum culling, and live `#net-crowd` telemetry (`120 FPS`, `1 ms` RTT, `0.1 ms` server tick) ([ADR-0013](docs/adr/ADR-0013-living-crowd-bots-and-realistic-nature.md))
- [x] Clean-room REA benchmark suite & permanent local study skill (`ankama-cleanroom-study`):
  - [ANKAMA_UI_UX_BENCHMARK_STUDY.md](docs/design/ANKAMA_UI_UX_BENCHMARK_STUDY.md) · [ANKAMA_CONTENT_AND_ANIMATION_DEEP_DIVE.md](docs/design/ANKAMA_CONTENT_AND_ANIMATION_DEEP_DIVE.md)
  - [ANKAMA_CLASS_SPELLS_ARENAS_AND_GROUP_FIGHT_REA_AUDIT.md](docs/design/ANKAMA_CLASS_SPELLS_ARENAS_AND_GROUP_FIGHT_REA_AUDIT.md) · [ANKAMA_ITEMS_RARITIES_AND_PANOPLIES_REA_STUDY.md](docs/design/ANKAMA_ITEMS_RARITIES_AND_PANOPLIES_REA_STUDY.md) · [ANKAMA_DUNGEON_ROOM_WALKTHROUGH_REA_STUDY.md](docs/design/ANKAMA_DUNGEON_ROOM_WALKTHROUGH_REA_STUDY.md)
- [x] Phase 4.5 Midnight Teal & Gilded Ink UI/UX Rebuild ([ADR-0017](docs/adr/ADR-0017-midnight-teal-bottom-console-and-slotted-workspace.md)): Direction A Unified Bottom Console + Direction B 3-Column Paperdoll & Slotted Inventory + Octagonal Radar Minimap + Diamond World Atlas (`[M]`)
- [x] Modular Blender 5.3.1 Character & Animation Foundry ([solvane_rig_kit.py](tools/blender/solvane_rig_kit.py), `24` frozen bones, `6` sockets, `30` shared Actions, `8/8` hair-suppression masks, `6`-zone DyeMask, `0` coplanar overlaps)
- [x] Canonical Lore Suite (`docs/lore/`): [SOLVANE_LORE_BIBLE.md](docs/lore/SOLVANE_LORE_BIBLE.md), [ACT_1_STORYLINE_AND_QUESTS.md](docs/lore/ACT_1_STORYLINE_AND_QUESTS.md), [LORE_STYLE_AND_CANON_GLOSSARY.md](docs/lore/LORE_STYLE_AND_CANON_GLOSSARY.md), [SOLVANE_PROGRESSION_QUESTS_CINEMATICS_AND_ZONES.md](docs/design/SOLVANE_PROGRESSION_QUESTS_CINEMATICS_AND_ZONES.md)
- [x] **ADR-0022 Architecture & Guardrails Overhaul (LIVE & VERIFIED):** True Bevy 0.20.1 `Schedule` + `SystemSet`s + typed Event/Message Buses in BOTH `sim-core` and `client-web`; canonical `ZoneRegistry` (`0` zone leaks); modular ES JS/CSS (`<= 450` lines) & Rust (`<= 500` lines); dedicated Dawnbreak Local Map | World Atlas
- [x] **Dawnbreak Isle v2 Grand Sky Sanctuary & Realism Engine (LIVE & VERIFIED, [ADR-0023](docs/adr/ADR-0023-dawnbreak-v2-audio-vfx-and-nature-realism.md), [ADR-0024](docs/adr/ADR-0024-dawnbreak-v2-grand-island-and-realism-engine.md)):** `160 m x 134 m` 7-district sanctuary (`world_dawnbreak_v2.glb`, `27,880` RLE cells), alpha-cutout botanical foliage (`1,209` placements, `foliage_atlas.png`, `bark_atlas.png`), 9-tap soft PCF shadows, leg IK walk, `1.4 m` flora deflection, autonomous Bevy ECS wildlife, smooth multi-waypoint NPC patrols (`Fleet 20G`), Optical Water Overhaul (Beer-Lambert depth, Schlick Fresnel reflections, HDR sun glitter, wet shores, `Fleet 24R`), `57` original Opus music/ambience/monster SFX streams (`0` WASM bytes), `10` NPCs, `9` monster species, `32` harvest sites, `7` artisan workshops, `12` quests, and playable `3`-room **Silent Crypt**
- [x] **Wearable 3D Sets, 44/44 Cycles Item Icons & 22/22 Cycles Monster Portraits (`Fleets 23B, 26C, 26D`):** [equipment_sets_pack.glb](assets/runtime/equipment_sets_pack.glb) (`16` roots, `0` overlaps) + [item_icons_atlas.png](assets/runtime/textures/item_icons_atlas.png) + [item_icons_adr27_atlas.png](assets/runtime/textures/item_icons_adr27_atlas.png) (`44/44` gear IDs) + [monster_portraits_atlas.png](assets/runtime/textures/monster_portraits_atlas.png) (`22/22` Bestiary portraits + `5` gilded Archmonster frames)
- [x] **Wave 25 Discovery, `13x13` Arenas, 4-Player Group Fights, Reconnect & `[B]`/`[U]` (LIVE & VERIFIED `?v=27`):** `7` shaped `13x13` arenas, Blue/Red placement pads, alternating Initiative timeline, Monster Pack hover cards, live mid-fight reload reconnection, `[B]` Encyclopedia, `[U]` Successes (`23` achievements), `[M]` Atlas Lock Seals, Quest `Follow` / `Walk There` auto-nav, and Audio v2
- [x] **Wave 26A + 26B Capstone (`ADR-0026` Wave 3 + `ADR-0027` + Physical Walkable Dungeons, BUILT & GATE-VERIFIED):** `72` active spells across `3` Elemental Ways + `12` Passives + `10`-slot Spell Bar (`Digit1..Digit0`) & `[K]` Deck Builder; `12`-Slot Paperdoll + `7` Rarity Tiers + max-1 `Relic`/`Epic` + `2H` lock + `8` Panoplies (`44` gear items); and Physical Walkable Multi-Room Dungeons (`RoomView`, `EngagePack`, doorway seals, physical Boss Relic Chest -> `BossLoot`) (`477/477` Rust tests, `86/86` JS tests, `774,158 B` WASM)
- [x] **Fleet 26E + Live `1440x900` GPU Playtest (LIVE & VERIFIED `?v=29`):** Post-fight resilience (fault-isolated `requestAnimationFrame` loop, always-dismissible Victory modal via `Continue`/`Escape`/`Enter`, hidden `#interact` behind Victory, Guest & Registered WebSocket integration tests), permanent `undefined%` drop fix + `/api/encyclopedia` 22-monster schema contract test, and Dofus/Wakfu Master-Detail Bestiary wiring all 22 Cycles portraits, live rotating 3D monster previews, monster spells & effects, 1:1 drop icons, monster cries, and Locate on Map (`119 FPS`, `0` console/HTTP/WS errors at `1440x900`, `775,983 B` WASM)
- [x] **Wave 27B (LIVE & VERIFIED):** Pure Bevy 0.20 ECS entity promotion (`ADR-0028` client peers/NPCs & room battles as full Bevy Entities)
- [ ] Party invite URLs and personal Sanctuary interior
- [ ] **Act II / III Charted Island Expansions:** *Vaelen-Koi* (Lv 30-45), *Coralis Canopy* (Lv 45-65), *Rimehold* (Lv 65-110), *Chorus Rift* (Lv 110-200)

---

## Milestone M3: Tactical Combat UX, Fight Systems & Tier-3 Formal Verification [DONE -> MAINTAINED]

Deliver modern tactical combat combining Wakfu's live open-world battle bubble + facing/LP depth with Dofus 3 Unity's pre-visualization clarity, backed by exhaustive Tier-3 formal proofs.

- [x] Authoritative in-world tactical battles, monster turns, Lock/Dodge Tackle, AP/MP/LP, and battle resume ([ADR-0009](docs/adr/ADR-0009-in-world-tactical-combat-and-monsters.md), [ADR-0011](docs/adr/ADR-0011-combat-forecasts-and-event-playback.md), [ADR-0012](docs/adr/ADR-0012-deep-tactics-coop-altars-and-formal-proofs.md))
- [x] Offline REA Combat Mechanics Deep Dive ([ANKAMA_COMBAT_MECHANICS_DEEP_DIVE.md](docs/design/ANKAMA_COMBAT_MECHANICS_DEEP_DIVE.md)) & [ADR-0019: Combat UX, Tactical Mode, and Next-Gen Fight Systems](docs/adr/ADR-0019-combat-ux-tactical-mode-and-systems.md)
- [x] **ADR-0019 Phase A & B (LIVE & VERIFIED):** Bottom-vs-top auto-framing, `[T]` Tactical Mode, AZERTY `event.code` shortcuts, clean cancel, 3-layer Pre-Vis, composable `EffectOp` + `StateFlag` elemental combos, Wakfu 4-way Directional Facing (`100%/110%/125%` + `0 AP` Compass), 4-archetype Utility AI, and `6` In-Fight Bonus Challenges (`+25% XP & Sunmarks`)
- [x] **Belfry of the Bell-Archon 3-Chamber Boss Dungeon (`ADR-0025`):** 3-phase `Mob_BellArchon_Boss` (Chime Shield + Resonant Bell Pillars), Wakfu Resonance Tiers `0..3`, Dungeon Keys & Tonics, and walkable multi-room `EngagePack` / `OpenBossChest` flow
- [x] **Tier-3 Formal Verification Expansion (`Fleet 26F`):**
  - **Stateright (`157,234` unique states, `0` violations + `8` real-code replays):** `combat_turn` (`156`), `combat_lifecycle_v2` (`149,340`: placement revision races, reconnect leases, idempotent victory receipts, offline modal dismissal), `dungeon_walkable_rooms` (`220`), `paperdoll_craft_economy` (`7,518`)
  - **Kani 0.67.0 (`22/22` harnesses PASS):** facing multipliers, resist/mastery bounds, 12-slot rarity/Relic/2H invariants, 13x13 arena bitmask geometry, AP/MP/LP/cast-limit saturation
  - **Lean 4 (`36` theorems, `0` `sorry`, `0` axioms):** [PaperdollAndArenaMath.lean](testing/lean-spec/GamingProofs/PaperdollAndArenaMath.lean) + [MutationEquivalence.lean](testing/lean-spec/GamingProofs/MutationEquivalence.lean)
  - **Mutation Testing (`cargo mutants -p sim-math`):** `322/331` viable caught (**`100%` non-equivalent kill rate**) + `6/6` break-the-fix counterexamples proven loud + `just formal-sync` (`76` SHA-256 fingerprints in [formal-manifest.toml](testing/formal-manifest.toml))
- [ ] Provision `anneal-rustc-capture` toolchain to run live `just anneal` Receipt v3 verification alongside Lean 4, and add `testing/sim-vopr` seeded network fault injection

---

## Milestone M4: IT Hare DB Reactor, Authoritative Inventory, Economy & Zero-Dupe Proofs [IN PROGRESS]

Deliver an ultra-optimized single-writer game database and player economy proven against item duplication and currency leaks ([ADR-0018](docs/adr/ADR-0018-ithare-db-reactor-inventory-and-authoritative-stats.md)).

- [x] Single-writer SQLite WAL Group-Commit `DbReactor` (`46,066 writes/s`, `70-100 us` p50 reads, savepoint isolation, durable crafting/battle receipts)
- [x] Authoritative `12`-slot Equipment & `7`-Rarity / Relic-Epic Inventory (`ADR-0027`), `[C]` Characteristics `+1` allocator, `4` SQLite WAL Professions (`GET /api/professions`), `15` atomic savepoint workshop recipes (`POST /api/craft`), and `8` Panoplies with live set bonuses
- [x] `stateright` `paperdoll_craft_economy` (`7,518` states) + Lean 4 conservation proofs (`Fleet 26F`)
- [ ] P2P Trade escrow (`stateright` `trade_and_auction_escrow`), asynchronous Auction House, and deferred dual-currency settlement rail ([ADR-0020](docs/adr/ADR-0020-dual-currency-economy-and-settlement-rail.md))

---

## Milestone M5: Multi-Region IT Hare Scaling, WebTransport/QUIC, Anti-Bot & Hot-Reload Luau [DONE -> MAINTAINED]

Scale horizontally across `us-east`, `eu-west`, and `ap-northeast`, harden security against bots/spam, and unlock rapid server content iteration.

- [x] Authored [ADR-0029: Multi-Region IT Hare Architecture, WebTransport/QUIC, Spatial AOI & Anti-Bot Security](docs/adr/ADR-0029-ithare-multi-region-webtransport-aoi-and-anti-bot-security.md) (`44/44` server/auth files mapped, `24` verified citations)
- [x] Authored [ADR-0030: Hot-Reload Content Tables (`data/content/*.toml`) & Metered Sandboxed Server Luau Scripting](docs/adr/ADR-0030-hot-reload-content-tables-and-server-luau-scripting.md) (`0` WASM bytes, pinned active-battle rules, metered worker + watchdog)
- [x] **Wave 27B + 27B-UI (LIVE & VERIFIED `?v=30`):** Production `Ed25519` auth + Privy `ES256` JWKS + Ankama 6-provider social strip & wallet drawer (`ADR-0028`), live WS session revocation fences, hierarchical rate limits, bounded slow-client eviction, silent shadow-mute chat spam shield, durable battle recovery, graceful `SIGTERM` drain, **Proposal 1 ("Gilded Atelier")** simultaneous draggable composable UI (`[C]`/`[I]`/`[J]` + `Edit HUD Layout`), all `6` new Fleet 27-Art 3D wearables mounted live on all `6` rigs, Pure Bevy 0.20 ECS across server & client, and Hot-Reloadable `data/content/{spells,monsters,drops}.toml` (`0.4 us` p99)
- [x] **Wave 27C (LIVE & VERIFIED):** Regional partitioning (`us-east` / `eu-west` / `ap-northeast`), `12` field shards + isolated dungeon actors with atomic `ShardHandoffReceipt`s, `16 m` Spatial AOI Grid (`35 m`/`42 m` hysteresis, `48`-peer cap) + quantized `i16` delta snapshots (**`5.273 KB/s`** peak across `200` live QUIC clients at `10 Hz`), **WebTransport (HTTP/3 + QUIC) on `https://127.0.0.1:4433/wt/world` with `/ws/world` fallback**, calibrated IT Hare behavioral Anti-Bot (`0/500` false positives), and **Sandboxed Server-Only Luau (`mlua`)** (`4 MiB` cap, `5 ms` watchdog, `57.9 us` median hook latency, `0` WASM bytes)
- [ ] Cross-browser QA matrix (Chrome/Dia, Firefox, Safari) + full `security-audit` pass before Public Alpha

---

## Milestone M6: Living Immersion, Voiced Cinematics, Day/Night Weather, Next-Gen Graphics & Rideable Mounts / Dragons [WAVE 28 LIVE -> WAVE 29 NEXT]

Elevate Solvane into a living, breathing AAA tactical MMORPG from the very first second a player arrives.

- [x] **Wave 28A - Gilded Successes `[U]`, Cartographic Atlas `[M]`, Voiced Lip-Sync Dialogue & 72-Spell Spellbook `[K]` (LIVE & VERIFIED `?v=31`):**
  - [WAVE_28_SUCCESSES_ATLAS_AND_CINEMATIC_VOICED_DIALOGUE.md](docs/design/WAVE_28_SUCCESSES_ATLAS_AND_CINEMATIC_VOICED_DIALOGUE.md) & [ANKAMA_SPELLBOOK_ICONS_AND_CLASS_IDENTITY_STUDY.md](docs/design/ANKAMA_SPELLBOOK_ICONS_AND_CLASS_IDENTITY_STUDY.md)
  - **Gilded Successes `[U]`:** Trophy Score Medallion, Total Progress Ring, persisted Equipable Titles (`POST /api/character/title`), Category Tree, sculpted reward cards, and atomic sequential Claim All
  - **Cartographic Atlas `[M]` & Brass Compass Minimap:** Zoom/pan viewport, 6 toggleable filter layers, pulsing Quest Beacon, hoverable POI detail cards with 1-click Waystone Fast Travel, custom ground waypoint pins, and sculpted octagonal Compass Bezel Minimap (`N/E/S/W` + perimeter quest arrow)
  - **Skyrim/Oblivion Voiced NPC Dialogue:** Smooth `450 ms` eye-level 3/4 camera swoop, `53` NPC voice lines (`voices_meta.json`, `7,083` 30 Hz viseme frames), articulated `12°` 3D Jaw lip-sync on `NPC_ElderBellkeeper`, `NPC_BridgeKeeper`, `NPC_TideCantor`, `NPC_RootWarden`, and harmonic fallback
  - **Upgraded `[K]` Gilded Atelier Spellbook & 72 Cycles Spell Medallions:** `72/72` Blender 5.3.1 Cycles painted spell medallions (`spells_72_atlas.png`, `1.44 MiB`, `0` WASM bytes), 6 Order Mastery profiles with 5-axis Role Radar, interactive `7x7` Range/AoE Mini-Grid, Elemental Combo Matrix, and live Canvas VFX rehearsal
- [x] **Wave 28B - Opening Cinematics, Day/Night Cycle, Dynamic Weather & Graphics/Animation Polish (LIVE & VERIFIED `?v=31`):**
  - **Arrival Flyover Cinematic:** Skippable (`Space`/`Escape`) first-arrival flyover across Dawnbreak Isle into the Awakening Dais
  - **Authoritative Day/Night Cycle & Weather:** Server-synced 48-minute `Dawn -> Noon -> Sunset -> Twilight -> Lantern Night` cycle (`GET /api/environment` + `[F3]` dev controls), warm lantern glow & fireflies, and dynamic weather (`Sunlit Breeze`, `Petal Gusts`, `Alpine Rain` with rain streaks & puddle ripple rings, `Morning Mist`)
  - **Graphics & Walk vs. Run Locomotion:** Enhanced tighter hero shadows, `Shift`/HUD Walk-vs-Run toggle, and athletic stride locomotion (`63 FPS` under Night + Rain, `0` console/HTTP errors at `1440x900`)
- [x] **Wave 28.5 - Engine-Wide Optimization (Shaders, WebGL2 Cache, SoA, ECS, HTTP/SQLite Caching & DRY, `?v=32`):**
  - **Client ([VERIFICATION-28.5-CLIENT.md](crates/client-web/VERIFICATION-28.5-CLIENT.md)):** `0` GLSL `pow()` calls (was `18`), `12 sin/frame` lantern flicker (was `12 sin/fragment`), `GlStateCache` cutting uniform uploads `70,296 -> 37,524` (`-46.6%`) and state calls `97,920 -> 64,044` (`-34.6%`), cached frustum planes + SoA culling (`12.92 -> 3.60 us` per 1,209 placements, `64 B -> 12 B`/entry), botanical buffer uploads `-35.4%`, ECS presentation passes `3 -> 1`, idle HUD/combat DOM ops `0` (was `590`/`2,100`), raw WASM shrunk `781,263 B -> 774,518 B` (`-6,745 B`, `11,914 B` headroom)
  - **Server ([VERIFICATION-28.5-SERVER.md](crates/server-zone/VERIFICATION-28.5-SERVER.md)):** 6-column SoA Spatial AOI + `FxHasher` + sorted `Vec<CharId>` (`2.17x` median, `856.72 us` standalone @ 200 viewers), tactical BFS `3.19x` (`1,368 ns`), turn+AI+snap `2.80x` (`6.59 us`, `216,590 turns/s`), world pathing `1.80x`, room actor p99 `1.65x` (`93.91 us`), proto codec `1.40x`, `DbReactor` read `1.27x` (`30.24 us`), HTTP strong `ETag`/`304`/`Cache-Control` + pre-serialized `Arc<[u8]>` catalog APIs, and `71 -> 0` uncached runtime SQL sites (`cache 64 -> 160`)
- [ ] **Wave 29 - Rideable Mounts & Winged Sky-Drakes (Dragodinde / Muldo / Dragons):**
  - Activate the reserved `Mount` Paperdoll slot (`[H]` quick mount/dismount, server-authoritative speed validation & auto-dismount in combat/interiors, dyeable saddles/plumage, mount stat bonuses)
  - **3 Iconic Mount Families in Blender 5.3.1:** **Sun-Strider** (agile feathered land runner, `+40%` speed), **Reef-Skimmer** (bioluminescent aquatic glider with water-wake shimmer, `+45%` speed), and **Aurelian Sky-Drake** (rideable winged dragon with majestic wingbeats, hover-trot & solar breath emote, `+55%` speed!)
- [ ] **Wave 30 - Native WebGPU Backend (Thin `web-sys` + External WGSL + GPU Compute + Seamless WebGL2 Fallback, [ADR-0031](docs/adr/ADR-0031-native-webgpu-backend-wgsl-and-webgl2-fallback.md)):**
  - [x] **Foundation COMPLETE:** `ADR-0031` (`464 B` Group 0 UBO, Group 1 textures, Group 2 SoA SSBOs, Phase A/B/C budgets `740/760/765 KiB`), `7/7` Naga-validated external WGSL shaders (`assets/shaders_wgsl/*.wgsl`, `20` entry points, max gamma error `0.000447`), and `tools/wgsl/validate_wgsl.py` (`23` defects rejected)
  - [ ] Phase A-C runtime integration: `RenderBackend` trait, thin `web-sys` WebGPU pipelines + `GPURenderBundle`, `@compute` frustum culling/particles, async pipeline compilation, and `device.lost` WebGL2 fallback
