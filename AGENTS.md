# Gaming - Agent Operating Law

Rust + Bevy 0.20 ECS tactical MMORPG targeting WASM browser + headless authoritative server, following IT Hare (`6it.dev`) Reactor/QnFSM architecture and strict automated engineering guardrails.

## Non-Negotiable Architecture Laws (Enforced by `tooling/xtask`)

1. **`crates/sim-math` stays zero-dependency scalar pure Rust.** No external crates, no `std::time`, no RNG, no IO. Every function is verified by `cargo-kani` and targetable by Google Anneal (`cargo anneal verify`, Rust MIR -> Lean 4).
2. **`crates/kernel` has zero Bevy and zero IO.** Branded IDs, grid coordinates, and fixed-point domain types only.
3. **`crates/sim-core` is pure deterministic simulation (`bevy_ecs` + `kernel` + `sim-math` only).** Zero `tokio`, zero `axum`, zero `web-sys`, zero `std::time::Instant`, zero unseeded RNG. Client and server execute the exact same deterministic rules.
4. **Strict Client/Server Separation.** `crates/client-web` never depends on `crates/server-zone`. `crates/server-zone` never depends on `crates/client-web` or rendering crates.
5. **IT Hare Server Authority.** Client sends typed intents (`proto::ClientIntent`) only. Server validates, mutates stateful in-memory room ECS, and broadcasts interest-filtered snapshots (`proto::ServerSnapshot`).
6. **Zero-Debt Ratchets (`ratchets.toml`).** No function > 85 lines, no `.unwrap()`/`.expect()` in prod, no bare `#[allow(...)]` (use `#[expect(..., reason = "...")]`), no `sleep` in unit tests, no `just` recipe > 10 body lines, `AGENTS.md` <= 4096 bytes, zero missing i18n keys across EN/FR/ES/PT/JA.
7. **Tier-3 Formal & Runtime Guardrails (`.agents/skills/solvane-formal-guardrails/SKILL.md`).** Combat, dungeon, paperdoll, economy, and math edits must update & pass Stateright + real-code replay, Kani, Lean 4 / Anneal, and `cargo mutants` with break-the-fix checks and `testing/formal-manifest.toml` in sync. Client frame loops and post-fight modals must stay fault-isolated and dismissible even offline, and every `/api/*` JSON field read by JS must be schema-tested.

## Verification Commands

- `just pr-ready` - Fast gate (< 5s): xtask ratchets, workspace laws, i18n check, fmt.
- `just check` - fmt + clippy (`-D warnings`) + workspace tests (`cargo-nextest`).
- `just verify-formal` - Stateright exhaustive models + Kani proofs + Lean 4 / Anneal checks.
- `just mutants-sim` - Mutation testing on `sim-math` (`cargo-mutants`).
- `just wasm-build` - Build `client-web` WASM bundle + `wasm-opt -Oz` + size ratchet check.
- `just run` - Serve WASM client and authoritative Bevy ECS WebSocket server locally on `127.0.0.1:4200`.

## Tracking & Decision Discipline

- Milestones live in `ROADMAP.md`.
- Task ownership and status live in `docs/tracker/tasks.tsv`.
- Append-only verified decisions and gate receipts live in `docs/tracker/decision-log.tsv`.
- Non-trivial architecture choices require a typed ADR under `docs/adr/ADR-NNNN-*.md`.
- Never claim a task done without running and recording the real verification command output.
