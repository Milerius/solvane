<div align="center">

# Solvane

**An open-source, browser-first 3D tactical MMORPG built in Rust, Bevy 0.20 ECS, Native WebGPU ("Sun-Ink Cinema" 4K) + WebGL2/WASM & IT Hare server architecture.**

[![Solvane CI](https://github.com/Milerius/solvane/actions/workflows/ci.yml/badge.svg)](https://github.com/Milerius/solvane/actions/workflows/ci.yml)
[![License: MIT OR Apache-2.0](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-d4af37.svg)](LICENSE-MIT)
[![Raw WASM <= 768 KiB](https://img.shields.io/badge/raw%20WASM-729%20KiB%20%2F%20768%20KiB-2aa198.svg)](ratchets.toml)
[![Formal Verification](https://img.shields.io/badge/verified-Stateright%20458k%20%7C%20Kani%2051%2F51%20%7C%20Lean%204%20(45)-8b5cf6.svg)](testing/formal-manifest.toml)

*Sun-drenched 4K sky sanctuaries, living 13x13 procedural tactical combat, rideable mounts & Sky-Drakes, neural-voiced NPCs, composable Gilded Atelier windows, 4-player co-op dungeons, WebTransport/QUIC networking, and machine-checked Rust invariants.*

<br />

<img src="docs/media/wave39b_dawnbreak_live.png" alt="Solvane Wave 39B Live in Browser: Dead-Flat Terraced Stone Plazas, Bevelled Stairs, Fractured Limestone Boulders, Ashlar Lamp Plinths and Sculpted Painterly Foliage" width="960" />

</div>

---

## Live Visual Showcase: Sun-Ink Cinema 4K, Tactical Combat & Mounts

Solvane runs natively in the browser at **60-120 FPS** from a **`746,616 B` (`729.1 KiB`) raw Rust/Bevy WASM binary** (`38.9 KiB` free headroom under `768 KiB`, `0` engine JS bloat, `0` `wgpu`/`naga` WASM overhead, `0` embedded map bytes), streaming checksummed terrain binaries (`480 x 420` Grand Mainland in `67.6 KiB`), custom Blender 5.3.1 3D worlds, **Native WebGPU "Sun-Ink Cinema" 4K** HDR rendering (with automatic WebGL2 fallback), BC7/ASTC + WebP Full-World 4K PBR materials (terrain, characters, buildings & trees), Beer-Lambert optical water, Kokoro-82M neural NPC voices, Cycles-rendered equipment/spell/monster atlases, and original Opus spatial audio.

### 59x Larger Grand Mainland (Wave 38) & Terraced Landscape Realism (Wave 39B)
<p align="center">
  <img src="docs/media/wave38_grand_mainland_live.png" alt="Wave 38 Live 1080p Valdoria Sun Court Plaza, Grand Guild Hall, Waystone Ring and Towering Dawn Oak on the 59x Larger Grand Mainland" width="49%" />
  <img src="docs/media/wave38_mainland_cycles_preview.png" alt="Wave 38 59x Larger 240x210 m Three-Province Grand Mainland: Valdoria Cascades, Solmere Bell-Abbey & Quay, Aethelwood Canopy" width="49%" />
</p>
<p align="center">
  <img src="docs/media/wave39b_realism_before_after.png" alt="Wave 39B Native 4K Dawn Metal Before and After: Terraced Flagstones, Triplanar Limestone Cliffs, Fractured Moss Boulders, Carved Ashlar Lamp Plinths and Painterly Multi-Tier Tree Crowns" width="98%" />
</p>

### Signature 3D Elemental Spell VFX & Procedural Combat SFX (Wave 36 Track 1)
<p align="center">
  <img src="docs/media/wave36_elemental_vfx_showcase.png" alt="Wave 36 Signature 3D Elemental Spell VFX in WebGPU Cinema 4K and Low: Solar Sun Pillar, Gale Wind Crescent, Root Bramble Crown, Tide Wave Crest, Shield Chime Barrier, Heal Rising Wisps, Heavy Backstab Impact Flare and Blink Departure Echo" width="98%" />
</p>

### Sun-Ink Cinema 4K & Full-World PBR (Wave 31.5)
<p align="center">
  <img src="docs/media/cinema_4k_sunset.png" alt="Rayleigh and Mie Golden-Hour Sunset and Volumetric Sunbeams through the Sun-Bell Arch" width="49%" />
  <img src="docs/media/cinema_4k_puddles.png" alt="4K Carved Limestone Flagstones with Steep POM Relief and Wet SSR Sky/Lantern Puddles" width="49%" />
</p>
<p align="center">
  <img src="docs/media/pbr_4k_dawnbreak_live.png" alt="Wave 31.5 Full-World 4K PBR Live on Dawnbreak Isle: Furrowed Bark, Stitched Hero Armor and Carved Limestone" width="49%" />
  <img src="docs/media/silent_crypt_gate_live.png" alt="Wave 35 Sculpted 3D Silent Crypt Entrance Gate on Dawnbreak Isle" width="49%" />
</p>

### Live Tactical Hover Preview, MP Breadcrumbs & 3-Mode Tactical View (Wave 35 & 36)
<p align="center">
  <img src="docs/media/combat_hover_preview_live.png" alt="Wave 36 Live Tactical Hover Preview showing Exact Damage, Burned Status, Resistances and Hatched HP Drain" width="49%" />
  <img src="docs/media/combat_tactical_breadcrumbs_live.png" alt="Wave 35 Plain Tactical Board with See-Through Occluder Fade and Wave 36 Numbered MP Path Breadcrumbs" width="49%" />
</p>

### Continuous 3-Chamber Dungeons (Wave 35) & 26x22 m Grand Guild Hall (Wave 34)
<p align="center">
  <img src="docs/media/dungeon_belfry_spine_preview.png" alt="Wave 35 Continuous 3-Chamber 3D Sunken Belfry Dungeon with Walkable Stairs and Animated Wrought-Iron Gates" width="49%" />
  <img src="docs/media/guild_hall_grand_preview.png" alt="Wave 34 26x22 m Grand Multi-Room Guild Hall with Twin 21-Step Stairs, Library, Armory and Elevated Gallery" width="49%" />
</p>

### Living Tactical Combat (Wave 32) & Rideable Mounts / Sky-Drakes (Wave 29)
<p align="center">
  <img src="docs/media/living_combat_live.png" alt="Wave 32 Living Tactical Combat with Clickable Initiative Timeline, 3D Overhead Unit Plates, Dynamic 30m Camera, and Procedural 13x13 Arena" width="49%" />
  <img src="docs/media/mounts_showcase.png" alt="Blender 5.3.1 Rideable Mounts: Sun Strider, Reef Skimmer, and Winged Sky-Drake" width="49%" />
</p>

### Gilded Atelier Composable UI & Signature 3D Wearables
<p align="center">
  <img src="docs/media/gilded_atelier_live.png" alt="Solvane Gilded Atelier Composable UI Live in Browser" width="49%" />
  <img src="docs/media/wearables_showcase.png" alt="Signature 3D Wearable Equipment Fitted Across All 6 Orders" width="49%" />
</p>

<details>
<summary><strong>Explore Cycles Art Atlases: 72 Spell Medallions, 22 Bestiary Portraits & 44 Item Icons</strong></summary>
<br />
<p align="center">
  <img src="docs/media/spells_72_showcase.png" alt="72 Blender Cycles Painted Spell Medallions Across All 6 Orders" width="98%" />
</p>
<p align="center">
  <img src="docs/media/bestiary_portraits.png" alt="22 Cycles Bestiary Monster Portraits and 5 Gilded Archmonsters" width="49%" />
  <img src="docs/media/item_icons_showcase.png" alt="ADR-0027 Cycles Item Icons" width="49%" />
</p>
</details>

---

## Key Features

### Native WebGPU "Sun-Ink Cinema" 4K & Living Immersion (`ADR-0031`, `ADR-0032`)
- **Zero-Bloat Native WebGPU + Automatic WebGL2 Fallback:** Thin `web-sys` bridge executing `20` Naga 30.0.2-validated external `.wgsl` shaders (`0` `wgpu`/`naga` in WASM) with instant `device.lost` recovery back to WebGL2.
- **8 "Sun-Ink Cinema" 4K Visual Pillars:** Progressive off-thread `1K / 2K / 4K` PBR streaming (`BC7`/`ASTC` + WebP fallback, packed `ORMH` + 2-texture `pigment_xy`), Steep Parallax Occlusion Mapping (POM), rain-driven wet limestone SSR puddles, `rgba16float` HDR + 5-level Dual Kawase Bloom, 2-3 Cascade CSM + PCSS soft shadows, half-res Hi-Z + GTAO + contact shadows, Rayleigh/Mie atmospheric scattering + volumetric cloud sea, backlit SSS + `@compute` bendable grass & pollen, Blender-calibrated `33x33x33` AgX filmic LUT, dialogue DoF bokeh, dynamic resolution scaling, and live `Low / Balanced 2K / Cinema 4K` presets in `ESC` Settings and `[F3]`.
- **59x Larger Grand Mainland, Streamed Terrain, Group Fight Bubbles & Peer Ornaments ([ADR-0042](docs/adr/ADR-0042-streamable-terrain-group-fight-bubbles-and-peer-ornaments.md), [ADR-0043](docs/adr/ADR-0043-grand-mainland-3d-world-expansion.md)):** Explore `18,399 m^2` (`73,597` walkable cells across `480 x 420` tiles) spanning **Valdoria** (twin waterfalls, Kip's Bridge, Sun Court, Sunken Belfry), **Solmere** (Bell-Abbey, stone quay, tidal causeway, `91.59 m` bay skiff crossing), and **Aethelwood** (Crystal Spring, elevated canopy stairs, hovering monoliths), with `9` districts, `18` combat clearings, `24` harvest sites, `98` warm lanterns, auto-scaled `[M]` Atlas + Waystone warps, live **Join Fight** bubbles over public encounters, peer ornaments & titles overhead, and checksummed HTTP `.terrain` streaming (`0` WASM bytes per continent; raw WASM dropped to `729.1 KiB`).
- **Terraced Plazas, Triplanar Cliffs, Limestone & Painterly Foliage ([ADR-0044](docs/adr/ADR-0044-terraced-plazas-triplanar-cliffs-and-painterly-nature.md)):** Dead-flat paved stone plazas with carved curbs and bevelled stairways (`0` sloped paving leaks across `65,536` shader samples), slope-aware triplanar limestone cliff strata, fractured stratified limestone boulders with muted velvet moss & clover skirts, fluted oak & bronze-collared ashlar lamp plinths, and sculpted multi-tier crowns on `Tree_DawnOak`, `Tree_CoralBlossom`, and `Tree_MediterraneanCypress` across both Dawnbreak Isle and the Grand Mainland.
- **Day/Night Cycle, Weather & Expressive Neural NPC Voices:** Server-synced 48-minute `Dawn -> Noon -> Sunset -> Twilight -> Lantern Night` cycle, dynamic weather (`Sunlit Breeze`, `Petal Gusts`, `Alpine Rain`, `Morning Mist`), skippable Arrival Flyover cinematic, and `53/53` Skyrim-style voiced NPC lines generated locally via **Kokoro-82M v1.0** (`6,898` waveform-correlated 30 Hz lip-sync jaw visemes + `53` acting cues).

### Living Tactical Combat & Deep RPG Systems (`ADR-0026`, `ADR-0027`, `ADR-0033`, `ADR-0034`)
- **6 Playable Orders & 72 Active Spells:** `Aegiswarden`, `Riftweaver`, `Hearthdruid`, `Golemsmith`, `Briarhex`, and `Galeblade`, each spanning **3 Elemental Ways** (`Solar`, `Tide`, `Gale`, `Root`) + Utility spells + 12 Passives + a **10-slot Spellbook Deck (`[K]`, `Digit1..Digit0`)** with `72/72` Cycles painted medallions, 5-axis Role Radar, interactive `7x7` AoE grid, and live VFX rehearsal.
- **One-Glance Living Tactical Combat (`ADR-0034`):** Clickable **Initiative Timeline** (portraits, HP + cyan Shield bars, status chips, order badges, click-to-target spells or inspect even during enemy turns, 45 s shared turn clock), **3D-projected overhead unit plates** with exact forecast overlays, living hero/monster combat stances + hit recoil/falls on both WebGPU and WebGL2, plus **deterministic procedural 13x13 open-world arenas** with varied Blue/Red placement constellations (Kani-proved fair & connected, while dungeon chambers keep canonical fixed layouts).
- **Fight Camera That Never Takes Control Away ([ADR-0037](docs/adr/ADR-0037-wakfu-fight-camera-and-dungeon-ux.md)):** The first frame shows every tile and fighter between the HUD panels. The lens then follows the weighted centre of all living fighters on one Kani-proved spring (`14..36 m`). Right-drag or middle-drag pans, and the view stays put until `C`. `T` cycles Scenic, Semi-Tactical and Full-Tactical boards, `O` cycles ghost, hidden and solid walls, `V` the follow profile.
- **Living Dungeon Packs:** Chambers stage `4`, `5`, then `6` breathing and napping bodies. A hover card lists levels, crowns, roles and elements, a click opens an `Engage` / `Inspect Bestiary` wheel, a tower badge shows Resonance `I..IV` and progress, and a compact result card floats over the live room.
- **Rideable Mounts & Winged Sky-Drakes (`ADR-0033`):** Three Blender 5.3.1 mounts in Paperdoll slot 11 (`Sun Strider` `+40%`, `Reef Skimmer` `+45%`, `Winged Sky-Drake` `+55%`, `3.81 m` wingspan) with `[H]` / HUD toggle, Mount Stables drawer, server-authoritative speed & auto-dismount in combat/interiors, peer replication, and live animated 32-bone saddle riding on WebGPU and WebGL2.
- **Signature 3D Elemental Spell VFX & Procedural Combat SFX ([ADR-0041](docs/adr/ADR-0041-signature-3d-elemental-spell-vfx-and-sfx.md)):** Distinct shader-generated 3D flight and landing languages for **Solar** (sun pillar & carved brass mandala), **Gale** (crescent wind blade & slipstream), **Root** (erupting bramble crown & sap spores), and **Tide** (cresting wave slash & caustic ripples), plus **Shield** chime domes, **Heal** wisps, **Heavy/Backstab** flares, **Blink** echoes, reduced-motion floor pulses, and layered procedural WebAudio cues across WebGPU Cinema 4K, WebGPU Low, and WebGL2 (`spell_fx.wgsl`, `+540 B` raw WASM).
- **Live Hover Preview, MP Path Breadcrumbs & Combat Juice ([ADR-0039](docs/adr/ADR-0039-tactical-hover-preview-breadcrumbs-and-combat-juice.md)):** Hovering any spell executes the authoritative room resolver on a local copy (`7` Kani parity proofs), painting exact damage, shield drain, heal, push/pull, collision, status chips, and `KO!` right on every affected plate alongside a crimson LoS-blocker highlight, numbered MP path pips with tackle costs, `850 ms` non-blocking turn banners, separated elemental popups, and `55 ms` hit-stop + damped `0.14 m` camera lift on heavy blows.
- **Quick-Claim Success Chest, Nameplate Ornaments & 5-Tab Zero-Dead-End Encyclopedia ([ADR-0040](docs/adr/ADR-0040-success-chest-ornaments-and-zero-dead-end-encyclopedia.md)):** Docked `#quick-claim-chest` with Trivet propping the lid ajar in your equipped hat, quiet-beat toast notifications, idempotent Claim All (`9`-state Stateright chest model replayed on SQLite), `90` Successes (`2,650` pts across a `13`-rung ladder), `30` Neighborly Titles (`Off Duty`, etc.), `14` five-piece SVG Nameplate Ornaments, `5` Trivet Hats, and a **5-Tab Zero-Dead-End `[B]` Encyclopedia & Lore Grimoire** (`212` linked records with `0` dead ends and `0` `undefined%`, served from 5-locale on-demand packs in `data/lore/locales/` at `0` WASM bytes).
- **Continuous 3-Chamber 3D Dungeons & Grand Guild Hall ([ADR-0036](docs/adr/ADR-0036-grand-guild-hall.md), [ADR-0038](docs/adr/ADR-0038-continuous-multi-room-dungeons-and-occlusion-shaders.md)):** Walk continuously through sculpted overworld dungeon entrances (*Silent Crypt* & *Sunken Belfry*) across three elevated chambers joined by walkable stairs and animated wrought-iron gates, see glowing next-room packs ahead, explore the 26x22 m Grand Multi-Room Guild Hall (Hearth Hall, War Room Map Table, West Library, East Armory, twin 21-step stairs to the elevated Guildmaster gallery), and dive into the 7-Volume **Solvane Lore & Gamification Canon** ([docs/lore/](docs/lore/00_SOLVANE_UNIVERSE_BIBLE.md)).
- **12-Slot Paperdoll, 7 Rarities & Gilded Atelier UI:** Full 12-socket loadout (`Head`, `Cloak`, `Main Hand`, `Offhand`, `Amulet`, `Breastplate`, `Belt`, `Boots`, `Ring 1`, `Ring 2`, `Charm`, `Mount`), 7 rarity tiers (max-1 Relic & max-1 Epic), 2H offhand lock, 8 Regional Panoplies, 4 SQLite WAL Professions, atomic savepoint crafting, and simultaneous draggable windows (`[C]`, `[I]`, `[J]`, `[K]`, `[B]` Bestiary, `[U]` Gilded Successes & Titles, `[M]` Cartographic Atlas).

### Production-Grade IT Hare Server Architecture (`ADR-0028`, `ADR-0029`, `ADR-0030`)
- **Single-Writer SQLite WAL DB Reactor (`server-db`):** Group-commit batching with per-command savepoints (`46,066 writes/s`, `30-70 us` reads, `0` uncached runtime SQL sites).
- **3-Region Partitioning, SoA AOI & Quantized `i16` Deltas:** Regional isolation (`us-east`, `eu-west`, `ap-northeast`), per-zone & per-dungeon actors with atomic `ShardHandoffReceipt`s, 6-column SoA Spatial AOI (`672 us` @ 200 viewers), and **`5.27 KB/s` peak downlink per client across 200 live QUIC clients at `10 Hz`**.
- **Dual-Channel WebTransport (HTTP/3 + QUIC) + WebSocket Fallback:** Unreliable QUIC datagrams for ephemeral movement + reliable streams for auth, combat, chat, and receipts, with automatic `/ws/world` fallback (`world.v8`, `postcard v14`).
- **Defense-in-Depth Auth & Anti-Bot:** `Ed25519` production sessions, Privy `ES256` JWKS + 6-provider social auth (`account_identities`), live WS revocation fences, unified token buckets (`quota.rs`), slow-client eviction, silent shadow-mute chat spam shield, and slow-macro/HTTP anti-bot (`66 ns/check`, `0/10,000` simulated human false positives).
- **Hot-Reloadable TOML & Sandboxed Server Luau (`0` WASM bytes):** Atomic `ArcSwap` content reloads (`0.4 us` p99) with active-battle version pinning + 4 hot-reloadable sandboxed `mlua` Luau modules (`10,788`-input load-time validation, `5 ms` watchdog, `68-85 us` median hook latency).

---

## Architecture Overview

```mermaid
flowchart LR
    Browser["Browser Client<br/>Rust/Bevy 0.20 WASM (729 KiB)<br/>Native WebGPU Cinema 4K + WebGL2"]
    WT["WebTransport / QUIC<br/>Datagrams + Streams"]
    WS["WebSocket Fallback<br/>world.v8 (postcard v16)"]
    HTTP["Axum HTTP API<br/>ETag/304 Cache, Auth, Craft, Quests"]
    Router["Zone & Dungeon Shard Router<br/>SoA AOI + i16 Deltas + Anti-Bot"]
    Sim["sim-core + sim-math<br/>Deterministic Bevy 0.20 ECS"]
    Luau["Hot-Reload TOML +<br/>4 Sandboxed Luau Modules"]
    DB["Single-Writer SQLite WAL<br/>Group-Commit DbReactor"]

    Browser <--> WT --> Router
    Browser <--> WS --> Router
    Browser <--> HTTP --> DB
    Router <--> Sim
    Router <--> Luau
    Router <--> DB
```

### Crate Map

| Crate | Purpose | Constraints (Mechanically Enforced) |
|---|---|---|
| `crates/kernel` | Branded IDs, grid coords, 12-slot paperdoll, mounts & 10-slot deck rules | Zero Bevy, zero IO |
| `crates/sim-math` | Pure combat, facing, resist, mount speed, terrain codec, battlefield, fight camera & preview math | Zero external deps; Kani (`51/51`) + Lean 4 (`45`) + Mutants verified |
| `crates/sim-core` | Shared deterministic Bevy 0.20 ECS simulation (world, combat, dungeons, mounts) | Zero `tokio`/`axum`/`web-sys`/wall-clock time |
| `crates/proto` | Versioned `postcard` binary wire protocol (`world.v8`, v16) | Strict `<= 4096 B` frame bounds & schema validation |
| `crates/i18n` | Externalized 5-locale catalog (`EN`, `FR`, `ES`, `PT`, `JA`, `523` keys) | `0` missing keys across all 5 locales |
| `crates/auth` | `Ed25519` sessions, `PBKDF2`, Privy `ES256` JWKS, social identities | Zero dev-key fallback in `SOLVANE_ENV=prod` |
| `crates/server-db` | SQLite WAL Group-Commit DB Reactor & idempotent receipts | Savepoint isolation per command |
| `crates/server-zone` | Sharded zone server, WebTransport/WS, SoA AOI, Anti-Bot, TOML & Luau | Rate-limited, bounded outboxes, `SIGTERM` drain |
| `crates/client-web` | Native WebGPU Cinema 4K + WebGL2 renderer, Bevy 0.20 WASM & Gilded Atelier UI | Raw WASM `<= 768 KiB`; zero `server-zone` deps |
| `testing/protocol-models` | Exhaustive Stateright models, Mermaid statecharts & real-code replays | Break-the-fix verified + `380`-file SHA-256 manifest |
| `testing/lean-spec` | Machine-checked Lean 4 theorems (`GamingProofs`) | `0` `sorry`, `0` custom axioms |
| `testing/sim-vopr` | Deterministic network fault-injection simulation harness (`100` seeds) | Drops, reordering, duplicates, reconnect leases |
| `tooling/xtask` | Fast mechanical gate runner (`pr-ready`, `wasm-build`, ratchets) | One-way ceilings (`ratchets.toml`) |

---

## Verified Benchmarks & Formal Proof Summary

| Gate / Proof | Verified Result | Command |
|---|---:|---|
| Pre-PR Ratchets & Workspace Laws | **PASS** (`0` prod `unwrap`, `0` bare `allow`, `0` zone leaks, `523` keys x `5` locales) | `just pr-ready` |
| Workspace Rust + Node + xtask Tests | **`1,087+` Rust + `358` Node JS (incl. WASM, terrain stream, VFX, audio & encyclopedia) PASS** | `just check` |
| Raw Optimized WASM Bundle | **`746,616 B` (`729.1 KiB`)** (`39,816 B` / `38.9 KiB` below `768 KiB` ceiling) | `just wasm-build` |
| WGSL Shader Validation (`Naga 30.0.2`) | **`20/20` PASS (`100%`)** across `24` WGSL files & `12` Cinema modules | `python3 tools/wgsl/validate_wgsl.py` |
| Stateright Exhaustive Models | **`458,213` unique states** (+ `9` chest states) across 6 models (`0` violations) + `34` replays | `just statechart-all` |
| Kani Bounded Model Checking | **`51/51` harnesses PASS** (`cargo-kani`, incl. `4` terrain codec, `11` arena, `4` lens & `7` preview proofs) | `just kani` |
| Lean 4 Machine-Checked Proofs | **`45` theorems PASS** (`0` `sorry`, `0` axioms, incl. `ElementalContact` bit-vector proofs) | `just lean-check` |
| Geometry & Coplanar Audit | **`0` coplanar overlaps across all `28` GLBs**; `73,597/73,597` Grand Mainland cells within `1 mm` | `just check-assets` |
| Mutation Testing (`sim-math`) | **`452/452` viable mutants caught (`100%`)**, `0` non-equivalent missed | `just mutants-sim` |
| 200 Live QUIC Clients (`10 Hz`) | **`5.273 KB/s`** peak downlink per client (`< 15 KB/s` target) | `cargo test -p server-zone` |
| Live Cinema 4K Native WebGPU | **`60-120 FPS`** (`13.63 ms` @ `2880x1620`, `0` console/HTTP errors) | `http://127.0.0.1:4200/?quality=cinema4k` |

---

## Quickstart

### Prerequisites
- Rust toolchain pinned in [rust-toolchain.toml](rust-toolchain.toml) (installed automatically by `rustup`)
- [`just`](https://github.com/casey/just), Node.js (`>= 20`), `wasm-bindgen-cli` (`0.2.130`), and `wasm-opt` (`binaryen`)

```bash
# 1. Clone the repository
git clone https://github.com/Milerius/solvane.git
cd solvane

# 2. Build the optimized WASM client and start the local server on http://127.0.0.1:4200
just run
```

Open **http://127.0.0.1:4200/** (or **http://127.0.0.1:4200/?quality=cinema4k** on a WebGPU-capable browser) in Chrome, Dia, Firefox, or Safari and click **Play as Guest** (or create an account) to enter Dawnbreak Isle immediately.

### Developer & Verification Commands

```bash
just pr-ready        # Fast (< 5s) ratchets, workspace laws, i18n, fmt
just check           # Format, strict Clippy (-D warnings) & full workspace tests
just wasm-build      # Compile WASM, run wasm-opt -Oz, verify <= 768 KiB ceiling
just verify-formal   # Stateright (6 models), Kani (51/51), Lean 4 (45 theorems) & 380-file manifest
just mutants-sim     # Run cargo-mutants against crates/sim-math
```

For production deployment flags (`SOLVANE_ENV=prod`, `SESSION_SECRET`, `SOLVANE_REGION`, `SOLVANE_WT_BIND`, Privy JWKS, and hot-reload content/Luau paths), see [crates/server-zone/README.md](crates/server-zone/README.md) and [crates/server-zone/OPERATIONS-27C.md](crates/server-zone/OPERATIONS-27C.md).

---

## Roadmap & Contributing

- Live milestone tracking lives in [ROADMAP.md](ROADMAP.md), and architecture decisions live under [docs/adr/](docs/adr/) (`ADR-0001` through `ADR-0044`).
- Contributions are warmly welcome! Please read [CONTRIBUTING.md](CONTRIBUTING.md) and [AGENTS.md](AGENTS.md) before opening a pull request.

## Clean-Room & License

All source code, Blender 3D models, shaders, Cycles icons, neural voice clips, Opus audio streams, and lore in this repository are original to Solvane. Dual-licensed under your choice of:

- **MIT License** ([LICENSE-MIT](LICENSE-MIT))
- **Apache License, Version 2.0** ([LICENSE-APACHE](LICENSE-APACHE))
