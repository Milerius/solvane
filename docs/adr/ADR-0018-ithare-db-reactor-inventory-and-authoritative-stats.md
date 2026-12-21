# ADR-0018: IT Hare DB Reactor (SQLite WAL), Server-Owned Inventory & Authoritative Character Characteristics

- **Status:** Accepted
- **Date:** 2026-12-19
- **Scope:** Real-Game Persistence Architecture (Replacing monolithic `accounts.json` rewrites with a dedicated IT Hare single-writer DB Reactor, normalized relational schema, server-owned item inventory, combat loot drops, persistent Chronicle milestones, and server-authoritative character characteristics)

## Context

Through Phases 1 to 4.5, Solvane persisted accounts by serializing the entire `AccountStore` to `data/accounts.json` on every write. While safe for early prototyping, a monolithic JSON file cannot scale to concurrent MMORPG worlds, and two gameplay gaps remained:
1. Heroes did not have real server-owned item inventories (all 12 cosmetic pieces appeared unlocked client-side, and harvested resources lived only in volatile room memory).
2. Hero characteristics (`Max HP`, `Damage %`, `Lock`, `Dodge`, elemental masteries, and level-up characteristic points) were only partially persisted and lacked full server-authoritative item + stat-point computation.

## Decision

1. **IT Hare Single-Writer DB Reactor (`crates/server-db`)**
   - Introduce `crates/server-db` (server-only; never linked by `client-web` so WASM stays byte-identical `<= 400 KiB`) powered by `rusqlite` (`bundled` SQLite 3) configured for high-throughput game workloads:
     - `PRAGMA journal_mode = WAL;`
     - `PRAGMA synchronous = NORMAL;`
     - `PRAGMA cache_size = -65536;` (64 MiB RAM page cache)
     - `PRAGMA mmap_size = 268435456;` (256 MiB memory-mapped I/O)
     - `PRAGMA temp_store = MEMORY;`
     - `PRAGMA foreign_keys = ON;`
   - Run all database I/O on a dedicated single-writer OS thread draining a bounded `mpsc` command channel with **group-commit transaction batching** (`BEGIN IMMEDIATE ... COMMIT` across queued writes) and `prepare_cached` statements. The 10 Hz Bevy ECS zone actor NEVER blocks on SQLite I/O.
   - Keep SQL strictly standard relational DDL/DML behind a clean repository API so Milestone M5 horizontal PostgreSQL sharding is a pure backend swap.
   - Auto-migrate legacy `data/accounts.json` cleanly into `data/solvane.db` on first startup if the database does not yet exist.

2. **Normalized MMORPG Relational Schema & Zero-Dupe Idempotency Ledger**
   - `accounts`, `characters` (with `unspent_stat_points`, allocated stat columns, and monotonic `version`), `account_active_chars`, `character_inventory` (`(char_id, item_id)` PK with `quantity`), `character_equipment` (`(char_id, slot)` PK referencing owned inventory), `character_charms`, `character_milestones`, and `tx_receipts` (`(char_id, tx_id)` PK storing idempotent commit receipts inside the exact same ACID transaction as balances/items).

3. **Authoritative Item Catalog, Ownership, Loot Drops & Characteristics (`crates/auth`, `crates/server-zone`)**
   - Define the canonical `ITEM_CATALOG` in `crates/auth/src/items.rs`:
     - All `12` Sun-Ink Couture equipment pieces (real balanced stats: `max_hp`, `damage_pct`, `lock`, `dodge`, `solar_pct`, `tide_pct`, `gale_pct`, `root_pct`, plus visual `slot` & `piece_index` mapping directly to existing 3D sockets!),
     - `3` gatherable materials (`mat_ley_herb`, `mat_tide_pearl`, `mat_amber_shard`),
     - Plus Order starter kits granted automatically on character creation so every hero genuinely owns and wears their starting gear in `character_inventory` + `character_equipment`.
   - Compute 100% authoritative `ComputedCharacterStats` server-side from:
     - Base Lv. 1 (`140 HP`, `6 AP`, `3 MP`, `6 LP`, `30 Lock`, `25 Dodge`) + `(level - 1) * 12 HP`
     - Allocated characteristic points (`+5` points granted on every level-up, spendable via `POST /api/character/stats`)
     - Equipped owned items from `character_equipment`
     - Unlocked permanent Tally Altar charms from `character_charms`
   - Feed those exact server-computed stats directly into `sim-core` combat battles AND expose them via `GET /api/character/{id}` + `GET /api/catalog` + `session_json` so the client NEVER guesses stats or item ownership!
   - Persist real combat loot drops (`award_party` drops region-appropriate gear/materials atomically), real harvests (`POST /api/harvest` / world harvest hook), real equip/unequip ownership checks (`POST /api/character/equip`), and durable Chronicle milestones (`POST /api/character/milestone`).

## Verification

- Unit + crash/restart + idempotency tests in `crates/auth` and `crates/server-db` + `crates/server-zone`.
- Dedicated DB Reactor micro-benchmark (`cargo test --release -p server-db -- --ignored bench` or bench binary) reporting real measured p50/p99 read and batched write latencies.
- `just pr-ready`, `just check`, `just check-assets`, `just wasm-build` (`<= 400 KiB` unchanged!), and live 1440x900 GPU browser QA verifying real owned inventory, equip ownership enforcement, live characteristic point allocation, combat loot drops, and persistence across reload!
