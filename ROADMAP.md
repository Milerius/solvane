# ROADMAP.md - Solvane Tactical MMORPG (Rust + Bevy 0.20 WASM + IT Hare Architecture)

> **Orchestrator:** Antigravity | **Coding, UI/UX, Formal Verification & 3D Asset Workers:** Codex (`gpt-6.3-astra`) + Claude Code (`Opus 5.6`, `prompting-claude-opus-5-6` skill, `pdd-kit`, `opengame-gui` MCP)
> **Tracking:** `ROADMAP.md` (milestones) | `docs/tracker/tasks.tsv` (tasks) | `docs/tracker/decision-log.tsv` (receipts) | `testing/formal-manifest.toml` (formal proofs, `303/303` synced) | `docs/adr/` (`ADR-0001`..`ADR-0038`)
> **Last Updated:** 2026-12-23
> **Open-Source Repo & CI:** `https://github.com/Milerius/solvane` (`<= 5m` Push/PR CI + `<= 30m` Nightly Formal CI)

---

## Live Architecture, Verification & Guardrail Snapshot (2026-12-23)

| Metric | Current Verified Value | Ceiling / Target |
|---|---:|---:|
| Raw WASM bundle (`dist/client_web_bg.wasm`) | `785,097 B` (`766.70 KiB`, `1,335 B` headroom, Waves 29 to 35 and 37 with both tracks and 31.5 unified) | `<= 768 KiB` (user-approved) |
| Workspace test suite (`cargo test --workspace`) | `1,029 passed, 0 failed, 2 ignored` including `14` xtask tests. Node JS passed `308`. | `0` failures |
| GitHub Actions CI (`Solvane CI` + `Nightly`) | Push/PR `4m20s` warm (`4/4` PASS); Nightly Stateright + Lean 4 + Kani + Mutants | `<= 5m` PR / `<= 30m` Nightly |
| Tier-3 Stateright Models (`just statechart-all`) | `458,213` unique states (`5` models, `0` violations) + `34/34` real-code replays | `0` violations |
| Kani Bounded Proofs (`just kani`) | `40/40` harnesses PASS (`cargo-kani 0.67.0`, `0` failures) | `100%` PASS |
| Lean 4 Machine-Checked Proofs (`just lean-check`) | `43` theorems (`0` `sorry`, `0` custom axioms). Anneal verified the selected `arena_row_mask` MIR unit on Linux. | `0` `sorry` |
| Mutation Testing (`cargo mutants -p sim-math`) | `452/452` viable caught (`100%`, `3` unviable, `0` timeouts) | `100%` non-equivalent |
| Architectural & ECS Guardrails (`just pr-ready`) | Rust `<= 500/500`, Frontend `<= 450/450`, ECS fields `<= 14/14`, `0` zone leaks, `0` forbidden dashes | Strict one-way ratchets |
| Server Hot-Path Benchmarks (Wave 28.5 release) | AOI 200p `856.72 us` (`2.17x` med), turn+AI `6.59 us` (`2.80x`), BFS `1.37 us` (`3.19x`), room p99 `93.91 us` (`1.65x`), DB read `30.24 us` (`1.27x`) | `<= 16 ms` tick |
| Client Shader & Frame Opts (Wave 28.5) | `0` GLSL `pow()`, `12 sin/frame`, uniforms `70,296->37,524`, culling `12.9->3.6 us`, idle DOM ops `0` | `>= 60 FPS` |
| Live World Telemetry (`http://127.0.0.1:4200/`) | `92 FPS` Native WebGPU (`1920x1080`) / `106 FPS` Daylight WebGL2, `1 ms` RTT, `0.0 ms` Srv tick, `5.44 KB/s` @ 200 QUIC | `<= 16 ms` tick |
| 3D Asset, Icon & Voice Libraries | `28` runtime GLBs (`0` overlaps, incl. 3 rideable mounts), `44/44` item icons, `22/22` monster portraits, `72/72` Cycles spell medallions, `57` Opus streams, `53` Kokoro-82M neural NPC voices (`6,898` visemes, `53` acting cues) | `0` overlaps |
| i18n Locales (`EN`, `FR`, `ES`, `PT`, `JA`) | `506` keys per locale (`16` deferred, `0` missing) | `0` missing keys |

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
- [x] **Wave 34 Grand Guild Hall** ([ADR-0036](docs/adr/ADR-0036-grand-guild-hall.md), [Cycles preview](assets/runtime/textures/guild_hall_preview.png)). Explore the hearth hall, map chamber, library and armory. Twin stairs lead to the Guildmaster's gallery 3.36 m above the nave. The local map, server and client share the 26 by 22 m floor plan.
- [x] **Wave 35 Track 1** ([ADR-0038](docs/adr/ADR-0038-continuous-multi-room-dungeons-and-occlusion-shaders.md), [Cycles preview](assets/runtime/textures/dungeon_belfry_spine_preview.png), [verification](docs/tracker/t038-verification.txt)). Sunken Belfry and Silent Crypt each have three courtyards, two reversible stairways, hinged gates and a physical exit. The server saves party crossings and restores existing runs. WebGL2 and WebGPU share fighter visibility, the 500 ms exterior fade and three tactical styles. Live browser QA stays with Antigravity.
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
- [x] **M3 Hardening (`testing/sim-vopr` & `just formal-sync`):** Refreshed `testing/formal-manifest.toml` (`160/160` files synced), built standalone deterministic `testing/sim-vopr` network fault-injection harness (`100` seeds, `4,455` ticks, drops/reordering/duplicates/malformed packets/reconnect leases + per-tick economic & combat invariants, `3/3` PASS in `1.19s`), and installed `githubnext/pdd-kit` (spec-first Verus / Lean 4 proofs)
- [ ] Provision `anneal-rustc-capture` toolchain to run live `just anneal` Receipt v3 verification alongside Lean 4 and Verus (`pdd-kit`)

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
- [x] **M5 Public-Alpha Security Audit:** [WAVE_285_PUBLIC_ALPHA_SECURITY_AUDIT.md](docs/security/WAVE_285_PUBLIC_ALPHA_SECURITY_AUDIT.md) (`118` verified citations across `63` files: `0` Critical, `0` High, `1` Medium Luau compile-vs-hook watchdog finding, `0` Low)
- [x] **IT Hare (`6it.dev`) Deep Pass (Claude Opus 5.6, MERGED):** [ITHARE_MMORPG_OPTIMIZATION_NETWORK_AND_FRAUD_AUDIT.md](docs/design/ITHARE_MMORPG_OPTIMIZATION_NETWORK_AND_FRAUD_AUDIT.md), closed `/health` bot-tuning leak, added slow-macro & HTTP crafting detection (`0/10,000` simulated human false positives), unified token buckets (`quota.rs`) & 10 HTTP handlers, cut 200-viewer AOI `-32%` (`982 -> 672 us`), anti-bot check `-44%` (`117 -> 66 ns`), and 512-hero gather `~290x` (`62,412 -> 214 ns`) (`655/655` tests, `24/24` replays, `10/10` break-the-fix defects caught)
- [x] **Wave 29.8 - Luau Gameplay Expansion & M1 Watchdog Fix (Claude Opus 5.6, MERGED, `0` WASM bytes):** Separated worker start (`2 s`), off-tick compile + exhaustive `10,788`-input validation (`500 ms` x 3), and live per-hook `5 ms` / instruction-count watchdog (`30/30` across 6 parallel runs, `12/12` saturated-host stress PASS, `0` spurious timeouts); shipped all 4 hot-reloadable modules (`data/scripts/{dawnbreak_ambient,belfry_boss_cues,act1_quests_and_npcs,flavor_and_challenges}.luau`, `68-85 us` median hook latency) with typed Rust `Proposal` decoders (`328/328` `server-zone` tests PASS)
- [ ] Cross-browser QA matrix (Chrome/Dia, Firefox, Safari) before Public Alpha

---

## Milestone M6: Living Immersion, Voiced Cinematics, Day/Night Weather, Next-Gen Graphics & Rideable Mounts / Dragons [WAVE 28 LIVE -> WAVE 29 NEXT]

- [x] [Solvane Master Lore Bible](docs/design/WORLD_LORE_AND_STORYLINE.md) (T-038). Six volumes connect the opening quests to the five acts of the Seven Tolls. Interactive Library shelves, new voyages and later encounters are proposed work.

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
- [x] **Wave 29.5 - Expressive Neural NPC Voices & Acting (LIVE on `:4200`):** Replaced robotic OS speech across all `53/53` NPC lines using free open-weight **Kokoro-82M v1.0** (`Apache-2.0` weights + `MIT` `kokoro-onnx`), custom character voice blends (weathered British baritone Elder Bellkeeper `Lewis 48% + George 32% + Santa 20%`, Bridge Keeper, Tide Cantor, Root Warden, etc.), `48 kHz 72 kbps` AAC-LC (`-16.0 LUFS`), pitch expressiveness `5.83 -> 10.67 semitones` (`+83%`), `6,898` waveform-correlated 30 Hz visemes (`min r = 0.987`), and `53` `acting_cues` ([EXPRESSIVE_NEURAL_VOICES_AND_NPC_ACTING.md](docs/design/EXPRESSIVE_NEURAL_VOICES_AND_NPC_ACTING.md))
- [ ] **Wave 29 - Rideable Mounts & Winged Sky-Drakes (Dragodinde / Muldo / Dragons):**
  - [x] **Wave 29-Art COMPLETE:** [mounts_pack.glb](assets/runtime/mounts_pack.glb) (`2.36 MiB`, `21,412` tris, `12` animations, `0` coplanar overlaps, `588/588` animation samples with `0` rider collisions, `4` dye zones each, [mounts_preview.png](assets/runtime/textures/mounts_preview.png)) for **SunStrider** (`+40%`), **ReefSkimmer** (`+45%`), and **SkyDrake** (`+55%`, `3.81 m` wingspan, solar breath emote)
  - [x] **Wave 29-Code COMPLETE ([ADR-0033](docs/adr/ADR-0033-rideable-mounts-and-server-authoritative-saddle.md), T-033, LIVE & VERIFIED):** Paperdoll slot 11, Mount Stables, `[H]` and HUD pill, server-owned saddle and speed (`1.40x` / `1.45x` / `1.55x`), automatic dismount, peer replication, and seated riders on WebGPU and WebGL2
- [x] **Wave 32 - Living Tactical Combat ([ADR-0034](docs/adr/ADR-0034-living-tactical-combat-hud-animation-camera-and-procedural-arenas.md), T-034, LIVE & VERIFIED):** Clickable turn order, 3D-projected nameplates with exact forecasts, fighter card in every phase, planted hero stances, breathing monsters, recoil and falls, critically damped 30 m fight camera with Follow Active, seeded fair arenas for open-world patrols with crash recovery, and 45 s shared turn clock (`33/33` Kani proofs, `camera.rs` clamp fix reclaiming `22.7 KiB` raw WASM)
- [x] **Wave 33 - Quest Audit, Crowd Bots & Living Ecology ([ADR-0035](docs/adr/ADR-0035-story-reach-crowd-playback-and-derived-ecology.md), T-035):** `12` quest bugs fixed including the unreachable Map Table (`1.77 m` vs `1.5 m` reach), all `23` story steps proved reachable, `E` / `F` story keys, per-peer crowd playback (`60` bots x `1,200` ticks, zero stuck/teleport), and six out-of-combat pack behaviours with `0` wire fields on both renderers ([report](docs/design/WAVE_33_QUEST_AUDIT_AND_LIVING_ECOLOGY.md))
- [x] **Wave 35 Track 2 - Fight Camera, Board Views & Dungeon Pack UX ([ADR-0037](docs/adr/ADR-0037-wakfu-fight-camera-and-dungeon-ux.md), T-037, browser review pending):** 4-state lens with exact opening fit, weighted living centre and sticky manual drag, `4` new Kani proofs (`38/38`), `T` / `O` / `V` / `C` controls, `480 B` frame uniform with the `combat_fx` lane, staged chamber packs with card and wheel, Resonance tower badge, and a compact result card over the live room. Track 1 geometry, gate animation and the stele socket remain open
- [x] **Wave 36 Track 2 - Tactical Hover Preview, Breadcrumbs & Combat Feedback ([ADR-0039](docs/adr/ADR-0039-tactical-hover-preview-breadcrumbs-and-combat-juice.md), T-039, LIVE & VERIFIED):** the hover runs the room's own spell resolver on a copy, so chips on every plate show exact damage, guard, heal, push, pull, collision, states and `KO!`. The tile or fighter that blocks the sight turns crimson, walks show numbered pips with their MP and tackle cost, and heavy blows get a `55 ms` hit-stop with a damped lift of at most `0.14 m`. Elemental popups on separate lines, an `850 ms` turn flash that ignores the pointer, `7` new Kani harnesses (`47/47`) and `784,633 B` raw WASM
- [x] **Wave 36 Track 1 - Signature 3D Elemental Spell VFX & Combat SFX ([ADR-0041](docs/adr/ADR-0041-signature-3d-elemental-spell-vfx-and-sfx.md), T-042):** Solar, Gale, Root and Tide have distinct 3D flights and impacts on WebGPU (Low & Cinema 4K) and WebGL2 (`spell_fx.wgsl`, `20/20` Naga PASS). Heavy blows, shields, healing, blink, area and status contacts share the combat clock with synthesized procedural WebAudio cues. Reduced motion keeps a fixed floor pulse. The [Dawn Metal sheet](assets/runtime/textures/wave36_vfx_preview.png) shows Low and Cinema 4K, and [t042-verification.txt](docs/tracker/t042-verification.txt) covers both resolutions at `785,173 B` raw WASM (`1,259 B` spare)
- [x] **Wave 37 - Success Chest, Nameplate Ornaments & Zero-Dead-End Encyclopedia ([ADR-0040](docs/adr/ADR-0040-success-chest-ornaments-and-zero-dead-end-encyclopedia.md), T-041, [verification](docs/tracker/t041-verification.txt)):** Docked Quick-Claim chest with Trivet under the lid in the equipped hat, quiet-beat toast and one-click Claim All, `90` Successes on a `13`-rung ladder (`27` live, `2,650` pts), wardrobe of `30` titles, `14` five-piece SVG ornaments and `5` hats, world and sheet nameplates that leave combat alone, Lore & Grimoire as Tab 5 with `42` pages at `16` reading sites, five on-demand locale packs, server-authored boss flags, and a link crawl over `212` served records without a dead end (`0` WASM bytes delta)
- [ ] **Wave 30 - Native WebGPU Backend (Thin `web-sys` + External WGSL + GPU Compute + Seamless WebGL2 Fallback, [ADR-0031](docs/adr/ADR-0031-native-webgpu-backend-wgsl-and-webgl2-fallback.md)):**
  - [x] **Foundation COMPLETE:** `ADR-0031` (`464 B` Group 0 UBO, Group 1 textures, Group 2 SoA SSBOs, Phase A/B/C budgets `740/760/765 KiB`), `7/7` Naga-validated external WGSL shaders (`assets/shaders_wgsl/*.wgsl`, `20` entry points, max gamma error `0.000447`), and `tools/wgsl/validate_wgsl.py` (`23` defects rejected)
  - [x] **Phase A + Wave 30-Parity COMPLETE (`785,760 B` raw WASM, `672 B` headroom, `0` `wgpu`/`naga` deps):** `RenderBackend` trait, `464 B` aligned `FrameUniforms`, SoA instance packing, thin JS WebGPU bridge compiling all `7/7` Naga-validated `.wgsl` shaders (`dist/assets/shaders_wgsl/`), `?renderer=webgpu|webgl2|auto` + live `[F3]` badge, automatic `device.lost` WebGL2 recovery, and full visual/gameplay parity (Dawnbreak & mainland NPC walk + jaw/nod speech animation in `hero.wgsl`, foliage wind sway, cloud sea + overhead tree-crown clearance, depth-occluded `13x13` tactical combat tiles/rings/spell VFX/butterflies/contact shadows, and clean top HUD spacing; verified live at **`1920x1080` @ `92 FPS`**, `0` console/HTTP errors)
  - [ ] Phase B-C: Full `GPURenderBundle` static world replay, SSBO 200-hero skinning, `@compute` frustum culling & particles, and cross-browser parity diff

---

## Milestone M7: Wave 31 - "Sun-Ink Cinema" 4K Realism Tier (`ADR-0032`) [DONE -> LIVE VERIFYING]

Elevate Solvane to an astonishing **4K painterly-real MMORPG** on top of Native WebGPU (with automatic graceful degradation on WebGL2) while enforcing strict real-time performance laws and keeping initial raw WASM **`<= 768 KiB`**.

- [x] **Wave 31 Foundation COMPLETE (`0` WASM bytes):** [ADR-0032](docs/adr/ADR-0032-sun-ink-cinema-4k-pbr-hdr-bloom-ssr-and-csm.md) + Blender 5.3.1 baker ([build_4k_pbr_materials.py](tools/blender/build_4k_pbr_materials.py)) + `35` byte-deterministic seamless PBR maps (`27.58 MiB`, `.ktx2` BC7/ASTC verified + `512`/`2K`/`4K` WebP + packed `ORMH` puddles, [manifest.json](assets/runtime/textures/pbr_4k/manifest.json), [pbr_4k_preview.png](assets/runtime/textures/pbr_4k_preview.png))
- [x] **Wave 31 Runtime Integration COMPLETE (`783,976 B` raw WASM, `-1,784 B` vs Wave 30, `13.63 ms` @ `2880x1620` Metal WebGPU):** Wired all 8 visual pillars on Native WebGPU (`12` Cinema WGSL modules, `19/19` Naga 30.0.2 PASS, off-thread streaming PBR Worker with BC7/ASTC + WebP fallback, HDR `rgba16float` + 5-level Dual Kawase Bloom, wetness-driven half-res SSR puddles, 2-3 Cascade CSM + PCSS, Hi-Z + GTAO + contact shadows, Steep POM, Rayleigh/Mie sky + volumetric cloud sea, SSS + `@compute` bendable grass & pollen, Blender AgX 33x33x33 LUT, dialogue DoF bokeh, dynamic resolution scaling, and `Low / Balanced / Cinema 4K` presets in `ESC` Settings & `[F3]`; `206/206` Node, `183/183` client Rust, `13/13` xtask, `4/4` HTTP cache tests PASS)

### Wave 31.5 full-world materials

- [x] [Eight new 2K materials](docs/adr/ADR-0034-sun-ink-world-materials.md) cover costume and saddle stitching, etched metal, masonry, plaster, roofing, bark and foliage. Buildings also use the existing cedar. Balanced and Cinema stream verified pairs after selection. WebGL2 can use the Fast 1K set.
- [x] [Compare Classic with Cinema](assets/runtime/textures/pbr_4k_world_preview.png) on the same poses in Dawn Metal. The twelve Classic controls match the pre-upgrade images byte for byte.
- [ ] Antigravity live GPU check for sustained frame rate and preset transitions.

### The 8 "Sun-Ink Cinema" 4K Visual Pillars

| Visual Pillar | Baseline (Wave 28.5) | Target 4K Realism Tier ("Sun-Ink Cinema") | Visual Impact |
|---|---|---|---|
| **1. PBR Materials & Streaming Textures** | Single shared terrain atlas (`~512 px` quadrants), vertex-tinted stone/grass | Progressive `4K` / `2K` Basis Universal (`.ktx2`) PBR tier (Albedo + Normal + Roughness/Metallic/AO + Height): crisp carved limestone flagstones, mossy crevices, damp grain, etched bronze runes, stitched leather & silk sheen on heroes (`Cinema 4K` toggle with instant `Fast 1K` fallback) | **Huge** |
| **2. True Puddle Wetness & Screen-Space Reflections (SSR)** | Procedural rain ripple rings drawn uniformly across dry stone and grass | Rain-accumulation wetness map (low stone pools darken & drop roughness to `0.06`), SSR / planar mirror puddles reflecting glowing lanterns, hero silhouette, and sky, plus wind-driven rain splash bursts only on exposed stone/canopy edges | **Huge** |
| **3. HDR Bloom, Volumetric God-Rays & Contact Shadows** | Single forward LDR pass + single shadow map, flat lantern halo | HDR `rgba16float` render target + multi-mip Kawase bloom (molten lanterns, runes, spell sparks glow organically), half-res volumetric sunbeams / fog shafts through tree canopies & cliffs, and SSAO / GTAO + screen-space contact shadows under boots, grass tufts, and stone curbs | **Massive** |
| **4. Cascaded Shadow Maps (CSM) + PCSS** | One tight moving directional shadow map | 2-3 Cascade CSM (`2048x2048` each on WebGPU) + Soft PCSS penumbra so shadows right around the hero & mounts are razor-crisp while distant cliffs & dragons cast smooth soft shadows across the whole island | **High** |
| **5. True Parallax Occlusion / Micro-Relief** | Flat normal-mapped flagstones and bark | Steep Parallax Occlusion Mapping (POM) on limestone cobbles, cliff strata, and tree bark (recessed 3D relief at close-up Skyrim dialogue angle and 4K zoom) | **High** |
| **6. Physically Based Sky & Volumetric Cloud Sea** | Procedural gradient + flat scrolling cloud mist layer | Rayleigh + Mie atmospheric scattering (golden-hour pink/amber horizon, crisp starfield + crescent moon at Lantern Night) + multi-layer raymarched cloud sea below Dawnbreak Isle catching sunlight from above and drifting around cliffs | **Huge** |
| **7. Real Hero & Botanical Depth** | `24`-bone characters + cutout foliage cards | Subsurface Scattering (SSS) on leaves/petals/ears/cloaks when backlit by sun or lanterns, anisotropic hair sheen, GPU-simulated grass blades (WebGPU `@compute`) bending under hero & mount footsteps + wind gusts, and procedural breath/dust/pollen micro-particles | **High** |
| **8. Resolution Scaling & Sharpness (`HiDPI / 4K`)** | Standard DPR scaling | Native 4K (`devicePixelRatio = 2`) with optional FXAA / lightweight TAA or FSR-1 spatial upscale + ACES AgX filmic grade, subtle depth-of-field bokeh during Skyrim NPC Dialogue and Arrival Flyover, and Quality Presets (`Low` / `Balanced` / `Cinema 4K`) | **High** |

### Mandatory 4K Performance & Best-Practice Engineering Laws
- **GPU-Compressed Streaming (`.ktx2` BC7 desktop / ASTC mobile) + Hardware Mipmaps + `8x-16x` Anisotropy:** Cuts 4K VRAM by `4x` vs uncompressed RGBA with zero main-thread decode stutter.
- **4-Channel `ORMH` Packing (`R=AO`, `G=Roughness`, `B=Metallic`, `A=Height/PuddleMask`) + 2-Channel XY Normals:** Cuts base material texture fetches from 6 down to 2 per fragment.
- **Reverse-Z Depth (`depth32float`) + Depth Pre-Pass:** Eliminates overdraw on heavy 4K PBR/POM pixels and prevents distant cliff/cloud z-fighting.
- **Half-Resolution Expensive Passes + Edge-Preserving Bilateral Upsample:** Kawase Bloom, GTAO, Volumetric Sun Shafts, and SSR puddles execute at `0.5x` resolution (`4x` fewer pixels) to hold `>= 60 FPS` at 4K.
- **Non-Blocking Worker Mip Streaming + Dynamic Resolution Scaling (`0.75x-1.0x`):** Instant sub-second boot on `512/1K` mips, silently promoting `2K/4K` top mips in the background with automatic resolution guard if frame time exceeds `16.6 ms`.
