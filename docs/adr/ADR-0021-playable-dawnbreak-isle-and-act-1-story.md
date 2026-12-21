# ADR-0021: Playable Dawnbreak Isle Starter Sanctuary and Act I Story Engine

- **Status:** Accepted
- **Date:** 2026-12-19
- **Context Inputs:**
  - Canonical Lore & Act I Quests: `docs/lore/SOLVANE_LORE_BIBLE.md`, `docs/lore/ACT_1_STORYLINE_AND_QUESTS.md`, `docs/lore/LORE_STYLE_AND_CANON_GLOSSARY.md`
  - Island Sculpt Sheet & Onboarding Spec: `docs/design/DAWNBREAK_ISLE_LORE_AND_ONBOARDING.md`
  - Verified Blender 5.3.1 Runtime Assets: `assets/runtime/world_dawnbreak.glb` (`3.17 MiB`, `3,485` walkable cells, `0` overlaps), `assets/runtime/dawnbreak_meta.json`, `assets/runtime/dawnbreak_cast_pack.glb` (`2.18 MiB`, `NPC_ElderBellkeeper`, `Mob_HollowEcho`, `Mob_BellArchon_Boss`, `0` overlaps)

## 1. Decision

Mount **Dawnbreak Isle** as Solvane's live multiplayer floating starter sanctuary (`SpaceId::Dawnbreak = 2`) and launch **Act I Chapter 0 ("The First Chime")** plus the data-driven **Act I Quest & Dialogue Registry** (`Q0.1..Q0.5`, `Q1.1..Q1.3`, `Q2.1..Q2.4`, `Q3.1`, plus side quests and Silent Crypt hook) directly on top of our IT Hare SQLite DB Reactor (`ADR-0018`) and ADR-0019 Combat UX.

## 2. Architecture (Zero WASM Bloat)

1. **`SpaceId::Dawnbreak = 2` (`crates/kernel`, `crates/sim-core`, `crates/proto`):**
   - Represent Dawnbreak Isle's `112 x 96` (`0.5 m` cell) walkable mask and elevation planes analytically via its 10 canonical rectangles + 4 overrides from `DAWNBREAK_ISLE_LORE_AND_ONBOARDING.md` Section 3 (`< 500 B` of Rust code, zero large static grid tables in WASM!).
   - Place the canonical Dawnbreak landmarks & interactables:
     - **Elder Bellkeeper** standing stone at `(19, 66)`, player wake-up spawn on the Awakening Dais `(19, 69)`
     - **3 Starter Harvest Nodes** in Sun-Dew Meadow & Brook (`Ley Herb`, `Tide Pearl`, `Amber Shard`)
     - **Hollow Echo** tactical patrol in the **Resonance Ring** (`81` clear tactical tiles centered at `c58, r28`)
     - **Initiate Tally Altar** on the Forge plinth (`c92..94, r26..28`)
     - **Silent Crypt Gate** at `c100..102, r55..61` (Act I mini-dungeon lore & future boss teaser)
     - **Dawn-Skiff Boarding Jetty** at `c88..95, r76..87` descending cleanly to `SpaceId::Exterior` (Valdoria bridge lantern!) and supporting return travel between Valdoria and Dawnbreak Isle!
2. **Server-Authoritative Quest & Dialogue Engine (`crates/server-zone`, `crates/server-db`):**
   - Expose **`GET /api/quests`** returning the canonical Act I quest catalog (`Q0.1..Q0.5` Chapter 0 + mainland Act I preview quests `Q1.1..Q3.1`) with punchy `<= 2`-sentence NPC dialogue beats from `docs/lore/ACT_1_STORYLINE_AND_QUESTS.md`, objectives, milestone IDs, and rewards.
   - Expose **`POST /api/quests/complete`** (`{ char_id, quest_id }`) validating prerequisites & durable SQLite milestones (`dawnbreak_talk_elder`, `dawnbreak_gather_three`, `dawnbreak_win_ring`, `dawnbreak_forge_charm`, `dawnbreak_board_skiff`), awarding quest XP + Sunmarks once atomically (idempotent via durable milestone flags!), and returning the updated `CharacterSummary`.
   - New Level 1 characters without `dawnbreak_board_skiff` automatically spawn on `SpaceId::Dawnbreak` (Awakening Dais); veterans who already descended spawn on `SpaceId::Exterior` (Valdoria), with seamless return travel via the Dawn-Skiff / World Atlas!
3. **Client 3D Scene & Story Dialogue Overlay (`crates/client-web`):**
   - Load `world_dawnbreak.glb` and `dawnbreak_cast_pack.glb` (`NPC_ElderBellkeeper`, `Mob_HollowEcho`, plus `Mob_BellArchon_Boss` ready for the Belfry) cleanly when entering `SpaceId::Dawnbreak`, rendering sky-sanctuary lighting, floating island ambience, and live multiplayer peers sharing Dawnbreak Isle.
   - Render a sleek Midnight Teal & Gilded Ink **NPC Dialogue & Quest Card** in `crates/client-web/index.html` (`0` WASM bytes!) whenever interacting (`[F]` or click) with the Elder Bellkeeper, Initiate Tally Forge, Silent Crypt Gate, Dawn-Skiff, or mainland regional guides, automatically advancing the top-left `Chronicles` active objective!
4. **Hard WASM Ceiling (`<= 409,600 B`):**
   - Keep analytical Dawnbreak map geometry super lean and keep all quest copy, dialogue beats, and Chronicles card rendering in `server-zone` JSON + `crates/client-web/index.html` so `dist/client_web_bg.wasm` stays strictly **`<= 400 KiB`**.

## 3. Verification Gate
- `cargo test --workspace` (including full Dawnbreak walkability `3,485`-cell parity, `SpaceId::Dawnbreak` -> `SpaceId::Exterior` Dawn-Skiff descent, and idempotent `Q0.1..Q0.5` quest completion tests)
- `node --test crates/client-web/hud_test.mjs`
- `cargo clippy --workspace --all-targets -- -D warnings`
- `just pr-ready && just check-assets && just wasm-build` (`<= 409,600 B`)
- Live `1440x900` GPU QA walking a brand-new Level 1 hero through **Dawnbreak Isle** -> talking to **Elder Bellkeeper** -> gathering -> Resonance Ring battle vs **Hollow Echo** -> Initiate Tally Forge -> boarding the **Dawn-Skiff** into **Valdoria** (`0` console errors, `0` failed requests).
