# ADR-0015: Character Select Carousel & Full-Screen 3D Character Creation Studio

- **Status:** Accepted
- **Date:** 2026-12-19
- **Scope:** Phase 3 of the Real Game Slice (Multi-Character Realm Roster, Active Character Binding, Safe Delete, and Full-Screen 3D Sun-Ink Couture Character Creation Studio)

## Context

Phase 1 and Phase 2 ([ADR-0014](ADR-0014-real-game-auth-realms-and-frontend-cleanup.md)) established real accounts, PBKDF2 passwords, epoch-revocable logout, the 3-realm directory (`Orelia`, `Vespera`, `Kaelis`), and the live 3D orbiting backdrop. However, clicking `Enter Realm` still auto-provisions a single placeholder Aegiswarden and drops directly into Valdoria without letting players view their realm roster, hold multiple heroes, or craft their own hero in a dedicated creation studio.

## Decision

1. **Multi-Character Realm Roster (`crates/auth`, `crates/server-zone`)**
   - Support up to `MAX_CHARACTERS_PER_REALM = 5` heroes per account per realm (`StoreError::RosterFull` -> `409 Conflict "roster_full"`).
   - Enforce case-insensitive per-account per-realm character name uniqueness (`StoreError::NameTaken` -> `409 Conflict "name_taken"`), while preserving idempotent retries on `(account_id, realm_id, request_id)`.
   - Persist `active_char_by_realm: BTreeMap<String, CharId>` on `Account` (`#[serde(default)]` for seamless migration) so `Account::active_character()` and `/ws/world` spawn the exact selected hero with zero wire-protocol changes (`world.v8` stays byte-compatible).
   - Add `POST /api/character/select` (`{ char_id }`) and `POST /api/character/delete` (`{ char_id, confirm_name }` requiring exact trimmed name confirmation).
   - Allow `POST /api/auth/realm` to accept optional `"create_starter": false` so the Phase 3 UI selects a realm without fabricating a placeholder hero.

2. **3D Studio Dais & Authoritative Spell Previews (`crates/client-web/src`, `crates/i18n`)**
   - Extend `Game` with a lean `set_studio(active, appearance, equipment, offset_x, pose)` stage mode that frames the selected hero on Valdoria's sunlit Sunburst Compass dais using the existing `Camera::fit` pipeline, supports 360-degree pointer-drag turntable rotation, scroll zoom, and live animation poses (`Idle`, `Stride`, `Wave`), while suppressing world movement/combat input.
   - Export authoritative per-class spell preview stats from `sim_core` so the Creation Studio renders live AP/LP/range/element data alongside `spells_atlas.webp` with zero duplicated spell tables.
   - Add complete 5-locale (`EN`, `FR`, `ES`, `PT`, `JA`) translations for Character Select, Creation Studio, Delete confirmation, Order roles/lore/difficulty, and `Switch Character` in the `ESC` System Menu.

3. **Real 5-Screen Game Flow (`crates/client-web/index.html`)**
   - `Login -> Server Select -> Character Select Carousel (0..5 slots) <-> 3D Character Creation Studio -> In-World` (plus `Switch Character` and `Switch Realm` in the `ESC` System Menu).
   - Styled in the approved **Warm Sun-Ink Parchment, Deep Indigo Ink & Gold Filigree** design language.

## Guardrails & Verification

- Keep `just pr-ready`, `just check`, `just check-assets`, `just wasm-build` (`<= 400 KiB` raw WASM), and release `server-zone` green.
- Verify the full live browser journey at `1440x900` (`Realm Select -> Empty Roster / Creation Studio -> Inspect all 6 Orders & Spell Previews -> Customize Body/Face/Hair/4-Zone Dyes/Pose -> Create Hero -> Character Select Carousel -> Create 2nd Hero -> Switch & Rotate Live 3D Heroes -> Enter World as Hero #2 -> ESC Switch Character -> Delete Hero with Name Confirmation`) with `0` console errors and `0` failed requests.
