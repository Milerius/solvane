# ADR-0001: Workspace Architecture, Fast Compile Seams & Formal Guardrails

- **Status:** Accepted
- **Date:** 2026-12-16
- **Deciders:** User + Antigravity (Orchestrator)

## Context

We are building a browser-first (WASM) tactical MMORPG in Rust using Bevy ECS (`0.20.1`) on both client and server, following IT Hare (`6it.dev`) server-authoritative Reactor/QnFSM patterns and strict automated engineering guardrails. Prior empirical measurements on this machine showed that full default `bevy_render` in WASM exceeded startup, frame-time, and binary-size budgets, whereas keeping `bevy_ecs` + `bevy_app` + `bevy_math` with a lean Rust WebGL2/Canvas renderer hits sub-second startup and tiny WASM payloads.

## Decision

1. **Layered Multi-Crate Workspace:** Separate `kernel` (zero Bevy/IO), `sim-math` (zero-dependency pure scalar math), `sim-core` (`bevy_ecs` only, deterministic rules), `proto` (shared `postcard` wire types), `i18n` (EN/FR/ES/PT/JA), `server-zone` (headless Bevy ECS + Axum binary WS), and `client-web` (Bevy ECS + lean Canvas/WebGL2 WASM).
2. **Enforceable Guardrails:** Standalone `tooling/xtask` enforces one-way `ratchets.toml` ceilings and workspace dependency laws in `< 300ms`.
3. **4-Tier Formal Verification:**
   - `stateright` (`testing/protocol-models`) exhaustively checks distributed turn & retry invariants and renders operator Mermaid statecharts.
   - `cargo-kani` checks real `sim-math` Rust functions for overflow, underflow, and conservation.
   - `Lean 4` (`testing/lean-spec`) and `google/anneal` (`crates/sim-math` Profile v1 target) prove unbounded arithmetic & ledger conservation laws.

## Performance & Compilation Sketch

- Inner-loop edits to `sim-math` or `sim-core` compile and test without touching `server-zone` or `client-web` (`< 2s` target).
- `[profile.dev]` sets `opt-level = 1` for workspace crates and `opt-level = 3` for dependencies.
- WASM release profile uses `opt-level = "s"`, `lto = "thin"`, `panic = "abort"`, plus `wasm-opt -Oz`, gated by `wasm_gzip_kib_max = 1500`.

## Consequences

- Agents (Antigravity + Codex) get instant compiler, ratchet, and formal feedback on every change.
- Graphics and UI polish can evolve independently in `crates/client-web` without ever disturbing verified simulation or server code.
