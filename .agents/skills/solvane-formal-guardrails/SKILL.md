---
name: solvane-formal-guardrails
description: Mandatory zero-bug development and formal-verification guardrails for Solvane (Stateright, Kani, Google Anneal/Lean 4, cargo-mutants, xtask ratchets, and browser frame/socket resilience). Load before implementing or modifying combat, dungeon, economy, paperdoll, persistence, protocol, or client HUD/lifecycle code in /Users/s/orca/projects/Gaming.
---

# Solvane Zero-Bug Formal Guardrails

Every high-consequence system in Solvane must be proven safe before shipping, not only spot-checked by happy-path unit tests. Follow these rules on every feature, refactor, or bugfix.

## 1. Pick the Required Verification Layers by Change Type

| Subsystem touched | Mandatory verification before claiming done |
|---|---|
| `crates/sim-math/**` (damage, facing, resist, AP/MP/LP, geometry, paperdoll/deck math) | `cargo kani -p sim-math` + `just lean-check` (+ `cargo anneal verify` when configured) + `cargo mutants -p sim-math --timeout 60` |
| `crates/sim-core/src/world/combat/**`, `crates/server-zone/src/world_room/**` (combat turns, placement, disconnect/reconnect, dungeons, settlement) | Update & run Stateright model (`combat_lifecycle_v2`, `dungeon_walkable_rooms`) + real-code replay test + `just check` |
| `crates/kernel/src/paperdoll.rs`, `crates/kernel/src/deck.rs`, `crates/server-db/**` (12-slot gear, Relic/Epic caps, 2H locks, crafting, wallet, receipts) | Update & run Stateright model (`paperdoll_craft_economy`) + real-code replay test + SQLite transaction/idempotency test |
| `crates/proto/**` or WebSocket / WebTransport framing | Roundtrip encode/decode + frame-size ceiling (`<= 4096 B`) + protocol version & invalid-frame rejection tests |
| `crates/client-web/**` (WASM bridge, HUD, combat modal, encyclopedia, deck, paperdoll) | `just wasm-build` (`<= 768 KiB` raw WASM) + `node --test crates/client-web/static/js/*.mjs` + live `1440x900` browser playtest checking console/network errors |

## 2. Non-Negotiable Runtime Bug Prevention Laws

1. **Never let an uncaught JS error kill the render/heartbeat loop.** Wrap `requestAnimationFrame` HUD updates so a single UI exception logs cleanly without halting `game.frame()`, WebSocket pings, or modal dismissal.
2. **Modals must always be dismissible, even offline.** Post-fight Victory/Defeat overlays (`Continue`, `Escape`) must force-close cleanly even if the WebSocket dropped or `combat.battle` was cleared mid-animation.
3. **Never change WASM/JS action codes without keeping `dist/` and `server-zone` in lockstep.** After any `crates/client-web` or `crates/proto` edit, rebuild both WASM (`just wasm-build`) and `server-zone` before playtesting.
4. **Assert exact JSON field names across Rust HTTP handlers and JS UI.** Every `/api/*` endpoint consumed by JS (`encyclopedia`, `catalog`, `spells`, `auth/session`, `dungeons`, `professions`) must have a schema contract test checking every field the UI reads (no `undefined%` or silent missing keys).
5. **Preserve all `ratchets.toml` ceilings.** Never bump a ratchet ceiling to silence a PR (`max_rust_file_lines <= 500`, `max_frontend_file_lines <= 450`, `too_many_lines <= 85`, `bare_allow = 0`, `unwrap_in_prod = 0`, `forbidden_dashes_max = 0`, `i18n_missing_keys = 0`, `sim_core_max_ecs_struct_fields <= 14`, `client_web_max_ecs_struct_fields <= 14`).

## 3. Formal Proof Hygiene (Break-the-Fix & Drift Tracking)

1. **True to code:** Every Stateright guard, Kani assumption, and Lean/Anneal theorem must map 1:1 to real repo symbols and file paths.
2. **Break-the-fix required:** Whenever you add or modify a formal check, plant a temporary defect in the guarded rule, confirm the verifier fails loudly, revert cleanly, and re-verify green.
3. **Real-code replay:** Every Stateright model must have a replay test executing the modeled steps on actual `sim-core` / `kernel` / `server-db` Rust code.
4. **Update `testing/formal-manifest.toml`:** Keep `sync_commit`, `covered_files`, `bounds`, and `exclusions` accurate whenever a covered file changes (see `rust-maintain-proofs`).
5. **Clean workspace, disk, and Docker hygiene:** Delete temporary statechart/mutant/scratch directories after running verifiers, remove any Docker containers/volumes/images you create immediately after use (`docker rm -f` / prune), never commit or push unless explicitly requested, and keep `ROADMAP.md` synchronized.
