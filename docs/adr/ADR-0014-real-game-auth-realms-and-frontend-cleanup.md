# ADR-0014: Real-Game Auth, Revocable Sessions, Realm Directory & Frontend Cleanup

- **Status:** Accepted
- **Date:** 2026-12-18
- **Scope:** Phase 1 + Phase 2 of the Real Game Slice (Cleanup, Login/Logout, Server/Realm Selection, Cinematic 3D Backdrop)

## Context

Through Waves 1 to 9, Solvane proved its deterministic Rust/Bevy ECS core, Sun-Ink Couture 6-class 3D rigs, Wakfu/Dofus-inspired tactical combat, realistic 3D flora, formal proofs (Kani, Stateright, Lean 4), and live 60-bot networking (`120 FPS`, `0.1 ms` server tick, `< 400 KiB` raw WASM).

However, opening the client still behaves like a technical sandbox: it silently creates a guest account, drops the player directly into Valdoria, leaves the bot-spawner debug widget visible in the HUD, and lacks real sign-in, password registration, logout revocation, or realm selection.

## Decision

1. **Real Accounts with Zero New Crypto Dependencies (`crates/auth`)**
   - Implement RFC 6070 PBKDF2-HMAC-SHA256 (`100_000` iterations, 16-byte CSPRNG salt, constant-time verification) on top of the existing FIPS 180-4 SHA-256 and HMAC primitives in `crates/auth/src/crypto.rs`.
   - Extend `Account` with backward-compatible `#[serde(default)]` fields (`username`, `email`, `password_hash`, `session_epoch`, `preferred_realm`) and `Character` with `realm_id` (defaulting to `"orelia"` for existing snapshots).
   - Support username/email + password registration and sign-in, in-place Guest-to-Account upgrade preserving all characters and progression, and Google OAuth initiation. Never serialize `password_hash` in any API response.

2. **Epoch-Revocable Sessions & Real Logout**
   - Upgrade `SessionSigner` to version 2 carrying `session_epoch: u64` (remaining backward-compatible with version 1 tokens as epoch `0`).
   - `POST /api/auth/logout` atomically increments `account.session_epoch`, immediately invalidating previous bearer tokens across both HTTP routes and `/ws/world` WebSocket handshakes with zero unbounded revocation memory growth.

3. **Authoritative Realm Directory (`GET /api/realms`, `POST /api/auth/realm`)**
   - Publish a canonical realm catalog (`orelia` EU-West Classic Recommended, `vespera` NA-East Pioneer, `kaelis` Asia-Pacific Classic) with live online counts, status, ruleset metadata, and per-account character counts per realm.
   - Persist `preferred_realm` and realm-scoped character lookup so Phase 3 (5-slot Character Select + 3D Character Creation Studio) slots directly between Server Select and In-World play.

4. **Cinematic Live 3D Backdrop & Clean Game State Machine (`crates/client-web`)**
   - Boot the WebGL2 world renderer immediately in `backdrop` mode (slow scenic orbit over Valdoria, no WebSocket until entering a realm, no player input, no speech bubbles).
   - Add `Game::enter_world(...)` and `Game::leave_world()` so switching realms or logging out reuses all already-uploaded GLBs with zero page reload.
   - Build full-screen **Title & Login** and **Server / Realm Select** overlays in the approved **Warm Sun-Ink Parchment, Deep Indigo Ink & Gold Filigree** aesthetic, localized across all 5 languages (`EN`, `FR`, `ES`, `PT`, `JA`).
   - Hide the Wave 9 bot-spawner and network crowd telemetry widget behind an explicit `F3` / `?dev=1` Dev Diagnostics toggle and add a clean `ESC` System Menu (`Switch Realm`, `Upgrade Account`, `Dev Diagnostics`, `Log Out`, `Resume`).

## Guardrails & Verification

- Keep `just pr-ready`, `just check`, `just check-assets`, `just wasm-build` (`<= 400 KiB` raw WASM), `just kani`, and `just lean-check` green.
- Verify the full live browser flow (`Login -> Register -> Realm Select -> Enter World -> System Menu -> Switch Realm -> Log Out -> Verify Revoked Token -> Guest Play -> Upgrade Guest`) at `1440x900` with `0` console errors and `0` failed requests.
