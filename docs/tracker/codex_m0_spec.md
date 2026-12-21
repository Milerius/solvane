# Task T-005 Spec - Shared Wire Protocol, Headless Bevy Server & Playable WASM Client (M0)

## Goal
Complete Milestone M0 in `/Users/s/orca/projects/Gaming` by implementing `crates/proto`, `crates/server-zone`, and `crates/client-web` so a player can open `http://127.0.0.1:4200/` in a browser, switch languages (EN/FR/ES/PT/JA), sign in as Guest or Google preview, and play a real-time server-authoritative tactical turn-based match over binary WebSocket (`postcard`) backed by headless Bevy 0.20 ECS (`sim-core`).

## Strict Guardrails (Enforced by `just pr-ready`, `just check`, `just wasm-check`, `just wasm-build`)
- Read `AGENTS.md` and `ratchets.toml` first.
- ZERO `.unwrap()` or `.expect()` in production code (use `?`, `Option`/`Result`, or safe fallbacks).
- ZERO bare `#[allow(...)]` (if ever needed, use `#[expect(..., reason = "...")]`).
- ZERO functions > 85 lines (`clippy::too_many_lines` is denied).
- Public items must have doc comments (`missing_docs` is warned -> `-D warnings` fails on missing docs).
- `crates/client-web` must NEVER depend on `crates/server-zone`; `crates/server-zone` must NEVER depend on `crates/client-web` or `web-sys`.
- Keep `dist/client_web_bg.wasm` well under `wasm_gzip_kib_max = 1500` KiB (`just wasm-build` enforces this automatically).
- Keep UI clean, crisp, and minimal (functional M0 proof-of-architecture, not heavy visual art).

## Exact Deliverables

### 1. `crates/proto`
- Implement versioned `ClientEnvelope { version: u16, seq: u64, intent: ClientIntent }` where `ClientIntent` covers `Join { hero_name: String, locale: Locale }`, `Command(CombatCommand)`, `Reset`, `Ping { client_ms: u64 }`.
- Implement `ServerEnvelope`: `Welcome { version: u16, unit_id: UnitId, snapshot: MatchSnapshot }`, `StateUpdate { last_seq: u64, snapshot: MatchSnapshot, note: String }`, `Rejected { seq: u64, reason: String }`, `Pong { client_ms: u64 }`.
- Provide `encode_client`, `decode_client`, `encode_server`, `decode_server` using `postcard` and rejecting `version != PROTOCOL_VERSION`.
- Add unit tests verifying round-trip serialization and protocol version mismatch rejection.

### 2. `crates/server-zone`
- Implement IT Hare single-writer Room Actor (`room.rs`) owning a headless `bevy_ecs::World` created via `sim_core::spawn_starter_world()` and a per-session monotonic `last_seq: u64` idempotency guard (duplicate `seq <= last_seq` is ignored safely without double-applying commands, matching `testing/protocol-models`).
- Process intents from a bounded `tokio::sync::mpsc::channel(128)`. On accepted `CombatCommand::EndTurn`, automatically run `sim_core::run_enemy_turns(&mut world)` and broadcast the new `MatchSnapshot`.
- Serve Axum router on `BIND_ADDR` (default `127.0.0.1:4200`):
  - `GET /health` -> JSON `{"status":"ok","protocol":1}`
  - `GET /ws` -> binary WebSocket upgrading a client connection, decoding `ClientEnvelope` via `proto::decode_client`, routing to the Room Actor, and forwarding `ServerEnvelope` frames.
  - Fallback static files from `dist/` via `tower_http::services::ServeDir::new("dist")`.
- Add unit/async tests proving: join -> move -> cast -> duplicate `seq` ignored (AP not double-spent) -> end turn -> enemy moves/acts -> reset.

### 3. `crates/client-web`
- Create `crates/client-web/index.html` loading `./client_web.js` (`init()`), containing a clean dark-slate layout:
  - Top bar: Game title (translated via `crates/i18n`), Language dropdown (`en`/`fr`/`es`/`pt`/`ja`), connection status + RTT ping ms + server revision `#N`.
  - Auth bar / gate: Hero name input, `"Play as Guest"` button, `"Continue with Google (Preview)"` button (both connect to `ws://<host>/ws` and send `ClientIntent::Join`).
  - Center `<canvas id="board" width="760" height="440">`: clean isometric 7x7 diamond grid rendered from authoritative `MatchSnapshot`, using shared `sim-core` (`TacticalBoard::has_line_of_sight`, `manhattan_distance`) locally in WASM for **0ms hover previews** (teal valid MP move cells, amber valid LoS cast cells, muted red blocked-LoS cells, pillar blocks, unit circles with HP/shield/AP/MP labels).
  - Bottom tactical bar: 3 spell buttons (`Spell 1 · 2 AP`, `Spell 2 · 3 AP`, `Spell 3 · 2 AP + Shield`), `End Turn` button, `Reset Arena` button, status banner.
- Wire Bevy ECS (`bevy_ecs::World` storing local `ClientState` resource + `MatchSnapshot`) in `crates/client-web/src/lib.rs`, connecting over binary `web_sys::WebSocket` (`BinaryType::Arraybuffer`), encoding `ClientEnvelope` with monotonic `seq` via `proto::encode_client`, and re-rendering the canvas & HUD immediately on every `ServerEnvelope` or hover/click event.

## Verification Commands You MUST Run Before Finishing
1. `just fmt-fix`
2. `just pr-ready`
3. `just check`
4. `just wasm-check`
5. `just wasm-build`
Report exact command outputs and the measured `dist/client_web_bg.wasm` size in KiB.
