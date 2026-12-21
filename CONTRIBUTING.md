# Contributing to Solvane

Welcome! Solvane uses strict mechanical guardrails (`ratchets.toml` + `tooling/xtask`) and Tier-3 formal verification so the codebase stays fast, clean, and bug-resistant as it scales.

## Architecture Boundaries (Mechanically Enforced)

1. **`crates/sim-math`** stays zero-dependency pure scalar Rust (verified by `cargo-kani`, Lean 4, and `cargo-mutants`).
2. **`crates/kernel`** has zero Bevy and zero IO.
3. **`crates/sim-core`** is pure deterministic Bevy 0.20 ECS simulation (`bevy_ecs` + `kernel` + `sim-math` only). Never import `tokio`, `axum`, `web-sys`, or wall-clock time.
4. **`crates/client-web`** never depends on `crates/server-zone`, and `crates/server-zone` never depends on rendering crates.
5. **WASM ceiling:** `dist/client_web_bg.wasm` must stay `<= 768 KiB` (`786,432` bytes). Keep rich UI, catalogs, and icons in external ES modules/assets (`0` WASM bytes).

## Code Quality Ratchets (`ratchets.toml`)

Run `just pr-ready` before every commit. Ceilings only move down:
- Rust files `<= 500` lines; frontend `.html`/`.css`/`.js`/`.mjs` files `<= 450` lines.
- Functions `<= 85` lines (`clippy::too_many_lines` denied).
- Zero `.unwrap()` / `.expect()` in production code, zero `unsafe_code`, zero bare `#[allow(...)]` (use `#[expect(..., reason = "...")]`).
- Zero missing i18n keys across `EN`, `FR`, `ES`, `PT`, and `JA`.
- Zero U+2014 or U+2013 dashes anywhere in code or docs.

## Pull Request Checklist

1. `just pr-ready` passes cleanly.
2. `just check` passes (`cargo clippy --workspace --all-targets -- -D warnings` + all workspace tests).
3. `node --test crates/client-web/*_test.mjs` passes.
4. `just wasm-build` passes within the `768 KiB` ceiling.
5. If you modify `sim-math`, `sim-core` combat/dungeons, `kernel` paperdoll/deck, or auth/economy rules, run `just verify-formal` and update `testing/formal-manifest.toml`.
6. Keep all contributions 100% original (clean-room only; never submit third-party proprietary assets or code).
