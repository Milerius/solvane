<div align="center">

# Solvane

**An open-source, browser-first 3D tactical MMORPG built in Rust, Bevy 0.20 ECS, WebGL2/WASM & IT Hare server architecture.**

[![Solvane CI](https://github.com/Milerius/solvane/actions/workflows/ci.yml/badge.svg)](https://github.com/Milerius/solvane/actions/workflows/ci.yml)
[![License: MIT OR Apache-2.0](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-d4af37.svg)](LICENSE-MIT)
[![Raw WASM <= 768 KiB](https://img.shields.io/badge/raw%20WASM-778%20KiB%20%2F%20768%20KiB-2aa198.svg)](ratchets.toml)
[![Formal Verification](https://img.shields.io/badge/verified-Stateright%20252k%20%7C%20Kani%2022%2F22%20%7C%20Lean%204-8b5cf6.svg)](testing/formal-manifest.toml)

*Sun-drenched sky sanctuaries, 13x13 tactical grid combat, composable Gilded Atelier windows, 4-player co-op dungeons, WebTransport/QUIC networking, and machine-checked Rust invariants.*

<br />

<img src="docs/media/gilded_atelier_live.png" alt="Solvane Gilded Atelier Composable UI Live in Browser" width="960" />

</div>

---

## Live In-World Exploration & Visual Craft

Solvane runs natively in the browser at **60-120 FPS** from a **`778 KiB` raw Rust/Bevy WASM binary** (`0` engine JS bloat), streaming custom Blender 5.3.1 3D worlds, alpha-cutout botanicals, Beer-Lambert optical water, Cycles-rendered equipment & monster atlases, and original Opus spatial audio.

<p align="center">
  <img src="docs/media/dawnbreak_isle_live.png" alt="Dawnbreak Isle Sunlit Sanctuary" width="49%" />
  <img src="docs/media/wearables_showcase.png" alt="Signature 3D Wearable Equipment Fitted Across All 6 Orders" width="49%" />
</p>

<details>
<summary><strong>Explore Cycles Bestiary Portraits (22 Species & Archmonsters) & Item Icons (44 Gear Pieces)</strong></summary>
<br />
<p align="center">
  <img src="docs/media/bestiary_portraits.png" alt="22 Cycles Bestiary Monster Portraits and 5 Gilded Archmonsters" width="49%" />
  <img src="docs/media/item_icons_showcase.png" alt="32 ADR-0027 Cycles Item Icons" width="49%" />
</p>
</details>

---

## Key Features

### Tactical Combat & Deep RPG Systems
- **6 Playable Orders & 72 Active Spells:** `Aegiswarden`, `Riftweaver`, `Hearthdruid`, `Golemsmith`, `Briarhex`, and `Galeblade`, each spanning **3 Elemental Ways** (`Solar`, `Tide`, `Gale`, `Root`) + Utility spells + 12 Passives + a **10-slot Spellbook Deck (`[K]`, `Digit1..Digit0`)**.
- **Modern Tactical Grid Combat:** 7 shaped `13x13` arenas with solid LoS cover pillars, shoot-over pits, 6 Blue vs. 6 Red placement pads (`>= 7`-tile separation), `[T]` Tactical Mode, 4-way **Directional Facing** (`100%` front / `110%` flank / `125%` backstab + `0 AP` Facing Compass), composable `EffectOp` + `StateFlag` elemental reactions (`Burned`, `Wet`, `Shocked`, `Rooted`, `Guarded`, `Hasted`, `Weakened`), 6 in-fight Bonus Challenges, and live mid-fight reload reconnection.
- **Physical Walkable Multi-Room Dungeons:** Explore multi-chamber sanctuaries (*Silent Crypt* & *Belfry of the Bell-Archon*), engage idling room packs, unlock doorway seals, challenge Resonance Tiers `0..3`, and open physical Boss Relic Chests.
- **12-Slot Paperdoll, 7 Rarities & Atomic Crafting:** Full 12-socket loadout (`Head`, `Cloak`, `Main Hand`, `Offhand`, `Amulet`, `Breastplate`, `Belt`, `Boots`, `Ring 1`, `Ring 2`, `Charm`, `Mount/Companion`), 7 rarity tiers (`Common` through `Epic` & `Relic`, max-1 Relic & max-1 Epic enforced authoritatively), 2H offhand lock, 8 Regional Panoplies, 4 SQLite WAL Professions, and atomic savepoint workshop crafting.
- **Gilded Atelier Composable UI (`0` WASM bytes):** Simultaneous non-modal floating windows (`[C]` Characteristics, `[I]` Equipment & Bag, `[J]` Adventure Codex + Quest Tracker, `[B]` 22-entry Cycles Illustrated Bestiary with live 3D monster turntable, `[U]` Successes, `[M]` World Atlas & Dawnbreak Local Map) with `Edit HUD Layout` and persistent geometry.

### Production-Grade IT Hare Server Architecture
- **Single-Writer SQLite WAL DB Reactor (`server-db`):** Group-commit batching with per-command savepoints verified at **`46,066 writes/s`** and **`70-100 us` p50 reads**.
- **3-Region Partitioning & Sharded Actors:** Regional isolation (`us-east`, `eu-west`, `ap-northeast`), per-zone & per-dungeon actors with atomic `ShardHandoffReceipt`s, and graceful `SIGTERM`/`SIGINT` drain.
- **`16 m` Spatial AOI & Quantized `i16` Deltas:** `35 m`/`42 m` hysteresis + `48`-peer priority cap keeping **200 live QUIC clients at `10 Hz` under `5.27 KB/s` peak downlink per client**.
- **Dual-Channel WebTransport (HTTP/3 + QUIC) + WebSocket Fallback:** Unreliable QUIC datagrams for ephemeral movement/snapshots + reliable ordered streams for auth, combat, chat, and receipts, with automatic `/ws/world` fallback.
- **Defense-in-Depth Auth & Anti-Bot:** `Ed25519` production sessions, Privy `ES256` JWKS + 6-provider social auth (`account_identities`), live WebSocket revocation fences on logout, hierarchical token-bucket rate limits, slow-client eviction, silent shadow-mute chat spam shield, and calibrated behavioral anti-bot (`0/500` human false positives).
- **Hot-Reloadable TOML & Sandboxed Server Luau (`0` WASM bytes):** Atomic `ArcSwap` content table reloads (`0.4 us` p99) with active-battle version pinning + sandboxed server-only `mlua` Luau host (`4 MiB` RAM cap, `5 ms` external watchdog, `57.9 us` median hook latency).

---

## Architecture Overview

```mermaid
flowchart LR
    Browser["Browser Client<br/>Rust/Bevy 0.20 WASM + WebGL2<br/>Gilded Atelier ES/CSS UI"]
    WT["WebTransport / QUIC<br/>Datagrams + Streams"]
    WS["WebSocket Fallback<br/>world.v8 (postcard v13)"]
    HTTP["Axum HTTP API<br/>Auth, Catalog, Craft, Quests"]
    Router["Zone & Dungeon Shard Router<br/>16m AOI + i16 Deltas + Anti-Bot"]
    Sim["sim-core + sim-math<br/>Deterministic Bevy 0.20 ECS"]
    Luau["Hot-Reload TOML +<br/>Sandboxed Luau Host"]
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
| `crates/kernel` | Branded IDs, grid coords, 12-slot paperdoll & 10-slot deck rules | Zero Bevy, zero IO |
| `crates/sim-math` | Pure combat, facing, resist, geometry & paperdoll math | Zero external deps; Kani + Lean 4 + Mutants verified |
| `crates/sim-core` | Shared deterministic Bevy 0.20 ECS simulation (world, combat, dungeons) | Zero `tokio`/`axum`/`web-sys`/wall-clock time |
| `crates/proto` | Versioned `postcard` binary wire protocol (`world.v8`, v13) | Strict `<= 4096 B` frame bounds & schema validation |
| `crates/i18n` | Externalized `locales.tsv` (`EN`, `FR`, `ES`, `PT`, `JA`) | `0` missing keys across all 5 locales |
| `crates/auth` | `Ed25519` sessions, `PBKDF2`, Privy `ES256` JWKS, social identities | Zero dev-key fallback in `SOLVANE_ENV=prod` |
| `crates/server-db` | SQLite WAL Group-Commit DB Reactor & idempotent receipts | Savepoint isolation per command |
| `crates/server-zone` | Sharded zone server, WebTransport/WS, AOI, Anti-Bot, TOML & Luau | Rate-limited, bounded outboxes, `SIGTERM` drain |
| `crates/client-web` | WebGL2 renderer, Bevy 0.20 WASM client & Gilded Atelier UI | Raw WASM `<= 768 KiB`; zero `server-zone` deps |
| `testing/protocol-models` | Exhaustive Stateright models, Mermaid statecharts & real-code replays | Break-the-fix verified + SHA-256 manifest |
| `testing/lean-spec` | Machine-checked Lean 4 theorems (`GamingProofs`) | `0` `sorry`, `0` custom axioms |
| `tooling/xtask` | Fast mechanical gate runner (`pr-ready`, `wasm-build`, ratchets) | One-way ceilings (`ratchets.toml`) |

---

## Verified Benchmarks & Formal Proof Summary

| Gate / Proof | Verified Result | Command |
|---|---:|---|
| Pre-PR Ratchets & Workspace Laws | **PASS** (`0` prod `unwrap`, `0` bare `allow`, `0` zone leaks, `0` missing i18n) | `just pr-ready` |
| Workspace Rust + JS + xtask Tests | **793 Rust + 124 Node JS + 9 xtask PASS** (`99.59%` backend line cov) | `just check` |
| Raw Optimized WASM Bundle | **`778,635 B`** (`7,797 B` below `768 KiB` ceiling) | `just wasm-build` |
| Stateright Exhaustive Models | **`252,671` unique states** across 5 models (`0` violations) + `24/24` replays | `just statechart-all` |
| Kani Bounded Model Checking | **`22/22` harnesses PASS** (`cargo-kani`) | `just kani` |
| Lean 4 Machine-Checked Proofs | **`36` theorems PASS** (`0` `sorry`, `0` axioms) | `just lean-check` |
| Mutation Testing (`sim-math`) | **`100%` non-equivalent kill rate** (`322/331` viable; 9 proved equivalent in Lean) | `just mutants-sim` |
| 200 Live QUIC Clients (`10 Hz`) | **`5.273 KB/s`** peak downlink per client (`< 15 KB/s` target) | `cargo test -p server-zone` |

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

Open **http://127.0.0.1:4200/** in Chrome, Dia, Firefox, or Safari and click **Play as Guest** (or create an account) to enter Dawnbreak Isle immediately.

### Developer & Verification Commands

```bash
just pr-ready        # Fast (< 5s) ratchets, workspace laws, i18n, fmt
just check           # Format, strict Clippy (-D warnings) & full workspace tests
just wasm-build      # Compile WASM, run wasm-opt -Oz, verify <= 768 KiB ceiling
just verify-formal   # Stateright (5 models), Kani (22/22) & Lean 4 (36 theorems)
just mutants-sim     # Run cargo-mutants against crates/sim-math
```

For production deployment flags (`SOLVANE_ENV=prod`, `SESSION_SECRET`, `SOLVANE_REGION`, `SOLVANE_WT_BIND`, Privy JWKS, and hot-reload content/Luau paths), see [crates/server-zone/README.md](crates/server-zone/README.md) and [crates/server-zone/OPERATIONS-27C.md](crates/server-zone/OPERATIONS-27C.md).

---

## Roadmap & Contributing

- Live milestone tracking lives in [ROADMAP.md](ROADMAP.md), and architecture decisions live under [docs/adr/](docs/adr/).
- Contributions are warmly welcome! Please read [CONTRIBUTING.md](CONTRIBUTING.md) and [AGENTS.md](AGENTS.md) before opening a pull request.

## Clean-Room & License

All source code, Blender 3D models, shaders, Cycles icons, audio streams, and lore in this repository are original to Solvane. Dual-licensed under your choice of:

- **MIT License** ([LICENSE-MIT](LICENSE-MIT))
- **Apache License, Version 2.0** ([LICENSE-APACHE](LICENSE-APACHE))
